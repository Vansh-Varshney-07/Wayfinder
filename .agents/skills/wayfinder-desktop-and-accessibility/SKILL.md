---
name: wayfinder-desktop-and-accessibility
description: >-
  Use for Wayfinder window and activation lifecycle, focus, shortcuts, system settings, keyboard navigation, assistive technology or locale changes.
---

# Desktop lifecycle and UX/accessibility audit

Use the [UI/UX inventory](../../../docs/design/COMPONENT-INVENTORY.md) to locate the actual control. Distinguish the egui accessibility features from the planned Tauri WebView2 environment. Record observed UIA, keyboard, render and screen-reader evidence individually. Apply [native/web research](../../../docs/research/extended/ui-ux-desktop-accessibility.md) and separate window DPI, text scaling and contrast themes. Keep unverifiable combinations open.

## Baseline

Use [desktop and interaction requirements](../../../docs/engineering-knowledge/requirements/desktop-and-interaction.json) and the [desktop evidence](../../../docs/research/extended/desktop-and-ux.md). Inspect `apps/wayfinder/desktop/src/main.rs`, `home.rs`, `native.rs` and the resolved eframe feature set where relevant. Architecture A13 controls per-root data ownership.

## Inspect the affected modes

- **Lifecycle.** For a new surface or activation, map owner, window count, start/close/minimize/quit, saved state, work area per monitor, DPI changes, focus, fullscreen, background work and user-visible recovery. Decide applicability individually. Fullscreen shortcut and login defaults have separate owner decisions. Enumerate effects on shared state and concurrent tasks.
- **Interaction.** For shortcut, focus, menu or localization changes, trace focus capture/return, active context, existing keys, IME preedit/commit, selected text and OS-reserved keys. Check readable status, empty/loading/denied states, focus visibility and an alternative to drag or pointer actions.
- **Accessibility.** Read applicable native controls and actual toolkit features. List UIA name, role, state and focus expectations. Verify keyboard-only behavior, screen-reader results and reduced motion on supported Windows builds. Treat web semantics as relevant only to a web surface.

Provide applicable DESK/UX IDs, observed current behavior, expected outcomes for mixed displays and input, and targeted regression tests. Hand off measurement or release verification when necessary. Record any new owner default or platform contract as a founder decision.
