# UIUX-01 · Establish the current baseline

Recorded 2026-12-06. Checkout baseline `f42effe2951f73415ff58b597390bed295f02e69`.

The authorized checkout was `main` at `f42effe2951f73415ff58b597390bed295f02e69`, with the UI/UX task ledger as the only untracked intake artifact. The root AGENTS file is the tracked entry point. The app manifest and lock identify eframe/egui 0.33.3 and Windows integration. The root architecture A03 specifies Tauri 2, React and TypeScript for the fresh V1 frontend. The checkpoint and target need separate technical evidence.

| Domain | Exact evidence and status |
| --- | --- |
| Layout, window and navigation | [main.rs](../../../apps/wayfinder/desktop/src/main.rs) opens the Windows shell, handles F11 and renders primary destinations, window controls, profile and workspace UI. [native.rs](../../../apps/wayfinder/desktop/src/native.rs) integrates animation preference, local time and file selection. |
| Fonts, theme, mark | [main.rs](../../../apps/wayfinder/desktop/src/main.rs), [theme.rs](../../../apps/wayfinder/desktop/src/theme.rs), [brand.rs](../../../apps/wayfinder/desktop/src/brand.rs). Current roles and bundled Inter exist. A canonical cross-platform token file is absent. |
| Actual and proposed product behavior | [home.rs](../../../apps/wayfinder/desktop/src/home.rs), [workspaces.rs](../../../apps/wayfinder/desktop/src/workspaces.rs), [activity.rs](../../../apps/wayfinder/desktop/src/activity.rs), [workspace_store.rs](../../../apps/wayfinder/desktop/src/workspace_store.rs), and [pages.rs](../../../apps/wayfinder/desktop/src/pages.rs). Home composer is locally bounded. Workspaces and Activity have local state/store paths. Routes for planned capabilities expose partial data or explanatory panels. |
| Accessibility and verification | [Cargo features](../../../apps/wayfinder/desktop/Cargo.toml) do not select AccessKit explicitly. [CI](../../../.github/workflows/wayfinder.yml) defines Rust format, lint, test and build. [Existing test notes](../../../testing/README.txt) and [checkpoint launcher](../../../testing/Run-Wayfinder.cmd) describe local qualification. There was no tracked visual regression baseline. |
| Authority and governance | [AGENTS](../../../AGENTS.md), [design](../../design/design.md), [architecture](../../architecture/ARCHITECTURE.md), [PRD](../../product/Wayfinder_PRD_v1.0.md), [engineering audit](../DOCUMENTATION-AUDIT.md), [legacy evidence](WF-01.md), [knowledge catalogue](../../engineering-knowledge/catalogue.json), and [skill registry](../SKILL-REGISTRY.md). |

Ran `git rev-parse HEAD`, `git status --short`, tracked-file queries and manifest/code inspection. The supported Windows version matrix and direct screen-reader evidence remain release questions. [Later observed visual evidence](UIUX-14.md)
