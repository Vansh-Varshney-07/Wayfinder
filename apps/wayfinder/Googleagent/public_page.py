"""Read one approved public HTTPS page without cookies, redirects or subresources."""
import http.client
import ipaddress
import json
import re
import socket
import ssl
import sys
from urllib.parse import urlsplit, urljoin
from html.parser import HTMLParser
from web_source import saved_page


def destination(url):
    if not re.fullmatch(r"https://[a-zA-Z0-9.-]+(?:/[a-zA-Z0-9._~/-]*)?", url) or len(url) > 1024:
        raise ValueError()
    parts = urlsplit(url)
    host = parts.hostname
    if not host or "." not in host or not host.split(".")[-1].isalpha():
        raise ValueError()
    if any(not re.fullmatch(r"[a-z0-9](?:[a-z0-9-]{0,61}[a-z0-9])?", label)
           for label in host.split(".")):
        raise ValueError()
    return host, parts.path or "/"


def resolve(host):
    addresses = socket.getaddrinfo(host + ".", 443, socket.AF_INET, socket.SOCK_STREAM)
    for entry in addresses:
        ip = ipaddress.ip_address(entry[4][0])
        if not ip.is_global or ip.is_multicast or ip.is_reserved:
            raise ValueError()
    return addresses[0][4][0]


class Links(HTMLParser):
    def __init__(self, url):
        super().__init__()
        self.url = url
        self.urls = []

    def handle_starttag(self, tag, attrs):
        if tag != "a" or len(self.urls) >= 20:
            return
        try:
            link = urljoin(self.url, dict(attrs).get("href") or "")
            if (destination(link)[0] == destination(self.url)[0]
                    and link != self.url and link not in self.urls):
                self.urls.append(link)
        except ValueError:
            pass


def extract(response, url):
    if response.status != 200 or response.getheader("Content-Encoding", "identity") != "identity":
        raise ValueError()
    kind = response.headers.get_content_type()
    if kind not in ("text/html", "text/plain"):
        raise ValueError()
    data = response.read(1_000_001)
    if len(data) > 1_000_000:
        raise ValueError()
    text = saved_page(data) if kind == "text/html" else data.decode("utf-8-sig")
    if not text.strip() or len(text.encode()) > 80000:
        raise ValueError()
    links = Links(url)
    if kind == "text/html":
        links.feed(data.decode("utf-8-sig"))
        links.close()
    return {"text": text, "links": links.urls}


def fetch(url):
    host, path = destination(url)
    address = resolve(host)
    context = ssl.create_default_context()
    connection = http.client.HTTPSConnection(host, timeout=8, context=context)
    # Keep the hostname for SNI and certificate validation. Connect only to the checked IP.
    with socket.create_connection((address, 443), timeout=8) as raw:
        with context.wrap_socket(raw, server_hostname=host) as stream:
            connection.sock = stream
            connection.request("GET", path, headers={"Connection": "close", "Accept": "text/html, text/plain"})
            with connection.getresponse() as response:
                return extract(response, url)


if __name__ == "__main__":
    try:
        result = fetch(json.load(sys.stdin)["url"])
    except Exception:
        result = {"error": "Cannot read page. Use a direct public HTTPS address with short UTF-8 HTML or text and no redirect."}
    sys.stdout.buffer.write(json.dumps({"version": 1, **result}, ensure_ascii=False).encode())
