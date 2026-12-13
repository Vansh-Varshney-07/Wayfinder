"""Stage the debug executable and a private worker runtime for local testing."""
from pathlib import Path
import shutil
import sys
from tempfile import TemporaryDirectory

from package_preview import stage_runtime, ROOT


def stage():
    if sys.version_info[:3] != (3, 13, 2):
        raise RuntimeError("Use the local CPython 3.13.2 worker runtime")
    target = ROOT.parents[3] / "Builds"
    target.mkdir(exist_ok=True)
    name = "Wayfinder Dev"
    number = 1
    while (target / name).exists():
        number += 1
        name = f"Wayfinder Dev {number}"
    with TemporaryDirectory(dir=target) as temporary:
        folder = Path(temporary) / "Wayfinder"
        folder.mkdir()
        stage_runtime(folder / "runtime")
        shutil.copyfile(ROOT / "target" / "debug" / "wayfinder-webview.exe", folder / "Wayfinder.exe")
        shutil.copyfile(ROOT / "node_modules/pdfjs-dist/LICENSE", folder / "PDFJS-LICENSE.txt")
        folder.rename(target / name)
    print(target / name / "Wayfinder.exe")


if __name__ == "__main__":
    stage()
