"""Bounded Windows microphone input for the trusted host. No recording files."""

from contextlib import contextmanager
import os
from pathlib import Path
import re
import subprocess

from google_tools import ToolError, checked_text
from transcription import MAX_AUDIO_BYTES, RATE


def capture_executable(value):
    ffmpeg = Path(value)
    if os.name != "nt" or not ffmpeg.is_absolute() or ffmpeg.suffix.lower() != ".exe":
        raise ToolError("invalid_input", "Configure a trusted Windows FFmpeg executable in the host.")
    return str(ffmpeg)


def list_microphones(ffmpeg_path, *, run=subprocess.run):
    """Enumerate device names for an explicit user selection without recording."""
    executable = capture_executable(ffmpeg_path)
    try:
        result = run([executable, "-hide_banner", "-list_devices", "true", "-f", "dshow", "-i", "dummy"],
                     stdin=subprocess.DEVNULL, stdout=subprocess.DEVNULL, stderr=subprocess.PIPE,
                     timeout=8, check=False, creationflags=getattr(subprocess, "CREATE_NO_WINDOW", 0))
    except (OSError, subprocess.TimeoutExpired):
        raise ToolError("unavailable", "Windows microphone enumeration did not complete.") from None
    listing = result.stderr.decode("utf-8", errors="replace")
    devices = []
    old_audio_section = False
    for line in listing.splitlines():
        if "DirectShow audio devices" in line:
            old_audio_section = True
        elif "DirectShow video devices" in line:
            old_audio_section = False
        match = re.search(r'\] "([^"\r\n:]+)"(?: \((audio|video|none)\))?\s*$', line)
        if match and (match.group(2) == "audio" or (old_audio_section and not match.group(2))):
            name = checked_text(match.group(1), 350, "microphone device")
            if name not in devices:
                devices.append(name)
    # DirectShow enumeration normally returns a nonzero exit code for the dummy input.
    if not devices and not re.search(r"No audio devices|Could not enumerate audio(?: only)? devices", listing, re.I):
        raise ToolError("unavailable", "FFmpeg did not report a usable microphone list.")
    return devices


@contextmanager
def microphone_pcm(ffmpeg_path, device, *, seconds, authorize, launch=subprocess.Popen):
    """Yield a binary PCM pipe. Leaving the context stops capture and closes the device."""
    device = checked_text(device, 350, "microphone device")
    if os.name != "nt" or ":" in device or type(seconds) is not int or not 1 <= seconds <= MAX_AUDIO_BYTES // (RATE * 2):
        raise ToolError("invalid_input", "Choose one Windows microphone and a bounded capture duration.")
    ffmpeg = capture_executable(ffmpeg_path)
    if not authorize(device, seconds):
        raise ToolError("denied", "Microphone capture was not approved.")
    try:
        process = launch([
            ffmpeg, "-hide_banner", "-loglevel", "error", "-nostdin",
            "-f", "dshow", "-i", f"audio={device}", "-t", str(seconds),
            "-vn", "-ac", "1", "-ar", str(RATE), "-f", "s16le", "pipe:1",
        ], stdin=subprocess.DEVNULL, stdout=subprocess.PIPE, stderr=subprocess.DEVNULL,
            shell=False, creationflags=getattr(subprocess, "CREATE_NO_WINDOW", 0))
    except OSError:
        raise ToolError("unavailable", "Could not start the configured microphone capture.") from None
    try:
        yield process.stdout
        if process.poll() not in (None, 0):
            raise ToolError("capture_failed", "The microphone stopped before capture completed.")
    finally:
        if process.poll() is None:
            process.kill()
        process.wait()
        process.stdout.close()
