"""Transcribe a host-authorized PCM stream in memory. Local is the default."""

import argparse
import json
import re
import sys


RATE = 16_000
BYTES_PER_SAMPLE = 2
BYTES_PER_SECOND = RATE * BYTES_PER_SAMPLE
MAX_AUDIO_BYTES = BYTES_PER_SECOND * 60 * 60
GOOGLE_CHUNK_BYTES = BYTES_PER_SECOND * 50


class TranscriptionError(Exception):
    """An actionable error safe to show in a developer or host status."""


def local_segments(audio, model_dir, device, language):
    try:
        import numpy
        from faster_whisper import WhisperModel
    except ImportError:
        raise TranscriptionError("Install faster-whisper in the agent environment to transcribe locally.") from None
    if not model_dir or not model_dir.is_dir():
        raise TranscriptionError("Choose a local faster-whisper model directory.")
    # The incoming stream is already in Whisper's sample format after normalization.
    samples = numpy.frombuffer(audio, dtype="<i2").astype(numpy.float32)
    samples /= 32_768.0
    compute = "int8" if device == "cpu" else "default"
    model = WhisperModel(str(model_dir), device=device, compute_type=compute, local_files_only=True)
    options = {"language": language.split("-")[0]} if language else {}
    segments, _ = model.transcribe(samples, **options)
    yield from ((round(segment.start * 1000), segment.text) for segment in segments)


def google_segments(audio, language, *, recognize):
    """Send bounded inline chunks through an authorized Google Speech client."""
    for offset in range(0, len(audio), GOOGLE_CHUNK_BYTES):
        start_ms = offset * 1_000 // BYTES_PER_SECOND
        request = {
            "config": {
                "explicit_decoding_config": {
                    "encoding": "LINEAR16",
                    "sample_rate_hertz": RATE,
                    "audio_channel_count": 1,
                },
                "language_codes": [language],
                "model": "long",
                "features": {"enable_word_time_offsets": True},
            },
            "content": audio[offset:offset + GOOGLE_CHUNK_BYTES],
        }
        response = recognize(request)
        for result in response.results:
            if not result.alternatives:
                continue
            alternative = result.alternatives[0]
            if not alternative.transcript.strip():
                continue
            if not alternative.words:
                raise TranscriptionError("Google did not return word timestamps for recognized speech.")
            offset_time = alternative.words[0].start_offset
            yield start_ms + offset_time.seconds * 1_000 + offset_time.microseconds // 1_000, alternative.transcript


def google_recognizer(project):
    try:
        from google.cloud import speech_v2
    except ImportError:
        raise TranscriptionError("Install google-cloud-speech in the connector environment to use Google Speech.") from None
    if not project or not re.fullmatch(r"[a-z][a-z0-9-]{4,28}[a-z0-9]", project):
        raise TranscriptionError("Enter a Google Cloud project ID.")
    client = speech_v2.SpeechClient()
    recognizer = f"projects/{project}/locations/global/recognizers/_"

    def recognize(request):
        return client.recognize(request={**request, "recognizer": recognizer}, retry=None, timeout=90)

    return recognize


def transcript(audio, provider="local", *, allow_cloud=False, local=None, google=None,
               language=None):
    if not isinstance(audio, bytes) or not audio or len(audio) > MAX_AUDIO_BYTES or len(audio) % BYTES_PER_SAMPLE:
        raise TranscriptionError("Provide up to 60 minutes of complete 16 kHz mono PCM samples.")
    if provider == "local" and local is not None:
        records = list(local(audio))
    elif provider == "google":
        if not allow_cloud:
            raise TranscriptionError("Approve sending this meeting's audio to Google Cloud first.")
        if not language or not google:
            raise TranscriptionError("Google location and spoken language must be configured.")
        records = list(google_segments(audio, language, recognize=google))
    else:
        raise TranscriptionError("The selected transcription provider is unavailable.")

    voiced = sorted((start, text.strip()) for start, text in records if text.strip())
    if not voiced:
        raise TranscriptionError("No speech was recognized. Check the selected audio sources.")
    duration_ms = len(audio) * 1_000 // BYTES_PER_SECOND
    if len(voiced) > 2_000 or any(start < 0 or start > duration_ms or len(text) > 4_000
                                  for start, text in voiced):
        raise TranscriptionError("The transcription exceeds the meeting segment limits.")
    return [
        {"id": f"s{index}", "start_ms": start, "speaker": None, "text": text}
        for index, (start, text) in enumerate(voiced, 1)
    ]


def main():
    from pathlib import Path

    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--provider", choices=("local", "google"), default="local")
    parser.add_argument("--model-dir", type=Path)
    parser.add_argument("--device", choices=("cpu", "cuda"), default="cpu")
    parser.add_argument("--language", help="Spoken language, such as en-US or hi-IN")
    parser.add_argument("--google-project")
    parser.add_argument("--allow-cloud", action="store_true")
    options = parser.parse_args()
    try:
        google = None
        if options.provider == "google":
            if not options.allow_cloud:
                raise TranscriptionError("Approve sending this meeting's audio to Google Cloud first.")
            if not options.language:
                raise TranscriptionError("Set the spoken language for Google Speech.")
            google = google_recognizer(options.google_project)
        audio = sys.stdin.buffer.read(MAX_AUDIO_BYTES + 1)
        result = transcript(
            audio, options.provider, allow_cloud=options.allow_cloud, language=options.language,
            google=google,
            local=lambda pcm: local_segments(pcm, options.model_dir, options.device, options.language),
        )
    except TranscriptionError as error:
        print(json.dumps({"error": str(error)}), file=sys.stderr)
        return 2
    except Exception:
        # Optional provider SDKs can embed requests and identifiers in their errors.
        print(json.dumps({"error": "Transcription did not complete. Check the provider setup."}), file=sys.stderr)
        return 2
    print(json.dumps({"version": 1, "segments": result}))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
