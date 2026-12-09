"""Optional public research through Gemini's Google Search grounding."""

import json
import re
from urllib.error import URLError
from urllib.parse import urlsplit
from urllib.request import Request, build_opener

from google_connection import RefuseRedirects
from google_tools import MAX_RESPONSE, ToolError, checked_text, text


SCHEMA = {"type": "object", "additionalProperties": False,
          "required": ["query"], "properties": {"query": text(500)}}


def run_request(model, api_key, payload):
    request = Request(
        f"https://generativelanguage.googleapis.com/v1beta/models/{model}:generateContent",
        data=json.dumps(payload).encode("utf-8"),
        headers={"Content-Type": "application/json", "x-goog-api-key": api_key},
    )
    try:
        with build_opener(RefuseRedirects()).open(request, timeout=30) as reply:
            raw = reply.read(MAX_RESPONSE + 1)
        if len(raw) <= MAX_RESPONSE:
            return json.loads(raw)
    except (URLError, OSError, ValueError, RecursionError):
        pass
    raise ToolError("unavailable", "Google Search did not return a usable response.")


def search_public_web(query, *, authorize, transport=run_request):
    """Authorize just the reviewed public query and resolve a configured model and key."""
    query = checked_text(query, 500, "public search query")
    configuration = authorize(query)
    if configuration is None:
        raise ToolError("denied", "This query was not approved for public search.")
    model, key = configuration
    if (not isinstance(model, str) or not re.fullmatch(r"gemini-[A-Za-z0-9][A-Za-z0-9_.-]{0,80}", model)
            or not isinstance(key, str) or not key.isascii() or not re.fullmatch(r"[A-Za-z0-9_-]{10,200}", key)):
        raise ToolError("unavailable", "Configure an authorized Gemini model and API key.")
    response = transport(model, key, {
        "contents": [{"parts": [{"text": query}]}],
        "tools": [{"google_search": {}}],
        "generationConfig": {"maxOutputTokens": 2_048},
    })
    try:
        candidate = response["candidates"][0]
        answer = "\n".join(
            part["text"] for part in candidate["content"]["parts"] if "text" in part and not part.get("thought")
        ).strip()
        grounding = candidate["groundingMetadata"]
        chunks = grounding.get("groundingChunks", [])
        sources = []
        for chunk in chunks:
            website = chunk.get("web", {})
            url = website.get("uri", "")
            parsed = urlsplit(url)
            if (parsed.scheme == "https" and parsed.hostname and parsed.username is None
                    and parsed.password is None and len(url) <= 4_096):
                sources.append({"title": str(website.get("title", ""))[:250], "url": url})
    except (KeyError, IndexError, TypeError, ValueError, AttributeError):
        raise ToolError("unverified", "Google Search returned no verifiable grounded result.") from None
    if not answer or not sources:
        raise ToolError("unverified", "Google Search returned no source-backed answer.")
    return {"answer": answer, "sources": sources[:20]}
