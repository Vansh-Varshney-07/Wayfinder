# Reliability, performance and operations

WF-16 · Independent research verified 2026-12-06 · Checkout `a8dc6f38f982dc555489c4669b775531525163a3`.

## Wayfinder baseline

The Windows CI job builds and tests the desktop. The Iron Web image configures two CPUs and a GPU execution path with a CPU diagnostic option. The repository contains retrieval scores but no reproducible baseline for desktop latency, frame time, integrated assistant performance or release SLOs.

<a id="f16-01"></a>

## F16-01 · Measure user-visible paths and resource pressure together

Evidence class — recommended practice.

Windows Performance Recorder/Analyzer traces can attribute wait time and CPU costs. Google's SRE guidance separates latency, traffic, errors and saturation. A single average hides cold launch, a stalled UI thread and allocator/GPU peaks. [SRC-WPR](https://learn.microsoft.com/en-us/windows/apps/develop/performance/profiling-tools) [SRC-THREAT](https://sre.google/sre-book/monitoring-distributed-systems/)

**Verification case.** Measure first painted and first interactive Home separately, cold and warm. Compare input-to-frame p50/p95/p99 while searching a large local session and embedding concurrently. Record sample count, fixture sizes, OS, hardware, display scale, CPU, GPU, private bytes and frame misses. Treat thresholds as founder/product proposals.

<a id="f16-02"></a>

## F16-02 · Bound retries and reconnects

Evidence class — recommended practice.

AWS describes how layered retries multiply work and why random jitter and a bounded deadline matter. The same policy cannot be applied to a harmless read and an uncertain external write. Product states should distinguish transient error, overload, offline and unknown. [SRC-RETRY](https://aws.amazon.com/builders-library/timeouts-retries-and-backoff-with-jitter/) [SRC-AWSID](https://aws.amazon.com/builders-library/making-retries-safe-with-idempotent-APIs/) [SRC-TEMP](https://docs.temporal.io/activity-definition)

**Verification case.** Inject a delayed local mock, dropped reply, network loss on resume and repeated rate limit. Count attempts across UI, Rust, worker and provider adapter. Keep a responsive cancel path, isolation between workspaces and a stable intent ID for any eligible replay.

<a id="f16-03"></a>

## F16-03 · Recover from storage, worker and device failures

Evidence class — recommended practice.

SQLite exercises failure at the storage boundary. GitLab's incident shows backup and operational assumptions can fail jointly. Iron Web's CUDA and CPU paths require explicit environment evidence, and an embedding failure must not commit a mismatched search profile. [SRC-SQLTEST](https://sqlite.org/testing.html) [SRC-POST](https://about.gitlab.com/blog/postmortem-of-database-outage-of-january-31/) [SRC-ORT](https://onnxruntime.ai/docs/execution-providers/CUDA-ExecutionProvider.html)

**Verification case.** Use a disposable DB and controlled unavailable model, simulated full disk, stalled worker and unavailable GPU. Record rollback, visible recovery state, resource release, repeatable reopen and last good data. Test concurrency and cancellation under repeated open/close cycles for leaks, hangs and stuck locks.

<a id="f16-04"></a>

## F16-04 · Keep traces useful at a privacy boundary

Evidence class — recommended practice.

OpenTelemetry semantic conventions supply interoperable names. Capture scope and version where conventions change. Redact or omit sensitive attributes before export. Run IDs can connect stages without attaching full prompts, titles, file paths or tokens. [SRC-OTEL](https://opentelemetry.io/docs/security/handling-sensitive-data/) [SRC-OSEM](https://opentelemetry.io/docs/specs/semconv/) [SRC-LOG](https://cheatsheetseries.owasp.org/cheatsheets/Logging_Cheat_Sheet.html)

**Verification case.** Trace one synthetic action across UI, core, worker and mock connector. Confirm start/end/error counts reconcile with durable receipts, partial spans are marked and benign private markers do not leave the local allowlist. Bound log volume when offline, including recovery from a full telemetry buffer.

## Open evidence

Reference hardware, acceptable tail latency, memory ceilings, corpus sizes, polling cadence and production telemetry are undecided. Figures below specify measurement dimensions, not measured budgets.

These verification cases are designs for later qualification. [Search history](../research-prompts/search-log.md) · [Source metadata](../sources/index.json) · [Research synthesis](../synthesis/research-synthesis.md).
