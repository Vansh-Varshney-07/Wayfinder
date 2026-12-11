# Durable workflows, schedules and external effects

WF-11 · Independent research verified 2026-12-06 · Checkout `a8dc6f38f982dc555489c4669b775531525163a3`.

## Wayfinder baseline

PRD and architecture C05/C06 require verification after an uncertain external effect. docs/architecture/database.md records a five-pending-slot limit per automation and pins runs to a published workflow revision. The desktop has no scheduler or durable dispatch engine.

<a id="f11-01"></a>

## F11-01 · Recover a lost acknowledgment without duplicating the effect

Evidence class — recommended practice.

HTTP defines idempotency by intended effect, and generic POST has no automatic safe-repeat guarantee. AWS describes client-provided intent keys and the danger of reusing one for a different intent. Preserve the approved operation identity and payload fingerprint across a retry. [SRC-HTTP](https://www.rfc-editor.org/rfc/rfc9110.html) [SRC-AWSID](https://aws.amazon.com/builders-library/making-retries-safe-with-idempotent-APIs/) [SRC-TEMP](https://docs.temporal.io/activity-definition)

**Verification case.** In a fake provider, accept a harmless write, lose its reply and restart the caller. Lookup or reconcile by the same intent before another dispatch. If verification is impossible, expose “unknown” for review. Separately reject the same key attached to changed arguments.

<a id="f11-02"></a>

## F11-02 · Specify clock and schedule semantics

Evidence class — platform convention.

RFC 5545 omits invalid recurrence instances including nonexistent local times for conforming recurrence rules. That interoperability rule does not decide what Wayfinder should do after sleep, an offline interval or a repeated clock hour. Temporal distinguishes a catch-up window from overlap policy. [SRC-DST](https://www.rfc-editor.org/rfc/rfc5545.html) [SRC-SCHED](https://docs.temporal.io/schedule)

**Verification case.** Exercise spring gap, fall fold, time-zone change, clock correction and an offline interval. Record zone identifier, intended local occurrence, resolved instant and selected catch-up behavior. Founder approval is needed for user-visible missed-run semantics.

<a id="f11-03"></a>

## F11-03 · Pin a version and bound a queue

Evidence class — recommended practice.

Schedules, workflow definitions and active runs have separate lifecycles. The existing database decisions fix published revisions and five pending slots per automation. A new revision or pause should not silently change already-started effects. Temporal exposes alternative overlap policies for comparison. [SRC-SCHED](https://docs.temporal.io/schedule) [SRC-TEMP](https://docs.temporal.io/activity-definition)

**Verification case.** Queue five occurrences and offer a sixth. Check documented overflow behavior, idempotent callbacks, fairness between two automations, revision identity after edit, and separation of paused future starts from in-flight work. Overflow, replay and concurrency choices need explicit decisions.

<a id="f11-04"></a>

## F11-04 · Cancellation, timeout and compensation have separate outcomes

Evidence class — recommended practice.

A timeout leaves room for a prior downstream success. Activities can obtain durable completion or heartbeat information. Retrying at several layers amplifies load. Compensation is a second authorized external action and can itself fail. [SRC-TEMP](https://docs.temporal.io/activity-definition) [SRC-RETRY](https://aws.amazon.com/builders-library/timeouts-retries-and-backoff-with-jitter/) [SRC-AWSID](https://aws.amazon.com/builders-library/making-retries-safe-with-idempotent-APIs/)

**Verification case.** Cancel a multi-step fake workflow after a local draft succeeds and an external mock becomes uncertain. Confine new dispatch, verify committed effects, record partial state and resume only unresolved eligible work. Introduce backoff with jitter and a shared deadline for the retryable read path.

## Open evidence

Calendar interpretation, offline catch-up, user-facing overlap policy, connector idempotency windows, compensation authority and scheduler choice remain open. Temporal is a reference implementation, not a selected dependency.

These verification cases are designs for later qualification. [Search history](../research-prompts/search-log.md) · [Source metadata](../sources/index.json) · [Research synthesis](../synthesis/research-synthesis.md).
