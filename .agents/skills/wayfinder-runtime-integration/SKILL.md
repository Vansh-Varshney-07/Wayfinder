---
name: wayfinder-runtime-integration
description: >-
  Use for Wayfinder Hermes workers, provider routing, model and tool limits, OpenShell policy or NemoClaw deployment, cancellation and upgrade.
---

# Hermes and OpenShell/NemoClaw runtime audits

## Identify actual versions and mode

Read the [Hermes reference](../../../docs/research/extended/hermes-and-framework-contracts.md), [OpenShell and NemoClaw reference](../../../docs/research/extended/openshell-and-nemoclaw.md) and [runtime/security catalogue](../../../docs/engineering-knowledge/requirements/runtime-and-security.json). Inspect the actual local adapter, executable, SDK, harness, image, service, OS and model/provider pins. Document missing pins and which side owns each responsibility. A research reference does not select a dependency.

- **Hermes.** Trace host-owned run/workspace/approval IDs to callbacks, model routing, tool schemas, persistence and terminal state. Check iteration, deadline, resource and cost limits for children. In an authorized mock, exercise invalid structured result, interleaved approvals, cancel/join, partial stream and late callbacks.
- **Sandbox/toolkit.** Distinguish startup-time and changeable policy and actual enforcement owner for network, filesystem, processes, inference and credentials. Use harmless allow/deny tests, isolated teardown, worker death and update/reconnect identity. Record version/host incompatibility and refusal when policy cannot be verified.
- **Handoff.** Keep approval and durable effects in Rust, observe downstream receipt independently and qualify recovery/restart. Escalate new runtime, provider, permissions or cost. Record chosen and excluded checks, integration risks, actual versions and a safe diagnostic repro using own benign fixtures.
