---
name: wayfinder-human-ai-interaction
description: >-
  Use for Wayfinder assistant streaming, progress, review, correction, cancellation, partial outcomes or human supervision.
---

# Human–AI interaction audit

## Inspect the user's view and underlying state

Use [desktop and assistant requirements](../../../docs/engineering-knowledge/requirements/desktop-and-interaction.json), [human–AI findings](../../../docs/research/extended/human-ai-and-orchestration.md), the PRD and authorized workflow scope. Current Home messages are local. For an integrated run trace proposal, review, execution, receipt, uncertainty, correction and recovery to durable state and the UI.

1. Show available capability, affected resource/account, intended action, evidence and clear control to correct, deny or stop. A revised consequential input needs its own approved intent. Preserve partial text and valid evidence without displaying them as final results.
2. Check progress signals against what is observed. A completion posts only after actual task evidence, and paused/interrupted work has an intelligible next action. Record who can stop the model, tools and their children.
3. Use benign fixtures for first use, unsupported provider, rejected proposal, ambiguous action receipt, broken stream, cancellation and a corrected draft. Record both transcript and environment result.
4. Return applicable AI IDs, affected UI/state transitions, existing vs expected outcomes, test and trust gaps, and optional UX improvements separately. Use the quality skill for trial scoring and decline outcomes when needed.
