from email.message import Message
import unittest
from unittest.mock import Mock, patch
import public_page as page


class PublicPageTests(unittest.TestCase):
    def test_scope(self):
        self.assertEqual(page.destination("https://example.org/docs"), ("example.org", "/docs"))
        for url in ("http://example.org/", "https://localhost/", "https://user@example.org/",
                    "https://example.org:8443/", "https://example.org/?secret", "https://127.0.0.1/"):
            with self.assertRaises(ValueError):
                page.destination(url)

    def test_mixed_resolution_denied(self):
        for address in ("127.0.0.1", "169.254.169.254", "10.0.0.1", "224.0.0.1"):
            with patch.object(page.socket, "getaddrinfo", return_value=[
                    (0, 0, 0, "", (ip, 443)) for ip in ("8.8.8.8", address)]):
                with self.assertRaises(ValueError):
                    page.resolve("example.org")

    def test_read_only(self):
        response = Mock(status=200, headers=Message())
        response.headers["Content-Type"] = "text/html"
        response.getheader.return_value = "identity"
        response.read.return_value = b"<script>hidden()</script><p>evidence</p>"
        text = page.extract(response, "https://example.org/")["text"]
        self.assertNotIn("hidden", text)
        self.assertIn("evidence", text)
        response.read.return_value = b"x" * 1000001
        with self.assertRaises(ValueError):
            page.extract(response, "https://example.org/")
        response.status = 302
        with self.assertRaises(ValueError):
            page.extract(response, "https://example.org/")

    def test_link_discovery(self):
        links = page.Links("https://example.org/")
        links.feed('<a href="/docs">Docs</a><a href="//other.com/">Offsite</a>'
                   '<a href="/docs">Repeat</a><a href="javascript:void(0)">Script</a>')
        self.assertEqual(links.urls, ["https://example.org/docs"])
