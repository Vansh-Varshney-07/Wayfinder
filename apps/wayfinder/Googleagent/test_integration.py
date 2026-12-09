import base64
from datetime import timedelta
from email.message import Message
import hashlib
from io import BytesIO
import json
from pathlib import Path
from threading import Thread
from types import SimpleNamespace
import unittest
from unittest.mock import patch
from urllib.parse import parse_qs, urlencode, urlsplit
from urllib.request import ProxyHandler, build_opener
from zipfile import ZipFile

import google_connection as oauth
from meeting_agent import artifact_package
from tool_catalog import catalog
from transcription import GOOGLE_CHUNK_BYTES, TranscriptionError, local_segments, transcript


class AgentIntegrationTests(unittest.TestCase):
    def test_desktop_tool_library_matches_registry(self):
        library = json.loads(Path(__file__).with_name("tool_library.json").read_text(encoding="utf-8"))
        registry = catalog()
        self.assertEqual(library["version"], registry.pop("version"))
        expected = {name: tool.get("approval_required", False)
                    for tools in registry.values() for name, tool in tools.items()}
        actions = [action for group in library["groups"] for action in group["actions"]]
        self.assertEqual(len(actions), len(expected))
        self.assertEqual({name: approval for name, _, approval in actions}, expected)
        for group in library["groups"]:
            self.assertTrue(all(group[key].strip() for key in ("name", "source", "description", "requires")))
            self.assertTrue(group["actions"])
            self.assertTrue(all(label.strip() for _, label, _ in group["actions"]))

    def test_package_only_contains_text_and_word_documents(self):
        example = json.loads(Path(__file__).with_name("example.json").read_text(encoding="utf-8"))
        package = artifact_package(**example)
        self.assertEqual(package, artifact_package(**example))
        self.assertEqual(package["workspace_id"], "example-workspace")
        self.assertEqual(len(package["files"]), 3)
        for file in package["files"]:
            content = base64.b64decode(file["bytes_base64"], validate=True)
            self.assertEqual(hashlib.sha256(content).hexdigest(), file["sha256"])
            if file["name"].endswith(".docx"):
                with ZipFile(BytesIO(content)) as word_file:
                    self.assertIsNone(word_file.testzip())
                    self.assertIn(b"Supplier comparison brief", word_file.read("word/document.xml"))
                    self.assertIn(b"Sources: 00:00:04, 00:00:11", word_file.read("word/document.xml"))
            else:
                self.assertTrue(file["name"].endswith(".txt"))
                self.assertTrue(content.decode("utf-8"))

    def test_local_mode_accepts_in_memory_pcm_and_is_the_default(self):
        pcm = b"\0\0" * 16_000
        audio = SimpleNamespace()

        def recognize(waveform, **_):
            self.assertIs(waveform, audio)
            return [SimpleNamespace(start=0.05, text="Hello")], None

        class Samples:
            def __itruediv__(self, divisor):
                self_test.assertEqual(divisor, 32_768.0)
                return audio

        def frombuffer(source, *, dtype):
            self.assertEqual(source, pcm)
            self.assertEqual(dtype, "<i2")
            return SimpleNamespace(astype=lambda _: Samples())

        self_test = self
        array_sdk = SimpleNamespace(frombuffer=frombuffer, float32="float32")
        sdk = SimpleNamespace(WhisperModel=lambda *_, **__: SimpleNamespace(transcribe=recognize))
        with patch.dict("sys.modules", {"faster_whisper": sdk, "numpy": array_sdk}):
            result = transcript(pcm, local=lambda audio: local_segments(audio, Path(__file__).parent, "cpu", "en-US"))
        self.assertEqual(result, [{"id": "s1", "start_ms": 50, "speaker": None, "text": "Hello"}])

    def test_google_mode_refuses_without_meeting_consent(self):
        with self.assertRaisesRegex(TranscriptionError, "Approve"):
            transcript(b"\0\0", "google", language="en-US", google=lambda _: self.fail("Cloud call"))

    def test_google_mode_sends_inline_chunks_with_continuous_timestamps(self):
        sizes = []

        def recognize(request):
            self.assertNotIn("uri", request)
            sizes.append(len(request["content"]))
            word = SimpleNamespace(start_offset=timedelta(milliseconds=50))
            choice = SimpleNamespace(transcript="Hello", words=[word])
            return SimpleNamespace(results=[SimpleNamespace(alternatives=[choice])])

        result = transcript(b"\0" * (GOOGLE_CHUNK_BYTES + 3_200), "google",
                            allow_cloud=True, language="en-US", google=recognize)
        self.assertEqual(sizes, [GOOGLE_CHUNK_BYTES, 3_200])
        self.assertEqual([item["start_ms"] for item in result], [50, 50_050])

    def test_pkce_and_callback_validate_state_and_host(self):
        self.assertEqual(oauth.challenge("dBjftJeZ4CVP-mB92K27uhbUJU1p1r_wW1gFWFOEjXk"),
                         "E9Melhoa2OwvFrEMTJguCHaoeK1t8URWbuGJSstw-cM")
        headers = Message()
        headers["Host"] = "127.0.0.1:19999"
        callback = "/?state=expected&code=example"
        self.assertEqual(oauth.callback_result(callback, headers, headers["Host"], "expected"), "example")
        self.assertIsNone(oauth.callback_result(callback, headers, headers["Host"], "wrong"))
        self.assertIsNone(oauth.callback_result(callback, headers, "127.0.0.1:20000", "expected"))
        with self.assertRaisesRegex(oauth.ConnectionError, "declined"):
            oauth.callback_result("/?state=expected&error=access_denied",
                                  headers, headers["Host"], "expected")

    def test_google_identity_requires_exact_permissions_and_verified_email(self):
        scopes = oauth.IDENTITY | {oauth.SCOPES["docs"]}
        response = {"access_token": "synthetic", "scope": " ".join(scopes), "token_type": "Bearer"}

        def profile(_url, *, authorization):
            self.assertEqual(authorization, "synthetic")
            return {"sub": "stable-id", "email": "user@example.com", "email_verified": True}

        self.assertEqual(oauth.verify_account(response, "user@example.com", scopes, profile), "stable-id")
        with_alias = {**response, "scope": response["scope"].replace(oauth.EMAIL_SCOPE, "email")}
        self.assertEqual(oauth.verify_account(with_alias, "user@example.com", scopes, profile), "stable-id")
        with self.assertRaisesRegex(oauth.ConnectionError, "different account"):
            oauth.verify_account(response, "wrong@example.com", scopes, profile)
        with self.assertRaisesRegex(oauth.ConnectionError, "different permissions"):
            oauth.verify_account(response, "user@example.com", oauth.IDENTITY, profile)

    def test_loopback_receives_the_browser_callback(self):
        received = []

        def open_browser(url):
            query = parse_qs(urlsplit(url).query)
            redirect = query["redirect_uri"][0]
            callback = redirect + "?" + urlencode({"code": "synthetic", "state": query["state"][0]})

            def respond():
                with build_opener(ProxyHandler({})).open(callback, timeout=3) as response:
                    received.append(response.status)

            thread = Thread(target=respond)
            thread.start()
            threads.append(thread)
            return True

        threads = []
        result, redirect = oauth.authorization_code(
            {"client_id": "synthetic"}, oauth.IDENTITY, "user@example.com", "verifier",
            open_browser=open_browser, wait=4,
        )
        for thread in threads:
            thread.join(timeout=4)
        self.assertEqual(received, [200])
        self.assertEqual(result, "synthetic")
        self.assertTrue(redirect.startswith("http://127.0.0.1:"))

    def test_connect_and_refresh_keep_tokens_in_credential_storage(self):
        scopes = oauth.IDENTITY | {oauth.SCOPES["docs"]}
        reply = {"access_token": "synthetic", "token_type": "Bearer", "scope": " ".join(scopes),
                 "refresh_token": "initial"}
        profile = {"sub": "id", "email": "user@example.com", "email_verified": True}
        client = {"client_id": "synthetic", "client_secret": "example"}
        original_verify = oauth.verify_account
        # Inject responses for verification without contacting Google or accessing real credentials.
        with (
            patch.object(oauth, "authorization_code", return_value=("code", "redirect")),
            patch.object(oauth, "google_request", return_value=reply),
            patch.object(oauth, "verify_account", side_effect=lambda reply, account, scopes:
                         original_verify(reply, account, scopes, lambda *args, **kwargs: profile)),
            patch.object(oauth, "write_secret") as save,
            patch.object(oauth, "read_secret", return_value='{"subject":"id","refresh_token":"initial"}'),
        ):
            oauth.connect(client, "target", "user@example.com", scopes)
            self.assertEqual(json.loads(save.call_args.args[1]), {"subject": "id", "refresh_token": "initial"})
            reply["refresh_token"] = "rotated"
            oauth.check_connection(client, "target", "user@example.com", scopes)
            self.assertEqual(json.loads(save.call_args.args[1]), {"subject": "id", "refresh_token": "rotated"})

    def test_google_credential_targets_separate_workspace_account_and_capability(self):
        client = {"client_id": "a-client.apps.googleusercontent.com"}
        targets = {oauth.credential_target(client, workspace, capability, account)
                   for workspace in ("one", "two") for capability in ("gmail", "docs")
                   for account in ("one@example.com", "two@example.com")}
        self.assertEqual(len(targets), 8)
        self.assertTrue(all("example.com" not in target for target in targets))


if __name__ == "__main__":
    unittest.main()
