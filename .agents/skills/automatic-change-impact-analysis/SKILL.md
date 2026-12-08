---
name: automatic-change-impact-analysis
description: >-
  Inspect a Wayfinder development change and find requirements, dependencies, risks, skills and tests. Use only after the founder accepts the standard offer or explicitly requests this analysis.
---

# Automatic Change-Impact Analysis

## Invocation

Offer this once per distinct development change or coherent implementation task before implementation. Use this exact text.

> Do you want me to run Automatic Change-Impact Analysis for this change to identify additional requirements, edge cases, dependencies, risks and testing obligations?

On explicit request invoke it directly. On acceptance perform analysis before implementation. Reoffer only when scope materially expands. On decline follow normal methodology and relevant safety, correctness and verification obligations. On a request to remember a permanent requirement use [knowledge maintenance](../wayfinder-knowledge-maintenance/SKILL.md), preserving approval status and future retrieval. Acceptance authorizes the analysis within the user's scope.

## UI/UX impact within the same analysis

When visible interfaces, navigation, controls, window behavior, copy, accessibility, tokens, AI feedback, permission/approval, or effects on memory, workflows, integrations or artifacts change, trace the user's path and backend outcome together. Load [design context](../../../design.md#design-context-for-implementation), [UI/UX catalogue](../../../docs/engineering-knowledge/requirements/ui-ux.json), [state inventory](../../../docs/design/COMPONENT-INVENTORY.md) and [matching skills](../../../docs/engineering/SKILL-REGISTRY.md#uiux-capability-owners). Include direct and indirect effects, current and target runtimes, relevant states, focus and recovery, authority, and rendered/interaction checks in the same report. Baseline UI/UX obligations apply after decline through the normal methodology. Retain an explicitly remembered requirement with its status, evidence, affected states and future trigger through the existing maintenance procedure.

## Procedure

1. Restate the requested outcome, changed behavior and non-goals.
2. Inspect actual source, entry points, current versions and authoritative specifications. Load [methodology](../../../docs/engineering/DEVELOPMENT-METHODOLOGY.md) and [decision authority](../../../docs/engineering/AI-AND-FOUNDER-DECISIONS.md).
3. Identify direct files, components and owners.
4. Identify indirect interfaces, dependencies and impacted callers.
5. Check new capability, private/public data, privileges, state, external effects, concurrency and resources.
6. Search [engineering knowledge](../../../docs/engineering-knowledge/README.md) by named domain, paths, behavior and trigger. Identify exclusions from actual scope and platform.
7. Traverse hard dependencies and applicable related IDs. Use a visited set to avoid repeating checks.
8. Find existing code and tests and record their actual evidence.
9. Identify missing or partial work, edge cases and regression risks. Distinguish scope-dependent and optional ideas.
10. Invoke the smallest relevant skill set through [the registry](../../../docs/engineering/SKILL-REGISTRY.md). Carry evidence forward and record exclusions.
11. Check primary sources when an important question remains uncertain or stale. Verify version, scope and confidence through [research](../../../docs/research/README.md).
12. Deduplicate and record newly verified reusable knowledge through the maintenance skill. Keep decisions and provenance.
13. Distinguish routine authorized obligations, optional recommendations, pending founder decisions and risk. Preserve known approvals and hold unauthorized effects.
14. Return the report below with actual repo-backed results.
15. Carry supported, applicable and already authorized work and tests into the implementation plan.
16. After implementation compare actual diff, scope and observed checks against the report. Record new impacts and offer an expanded pass when required.

## Report

Give the requested outcome; direct and indirect components; applicable requirement IDs and evidence; existing, missing or partial behavior; additional required work; used/excluded specialized skills; tests and expected results; optional improvements; founder decisions; newly recorded knowledge; and remaining risks/uncertainty. State authorized and held work. Confirm that analysis alone makes no feature changes.

## Routing examples

- New window. Check per-root ownership, activation and lifecycle, geometry/monitors/DPI, focus, fullscreen and shortcuts only where applicable, accessibility, shared state and concurrent work. Route Desktop and Architecture for relevant boundaries. Give fixture checks and held policy choices.
- Connector. Check account, credential scope and revocation, explicit approval and external intent/receipt. Use Connector plus Security or Workflow only if the related boundary is touched.
- Memory. Check provenance, workspace, context, time, deletion and benign contamination resistance, plus evaluation and migrations when relevant. Call Memory and targeted Data or Quality.
