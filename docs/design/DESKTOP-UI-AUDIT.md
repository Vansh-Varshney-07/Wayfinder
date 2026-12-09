# Wayfinder native desktop audit

Baseline `f42effe2951f73415ff58b597390bed295f02e69`. Reviewed the current eframe/egui 0.33.3 Windows app, its route and component code, the [product design](../../design.md), [PRD](../../Wayfinder_PRD_v1.0.md), [component inventory](COMPONENT-INVENTORY.md), and the applicable [UI/UX knowledge](../engineering-knowledge/requirements/ui-ux.json). The approved V1 target has a separate runtime. App-wide changes here apply to the current desktop.

## December 7 native interface polish

The updated design uses a quiet navigation surface, distinct workspace and profile controls, shared selected and focus indicators, and consistent action sizes. Home keeps its eight cards, single greeting, local search, composer and chat. Activity uses a grouped filter row, a compact timeline and a table that wraps long workspaces. Settings and Profile use shorter reading widths. Informational pages describe the next available action and the current state of each capability.

### Reference review

- Use deliberate density and keep persistent navigation quieter than the workspace content. [Linear design write-up](https://linear.app/now/how-we-redesigned-the-linear-ui) · [Mobbin side navigation example](https://mobbin.com/explore/screens/a0193431-e1b3-44c4-b1a2-1d1f4a017ccc)
- Keep search scope clear and place the choice and text input near the results. Use a labeled field and place validation beside it. [Mobbin search example](https://mobbin.com/explore/screens/37074622-d3f7-4df5-81b3-340179148704) · [Mobbin create form example](https://mobbin.com/explore/screens/0038ab5f-b33a-494c-b070-efd0189b20d7)
- Use consistent spacing, logical headings, and explicit focus treatment. [Fluent 2 layout](https://fluent2.microsoft.design/layout) · [Fluent 2 accessibility](https://fluent2.microsoft.design/accessibility)

The Product Design plugin guided the baseline audit and rendered review. Mobbin's connector requested an authentication retry and became unavailable in the session. The public reference pages supplied the examples above.

### Current screenshots

The native fixture rendered 50 states on Windows build 26300 at 125% display scale using synthetic local records and disposable settings. It used 1200×800 and 700×520 logical client areas. The review caught clipped search hints at minimum width and alignment problems in the workspace picker. The final captures reflect the shorter hints, aligned picker rows and adjusted control sizes. Settings keeps its shortcut list in the scroll area at minimum height.

| Surface | Final evidence |
| --- | --- |
| Matched Home, Activity and Settings | [Previous and current builds](evidence/desktop-ui-review/polished/comparison.webp) |
| Landing, expanded and collapsed shell, Home, filters, chat and attachments | [Home and conversation gallery](evidence/desktop-ui-review/polished/home-and-conversation.webp) · [Royal Amethyst Home](evidence/desktop-ui-review/polished/home-populated.webp) · [Moonlight Silver Home](evidence/desktop-ui-review/polished/home-light.webp) · [Compact search](evidence/desktop-ui-review/polished/home-search-minimum.webp) |
| Empty and populated workspace pickers, create, validation and delete | [Workspace gallery](evidence/desktop-ui-review/polished/workspaces.webp) · [Compact light picker](evidence/desktop-ui-review/polished/workspaces-picker-minimum-light.webp) · [Duplicate name](evidence/desktop-ui-review/polished/workspace-invalid.webp) |
| Global, scoped, empty and filtered Activity, timeline detail and compact table | [Activity gallery](evidence/desktop-ui-review/polished/activity.webp) · [Compact dark table](evidence/desktop-ui-review/polished/activity-table-minimum.webp) · [Compact light table](evidence/desktop-ui-review/polished/activity-table-minimum-light.webp) |
| Artifacts, Automations, Agents, Skills, Tools, Connections, Browser Sessions, Settings and Profile | [Libraries and settings gallery](evidence/desktop-ui-review/polished/libraries-and-settings.webp) · [Compact light settings](evidence/desktop-ui-review/polished/settings-minimum-light.webp) · [Profile](evidence/desktop-ui-review/polished/profile.webp) |
| Data and Security overview and every current subsection | [Data and security gallery](evidence/desktop-ui-review/polished/data-and-security.webp) |

### Build and interaction checks

The existing desktop shortcut targets the rebuilt debug executable. The 12 Rust tests cover the compact Home search and Ctrl+K, card expansion, workspace persistence and dialog focus return, the four-column Activity table, Profile's width within the shell, the two palettes and F11. The 3 SQLite tests, Rust formatting, Clippy with warnings denied, governance and the desktop guideline fingerprint check also passed. This render run used one display scale. Windows Narrator, Windows contrast themes and cross-monitor transitions retain their separate [qualification status](#windows-accessibility-qualification-status).

## Render and source coverage

Captured 40 actual framebuffer states from a disposable copy of the current crate on Windows at 125% display scale. The standard view was 1200×800 logical (1500×1000 rendered) and the minimum was 700×520 (875×650 rendered). Both approved palettes appear in the set. The store used synthetic databases and the isolated clipboard-free preset filled local chat and interaction states. The native fixture used the same renderer, page widgets, and stylesheet as the app. Setting a view or form state in the fixture provides visual evidence for that state. Functional tests provide the evidence for reaching it through user actions.

| Surface and source | Elements and states inspected | Representative baseline |
| --- | --- | --- |
| Landing and shell in [main.rs](../../apps/wayfinder/desktop/src/main.rs), [theme.rs](../../apps/wayfinder/desktop/src/theme.rs), [brand.rs](../../apps/wayfinder/desktop/src/brand.rs) and [native.rs](../../apps/wayfinder/desktop/src/native.rs) | Starting screen, brand/Home button, sidebar grip, collapsed icons, primary and system rows, Agents submenu, keyboard shortcut, theme switch, profile and workspaces header controls. Reviewed save/restore, F11 repeat protection, Windows motion preference and file-picker boundary in code. | [Landing](evidence/desktop-ui-review/before/landing.webp) · [Collapsed shell](evidence/desktop-ui-review/before/sidebar-collapsed.webp) |
| Home and search in [home.rs](../../apps/wayfinder/desktop/src/home.rs) | Clock, greeting, active scope, Running Tasks, Needs Attention, Scheduled, Completed, Recent Activity and Workspace Overview cards, Widget and Robot placeholders, scroll region, preview and expanded detail, search field, category, sort, result and no-match. | [First run](evidence/desktop-ui-review/before/home-first-run.webp) · [Populated minimum](evidence/desktop-ui-review/before/home-minimum.webp) · [Light](evidence/desktop-ui-review/before/home-light.webp) · [Detail](evidence/desktop-ui-review/before/home-detail.webp) · [Search](evidence/desktop-ui-review/before/home-search.webp) |
| Conversation in [home.rs](../../apps/wayfinder/desktop/src/home.rs) and [native.rs](../../apps/wayfinder/desktop/src/native.rs) | Inline draft, open conversation, attach, send, workspace context, blank and populated transcript, local message and file name, attachment removal, close, keyboard and retained drafts. The native file picker is provided by Windows. | [Empty minimum](evidence/desktop-ui-review/before/chat-empty.webp) · [Draft and file](evidence/desktop-ui-review/before/chat-draft.webp) |
| Workspaces in [workspaces.rs](../../apps/wayfinder/desktop/src/workspaces.rs) and [workspace_store.rs](../../apps/wayfinder/desktop/src/workspace_store.rs) | Empty/filled picker, scope selection, create, duplicate validation, delete, exact typed confirmation, active-workspace block, pending/error paths and persisted selection. | [Empty](evidence/desktop-ui-review/before/workspaces-empty.webp) · [Picker](evidence/desktop-ui-review/before/workspaces-picker.webp) · [Validation](evidence/desktop-ui-review/before/workspace-invalid.webp) · [Blocked delete](evidence/desktop-ui-review/before/workspace-delete-blocked.webp) |
| Activity in [activity.rs](../../apps/wayfinder/desktop/src/activity.rs) | Global/scoped switch, timeline/table, disclosure, time/workspace/type fields, search, type choices, clear, no matching results and absent selection. | [Global](evidence/desktop-ui-review/before/activity-global.webp) · [Expanded event](evidence/desktop-ui-review/before/activity-expanded.webp) · [Table minimum](evidence/desktop-ui-review/before/activity-table-minimum.webp) · [Scoped](evidence/desktop-ui-review/before/activity-workspace.webp) · [No match](evidence/desktop-ui-review/before/activity-no-match.webp) |
| Settings and Profile in [main.rs](../../apps/wayfinder/desktop/src/main.rs) | General/Connections tabs, both themes, Data, Browser Sessions, Security links, shortcut and About text, Profile display name and greeting effect. | [Settings minimum](evidence/desktop-ui-review/before/settings-minimum-light.webp) · [Profile](evidence/desktop-ui-review/before/profile.webp) |
| Artifacts and Automations in [pages.rs](../../apps/wayfinder/desktop/src/pages.rs) | Artifacts Library/Collections/Trash, Automations Library/Runs and Activities link. | [Artifacts](evidence/desktop-ui-review/before/artifacts.webp) · [Trash](evidence/desktop-ui-review/before/artifacts-trash.webp) · [Runs](evidence/desktop-ui-review/before/automation-runs.webp) |
| Agents, Skills and Tools in [pages.rs](../../apps/wayfinder/desktop/src/pages.rs) | Library/status panels and Tools to Connections navigation. | [Agents](evidence/desktop-ui-review/before/agents.webp) · [Skills](evidence/desktop-ui-review/before/skills.webp) · [Tools](evidence/desktop-ui-review/before/tools.webp) |
| Connections and Browser Sessions in [pages.rs](../../apps/wayfinder/desktop/src/pages.rs) | Accounts, Tool Dependencies, Saved sessions, Tools and Activity handoffs. | [Accounts](evidence/desktop-ui-review/before/connections.webp) · [Dependencies](evidence/desktop-ui-review/before/connections-dependencies.webp) · [Browser Sessions](evidence/desktop-ui-review/before/browser-sessions.webp) |
| Data and Security in [pages.rs](../../apps/wayfinder/desktop/src/pages.rs) | Local database state, record counts, storage/cleanup, retention, export/restore, security overview, permissions, approvals and event handoff. | [Data](evidence/desktop-ui-review/before/data.webp) · [Export](evidence/desktop-ui-review/before/data-export.webp) · [Security](evidence/desktop-ui-review/before/security.webp) · [Approvals](evidence/desktop-ui-review/before/security-approvals.webp) |

## Reusable patterns and defects

| Shared pattern | Observation and disposition |
| --- | --- |
| Page header, segmented choice and status panel | Activity, Settings, Profile and information pages use similar content structures with inconsistent heading, control and panel treatment. The nested Connections view repeats the same visual prominence as Settings. Adopt shared heading, panel and choice treatment. Indicate real availability and authoritative scope. |
| Toolbar and sidebar | Workspace control purpose is hidden behind a grid icon and hover text. In the collapsed sidebar, the resize handle has a weak focus indication, and the blank click region duplicates keyboard traversal. Keep the current routes and add explicit workspace and sidebar affordances, focus treatment, and distinguishable selected state. |
| Forms and modals | Create, delete and chat share a title, scope, content and footer. Create allows input edits while waiting, the blocked delete branch has no explicit starting focus, and dialogs lack explicit focus restoration. Use named inputs, waiting feedback, a single effect-specific action and a safe focus path. |
| Scoped search and Activity | Home's filters show categories without searchable data. Activity's compact table clips the rightmost fields with a long workspace name, and its empty cases leave next steps implicit. Describe search coverage, preserve results scope, reflow columns, and distinguish no data from no matches. |
| Local assistant UI | The composer can imply immediate assistant execution, despite local-only handling in this checkpoint. Labels and the attachment/send controls must reflect local behavior, and the chat needs a visible exit and preserved draft. Preserve the existing session messages and native file selection boundary. |
| Theme and motion | The two palettes, mark, typography and dashboard composition already provide recognizable identity. Reuse roles and the same focus and state semantics across both. Keep screen-reader and OS-mode evidence separate from visual inspection. |

## Automatic Change-Impact Analysis

User accepted analysis alongside the audit. The authorized outcome is a consistent and more accessible current native UI plus a maintained implementation guide. The [guidelines](UI-UX-GUIDELINES.md#audit-driven-implementation-plan) record the implementation and verification sequence.

| Effect and owners | Applicable knowledge | Required check and boundary |
| --- | --- | --- |
| Shell, viewport, typography, control roles and shared spacing | UIUX-001, UIUX-003, UIUX-004, UIUX-009, UIUX-013, DESK-006–009 and DESK-019 | Compare default and minimum window evidence in both palettes. Preserve F11, active routes, sidebar persistence and Windows motion preference. Check keyboard focus on custom controls. |
| Workspace picker and dialog states, Home draft and context | UIUX-002, UIUX-005, UIUX-007, UIUX-008, UX-001, DESK-008–009 and SEC-001 where consequences are involved | Exercise select/create/duplicate/cancel/typed delete, focus entry/return and column or picker overflow. Maintain exact local store checks and per-workspace drafts. The UI does not grant or transfer authority. |
| Activity, settings and informational states | UIUX-001, UIUX-005, UIUX-008, UIUX-012 and UX-001 | Verify scoped and global history, filter recovery and compact table, truthful incomplete states, actual navigation and theme toggle. Keep sort and selection scope local. |
| Conversation, search and progress user expectations | UIUX-005, UIUX-010, AI-001 and AI-004 where relevant to new runtime feedback | Check local send/close, attachment affordance and scoped local results. No runtime, artifact renderer, account access or AI execution is introduced. |
| Guideline maintenance | UIUX-012 and QUALITY-003 | Route requests and manual drift to a single maintenance skill. Compare recorded UI source with current source in CI, and record affected guidance and observed evidence. |

Specialist routes used were Wayfinder UI/UX, desktop accessibility, quality, Human–AI feedback for local behavior, and knowledge maintenance. Research focused on the installed toolkit and published guidance for keyboard, focus and contrast. Platform API testing, the complete target navigation redesign, new integrations, OS-level permissions, Windows package distribution and changes to consent or product identity need their relevant verification or authority. [Windows keyboard guidance](https://learn.microsoft.com/en-us/windows/apps/develop/input/keyboard-interactions) · [egui 0.33.3](https://docs.rs/egui/0.33.3/egui/) · [WCAG 2.2 web criteria](https://www.w3.org/TR/WCAG22/)

## Application evidence

### Visual comparison

The applied screens use the same fixture data and viewport sizes. I reviewed the first run, populated and minimum-size Home, local search, conversation, workspace picker and dialogs, Activity, and the shared information and settings pages. The rendered review caught a width limit that exceeded the area actually available in the full shell. It also caught an Activity row-height problem with wrapped names. The implementation now constrains page width to the visible shell and lays out each table row using its own content height. The responsive check now runs through the full shell as well as the table itself.

| Result | Evidence |
| --- | --- |
| Workspaces and sidebar controls have visible affordances. Popup selection, create and typed delete show active scope and actionable state. | [Workspace list](evidence/desktop-ui-review/after/workspaces-picker.webp) · [New workspace](evidence/desktop-ui-review/after/workspace-create.webp) · [Blocked delete](evidence/desktop-ui-review/after/workspace-delete-blocked.webp) |
| Activity keeps the four columns visible at minimum size. Rows accommodate wrapped workspace names. Scope and empty/no-match states provide the next available action. | [Activity minimum](evidence/desktop-ui-review/after/activity-table-minimum.webp) · [No selection](evidence/desktop-ui-review/after/activity-empty.webp) · [No matches](evidence/desktop-ui-review/after/activity-no-match.webp) |
| Home keeps the eight cards and local composer visible at minimum size. Search explains its session scope and the chat displays draft and attachment controls. | [Home minimum](evidence/desktop-ui-review/after/home-minimum.webp) · [Session search](evidence/desktop-ui-review/after/home-search.webp) · [Chat draft](evidence/desktop-ui-review/after/chat-draft.webp) |
| Settings and Profile use labeled sections, and information pages distinguish current local summaries from unavailable feature actions. | [Light settings minimum](evidence/desktop-ui-review/after/settings-minimum-light.webp) · [Profile](evidence/desktop-ui-review/after/profile.webp) · [Local data](evidence/desktop-ui-review/after/data.webp) |

### Automated and launcher checks

- Rust formatting, all 12 locked offline desktop tests, Clippy with warnings denied, and the locked offline build passed. The suite includes keyboard cancellation and focus return, full-shell minimum-width Activity, adjacent wrapped rows, theme contrast, existing navigation, F11 and draft continuity.
- All three disposable SQLite tests passed. The regular project shortcut targets the rebuilt executable at `apps/wayfinder/desktop/target/debug/wayfinder.exe`. Its SHA-256 was `54BB67B74F0B3A46D5F2FEB55533D2BF427A08A4D5AD87ACE0143ACBA75416E8`.
- Codex discovered the exact guideline maintenance skill in repository context. A disposable manual-edit simulation confirmed that `--check` catches drift and `--sync` updates only the generated fingerprint, preserving the guideline text and Windows line endings.
- The standard governance and UI/UX structural checks were run. See the [maintenance procedure](UI-UX-GUIDELINES.md#maintaining-this-guide) for the repeatable app check.

### Evidence limits

The screenshots use actual native framebuffer output and disposable data. The keyboard evidence covers the tested paths in egui. Direct Narrator/UI Automation, Windows contrast themes, IME, mixed-DPI monitor transitions, the OS-native attachment picker, and representative human usability remain separate runtime checks. The eventual WebView2 frontend has its own implementation and qualification.

## December 9 tool library and connection controls

The reported Tools route rendered a static placeholder even though the Google agent had a callable catalog. Settings displayed account controls above a second set of tabs and a redundant setup card. The change traces to Tools Q01–Q05 and Connections Q01, and to UIUX-001, UIUX-003, UIUX-005, UIUX-007, UIUX-008, UIUX-009 and UIUX-013. The manifest describes capabilities, dependencies and review requirements. It carries no workspace grants, credentials or execution parameters. Connector authorization and readiness checks retain their existing owners.

| Before | After | Why |
| --- | --- | --- |
| Tools displays a single placeholder. | Seven groups support search, Google Workspace filtering and action details. | The desktop exposes the existing catalog and what each action requires. |
| Account controls sit above a second setup card. | Accounts and Tool dependencies each show task-specific content. | Connection status stays beside the service and the dependency list can be inspected independently. |
| Small account buttons and checkbox marks blend into nearby content. | Form actions use the shared height and hierarchy. Checkboxes have a larger box, a visible checkmark and a focus outline. | The pointer target, keyboard target and selected state are easier to see. |

- Rendered the rebuilt Windows egui Home and Tools screens at the default 1200×800 client size with an isolated SQLite workspace named Catalog review. Observed Tools in Moonlight Silver and Royal Amethyst with real catalog group names, counts and descriptions. The interactive native review stopped before opening a detail, Connections, or the model form. The attached screenshots are the light-theme baseline for Tools and Connections.
- The 700×520 egui regression exercised search by action ID, group detail, approval label, Escape, focus restoration with Enter, the Connections link and the dependency view. Native pointer and keyboard checks at minimum size, Narrator, mixed DPI and Windows contrast themes remain unverified for this pass. No browser view was changed.
- Verified 41 Python tests, including catalog parity, 18 Rust tests with two opt-in tests skipped, formatting, Clippy and a locked Windows GNU build. The build refreshed the local launcher.

## Folder discovery and all-page captures

Inspected the native egui desktop using an isolated Windows profile with two demo workspaces, a redacted activity event, an imported text artifact record and synthetic library packages. The [screenshot folder](../../screenshots/) contains all 13 product surfaces, including the Workspaces picker and Connections within Settings. It also contains Profile, Gmail tool details and the App assistant tab. Captures are at 1202×831 and 1536×816 window bounds in Moonlight Silver. The maximized Tools view shows three columns and the distinct local discovery section. Opened Gmail Details and followed its connection link. The Agents page showed the external fixture and Settings showed the built-in assistant.

The impact review applied architecture E02 and E04, ART-001 and ART-005, and UIUX-001, UIUX-005, UIUX-008 and UIUX-013. The native folder scanner handles presentation metadata and skips linked paths, wrong kinds, oversized descriptors and invalid entries. It does not load skill instructions or alter tool registration, workspace permissions, scheduler state, or managed artifact storage. Folder discovery creates its directories lazily; page entry and Refresh folder rescan them. No database migration was needed.

Verified 19 Rust tests with two opt-in tests skipped, 41 Python tests, formatting, Clippy and the UI guidelines fingerprint. Windows initially denied Cargo's replacement of the debug executable. The freshly linked executable ran successfully in the isolated profile and was then copied into place; the hash and launcher target were verified. Native assistive technology, mixed DPI and actual connector calls were outside this pass.

### Resource list cleanup

Removed the shared folder header, Refresh folder control, path and setup copy from Tools, Agents, Skills and Automations. The entry scan still runs on page entry, and discovered items display their registration status. The Tools list omits its discovery section when there are no discovered tools. Folder guidance lives in the [README](../../README.md#local-resource-folders). The impact review applied UIUX-001, UIUX-005 and UIUX-008 to the shared native list. The scanner, data ownership and registration boundary kept their existing behavior.

Observed all four populated resource views in the isolated Windows egui profile and replaced their captures in the [screenshot folder](../../screenshots/). Tools was checked at default and maximized size. The locked Windows build, formatting, Clippy and 19 Rust tests passed. Two opt-in provider tests were skipped. Native assistive technology was outside this pass.

## Native V2 verification

The [native implementation task list](NATIVE-V2-IMPLEMENTATION.md) maps the handoff to Rust owners and acceptance criteria. The archive checksums matched. Two supplied Playwright suites passed in Edge, including the default and minimum-size layouts and both appearance modes. The supplied motion suite stopped on its first assertion for control identity and animation replay while typing. These browser outcomes apply to the reference preview.

On Windows build 26300, inspected the native egui app in an isolated profile at 1202×831 window bounds, corresponding to the 1200×800 client size. Observed Home in Moonlight Silver and the fixture’s saved GitHub Dark theme, the Tools three-column grid, expandable Activity details and the local provider’s meeting form. Imported a disposable text file through the Windows picker and saw it appear in the same Artifacts library. Opened an existing text preview and observed Escape dismiss it, remain in Artifacts and restore the file tile’s visible focus. Model chat also returned focus to its Chat trigger on dismissal.

The final Windows development build and Clippy passed. All 24 Rust tests passed, including both opt-in provider checks against the loopback fixture or the local-policy denial path. All 41 Python tests, formatting and the UI source check passed. Deterministic Rust coverage includes the 700×520 shell paths, rail reversal and reduced-motion settling, dialog exit replacement, artifact routing, focus, and all 32 palette contracts.

The live walkthrough ended when computer use was stopped. The final meeting form sizing adjustment and same-mode theme blending have build/test evidence and still need fresh rendered comparison. Live 700×520 and 125% DPI, increased Windows text size, Narrator/UI Automation, the Windows motion preference changing mid-interaction, IME continuity and native frame-time capture remain open. The application continues to use its native egui accessibility feature set. Paint effects approximate the preview using native fades, disclosure geometry and small offsets. Popover and modal scaling, full page translate, and cross-mode surface interpolation differ from the browser reference. Light/dark swaps are atomic to preserve contrast, and only compatible same-mode surfaces blend.

## Unified Home composer

The Home editor and native adapter now share one workspace draft. The composer exposes file staging, provider selection, Model settings, and Send or Stop. Model settings and replies replace the dashboard’s content area, and Dashboard returns to the cards. The old session-message and provider chat dialogs are retired. This applies UIUX-001, UIUX-008, UIUX-010 and AI-005 at the existing provider boundary. Selecting a provider leaves dispatch tied to Send and the workspace’s explicit remote-model permission. Staged files stay local.

Observed the rebuilt composer, setup guidance, provider selector, and compact action row in an isolated 1200×800 Windows egui client. Desktop input interrupted the remaining visual walkthrough. The Rust regression exercised inline Model settings and draft retention, and the local loopback test verified the new submission path, reply, and draft reset. The cloud denial used the existing local-only boundary. All 24 Rust tests, 41 Python tests, and Clippy passed. Live cloud calls and native assistive technology were outside this pass.

## Windows accessibility qualification status

On 2026-12-07 the read-only baseline reported Windows build 10.0.26300, one active integrated display, an installed Narrator executable, and system contrast off. The approval service stopped the isolated build because the workspace was out of credits. The standard Windows shell and the desktop control tool both also failed to start with process error 1920. The contrast setting stayed off throughout the checks.

| Requested check | Baseline finding and evidence still needed |
| --- | --- |
| Narrator | The current [desktop manifest](../../apps/wayfinder/desktop/Cargo.toml) disables eframe defaults and omits its native AccessKit feature. That is a source-level gap in the tested checkpoint. The isolated build and Narrator speech check could not run. Verify the UI Automation tree and actual announcements before recording a pass. |
| Windows contrast themes | The current [native settings code](../../apps/wayfinder/desktop/src/native.rs) reads Windows motion preference. [Theme selection](../../apps/wayfinder/desktop/src/theme.rs) uses Wayfinder's two app palettes, with no Windows contrast-theme handling. The system setting was queried, but theme switching and new screenshots could not be run. |
| Mixed-DPI monitors | Windows enumerated one display, `\\.\DISPLAY1`, with reported bounds 1536×864 in the probe's coordinates. A second active display with a different DPI is required to test a window moving between monitors. |

The screenshot pairs below show the prior 125% fixture with Royal Amethyst and Moonlight Silver. They cover Wayfinder's regular palettes and responsive layout at that scale.

## Matched screenshot index

The 40 cases contain paired captures from the actual app renderer at the listed logical window size. The captures represent a synthetic state matrix, with theme and workspace variants. The final Activity table capture was refreshed after the row-layout fix.

| State | Size and theme | Baseline | Applied |
| --- | --- | --- | --- |
| Startup | 1200×800 · Royal Amethyst | [Before](evidence/desktop-ui-review/before/landing.webp) | [After](evidence/desktop-ui-review/after/landing.webp) |
| First-run Home | 1200×800 · Royal Amethyst | [Before](evidence/desktop-ui-review/before/home-first-run.webp) | [After](evidence/desktop-ui-review/after/home-first-run.webp) |
| Home with workspace data | 1200×800 · Royal Amethyst | [Before](evidence/desktop-ui-review/before/home-populated.webp) | [After](evidence/desktop-ui-review/after/home-populated.webp) |
| Home at minimum size | 700×520 · Royal Amethyst | [Before](evidence/desktop-ui-review/before/home-minimum.webp) | [After](evidence/desktop-ui-review/after/home-minimum.webp) |
| Home in Moonlight Silver | 1200×800 · Moonlight Silver | [Before](evidence/desktop-ui-review/before/home-light.webp) | [After](evidence/desktop-ui-review/after/home-light.webp) |
| Expanded Running Tasks | 1200×800 · Royal Amethyst | [Before](evidence/desktop-ui-review/before/home-detail.webp) | [After](evidence/desktop-ui-review/after/home-detail.webp) |
| Local search results | 1200×800 · Royal Amethyst | [Before](evidence/desktop-ui-review/before/home-search.webp) | [After](evidence/desktop-ui-review/after/home-search.webp) |
| Local search with no matches | 1200×800 · Royal Amethyst | [Before](evidence/desktop-ui-review/before/home-search-empty.webp) | [After](evidence/desktop-ui-review/after/home-search-empty.webp) |
| Empty chat at minimum size | 700×520 · Royal Amethyst | [Before](evidence/desktop-ui-review/before/chat-empty.webp) | [After](evidence/desktop-ui-review/after/chat-empty.webp) |
| Chat draft and attachment | 1200×800 · Royal Amethyst | [Before](evidence/desktop-ui-review/before/chat-draft.webp) | [After](evidence/desktop-ui-review/after/chat-draft.webp) |
| Empty workspace picker | 1200×800 · Royal Amethyst | [Before](evidence/desktop-ui-review/before/workspaces-empty.webp) | [After](evidence/desktop-ui-review/after/workspaces-empty.webp) |
| Workspace picker with long names | 1200×800 · Royal Amethyst | [Before](evidence/desktop-ui-review/before/workspaces-picker.webp) | [After](evidence/desktop-ui-review/after/workspaces-picker.webp) |
| New workspace | 1200×800 · Royal Amethyst | [Before](evidence/desktop-ui-review/before/workspace-create.webp) | [After](evidence/desktop-ui-review/after/workspace-create.webp) |
| Duplicate workspace name | 1200×800 · Royal Amethyst | [Before](evidence/desktop-ui-review/before/workspace-invalid.webp) | [After](evidence/desktop-ui-review/after/workspace-invalid.webp) |
| Typed workspace deletion | 1200×800 · Royal Amethyst | [Before](evidence/desktop-ui-review/before/workspace-delete.webp) | [After](evidence/desktop-ui-review/after/workspace-delete.webp) |
| Blocked active-workspace deletion | 1200×800 · Royal Amethyst | [Before](evidence/desktop-ui-review/before/workspace-delete-blocked.webp) | [After](evidence/desktop-ui-review/after/workspace-delete-blocked.webp) |
| Global Activity timeline | 1200×800 · Royal Amethyst | [Before](evidence/desktop-ui-review/before/activity-global.webp) | [After](evidence/desktop-ui-review/after/activity-global.webp) |
| Expanded activity event | 1200×800 · Royal Amethyst | [Before](evidence/desktop-ui-review/before/activity-expanded.webp) | [After](evidence/desktop-ui-review/after/activity-expanded.webp) |
| Activity table with long names | 700×520 · Royal Amethyst | [Before](evidence/desktop-ui-review/before/activity-table-minimum.webp) | [After](evidence/desktop-ui-review/after/activity-table-minimum.webp) |
| Scoped Activity | 1200×800 · Royal Amethyst | [Before](evidence/desktop-ui-review/before/activity-workspace.webp) | [After](evidence/desktop-ui-review/after/activity-workspace.webp) |
| Activity with no matching results | 1200×800 · Royal Amethyst | [Before](evidence/desktop-ui-review/before/activity-no-match.webp) | [After](evidence/desktop-ui-review/after/activity-no-match.webp) |
| Activity with no workspace selected | 1200×800 · Royal Amethyst | [Before](evidence/desktop-ui-review/before/activity-empty.webp) | [After](evidence/desktop-ui-review/after/activity-empty.webp) |
| Artifact library | 1200×800 · Royal Amethyst | [Before](evidence/desktop-ui-review/before/artifacts.webp) | [After](evidence/desktop-ui-review/after/artifacts.webp) |
| Artifact trash | 1200×800 · Royal Amethyst | [Before](evidence/desktop-ui-review/before/artifacts-trash.webp) | [After](evidence/desktop-ui-review/after/artifacts-trash.webp) |
| Automations library | 1200×800 · Royal Amethyst | [Before](evidence/desktop-ui-review/before/automations.webp) | [After](evidence/desktop-ui-review/after/automations.webp) |
| Automation runs | 1200×800 · Royal Amethyst | [Before](evidence/desktop-ui-review/before/automation-runs.webp) | [After](evidence/desktop-ui-review/after/automation-runs.webp) |
| Agents library | 1200×800 · Royal Amethyst | [Before](evidence/desktop-ui-review/before/agents.webp) | [After](evidence/desktop-ui-review/after/agents.webp) |
| Skills library | 1200×800 · Royal Amethyst | [Before](evidence/desktop-ui-review/before/skills.webp) | [After](evidence/desktop-ui-review/after/skills.webp) |
| Tool groups | 1200×800 · Royal Amethyst | [Before](evidence/desktop-ui-review/before/tools.webp) | [After](evidence/desktop-ui-review/after/tools.webp) |
| Connections accounts | 1200×800 · Royal Amethyst | [Before](evidence/desktop-ui-review/before/connections.webp) | [After](evidence/desktop-ui-review/after/connections.webp) |
| Connection dependencies | 1200×800 · Royal Amethyst | [Before](evidence/desktop-ui-review/before/connections-dependencies.webp) | [After](evidence/desktop-ui-review/after/connections-dependencies.webp) |
| Browser sessions | 1200×800 · Royal Amethyst | [Before](evidence/desktop-ui-review/before/browser-sessions.webp) | [After](evidence/desktop-ui-review/after/browser-sessions.webp) |
| Local data overview | 1200×800 · Royal Amethyst | [Before](evidence/desktop-ui-review/before/data.webp) | [After](evidence/desktop-ui-review/after/data.webp) |
| Export and restore status | 1200×800 · Royal Amethyst | [Before](evidence/desktop-ui-review/before/data-export.webp) | [After](evidence/desktop-ui-review/after/data-export.webp) |
| Security overview | 1200×800 · Royal Amethyst | [Before](evidence/desktop-ui-review/before/security.webp) | [After](evidence/desktop-ui-review/after/security.webp) |
| Approval status | 1200×800 · Royal Amethyst | [Before](evidence/desktop-ui-review/before/security-approvals.webp) | [After](evidence/desktop-ui-review/after/security-approvals.webp) |
| General settings | 1200×800 · Royal Amethyst | [Before](evidence/desktop-ui-review/before/settings.webp) | [After](evidence/desktop-ui-review/after/settings.webp) |
| Settings in Moonlight Silver | 700×520 · Moonlight Silver | [Before](evidence/desktop-ui-review/before/settings-minimum-light.webp) | [After](evidence/desktop-ui-review/after/settings-minimum-light.webp) |
| Profile display name | 1200×800 · Royal Amethyst | [Before](evidence/desktop-ui-review/before/profile.webp) | [After](evidence/desktop-ui-review/after/profile.webp) |
| Collapsed sidebar | 1200×800 · Royal Amethyst | [Before](evidence/desktop-ui-review/before/sidebar-collapsed.webp) | [After](evidence/desktop-ui-review/after/sidebar-collapsed.webp) |

## Home model settings and NVIDIA smoke test

Model settings now groups the editable model ID and NVIDIA preset under Model, credential actions under API key, and response format and language under Output. The Windows desktop build succeeded. Rust tests passed (22 passed, 2 ignored), connector tests passed (41 passed), and the desktop inventory check passed. Interactive Windows rendering and keyboard focus for the new controls remain unverified.

The live NVIDIA adapter returned a chat reply and a structured preview from a synthetic timestamped transcript. The meeting output inferred an unsupported absolute due date and proposed extra follow-ups, so the preview needs human review. A separate NVIDIA request produced a synthetic function call with the expected arguments. Home chat has no tool execution loop and the smoke tests exercised no external actions.
