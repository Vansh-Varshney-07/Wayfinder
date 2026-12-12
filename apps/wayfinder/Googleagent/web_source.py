"""Read a user-selected saved HTML page without opening any links."""
from html.parser import HTMLParser
from urllib.parse import urlsplit
import re


class SavedPage(HTMLParser):
    ignored = {"script", "style", "template", "noscript", "svg", "iframe", "object"}
    blocks = {"p", "div", "h1", "h2", "h3", "h4", "h5", "h6", "section",
              "article", "li", "tr", "br", "title", "blockquote", "pre"}

    def __init__(self):
        super().__init__()
        self.skip = []
        self.lines = []
        self.url = ""

    def handle_starttag(self, tag, attrs):
        if tag in self.ignored:
            self.skip.append(tag)
        elif not self.skip:
            if tag == "link" and not self.url:
                fields = dict(attrs)
                if "canonical" in (fields.get("rel") or "").lower().split():
                    link = fields.get("href") or ""
                    try:
                        parts = urlsplit(link)
                        if (parts.scheme == "https" and parts.hostname and not parts.username
                                and not parts.password and not re.search(r"[\s<>]", link)):
                            self.url = parts._replace(query="", fragment="").geturl()
                    except ValueError:
                        pass
            if tag in self.blocks:
                self.lines.append("\n")
            if tag in {"td", "th"}:
                self.lines.append(" ")

    def handle_endtag(self, tag):
        if self.skip and tag == self.skip[-1]:
            self.skip.pop()
        elif not self.skip and tag in self.blocks:
            self.lines.append("\n")

    def handle_data(self, data):
        if not self.skip:
            self.lines.append(re.sub(r"\s+", " ", data))


def saved_page(data):
    page = SavedPage()
    page.feed(data.decode("utf-8-sig"))
    page.close()
    body = "\n".join(line.strip() for line in "".join(page.lines).splitlines() if line.strip())
    if not body:
        raise ValueError("No text")
    origin = "Declared URL (unverified): " + page.url if page.url else "Original URL unavailable"
    return origin + "\n\n" + body
