"""Developer Google Desktop OAuth client. Run outside the meeting worker."""

import argparse
from base64 import urlsafe_b64encode
from contextlib import contextmanager
import hashlib
from http.server import BaseHTTPRequestHandler, HTTPServer
import json
import os
from pathlib import Path
import secrets
import sys
import time
from urllib.error import HTTPError, URLError
from urllib.parse import parse_qs, urlencode, urlsplit
from urllib.request import HTTPRedirectHandler, Request, build_opener
import webbrowser

from windows_credentials import delete_secret, read_secret, write_secret


AUTHORIZE = "https://accounts.google.com/o/oauth2/v2/auth"
TOKEN = "https://oauth2.googleapis.com/token"
REVOKE = "https://oauth2.googleapis.com/revoke"
USERINFO = "https://openidconnect.googleapis.com/v1/userinfo"
IDENTITY = frozenset({"openid", "https://www.googleapis.com/auth/userinfo.email"})
SCOPES = {
    "gmail": "https://www.googleapis.com/auth/gmail.send",
    "calendar": "https://www.googleapis.com/auth/calendar.events",
    "docs": "https://www.googleapis.com/auth/drive.file",
}
CALLBACK = "/"
EMAIL_SCOPE = "https://www.googleapis.com/auth/userinfo.email"
SCOPE_LABELS = {**{scope: name for name, scope in SCOPES.items()},
                "openid": "Google account identity", EMAIL_SCOPE: "verified Google email"}


class ConnectionError(Exception):
    """An actionable connection failure without a token or raw provider body."""


class RefuseRedirects(HTTPRedirectHandler):
    def redirect_request(self, req, fp, code, msg, headers, newurl):
        return None


def google_request(url, *, form=None, authorization=None):
    data = urlencode(form).encode("ascii") if form is not None else None
    headers = {"Accept": "application/json"}
    if authorization:
        headers["Authorization"] = f"Bearer {authorization}"
    request = Request(url, data=data, headers=headers)
    try:
        with build_opener(RefuseRedirects()).open(request, timeout=15) as response:
            if url == REVOKE:
                return {}
            raw = response.read(65_537)
            if len(raw) > 65_536:
                raise ConnectionError("Google returned an oversized response.")
            value = json.loads(raw)
            if not isinstance(value, dict):
                raise ConnectionError("Google returned an unexpected response.")
            return value
    except HTTPError as error:
        raise ConnectionError(f"Google returned HTTP {error.code}. For expired consent, reconnect.") from None
    except (URLError, TimeoutError, ValueError, RecursionError):
        raise ConnectionError("Could not complete the Google request.") from None


def load_client(path):
    try:
        with path.open(encoding="utf-8-sig") as stream:
            client = json.loads(stream.read(32_769))["installed"]
        if not isinstance(client, dict):
            raise TypeError
        client_id = client["client_id"]
        client_secret = client["client_secret"]
        if not isinstance(client_id, str) or not client_id.endswith(".apps.googleusercontent.com"):
            raise ValueError
        if not isinstance(client_secret, str) or not client_secret:
            raise ValueError
    except (OSError, TypeError, ValueError, KeyError):
        raise ConnectionError(f"Save the downloaded Desktop OAuth client JSON at {path}.") from None
    return {"client_id": client_id, "client_secret": client_secret}


def challenge(verifier):
    return urlsafe_b64encode(hashlib.sha256(verifier.encode("ascii")).digest()).rstrip(b"=").decode("ascii")


def callback_result(path, headers, expected_host, expected_state):
    try:
        parsed = urlsplit(path)
        if parsed.path != CALLBACK or headers.get_all("Host") != [expected_host]:
            return None
        query = parse_qs(parsed.query, max_num_fields=20)
    except ValueError:
        return None
    state = query.get("state", [])
    if len(state) != 1 or not state[0].isascii() or not secrets.compare_digest(state[0], expected_state):
        return None
    if "error" in query:
        raise ConnectionError("Google sign-in was declined or could not finish.")
    codes = query.get("code", [])
    return codes[0] if len(codes) == 1 and len(codes[0]) <= 4096 else None


class LoopbackServer(HTTPServer):
    def get_request(self):
        connection, address = super().get_request()
        connection.settimeout(2)
        return connection, address


def authorization_code(client, scopes, account, verifier, *, open_browser=webbrowser.open, wait=180):
    state = secrets.token_urlsafe(32)
    outcome = []

    class CallbackHandler(BaseHTTPRequestHandler):
        def log_message(self, *_args):
            return

        def do_GET(self):
            try:
                code = callback_result(self.path, self.headers, host, state)
            except ConnectionError as error:
                outcome.append(error)
                self.respond(400, b"Google sign-in was declined. Return to Wayfinder.")
                return
            if code is None:
                self.respond(400, b"This is not an active Wayfinder sign-in callback.")
                return
            outcome.append(code)
            self.respond(200, b"Google returned a response. Return to Wayfinder to finish sign-in.")

        def respond(self, status, message):
            self.send_response(status)
            self.send_header("Content-Type", "text/plain; charset=utf-8")
            self.send_header("Cache-Control", "no-store")
            self.send_header("Referrer-Policy", "no-referrer")
            self.end_headers()
            self.wfile.write(message)

    with LoopbackServer(("127.0.0.1", 0), CallbackHandler) as server:
        host = f"127.0.0.1:{server.server_port}"
        redirect = f"http://{host}"
        url = AUTHORIZE + "?" + urlencode({
            "client_id": client["client_id"],
            "redirect_uri": redirect,
            "response_type": "code",
            "scope": " ".join(sorted(scopes)),
            "state": state,
            "code_challenge": challenge(verifier),
            "code_challenge_method": "S256",
            "access_type": "offline",
            "prompt": "consent select_account",
            "login_hint": account,
        })
        if not open_browser(url):
            raise ConnectionError("Could not open the system browser.")
        deadline = time.monotonic() + wait
        while not outcome and time.monotonic() < deadline:
            server.timeout = min(1, max(0, deadline - time.monotonic()))
            server.handle_request()
    if not outcome:
        raise ConnectionError("Google sign-in timed out.")
    if isinstance(outcome[0], ConnectionError):
        raise outcome[0]
    return outcome[0], redirect


def verify_account(response, account, scopes, request=google_request):
    token = response.get("access_token")
    granted = response.get("scope")
    token_type = response.get("token_type")
    if not isinstance(token, str) or not token or not isinstance(token_type, str) or token_type.lower() != "bearer":
        raise ConnectionError("Google did not return a usable access token.")
    if not isinstance(granted, str):
        raise ConnectionError("Google returned no permission list. Reconnect and review the consent screen.")
    actual = {EMAIL_SCOPE if scope == "email" else scope for scope in granted.split()}
    if actual != scopes:
        details = []
        if missing := scopes - actual:
            details.append("missing " + ", ".join(sorted(SCOPE_LABELS.get(scope, "requested access")
                                                         for scope in missing)))
        if extra := actual - scopes:
            details.append(f"{len(extra)} unexpected permission(s)")
        raise ConnectionError(f"Google returned different permissions than requested ({'; '.join(details)}).")
    profile = request(USERINFO, authorization=token)
    subject = profile.get("sub")
    email = profile.get("email")
    if not isinstance(subject, str) or not subject or not isinstance(email, str):
        raise ConnectionError("Google did not return a verified account identity.")
    if profile.get("email_verified") is not True or email.casefold() != account.casefold():
        raise ConnectionError("Google signed in a different account. Choose the requested account.")
    return subject


def credential_target(client, workspace, capability, account):
    identity = json.dumps([client["client_id"], workspace, capability, account.casefold()]).encode("utf-8")
    return "Wayfinder/Googleagent/" + hashlib.sha256(identity).hexdigest()


@contextmanager
def connection_lock(settings_directory, target):
    import msvcrt

    lock_path = settings_directory / (target.rsplit("/", 1)[-1] + ".lock")
    with lock_path.open("a+b") as lock:
        lock.seek(0)
        try:
            msvcrt.locking(lock.fileno(), msvcrt.LK_NBLCK, 1)
        except OSError:
            raise ConnectionError("This Google connection is already being updated.") from None
        yield  # Closing the handle releases the lock, including on errors.


def connect(client, target, account, scopes):
    verifier = secrets.token_urlsafe(64)
    code, redirect = authorization_code(client, scopes, account, verifier)
    response = google_request(TOKEN, form={
        **client, "code": code, "code_verifier": verifier, "redirect_uri": redirect,
        "grant_type": "authorization_code",
    })
    subject = verify_account(response, account, scopes)
    refresh_token = response.get("refresh_token")
    if not isinstance(refresh_token, str) or not refresh_token:
        raise ConnectionError("Google did not return a refresh token. Reconnect with consent.")
    write_secret(target, json.dumps({"subject": subject, "refresh_token": refresh_token}))


def saved_connection(target):
    try:
        return json.loads(read_secret(target))
    except OSError as error:
        if getattr(error, "winerror", None) == 1168:
            raise ConnectionError("No saved Google connection was found. Run connect and approve access.") from None
        raise


def check_connection(client, target, account, scopes, *, expected_subject=None):
    record = saved_connection(target)
    if expected_subject is not None and record["subject"] != expected_subject:
        raise ConnectionError("The saved connection does not match the requested Google account.")
    response = google_request(TOKEN, form={
        **client, "refresh_token": record["refresh_token"], "grant_type": "refresh_token",
    })
    # OAuth permits omission when the grant is unchanged.
    response.setdefault("scope", " ".join(scopes))
    if verify_account(response, account, scopes) != record["subject"]:
        raise ConnectionError("The saved connection no longer matches the authorized account.")
    refresh_token = response.get("refresh_token")
    if isinstance(refresh_token, str) and refresh_token:
        write_secret(target, json.dumps({**record, "refresh_token": refresh_token}))
    return response["access_token"]


def refresh_saved_connection(settings_directory, workspace, capability, account, expected_subject):
    """Refresh a host-selected grant. The host must check permission again before dispatch."""
    if capability not in SCOPES or not expected_subject:
        raise ConnectionError("Select a verified Google connection for this operation.")
    client = load_client(settings_directory / "oauth-client.json")
    target = credential_target(client, workspace, capability, account)
    with connection_lock(settings_directory, target):
        return check_connection(client, target, account, IDENTITY | {SCOPES[capability]},
                                expected_subject=expected_subject)


def probe_workspace_api(capability, access_token, request=None):
    """Verify endpoint access without returning content or performing an external write."""
    from google_tools import CALENDAR, DRIVE, ToolError, google_json

    endpoints = {
        "docs": DRIVE + "?pageSize=1&fields=kind",
        "calendar": CALENDAR + "primary/events?maxResults=1&fields=kind",
    }
    if capability not in endpoints:
        raise ConnectionError("Gmail send-only permission supports the sign-in check. Delivery needs a reviewed send.")
    try:
        call = request if request is not None else google_json
        reply = call(endpoints[capability], access_token)
    except ToolError as error:
        raise ConnectionError(str(error)) from None
    expected = "drive#fileList" if capability == "docs" else "calendar#events"
    if reply.get("kind") != expected:
        raise ConnectionError("Google returned an unexpected result from the connection check.")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("command", choices=("connect", "check", "probe", "disconnect"))
    parser.add_argument("--account", required=True)
    parser.add_argument("--workspace", required=True)
    parser.add_argument("--capability", required=True, choices=SCOPES)
    arguments = parser.parse_args()
    try:
        local_appdata = os.environ.get("LOCALAPPDATA")
        if sys.platform != "win32" or not local_appdata:
            raise ConnectionError("The development connection requires Windows Credential Manager.")
        settings_directory = Path(local_appdata) / "Wayfinder" / "Googleagent"
        client = load_client(settings_directory / "oauth-client.json")
        target = credential_target(client, arguments.workspace, arguments.capability, arguments.account)
        scopes = IDENTITY | {SCOPES[arguments.capability]}
        with connection_lock(settings_directory, target):
            if arguments.command == "connect":
                connect(client, target, arguments.account, scopes)
            elif arguments.command == "check":
                check_connection(client, target, arguments.account, scopes)
            elif arguments.command == "probe":
                token = check_connection(client, target, arguments.account, scopes)
                probe_workspace_api(arguments.capability, token)
            else:
                record = saved_connection(target)
                google_request(REVOKE, form={"token": record["refresh_token"]})
                delete_secret(target)
    except ConnectionError as error:
        print(str(error), file=sys.stderr)
        return 2
    except (OSError, ValueError, KeyError, TypeError):
        print("The connection could not be opened or updated. Check Windows Credential Manager or reconnect.",
              file=sys.stderr)
        return 2
    print({"connect": "Google connection saved.", "check": "Google connection verified.",
           "probe": "Google endpoint access verified without changing remote data.",
           "disconnect": "Google authorization revoked and local credential removed."}[arguments.command])
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
