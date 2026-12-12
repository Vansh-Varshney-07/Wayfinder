"""Check or refresh the reviewed native UI source fingerprint in the guidelines."""

import argparse
import hashlib
from pathlib import Path
import re
from tempfile import NamedTemporaryFile


ROOT = Path(__file__).resolve().parents[1]
DESKTOP = ROOT / "apps/wayfinder/desktop"
GUIDE = ROOT / "docs/design/UI-UX-GUIDELINES.md"
MARKER = re.compile(r"(?m)^<!-- wayfinder-desktop-ui-source: (pending|[0-9a-f]{64}) -->(?=\r?$)")


def source_snapshot():
    views = (path for path in (DESKTOP / "src").rglob("*.rs") if path.name != "workspace_store.rs")
    assets = (
        path for path in (DESKTOP / "assets").rglob("*")
        if path.is_file() and path.suffix.lower() in {".ttf", ".otf", ".png", ".svg", ".ico", ".webp", ".mask", ".rgba"}
    )
    webview = DESKTOP.parent / "webview"
    web_sources = [path for path in (webview / "frontend").rglob("*") if path.is_file() and path.suffix in {".ts", ".tsx", ".css", ".html"}]
    sources = sorted([DESKTOP / "Cargo.toml", DESKTOP.parent / "Googleagent/tool_library.json", webview / "src/main.rs", *web_sources, *views, *assets])
    digest = hashlib.sha256()
    for path in sources:
        contents = path.read_bytes()
        if path.suffix in {".json", ".rs", ".toml", ".svg", ".ts", ".tsx", ".css", ".html"}:
            contents = contents.replace(b"\r\n", b"\n")
        digest.update(path.relative_to(ROOT).as_posix().encode("utf-8"))
        digest.update(b"\0")
        digest.update(hashlib.sha256(contents).digest())
    return digest.hexdigest(), len(sources)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    mode = parser.add_mutually_exclusive_group(required=True)
    mode.add_argument("--check", action="store_true")
    mode.add_argument("--sync", action="store_true")
    args = parser.parse_args()
    guide = GUIDE.read_bytes().decode("utf-8")
    markers = list(MARKER.finditer(guide))
    if len(markers) != 1:
        parser.error("Expected one desktop UI source marker in the guidelines.")
    current, count = source_snapshot()
    recorded = markers[0][1]
    if args.sync and recorded != current:
        updated = MARKER.sub(f"<!-- wayfinder-desktop-ui-source: {current} -->", guide)
        temporary = None
        try:
            with NamedTemporaryFile(dir=GUIDE.parent, delete=False) as file:
                temporary = Path(file.name)
                file.write(updated.encode("utf-8"))
            temporary.replace(GUIDE)
        finally:
            if temporary is not None:
                temporary.unlink(missing_ok=True)
    elif recorded != current:
        parser.exit(
            1,
            "Wayfinder UI source changed. Review docs/design/UI-UX-GUIDELINES.md and the "
            "affected evidence, then run python -B testing/verify_desktop_ui.py --sync.\n",
        )
    print(f"Wayfinder desktop UI guidelines match {count} source and asset files.")


if __name__ == "__main__":
    main()
