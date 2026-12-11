---
name: wayfinder-ui-ux-guidelines
description: Keep the Wayfinder desktop UI/UX guidelines current when a founder requests a change, an agent implements one, or a manual UI/UX edit appears in the checkout. Maintain observed rules, code provenance, and rendered evidence.
---

# Maintain the Wayfinder UI/UX guidelines

## Activation

Use for visible behavior, controls, copy, layout, themes, navigation, accessibility, or backend changes with user-facing consequences. Activate at the request, after implementation, or when a human UI change is detected in the working tree or history. Use the ordinary domain procedure for headless changes without a user-facing effect.

## Procedure

1. Read the [guidelines](../../../docs/design/UI-UX-GUIDELINES.md), [product decisions](../../../docs/design/design.md#design-context-for-implementation), [desktop inventory](../../../docs/design/COMPONENT-INVENTORY.md) and [current audit](../../../docs/design/DESKTOP-UI-AUDIT.md). Inspect git status and the relevant diff, then run `python -B testing/verify_desktop_ui.py --check` from the Wayfinder root. Keep any existing user edits.
2. For a request without code yet, record the affected rule, expected behavior and acceptance check in the plan or affected feature. For existing edits, identify scope, owner, states, input, and which previous guidance actually needs a change. Apply the relevant [UI/UX review skill](../wayfinder-ui-ux/SKILL.md) and [founder authority](../../../docs/engineering/AI-AND-FOUNDER-DECISIONS.md#uiux-decision-authority). An observed change alone cannot approve a new identity, navigation hierarchy, consent policy or authority boundary.
3. Update only affected rules and current behavior references. Preserve superseded evidence and flag unknowns or an unresolved decision. Capture and compare the same affected states where possible. Record toolkit, viewport, theme, data fixture, deterministic checks and accessibility gaps. Use [knowledge maintenance](../wayfinder-knowledge-maintenance/SKILL.md) for durable cross-feature requirements.
4. Run `python -B testing/verify_desktop_ui.py --sync` after reviewing the change and updating guidance. Run `--check` again and report the revised rules, actual verification and open decisions. The fingerprint records monitored source state. It cannot infer design intent or substitute for updating the prose. CI detects stale source after standalone manual edits. This skill handles them when an agent next reviews the change.
