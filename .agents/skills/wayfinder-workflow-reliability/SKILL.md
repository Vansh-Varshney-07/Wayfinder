---
name: wayfinder-workflow-reliability
description: >-
  Use for Wayfinder schedules, durable jobs, retry and concurrency, I/O failure, resource regressions or performance measurements.
---

# Workflow reliability, concurrency and performance analysis

## Select the affected checks

Read [workflow and data requirements](../../../docs/engineering-knowledge/requirements/memory-workflows-and-data.json), [operational constraints](../../../docs/engineering-knowledge/requirements/operations-and-delivery.json), and [reliability evidence](../../../docs/research/extended/reliability-and-performance.md).

- **Durability and scheduling.** Record intended occurrence with zone and revision, queue limit, overlap, retry, next eligibility and ownership. Compare pause, cancellation, sleep, restart, DST gaps/folds and conflicting or stale events. Confirm the existing five-pending-slot decision where applicable.
- **Effects and concurrency.** Classify reads, idempotent effects and operations with an uncertain outcome. Preserve intent identity across eligible retries. Reconcile a lost acknowledgment in a harmless fake before dispatching another effect. Identify timeouts, contention, rollback, compensation permission and observable cleanup.
- **Performance.** Define hardware, dataset, cold/warm setup and sample. Trace relevant input-to-response, queue latency, memory/CPU/GPU, retries and saturation. Compare percentiles and failed/abstained cases. Treat thresholds as proposals unless recorded. Bound fixture size and isolate runs.
- **Return.** Name owners, failing cases, test criteria, observed results and pending approval for user-facing scheduling, costs, migrations or access. Use architecture review for persistent engine changes and quality routes for independent checks.
