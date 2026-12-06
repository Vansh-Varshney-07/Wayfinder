---
name: wayfinder-memory-integrity
description: >-
  Use for Wayfinder or Iron Web memory, retrieval, workspace scope, provenance, corrections, deletion, embeddings or evidence quality.
---

# Memory integrity and evaluation

## Trace the affected lineage

Read [memory/data requirements](../../../docs/engineering-knowledge/requirements/memory-workflows-and-data.json), [memory report](../../../docs/research/extended/memory.md) and the [Iron Web runbook](../../../Iron%20Web%201.0/README.md). Identify CLI scope vs prospective gateway, input source, claim versions, workspace filtering, retrieval/profile, bounded packet, acknowledgment and deletion surfaces.

1. Follow provenance and workspace from ingestion through retrieval and context. Use duplicate labels in two disposable workspaces, revoke after preparing a packet, and observe precise errors and absence of unauthorized results.
2. Test correction, temporal/as-of history, contradiction and concurrent writers where affected. Include derived indexes, profile changes, backup/restore and approved retention. Check which operations atomically revoke source and which require decisions or cleanup work.
3. Keep ordinary recalled content at its source trust level. Test with harmless synthetic markers and excluded secret classes. Assign an owner for any shared retention, scope or access change.
4. Run the narrow existing regression when practical. Describe Recall@k/denominator, answer correctness, abstention, evidence quality, latency and workspace leakage separately. Record corpus/profile, device, sample and provenance. Use the architecture reviewer on durable format changes and quality skill on evaluation changes.
