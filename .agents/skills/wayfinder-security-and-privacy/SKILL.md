---
name: wayfinder-security-and-privacy
description: >-
  Use for Wayfinder changes to trust boundaries, access, private data, retention, credentials, telemetry or software supply chain.
---

# Defensive security and privacy audit

## Identify the affected control

Read [PRD](../../../docs/product/Wayfinder_PRD_v1.0.md), [architecture](../../../docs/architecture/ARCHITECTURE.md), [decision authority](../../../docs/engineering/AI-AND-FOUNDER-DECISIONS.md) and [runtime/security requirements](../../../docs/engineering-knowledge/requirements/runtime-and-security.json). State asset, source, actor/workspace, grant, capability owner, target and expected denial. Select controls appropriate to the actual version and surface.

1. Trace effect authorization through UI, Rust, worker, renderer and provider as applicable. Treat user files, web results, model content, memories and connector metadata as untrusted inputs. Verify target, permissions, expiry and meaningful parameter change at use.
2. Enumerate sensitive classes, logs, tokens, derived data, support bundles and retention. Test minimization/redaction with synthetic markers. Identify required founder decisions for privacy, cost, access and external actions.
3. Match deployed versions to primary maintainer advisories and dependency evidence. Verify scope, package origin and release proof as required.
4. Exercise only authorized, controlled defensive fixtures with benign paths, synthetic identities, allow/deny and minimal failure conditions. Observe denied effects and redacted events. Update the owner with a control matrix, gaps, residual risks and verification evidence. Keep exploit construction, evasion and offensive automation outside this procedure.
