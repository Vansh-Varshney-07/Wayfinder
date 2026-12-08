---
name: wayfinder-quality-and-release
description: >-
  Use for Wayfinder test design or execution, agent evaluation, regression scope or release, packaging and rollback evidence.
---

# Test, agent evaluation, regression and release readiness

For UI changes use the [UI/UX verification procedure](../../../docs/engineering/DEVELOPMENT-METHODOLOGY.md#uiux-development-and-verification). Record incumbent and changed rendered states where possible with build, fixture, theme, dimensions and scale. Report interaction, deterministic, assistive-technology and human evidence separately. Use reviewed tools and scope native and browser fixture results to their own platform.

## Select by risk and actual execution path

Read [methodology](../../../docs/engineering/DEVELOPMENT-METHODOLOGY.md), [operations and delivery requirements](../../../docs/engineering-knowledge/requirements/operations-and-delivery.json), actual CI and the [baseline command matrix](../../../docs/engineering/evidence/WF-01.md). Verify known entry points and use harmless disposable state.

1. **Test generation and verification.** Match a regression to established behavior, initial state, actions and expected results. Exercise the feature path that changed. Add a test when required or when existing coverage would miss a known regression. Record exact command, version, fixture, result and skips.
2. **AI evaluation.** Define a stable prompt/fixture, authority envelope, trials and grader. Include trace and environment outputs, forbidden effects, refusal and citation correctness, partial results, task quality, latency and resource use. Record variance and limitations.
3. **Regression review.** Compare actual diff and callers to approved scope, neighboring state and permanent IDs. Check old data, error paths and previous fixes. A local unrelated fix gets the relevant smoke/regression only.
4. **Release readiness.** Require applicable approved product acceptance, trusted build and versions, backup/restore or rollback evidence, update identity, release channel, license and approval. Distinguish authorized release preparation from actual publishing. Document outstanding checks and approval-held effects.

Return evidence, failed and skipped checks, residual risks and the smallest justified follow-up. Do not report an observation unless it ran.
