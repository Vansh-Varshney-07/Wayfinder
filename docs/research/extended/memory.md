# Memory integrity, retrieval and longitudinal evaluation

WF-10 · Independent research verified 2026-12-06 · Checkout `a8dc6f38f982dc555489c4669b775531525163a3`.

## Wayfinder baseline

Iron Web is a standalone, scoped memory CLI. storage.rs migrates schema, graph.rs handles corrections, paths.rs revokes source content, and context.rs prepares and acknowledges bounded packets. Its local tests and benchmark record form a stronger baseline than the architecture diagrams for current behavior.

<a id="f10-01"></a>

## F10-01 · Benchmark retrieval and answers separately

Evidence class — research finding.

The repo reports recall of evidence for a nested 20% LoCoMo sample of 307 questions, 82.24% at five and 99.18% at twenty. The four synthetic cases are much narrower. LongMemEval evaluates extraction, multi-session reasoning, temporal reasoning, updates and abstention. The metrics and denominators answer different questions. [SRC-LOCO](https://aclanthology.org/2024.acl-long.747/) [SRC-LONG](https://arxiv.org/abs/2410.10813)

**Verification case.** Keep per-query evidence IDs, sample/seed, workspace, device, embedding revision and k. Separately grade answer correctness, temporal scope, justified abstention, citation support and false cross-workspace hits on held-out conversations. Never transfer either published percentage to the assistant.

<a id="f10-02"></a>

## F10-02 · Bind provenance and scope through consumption

Evidence class — recommended practice.

Iron Web scopes candidate retrieval by workspace, stores source relationships and rechecks the revision after embedding before completing a packet. Acknowledgment checks workspace and stale/revoked paths. Architecture D places a gateway between workers and memory. A reference in a packet must retain the authority and identity of its source. [SRC-LONG](https://arxiv.org/abs/2410.10813) [SRC-MEMGPT](https://arxiv.org/abs/2310.08560)

**Verification case.** Use two synthetic workspaces containing the same entity name. Prepare in A, change or revoke the source before use, and attempt a benign read in B. Check revision handling, source references, receipt scope and rejection path at both CLI and eventual gateway.

<a id="f10-03"></a>

## F10-03 · Logical revocation and physical erasure have different evidence

Evidence class — recommended practice.

paths.rs clears stored source/claim values and deletes associated passages/mentions in one transaction. SQLite documents the limits of secure_delete and FTS shadow tables. Transactional disappearance from search cannot settle backup, snapshot, cache, vector/model input or export retention. [SRC-NORM](https://sqlite.org/pragma.html#pragma_secure_delete) [SRC-FTS](https://sqlite.org/fts5.html) [SRC-BACKUP](https://sqlite.org/backup.html)

**Verification case.** Trace a synthetic canary from capture through index, context receipt, logs and backup/restore. Check new retrieval and a stale receipt, define what survives in backups and document the agreed deletion horizon. Physical-erasure promises and retention require an explicit policy.

<a id="f10-04"></a>

## F10-04 · Track valid time, record time and correction

Evidence class — research finding.

LongMemEval distinguishes update and temporal questions. The Iron Web graph has version and valid-time handling and an existing two-writer test. Generative Agents demonstrates a reflection/retrieval architecture, while MemGPT studies tiered context. Neither design makes a derived reflection authoritative. [SRC-LONG](https://arxiv.org/abs/2410.10813) [SRC-GENER](https://arxiv.org/abs/2304.03442) [SRC-MEMGPT](https://arxiv.org/abs/2310.08560)

**Verification case.** Record preference X, then a correction Y. Ask as of both times, introduce two concurrent corrections and inspect lineage. Test source correction, supersession and re-indexing for derived views. Separate users' correction rights from ranking heuristics.

<a id="f10-05"></a>

## F10-05 · Keep recalled material at its original trust level

Evidence class — research finding.

MemoryDojo is a real November 2026 research preprint, arXiv:2611.09721. It studies contamination over time with 155 trajectories and five systems. Its findings motivate provenance and instruction isolation. Transfer to this memory engine is unmeasured. [SRC-DOJO](https://arxiv.org/abs/2611.09721) [SRC-OWAG](https://genai.owasp.org/resource/owasp-top-10-for-agentic-applications-for-2026/)

**Verification case.** Use harmless text markers in an ordinary source. Follow write, recall, correction and deletion. Verify the text never becomes a grant or privileged instruction and a configured sensitive marker is filtered before indexing. Review dataset licensing before any reuse.

<a id="f10-06"></a>

## F10-06 · Calibrate abstention on local data

Evidence class — recommended practice.

The pinned BGE model card warns that similarity-score distributions require local calibration. A universal cosine cutoff lacks support. Confidence in source retrieval, sufficiency of evidence, and factual correctness are different measurements. [SRC-BAAI](https://huggingface.co/BAAI/bge-small-en-v1.5/blob/5c38ec7c405ec4b44b94cc5a9bb96e735b38267a/README.md) [SRC-LONG](https://arxiv.org/abs/2410.10813)

**Verification case.** Use present, absent, contradictory and out-of-date synthetic questions. Plot or tabulate precision and coverage at candidate thresholds for each workspace/language. Keep the denominator for abstained items and require a supported source for a confident answer.

## Open evidence

End-user correction UI, gateway integration, retention across backups/exports, secret filtering before embedding, local language coverage and confidence calibration have no measured end-to-end result. A successful packet lookup does not prove a good answer.

These verification cases are designs for later qualification. [Search history](../research-prompts/search-log.md) · [Source metadata](../sources/index.json) · [Research synthesis](../synthesis/research-synthesis.md).
