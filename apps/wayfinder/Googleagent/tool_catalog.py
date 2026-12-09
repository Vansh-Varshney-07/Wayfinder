"""Versioned inventory for the host's reviewed tool registry."""

import json

from google_tools import TOOLS
from research_tool import SCHEMA as RESEARCH_SCHEMA


def catalog():
    return {
        "version": 1,
        "workspace": TOOLS,
        "public_research": {
            "research.public_web": {
                "input_schema": RESEARCH_SCHEMA,
                "approval_required": True,
                "connector": "Gemini Google Search",
            },
        },
        "meeting": {
            "capture.list_microphones": {
                "entry_point": "capture_tool.list_microphones",
                "output": "Windows microphone names for user selection",
            },
            "capture.microphone": {
                "entry_point": "capture_tool.microphone_pcm",
                "approval_required": True,
                "source": "Explicitly selected Windows microphone",
                "output": "16 kHz mono signed 16-bit little-endian PCM pipe",
            },
            "speech.transcribe_local": {
                "entry_point": "transcription.transcript",
                "input": "Host-authorized PCM stream",
                "output": "Timestamped transcript segments",
            },
            "speech.transcribe_google": {
                "entry_point": "transcription.transcript",
                "input": "PCM stream and Google Speech configuration",
                "output": "Timestamped transcript segments",
                "approval_required": True,
            },
            "meeting.prepare_analysis": {
                "entry_point": "meeting_agent.prepare_job",
                "input": "Version 1 meeting job",
                "output": "Instructions and transcript data for the selected model",
            },
            "meeting.validate_analysis": {
                "entry_point": "meeting_agent.finish_job",
                "input": "Version 1 job and model result",
                "output": "Summary, decisions, tasks and follow-up drafts",
            },
            "meeting.stage_artifacts": {
                "entry_point": "meeting_agent.artifact_package",
                "input": "Version 1 job and model result",
                "output": "Verified transcript, notes and optional Word draft bytes",
            },
        },
    }


if __name__ == "__main__":
    print(json.dumps(catalog(), indent=2))
