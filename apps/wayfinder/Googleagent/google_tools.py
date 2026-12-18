"""Google Workspace adapters for use by the trusted Wayfinder host."""

from base64 import urlsafe_b64encode
from dataclasses import dataclass, field
from datetime import datetime, timedelta
from email.errors import HeaderParseError
from email.headerregistry import Address
from email.message import EmailMessage
from email.policy import SMTP
import hashlib
import json
import re
import secrets
from urllib.error import HTTPError, URLError
from urllib.parse import quote, urlencode, urlsplit
from urllib.request import Request, build_opener

from google_connection import RefuseRedirects, SCOPES


GMAIL = "https://gmail.googleapis.com/gmail/v1/users/me/messages/send"
CALENDAR = "https://www.googleapis.com/calendar/v3/calendars/"
DOCS = "https://docs.googleapis.com/v1/documents/"
DRIVE = "https://www.googleapis.com/drive/v3/files"
UPLOAD = "https://www.googleapis.com/upload/drive/v3/files"
DOC_TYPE = "application/vnd.google-apps.document"
MAX_RESPONSE = 2_000_000


class ToolError(ValueError):
    def __init__(self, status, message):
        super().__init__(message)
        self.status = status


def text(limit, *, multiline=False):
    return {"type": "string", "minLength": 1, "maxLength": limit,
            "pattern": r"^[^\x00-\x1f\x7f]+$" if not multiline else r"^[^\x00]*$"}


EMAILS = {"type": "array", "minItems": 1, "maxItems": 20,
          "uniqueItems": True, "items": {"type": "string", "format": "email", "maxLength": 254}}
TIME = {"type": "string", "format": "date-time"}


def definition(capability, writes, required, **properties):
    return {
        "capability": capability,
        "approval_required": writes,
        "input_schema": {"type": "object", "additionalProperties": False,
                         "required": required.split(), "properties": properties},
    }


TOOLS = {
    "docs.read": definition("docs", False, "document_id", document_id=text(256)),
    "docs.create": definition("docs", True, "title body", title=text(250),
                              body=text(100_000, multiline=True)),
    "calendar.list": definition("calendar", False, "calendar_id start end",
                                calendar_id=text(254), start=TIME, end=TIME, page_token=text(500)),
    "calendar.create": definition("calendar", True, "calendar_id title start end attendees",
                                  calendar_id=text(254), title=text(250), start=TIME, end=TIME,
                                  attendees=EMAILS, description=text(8_000, multiline=True)),
    "gmail.send": definition("gmail", True, "to subject body", to=EMAILS,
                             subject=text(250), body=text(32_000, multiline=True)),
}


def checked_text(value, limit, label, *, multiline=False):
    forbidden = r"[\x00-\x08\x0b\x0c\x0e-\x1f\x7f]" if multiline else r"[\x00-\x1f\x7f]"
    if (not isinstance(value, str) or not value.strip() or len(value) > limit
            or re.search(forbidden, value) or re.search(r"[\ud800-\udfff]", value)):
        raise ToolError("invalid_input", f"Provide valid {label}.")
    return value


def addresses(value):
    if not isinstance(value, list) or not 1 <= len(value) <= 20:
        raise ToolError("invalid_input", "Provide one to twenty explicit email addresses.")
    result = []
    for address in value:
        cleaned = checked_text(address, 254, "email address")
        try:
            parsed = Address(addr_spec=cleaned)
        except (ValueError, IndexError, HeaderParseError) as error:
            raise ToolError("invalid_input", "Provide plain email addresses without display names.") from error
        if not (parsed.username and parsed.domain and cleaned.isascii() and cleaned == parsed.addr_spec):
            raise ToolError("invalid_input", "Provide plain email addresses without display names.")
        result.append(cleaned)
    if len(set(address.casefold() for address in result)) != len(result):
        raise ToolError("invalid_input", "Remove duplicate email addresses.")
    return result


def date_time(value):
    value = checked_text(value, 32, "date and time")
    if not re.fullmatch(r"\d{4}-\d{2}-\d{2}T\d{2}:\d{2}:\d{2}(?:Z|[+-]\d{2}:\d{2})", value, re.ASCII):
        raise ToolError("invalid_input", "Use a date and time with an explicit UTC offset.")
    try:
        return datetime.fromisoformat(value)
    except ValueError as error:
        raise ToolError("invalid_input", "Use a valid date, time, and UTC offset.") from error


def google_id(value, name):
    value = checked_text(value, 256, name)
    if not re.fullmatch(r"[A-Za-z0-9_.@+\-]+", value) or value in {".", ".."}:
        raise ToolError("invalid_input", f"Provide a valid {name}, without a URL.")
    return value


def validate(name, arguments):
    schema = TOOLS[name]["input_schema"]
    if (not isinstance(arguments, dict) or not set(schema["required"]) <= arguments.keys()
            or not arguments.keys() <= schema["properties"].keys()):
        raise ToolError("invalid_input", "The tool request has missing or unexpected fields.")
    clean = {}
    for key, value in arguments.items():
        if key in {"calendar_id", "document_id"}:
            clean[key] = google_id(value, key.replace("_", " "))
        elif key in {"to", "attendees"}:
            clean[key] = addresses(value)
        elif key in {"start", "end"}:
            clean[key] = date_time(value).isoformat()
        else:
            clean[key] = checked_text(value, schema["properties"][key]["maxLength"],
                                      key.replace("_", " "), multiline=key in {"description", "body"})
    if "start" in clean:
        interval = date_time(clean["end"]) - date_time(clean["start"])
        if not timedelta(0) < interval <= timedelta(days=31):
            raise ToolError("invalid_input", "Choose an end after the start, within 31 days.")
    return clean


def canonical(value):
    return json.dumps(value, sort_keys=True, separators=(",", ":"), ensure_ascii=True)


@dataclass(frozen=True)
class ToolRequest:
    name: str
    workspace_id: str
    account_subject: str
    intent_id: str
    arguments_json: str = field(repr=False)

    @property
    def fingerprint(self):
        return hashlib.sha256(canonical([
            1, self.workspace_id, self.account_subject, self.intent_id,
            self.name, json.loads(self.arguments_json),
        ]).encode("ascii")).hexdigest()


@dataclass(frozen=True)
class CredentialGrant:
    """Issued only by the trusted host after checking current authority."""

    workspace_id: str
    account_subject: str
    email: str
    scope: str
    fingerprint: str
    access_token: str = field(repr=False)


def prepare(name, arguments, *, workspace_id, account_subject, intent_id):
    if name not in TOOLS:
        raise ToolError("invalid_input", "The Google tool name is unknown.")
    return ToolRequest(
        name, checked_text(workspace_id, 128, "workspace"),
        checked_text(account_subject, 128, "Google account identity"),
        checked_text(intent_id, 128, "intent identity"), canonical(validate(name, arguments)),
    )


def google_json(url, token, *, body=None, content_type="application/json"):
    parsed = urlsplit(url)
    if parsed.scheme != "https" or parsed.netloc not in {
        "www.googleapis.com", "gmail.googleapis.com", "docs.googleapis.com",
    }:
        raise ToolError("denied", "The Google destination is outside this adapter.")
    headers = {"Accept": "application/json", "Authorization": f"Bearer {token}"}
    if body is not None:
        headers["Content-Type"] = content_type
    request = Request(url, headers=headers, data=body)
    try:
        with build_opener(RefuseRedirects()).open(request, timeout=20) as reply:
            payload = reply.read(MAX_RESPONSE + 1)
            if len(payload) > MAX_RESPONSE:
                raise ValueError
            value = json.loads(payload)
            if not isinstance(value, dict):
                raise ValueError
            return value
    except HTTPError as error:
        code = error.code
        if code in {401, 403}:
            raise ToolError("access_denied", "Google denied access. Check the account grant.") from None
        if code == 404 and body is None:
            raise ToolError("not_found", "The Google item is unavailable.") from None
        if code == 429:
            raise ToolError("rate_limited", "Google returned a quota or rate limit.") from None
        if code in {400, 404, 422}:
            raise ToolError("rejected", "Google rejected the request.") from None
    except (URLError, OSError, ValueError, RecursionError):
        pass
    status = "needs_reconciliation" if body is not None else "unavailable"
    raise ToolError(status, "Google did not confirm the outcome. Check before retrying.")


def remote_id(response, key, *, write=False):
    try:
        return google_id(response.get(key), "provider item ID")
    except ToolError:
        raise ToolError("needs_reconciliation" if write else "unavailable",
                        "Google did not return a usable item ID.") from None


def docs_receipt(response, *, write):
    item_id = remote_id(response, "id", write=write)
    return {"status": "confirmed", "id": item_id,
            "url": f"https://docs.google.com/document/d/{quote(item_id, safe='')}/edit"}


def date_fields(args):
    return {"start": {"dateTime": args["start"]}, "end": {"dateTime": args["end"]}}


def dispatch(tool, *, authorize, verify_only=False, transport=google_json):
    """Resolve the live grant and handle one reviewed request or read-only receipt check."""
    if tool.name not in TOOLS:
        raise ToolError("invalid_input", "The Google tool name is unknown.")
    try:
        args = json.loads(tool.arguments_json)
    except (ValueError, RecursionError):
        raise ToolError("invalid_input", "The reviewed request is not valid JSON.") from None
    if prepare(tool.name, args, workspace_id=tool.workspace_id,
               account_subject=tool.account_subject, intent_id=tool.intent_id) != tool:
        raise ToolError("denied", "The reviewed arguments changed.")
    spec = TOOLS[tool.name]
    grant = authorize(tool, verify_only)
    if (not isinstance(grant, CredentialGrant) or not grant.access_token
            or (grant.workspace_id, grant.account_subject, grant.scope, grant.fingerprint) != (
                tool.workspace_id, tool.account_subject, SCOPES[spec["capability"]], tool.fingerprint)):
        raise ToolError("denied", "The workspace, account, scope, or reviewed action did not match.")

    def get(url):
        return transport(url, grant.access_token)

    def post(url, payload):
        return transport(url, grant.access_token, body=canonical(payload).encode("ascii"))

    marker = tool.fingerprint
    if verify_only:
        return verify_receipt(tool.name, args, marker, get)
    if tool.name == "docs.read":
        document = get(DOCS + quote(args["document_id"], safe=""))
        doc_id = remote_id(document, "documentId")
        if doc_id != args["document_id"]:
            raise ToolError("unavailable", "Google returned a different document.")
        return {"id": doc_id, "title": document.get("title"), "first_tab": document.get("body")}
    if tool.name == "docs.create":
        boundary = "wayfinder-" + secrets.token_hex(16)
        metadata = {"name": args["title"], "mimeType": DOC_TYPE, "appProperties": {"wayfinderIntent": marker}}
        payload = (
            f"--{boundary}\r\nContent-Type: application/json; charset=UTF-8\r\n\r\n"
            f"{canonical(metadata)}\r\n--{boundary}\r\nContent-Type: text/plain; charset=UTF-8\r\n\r\n"
            f"{args['body']}\r\n--{boundary}--\r\n"
        ).encode("utf-8")
        url = UPLOAD + "?" + urlencode({"uploadType": "multipart", "fields": "id,mimeType,appProperties"})
        reply = transport(url, grant.access_token, body=payload,
                          content_type=f"multipart/related; boundary={boundary}")
        if reply.get("mimeType") != DOC_TYPE or not has_marker(reply, marker):
            raise ToolError("needs_reconciliation", "Google did not confirm the document and its reference.")
        return docs_receipt(reply, write=True)
    if tool.name.startswith("calendar."):
        url = CALENDAR + quote(args["calendar_id"], safe="") + "/events"
        if tool.name == "calendar.list":
            query = {"timeMin": args["start"], "timeMax": args["end"], "maxResults": 50,
                     "singleEvents": "true", "orderBy": "startTime",
                     "fields": "nextPageToken,items(id,summary,start,end,status,htmlLink)"}
            if "page_token" in args:
                query["pageToken"] = args["page_token"]
            return get(url + "?" + urlencode(query))
        event = post(url + "?sendUpdates=all", {
            "id": marker, "summary": args["title"], **date_fields(args),
            "attendees": [{"email": address} for address in args["attendees"]],
            "description": args.get("description", ""),
            "extendedProperties": {"private": {"wayfinderIntent": marker}},
        })
        return calendar_receipt(event, marker, args)

    sender = addresses([grant.email])[0]
    mail = EmailMessage(policy=SMTP)
    mail["From"] = sender
    mail["To"] = ", ".join(args["to"])
    mail["Subject"] = args["subject"]
    mail["Message-ID"] = f"<{marker}@wayfinder.invalid>"
    mail.set_content(args["body"])
    reply = post(GMAIL, {"raw": urlsafe_b64encode(mail.as_bytes()).decode("ascii")})
    return {"status": "confirmed", "id": remote_id(reply, "id", write=True),
            "message_id": str(mail["Message-ID"])}


def has_marker(item, marker):
    properties = item.get("appProperties")
    return isinstance(properties, dict) and properties.get("wayfinderIntent") == marker


def calendar_receipt(event, marker, args):
    properties = event.get("extendedProperties")
    private = properties.get("private") if isinstance(properties, dict) else None
    try:
        times_match = all(datetime.fromisoformat(event[key]["dateTime"]) == date_time(args[key])
                          for key in ("start", "end"))
        guests = sorted(item["email"].casefold() for item in event["attendees"])
    except (KeyError, TypeError, ValueError, AttributeError):
        times_match = False
    if (not times_match or guests != sorted(email.casefold() for email in args["attendees"])
            or event.get("attendeesOmitted") or event.get("summary") != args["title"]
            or event.get("description", "") != args.get("description", "")
            or event.get("id") != marker or not isinstance(private, dict)
            or private.get("wayfinderIntent") != marker or event.get("status") != "confirmed"):
        raise ToolError("needs_reconciliation", "Google did not confirm the matching calendar event.")
    return {"status": "confirmed", "id": marker}


def verify_receipt(name, args, marker, get):
    if name == "calendar.create":
        url = CALENDAR + quote(args["calendar_id"], safe="") + "/events/" + marker
        try:
            return calendar_receipt(get(url), marker, args)
        except ToolError as error:
            if error.status != "not_found":
                raise
    elif name == "docs.create":
        query = {"q": f"trashed = false and appProperties has {{ key='wayfinderIntent' and value='{marker}' }}",
                 "fields": "nextPageToken,incompleteSearch,files(id,mimeType,appProperties)", "pageSize": 10}
        files = []
        seen = set()
        for _ in range(5):
            result = get(DRIVE + "?" + urlencode(query))
            page = result.get("files")
            if result.get("incompleteSearch") or not isinstance(page, list) or len(files) + len(page) > 1:
                break
            files.extend(page)
            token = result.get("nextPageToken")
            if token is None:
                if (files and isinstance(files[0], dict) and files[0].get("mimeType") == DOC_TYPE
                        and has_marker(files[0], marker)):
                    return docs_receipt(files[0], write=True)
                break
            if not isinstance(token, str) or not 0 < len(token) <= 2048 or token in seen:
                break
            seen.add(token)
            query["pageToken"] = token
    elif name == "gmail.send":
        return {"status": "needs_reconciliation", "message_id": f"<{marker}@wayfinder.invalid>"}
    else:
        raise ToolError("invalid_input", "Receipt checks are for previously attempted writes.")
    return {"status": "needs_reconciliation"}
