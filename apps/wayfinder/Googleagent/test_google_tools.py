from base64 import urlsafe_b64decode
from email import policy
from email.parser import BytesParser
from io import BytesIO
import json
import os
from pathlib import Path
from types import SimpleNamespace
import unittest
from unittest.mock import patch
from urllib.error import HTTPError
from urllib.parse import parse_qs, urlsplit

from capture_tool import list_microphones, microphone_pcm
from google_connection import ConnectionError, SCOPES
import google_connection
from google_tools import CredentialGrant, ToolError, dispatch, google_json, prepare
from research_tool import search_public_web
from tool_catalog import catalog


def request(name, **arguments):
    return prepare(name, arguments, workspace_id="workspace", account_subject="google-subject",
                   intent_id="intent-one")


def grant(tool, _verify_only, *, workspace="workspace", fingerprint=None, scope=None):
    capability = catalog()["workspace"][tool.name]["capability"]
    return CredentialGrant(workspace, "google-subject", "host@example.com", scope or SCOPES[capability],
                           fingerprint or tool.fingerprint, "synthetic-access-token")


class GoogleToolsTests(unittest.TestCase):
    def test_access_is_bound_to_scope_workspace_and_exact_arguments(self):
        tool = request("docs.create", title="Meeting notes", body="Approved text")
        edited = request("docs.create", title="Meeting notes", body="Edited text")
        for permission in [
            lambda *_: None,
            lambda tool, mode: grant(tool, mode, workspace="other"),
            lambda tool, mode: grant(tool, mode, fingerprint=edited.fingerprint),
            lambda tool, mode: grant(tool, mode, scope=SCOPES["gmail"]),
        ]:
            with self.assertRaisesRegex(ToolError, "did not match"):
                dispatch(tool, authorize=permission, transport=lambda *_: self.fail("Unexpected dispatch"))

    def test_docs_upload_uses_a_single_write_with_private_marker(self):
        tool = request("docs.create", title="Meeting notes", body="Review ₹100 and T&Cs.")

        def transport(url, _token, *, body, content_type):
            self.assertEqual(parse_qs(urlsplit(url).query)["uploadType"], ["multipart"])
            self.assertTrue(content_type.startswith("multipart/related; boundary="))
            self.assertIn(b'"wayfinderIntent":"' + tool.fingerprint.encode("ascii"), body)
            self.assertIn("Review ₹100 and T&Cs.".encode("utf-8"), body)
            return {"id": "new-doc", "mimeType": "application/vnd.google-apps.document",
                    "appProperties": {"wayfinderIntent": tool.fingerprint}}

        receipt = dispatch(tool, authorize=grant, transport=transport)
        self.assertEqual(receipt["url"], "https://docs.google.com/document/d/new-doc/edit")

    def test_docs_read_requires_the_requested_id_and_returns_the_first_tab(self):
        tool = request("docs.read", document_id="existing-doc")
        body = {"content": [{"paragraph": {"elements": [{"textRun": {"content": "Meeting"}}]}}]}

        def transport(url, _token):
            self.assertTrue(url.endswith("/existing-doc"))
            return {"documentId": "existing-doc", "title": "Meeting", "body": body}

        self.assertEqual(dispatch(tool, authorize=grant, transport=transport)["first_tab"], body)

    def test_reconciliation_only_reads_and_missing_result_remains_uncertain(self):
        tool = request("docs.create", title="Meeting notes", body="Notes")

        def transport(url, _token):
            self.assertIn(tool.fingerprint, parse_qs(urlsplit(url).query)["q"][0])
            return {"files": []}

        self.assertEqual(dispatch(tool, authorize=grant, verify_only=True, transport=transport),
                         {"status": "needs_reconciliation"})

    def test_document_reconciliation_follows_pages_without_replaying_writes(self):
        tool = request("docs.create", title="Notes", body="Reviewed")
        doc = {"id": "file-1", "mimeType": "application/vnd.google-apps.document",
               "appProperties": {"wayfinderIntent": tool.fingerprint}}

        def check(first, last):
            pages = iter([{"files": first, "nextPageToken": "a+b"}, last])
            def transport(url, _token):
                page = next(pages)
                if page is last:
                    self.assertEqual(parse_qs(urlsplit(url).query)["pageToken"], ["a+b"])
                return page
            return dispatch(tool, authorize=grant, verify_only=True, transport=transport)["status"]

        self.assertEqual(check([], {"files": [doc]}), "confirmed")
        self.assertEqual(check([doc], {"files": [doc]}), "needs_reconciliation")
        self.assertEqual(check([doc], {"files": [], "nextPageToken": "a+b"}), "needs_reconciliation")
        self.assertEqual(check([doc], {"files": [], "incompleteSearch": True}), "needs_reconciliation")

    def test_calendar_create_honors_reviewed_calendar_zone_and_invitees(self):
        tool = request("calendar.create", title="Follow-up", calendar_id="calendar@example.com",
                       start="2026-12-10T10:00:00+05:30", end="2026-12-10T10:30:00+05:30",
                       attendees=["attendee@example.com"])

        def transport(url, _token, *, body):
            self.assertIn("/calendar%40example.com/events?sendUpdates=all", url)
            payload = json.loads(body)
            self.assertEqual(payload["start"], {"dateTime": "2026-12-10T10:00:00+05:30"})
            self.assertEqual(payload["attendees"], [{"email": "attendee@example.com"}])
            self.assertEqual(payload["id"], tool.fingerprint)
            return {**payload, "status": "confirmed"}

        self.assertEqual(dispatch(tool, authorize=grant, transport=transport)["status"], "confirmed")
        lookup = lambda *_: {"id": tool.fingerprint, "status": "confirmed", "summary": "Follow-up",
            "attendees": [{"email": "attendee@example.com"}],
            "start": {"dateTime": "2026-12-10T04:30:00Z"}, "end": {"dateTime": "2026-12-10T05:00:00Z"},
            "extendedProperties": {
            "private": {"wayfinderIntent": tool.fingerprint},
        }}
        self.assertEqual(dispatch(tool, authorize=grant, verify_only=True, transport=lookup)["id"],
                         tool.fingerprint)
        for changed in ({"status": "cancelled"}, {"attendees": []}, {"summary": "Other"},
                        {"end": {"dateTime": "2026-12-10T05:30:00Z"}}, {"start": {}}):
            with self.assertRaises(ToolError) as error:
                dispatch(tool, authorize=grant, verify_only=True, transport=lambda *_: {**lookup(), **changed})
            self.assertEqual(error.exception.status, "needs_reconciliation")

    def test_calendar_list_reuses_checked_range_and_page_token(self):
        tool = request("calendar.list", calendar_id="primary", start="2026-12-10T10:00:00Z",
                       end="2026-12-10T11:00:00Z", page_token="more+results")

        def transport(url, _token):
            query = parse_qs(urlsplit(url).query)
            self.assertEqual(query["pageToken"], ["more+results"])
            self.assertEqual(query["timeMin"], ["2026-12-10T10:00:00+00:00"])
            return {"items": []}

        self.assertEqual(dispatch(tool, authorize=grant, transport=transport), {"items": []})

    def test_gmail_builds_exact_plain_text_and_uses_the_authorized_sender(self):
        tool = request("gmail.send", to=["invitee@example.com"], subject="Meeting", body="Here are the notes.")

        def transport(url, _token, *, body):
            self.assertTrue(url.endswith("/users/me/messages/send"))
            raw = urlsafe_b64decode(json.loads(body)["raw"])
            message = BytesParser(policy=policy.default).parsebytes(raw)
            self.assertEqual(message["From"].addresses[0].addr_spec, "host@example.com")
            self.assertEqual(message["To"].addresses[0].addr_spec, "invitee@example.com")
            self.assertEqual(message["Subject"], "Meeting")
            self.assertEqual(message.get_body().get_content().strip(), "Here are the notes.")
            return {"id": "mail-id"}

        self.assertEqual(dispatch(tool, authorize=grant, transport=transport)["id"], "mail-id")
        unclear = dispatch(tool, authorize=grant, verify_only=True, transport=lambda *_: self.fail("Network"))
        self.assertEqual(unclear["status"], "needs_reconciliation")

    def test_invalid_header_and_ambiguous_calendar_time_are_rejected_before_dispatch(self):
        for email in ["invitee@example.com\nBcc: other@example.com", "Invitee <invitee@example.com>", "a@"]:
            with self.subTest(email=email), self.assertRaises(ToolError):
                request("gmail.send", to=[email], subject="Meeting", body="Notes")
        with self.assertRaisesRegex(ToolError, "explicit UTC offset"):
            request("calendar.create", calendar_id="primary", title="Meeting", start="2026-12-10T09:00:00",
                    end="2026-12-10T10:00:00Z", attendees=["invitee@example.com"])

    def test_saved_account_subject_is_checked_before_refresh(self):
        with (patch.object(google_connection, "read_secret", return_value='{"subject":"other"}'),
              patch.object(google_connection, "google_request") as network):
            with self.assertRaisesRegex(ConnectionError, "does not match"):
                google_connection.check_connection({}, "test", "person@example.com", set(),
                                                   expected_subject="selected")
            network.assert_not_called()

    def test_write_error_status_is_safe_and_no_request_is_replayed(self):
        url = "https://www.googleapis.com/drive/v3/files"
        for status, expected in [(403, "access_denied"), (429, "rate_limited"),
                                 (409, "needs_reconciliation"), (503, "needs_reconciliation")]:
            remote = HTTPError(url, status, "Private provider error", {}, None)
            with self.subTest(status=status), patch("google_tools.build_opener") as opener:
                request = opener.return_value.open
                request.side_effect = remote
                with self.assertRaises(ToolError) as caught:
                    google_json(url, "synthetic", body=b"{}")
                self.assertEqual(caught.exception.status, expected)
                self.assertNotIn("Private", str(caught.exception))
                request.assert_called_once()

    def test_read_only_probe_never_requests_a_document_or_mail_body(self):
        def probe(url, token):
            self.assertEqual(token, "synthetic-token")
            self.assertEqual(parse_qs(urlsplit(url).query), {"pageSize": ["1"], "fields": ["kind"]})
            return {"kind": "drive#fileList"}

        google_connection.probe_workspace_api("docs", "synthetic-token", probe)
        with self.assertRaisesRegex(ConnectionError, "reviewed send"):
            google_connection.probe_workspace_api("gmail", "synthetic-token",
                                                  lambda *_: self.fail("Unexpected request"))

    def test_research_requires_approval_and_returns_only_grounded_sources(self):
        def transport(_model, _key, payload):
            self.assertEqual(payload["contents"], [{"parts": [{"text": "Public railway history"}]}])
            return {"candidates": [{
                "content": {"parts": [{"text": "First answer."}]},
                "groundingMetadata": {"groundingChunks": [
                    {"web": {"title": "Railway museum", "uri": "https://example.com/history"}},
                    {"web": {"title": "Invalid", "uri": "file:///secret.txt"}},
                ]},
            }]}

        self.assertEqual(search_public_web("Public railway history",
            authorize=lambda query: ("gemini-test", "synthetic-key"), transport=transport)["sources"],
            [{"title": "Railway museum", "url": "https://example.com/history"}])
        with self.assertRaisesRegex(ToolError, "not approved"):
            search_public_web("Private query", authorize=lambda _: None, transport=lambda *_: self.fail("Network"))

    @unittest.skipUnless(os.name == "nt", "Windows audio entry point")
    def test_microphone_discovery_accepts_audio_only(self):
        listing = (
            b'[dshow @ 123] "Camera" (video)\n'
            b'[dshow @ 123] "Microphone" (audio)\n'
            b'[dshow @ 123]  Alternative name "@device_hidden"\n'
            b'[dshow @ 123] DirectShow audio devices\n'
            b'[dshow @ 123] "Headset mic"\n'
        )
        devices = list_microphones(Path("C:/tools/ffmpeg.exe"),
                                   run=lambda *_, **__: SimpleNamespace(stderr=listing))
        self.assertEqual(devices, ["Microphone", "Headset mic"])
        unavailable = b"[in#0 @ 123] Could not enumerate audio only devices (or none found)."
        self.assertEqual(list_microphones(Path("C:/tools/ffmpeg.exe"),
                         run=lambda *_, **__: SimpleNamespace(stderr=unavailable)), [])

    @unittest.skipUnless(os.name == "nt", "Windows audio entry point")
    def test_microphone_only_launches_after_authorization_and_closes_the_pipe(self):
        path = Path("C:/tools/ffmpeg.exe")
        with self.assertRaisesRegex(ToolError, "not approved"):
            with microphone_pcm(path, "Test mic", seconds=10, authorize=lambda *_: False,
                                launch=lambda *_args, **_kwargs: self.fail("Unexpected capture")):
                self.fail("Unexpected capture")

        class SimulatedCapture:
            stdout = BytesIO(b"\0\0")
            stopped = False

            def poll(self):
                return 0 if self.stopped else None

            def kill(self):
                self.stopped = True

            def wait(self):
                return 0

        process = SimulatedCapture()

        def launch(args, **settings):
            self.assertEqual(args[-1], "pipe:1")
            self.assertIn("audio=Test mic", args)
            self.assertFalse(settings["shell"])
            return process

        with microphone_pcm(path, "Test mic", seconds=10, authorize=lambda *_: True, launch=launch) as pcm:
            self.assertEqual(pcm.read(), b"\0\0")
        self.assertTrue(process.stopped)
        self.assertTrue(process.stdout.closed)


if __name__ == "__main__":
    unittest.main()
