"""Build an unsigned local Windows preview with an isolated CPython worker."""
from hashlib import sha256
import json
import os
from pathlib import Path
import shutil
import subprocess
import sys
from tempfile import TemporaryDirectory
from zipfile import ZIP_DEFLATED, ZipFile


ROOT = Path(__file__).resolve().parent
PYTHON = Path(sys.base_prefix)
WORKERS = (
    "artifacts.py", "google_connection.py", "google_tools.py", "meeting_agent.py", "office_text.py",
    "provider_chat.py", "tool_library.json", "web_source.py", "public_page.py", "windows_credentials.py",
)


def digest(path):
    with path.open("rb") as stream:
        return sha256(stream.read()).hexdigest()


def stage_runtime(runtime):
    runtime.mkdir()
    for name in ("python.exe", "python3.dll", "python313.dll", "LICENSE.txt",
                 "vcruntime140.dll", "vcruntime140_1.dll"):
        shutil.copyfile(PYTHON / name, runtime / name)
    for name in ("libcrypto-3.dll", "libffi-8.dll", "libssl-3.dll", "zlib1.dll"):
        shutil.copyfile(PYTHON / "DLLs" / name, runtime / name)
    for path in (PYTHON / "DLLs").glob("*.pyd"):
        if path.name.startswith("_test") or path.stem in {"_tkinter", "_sqlite3"}:
            continue
        shutil.copyfile(path, runtime / path.name)
    library = PYTHON / "Lib"
    with ZipFile(runtime / "python313.zip", "w", ZIP_DEFLATED) as archive:
        for path in sorted(library.rglob("*.py")):
            relative = path.relative_to(library)
            if relative.parts[0] in {"site-packages", "test", "idlelib", "tkinter", "ensurepip", "venv"}:
                continue
            if path.is_symlink() or not path.resolve().is_relative_to(library):
                raise RuntimeError("Unexpected Python library link")
            archive.write(path, relative.as_posix())
    (runtime / "python313._pth").write_text("python313.zip\n.\nworkers\n", encoding="ascii")
    workers = runtime / "workers"
    workers.mkdir()
    for name in WORKERS:
        shutil.copyfile(ROOT.parent / "Googleagent" / name, workers / name)
    subprocess.run([runtime / "python.exe", "-I", "-S", "-B", "-c",
                    "import sys, provider_chat, office_text, public_page, ssl; "
                    "assert sys.version_info[:3] == (3,13,2); "
                    "assert office_text.word_copy('Preview').startswith(b'PK')"],
                   cwd=runtime, check=True, timeout=20)


def package():
    if sys.platform != "win32" or sys.version_info[:3] != (3, 13, 2) or sys.maxsize < 2**32:
        raise RuntimeError("Use the qualified Windows x64 CPython 3.13.2 development runtime")
    output = ROOT / "target" / "preview"
    output.mkdir(parents=True, exist_ok=True)
    with TemporaryDirectory(dir=output) as temp:
        stage = Path(temp) / "Wayfinder"
        stage.mkdir()
        stage_runtime(stage / "runtime")
        shutil.copyfile(ROOT / "target/release/wayfinder-webview.exe", stage / "Wayfinder.exe")
        shutil.copyfile(ROOT / "node_modules/pdfjs-dist/LICENSE", stage / "PDFJS-LICENSE.txt")
        # Check the actual worker protocol under the private runtime before archiving.
        runtime = stage / "runtime"
        for worker, request, expected in (
            ("public_page.py", {"url": "http://localhost/"}, "error"),
            ("office_text.py", {"operation": "word_copy", "text": "Release check"}, "bytes"),
        ):
            check = subprocess.run([runtime / "python.exe", "-E", "-s", "-S", "-B",
                                    runtime / "workers" / worker],
                                   input=json.dumps(request).encode(), capture_output=True,
                                   check=True, timeout=20, cwd=runtime)
            reply = json.loads(check.stdout)
            if reply.get("version") != 1 or not reply.get(expected):
                raise RuntimeError(f"{worker} protocol check failed")
        hashes = {p.relative_to(stage).as_posix(): digest(p)
                  for p in sorted(stage.rglob("*")) if p.is_file()}
        (stage / "SHA256.json").write_text(json.dumps(hashes, indent=2), encoding="utf-8")
        bundle = Path(temp) / "Wayfinder-preview.zip"
        with ZipFile(bundle, "w", ZIP_DEFLATED) as archive:
            for path in sorted(stage.rglob("*")):
                if path.is_file():
                    archive.write(path, path.relative_to(temp).as_posix())
        with ZipFile(bundle) as archive:
            for name, expected in hashes.items():
                if sha256(archive.read("Wayfinder/" + name)).hexdigest() != expected:
                    raise RuntimeError("Package verification failed")
        target = output / f"Wayfinder-preview-{digest(bundle)[:12]}.zip"
        os.replace(bundle, target)
        print(target)


if __name__ == "__main__":
    package()
