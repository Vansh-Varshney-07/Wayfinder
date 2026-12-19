# Wayfinder desktop UI/UX guidelines

Use this guide for the native Windows Wayfinder checkpoint. [Product design](design.md#design-context-for-implementation) governs product decisions. The [desktop audit](DESKTOP-UI-AUDIT.md) records observed behavior and screenshots. The [V1 architecture](../architecture/ARCHITECTURE.md) defines the future Tauri and React implementation. Carry these interaction rules forward and verify them in its own runtime.

## Visual and component rules

| Area | Wayfinder guideline |
| --- | --- |
| Color and type | Reuse the semantic roles in `theme.rs`, Inter regular and bold, and the monochrome Wayfinder SVG set. Tint the mark and icons from the active palette. Use the text role for primary content, muted for supporting context, accent for focus, and attention plus readable text for warnings. The selected state needs a visible marker or label alongside color. Apply those roles to every optional theme. |
| Page hierarchy | Use one page heading. Present workspace or application scope where it changes the user's interpretation. Keep Settings and Profile distinct from workspace data. Group preference controls, status, optional help and actions into sections with clear links where an action exists. |
| Shared parts | Use the shared heading, surface, choice, action and focus treatment across the native pages. Give the primary action a filled control and use readable warning copy at the point of a destructive choice. Mark selection with a visible indicator in addition to its fill. Use the content area for workspace creation, project chats and model selection. Keep typed workspace deletion in a confirmation dialog. [Component inventory](COMPONENT-INVENTORY.md) |
| Layout | Space related controls in a row that can wrap or reflow. Use a maximum of 1360 logical points for Tools, 930 for Activity, 760 for settings and information panels, and 560 for the Profile form. Tool cards use one column below 640 logical points of content width, two from 640, and three from 900. Keep focus and actions reachable when content scrolls at the 700×520 logical minimum. |
| Navigation | The brand leads to Home. Put the sidebar toggle at the start of the toolbar and use the divider for direct and keyboard resizing. Preserve the last expanded width. Give Chats its own rail destination and expose Agents, Skills and Tools together. Keep search, New workspace, appearance controls, active workspace and Profile discoverable. Use clear accessible names for painted controls and retain Ctrl+K at compact widths. |
| Workspace scope | The toolbar exposes Workspaces and clearly displays the active workspace where it changes data. In peer workspaces, preserve explicit activation and per-workspace drafts. Keep display, validation and destructive targets traceable to one selected record. |
| Forms and focus | Use a visible field label or a meaningful programmatic name for a compact input. Group action-specific help and status with the relevant form. Use 32-point actions and checkbox targets in the connection, model and search controls. Keep a visible checkmark, a distinct checked fill, and an outline with keyboard focus. Preserve the native checkbox role and activation. On dialog entry place focus at the appropriate input or Cancel, then restore focus on dismissal. Keep typed delete confirmation and database protections. |
| States and copy | Name what happened and the next available action. Distinguish loading, usable results, no results, available but empty, and capability unavailable. Search, chat and attachments show their workspace scope. Show a verified account only from an actual connection check. Preserve honest task state, approved action boundaries and recovery. |
| Accessibility and motion | Use explicit focus outlines on custom targets and visible text beside status color. Verify Tab, Shift+Tab, Enter, Space and Escape in the affected path, plus supported shortcuts. Honor Windows motion preference. Test UI Automation, Narrator, Windows contrast themes, and mixed-DPI behavior in the target environment before claiming support. |

## Audit-driven implementation plan

### December 11 · Workspaces and Library

The founder requested Workspace organisation, navigation and document management using the Notion investigation as interaction evidence, and renamed the destination to **Library** across React, Tauri and Rust. Preserve Wayfinder's wordmark, theme tokens and original icons. The [implementation record](WORKSPACES-LIBRARY-IMPLEMENTATION.md) owns the accepted impact analysis, source references, verification and remaining qualification.

- Opening a workspace browses its context. **Activate workspace** is the explicit scope change and returns Home. New workspaces open Overview. Pinned, Recent, All and Archived views keep search separate from activation. Detail navigation restores the last section. Archived workspaces preserve documents and history. Resolve unfinished tasks and choose a replacement before archiving the active workspace.
- Library uses a document thumbnail grid, a scoped collection rail, title/content search, format and sort controls, Favourites, Recent and Trash. Collections are virtual and can be nested. Removing a collection preserves documents. The React view retains listing filters and selection while inspecting a document.
- Supported editable formats are UTF-8 text and Markdown, up to 1 MB. Imported content is presented as text and cannot execute markup. Preview precedes explicit Edit. Autosave reports Saving, Saved or Save failed. Rust checks the workspace and expected revision, verifies managed bytes, and keeps a recovery draft before a failed save. A history restore produces a new revision. Native close is held while an unsaved editor draft needs review.
- Native pickers grant import and export paths. Import creates a managed copy. Export verifies the selected revision and resulting bytes and preserves existing destination files. The initial adapter requires an unused destination filename. Cross-workspace transfer names the destination; a move retains the original in Trash. Generated revisions and legacy import IDs stay compatible.
- Verify keyboard traversal, modal Escape/focus return, compact layout, loading/empty/error states and light/dark themes in each runtime. Deterministic Rust tests and TypeScript checks are separate from rendered and assistive-technology evidence. Full format support, linked-source synchronisation, retention purge, collaboration and screen-reader qualification remain outside this text/Markdown implementation checkpoint.

The December 7 native polish covers the existing shell, Home cards and session, Workspace menus and dialogs, Activity, Settings and Profile, and the informational destinations. Keep the approved route order, palettes, product scope and behavior. Use one toolbar baseline, a quiet navigation surface, repeatable section spacing, distinct primary and destructive actions, and a visible selected state on choices. Check compact and default windows, both palettes, long content, unavailable states and keyboard focus in the rendered build.

1. Capture the isolated baseline at default and minimum sizes and compare representative dark and light screens. Trace every current destination and repeated component to code and accepted scope.
2. Establish consistent page, panel, field and focus treatment. Apply it to Settings, Profile and informational pages. Preserve local behavior and make capabilities and next steps explicit.
3. Make the global workspace and sidebar controls discoverable. Follow through the workspace picker, scope labels, creation, validation, pending and confirmed deletion. Verify focus return and preserved context.
4. Improve Activity's empty, scoped, filtered, timeline and compact table states. Fit meaningful columns at minimum width and retain the current underlying event filters and ordering.
5. Improve Home's local search and chat affordances, labels, action visibility and focus. Preserve the approved dashboard, per-session state, attachment behavior and both themes.
6. Rerender the same fixture states, compare screen by screen, run interaction and Rust checks, and record outcomes and gaps in the desktop audit. Run the guideline freshness check after recording the applied decisions.

## Maintaining this guide

Invoke [the guideline maintenance skill](../../.agents/skills/wayfinder-ui-ux-guidelines/SKILL.md) at intake for UI/UX work. In each turn that changes the Wayfinder interface or its review preview, update the affected guideline and record what was verified before closing the work. Record review proposals in the preview section. For implemented behavior, update the current rule using evidence from the relevant runtime and sync the source snapshot when monitored native files change. The desktop CI check detects stale snapshots in branches and pull requests.

- Check with `python -B testing/verify_desktop_ui.py --check`.
- After reviewing and recording changes to monitored native UI files, sync with `python -B testing/verify_desktop_ui.py --sync`. The generated fingerprint represents the reviewed native source.
- For backend changes that alter visible behavior, update the affected guarantee and evidence even when the native source fingerprint is unchanged. Keep representative screenshots with the audit or affected feature.

## Applied decisions and verification

Applied to the native desktop on 2026-12-06.

- Shared layout and focus styles live in [ui_parts.rs](../../apps/wayfinder/desktop/src/ui_parts.rs). Settings, Profile, Activity and information panels use consistent sections, scope and state copy.
- The Workspaces button and sidebar controls have visible affordances. Workspace operations show active scope and pending state. Dismissed dialogs restore keyboard focus after the modal layer clears.
- At the 700×520 minimum, Activity shows all four columns with text wrapping. The shell limits page width to available space and table rows grow with the longest cell. Settings sections fit that same width.
- Home preserves the two palettes and adaptive dashboard. Chat and search explain session scope, keep the current draft, show labeled actions and return focus when the dialog closes.
- The [matched screenshot index](DESKTOP-UI-AUDIT.md#matched-screenshot-index) and [verification](DESKTOP-UI-AUDIT.md#automated-and-launcher-checks) record the first review pass.

### December 7 visual polish

- Royal Amethyst and Moonlight Silver distinguish canvas, toolbar, panel, selection and primary action. Home keeps its eight-card grid and uses the W mark as a quiet backdrop outside the compact layout.
- Home uses a single greeting and scope row. Give the session composer named actions and use a separate transcript and editor in chat. Return focus to the editor after sending from the dialog.
- Keep workspace rows left-aligned and wrap long names at a common text width. Use the visible active-workspace label and a selection indicator in the picker. Keep errors beside the input that resolves them.
- Activity groups search and filtering on one surface. Use one event list with dividers, show a compact summary while the entry is closed and show labeled detail when it opens. Retain all four table columns at the minimum window size.
- The current render comparison, viewport and interaction checks are in the [December 7 audit](DESKTOP-UI-AUDIT.md#december-7-native-interface-polish).

### December 8 native themes, Home cards and motion

- **Appearance.** Offer 30 local palette adaptations in Settings → General → Appearance alongside Royal Amethyst and Moonlight Silver. Use separate lists with swatches for light and dark. Restore each mode's last choice and the last active theme. Existing theme IDs and default behavior remain valid. Selection uses catalog visibility, Marketplace install rankings and a useful mix of light and dark variants. [VS Code Themes](https://vscodethemes.com/) · [Marketplace install rankings](https://vsxrank.com/tools/color-themes)
- **Home.** Keep the order in the supplied eight-card reference, with the secondary right column narrower on wide screens and a two-column layout at minimum size. Give every card the same resting height within its layout. Scroll records inside an operational card, use its heading to expand the section, and use a preview row to open its details. Keep the composer available and restore dashboard context on Back. Refresh saved records for the active workspace while Home or Activity is visible. Show measured progress only when supplied. Keep scheduled, shortcut and companion stubs explicit when their data or capability is unavailable.
- **Motion.** Use the shared Windows animation setting. Give sidebar and picker controls, navigation, page and section changes, populated card feeds, dashboard details and chat a short response to deliberate interaction. Reveals take up to 170 ms. Chat leaves with a roughly 110 ms paint-only fade so the closing visuals cannot intercept input. Keep scroll, focus targets and the composer stable. Skip these transitions when Windows animations are disabled. See the motion references in the preview section for the earlier exploration.

The Windows egui fixture rendered Gruvbox Light and Catppuccin Mocha at 1200×800 logical points and the compact Home grid at 700×520, all at 125% scale with synthetic tasks. The 14 Rust tests passed, including theme switching and palette contrast, scrolling and selecting rows in place, minimum-size layout, and refresh ordering and scope. Clippy with warnings denied and the locked desktop build passed. Native screen-reader, Windows contrast theme and mixed-DPI qualification remain separate.

### December 8 preview integration

The founder approved the preview as the presentation for the native checkpoint and retained the 32 available palettes and the eight fixed-height, independently scrollable Home cards. The Windows app applies the preview's visual hierarchy directly in egui with its local workspace, Activity and session state.

- **Sidebar and toolbar.** The toolbar toggle controls a 64-point compact rail. The divider drags directly, accepts Left and Right for 12-point steps, uses Home to collapse and End for the maximum, and resets to 218 points on double-click. Expanded width respects the available window and persists with the sidebar preference. Icons retain their horizontal anchors while labels fade. Use the compact Resources flyout without opening the rail. Return focus on Escape. The Workspaces button displays the active workspace name with a complete accessible label.
- **Home and session.** The welcome panel contains the greeting, workspace action and contour artwork. Keep working cards in the eight-card grid. View history uses the Recent Activity card's inline detail view and links to Activity. Workspace overview links to scoped Activity. Back retains the draft and card scroll positions. Use the composer with a session-scope note at roomy sizes and a single control row at short heights. Local chat remains attached to the selected session and restores focus on close.
- **Shared screens and assets.** Apply the preview's section tabs, scope headings, empty states with real actions, and labeled device-navigation rows. Use the original SVG mark, interface glyphs and welcome artwork from `assets/preview-icons.svg` and its native coverage mask. Regenerate the mask with `testing/generate_preview_icons.ps1` when editing the sprite.
- **Motion.** Sidebar toggles ease over 200 ms and labels fade over 130 ms. Resources opens inline and menus make a small movement from their anchors on entry over 155 ms. Their 110 ms exit is paint-only. Home details reveal over 145 ms and the 125 ms chat exit leaves controls available immediately. Disable these transitions with the Windows motion preference.

The Windows egui fixture rendered nine states at 125% scale, including both sidebar widths, Settings, View history, local chat and the 700×520 minimum layout. The fixture used an isolated SQLite profile with a sample workspace and saved tasks. All 14 Rust tests passed, including the pointer resize and keyboard width steps, compact Resources dismissal, workspace create/select/delete, scrolling and opening card items, and draft continuity through chat, View history and Activity. Clippy and the locked Windows build passed. Native screen-reader, Windows contrast theme and mixed-DPI qualification remain separate.

### Meeting text in Artifacts

The native Artifacts Library displays plain-text meeting outputs only in
the active workspace. Import reuses the Windows file picker and creates a
managed copy. Select a tile to open a plain-text preview. Escape and Close
preview dismiss it, and the view requests focus on the originating tile.
The preview caps displayed text at 64 KiB and labels truncation. Show a
reason when a file cannot be imported or opened.

The Windows Rust tests cover reopening the artifact store, denying a
cross-workspace read, rejecting invalid text, removing an unpublished
copy on restart, and exercising Escape at 700×520 in an egui frame.
Native picker focus, screen-reader announcements, Windows contrast and
mixed-DPI behavior still need interactive qualification.

### Model chat and credentials

Home uses one composer with a plus button for local file staging, a provider picker, Model settings, and a Send or Stop action. Enter sends and Shift+Enter adds a line. Replies and settings appear above the same editor. Dashboard returns to the cards. Files staged here stay on the device. Search covers the selected conversation and staged file names.

Separate Model, API key, and Output in Model settings. Offer the Nemotron 3.5 Lightning preset when NVIDIA is selected while keeping the model ID editable. Show the destination for remote requests. Remote models start disabled for each workspace session. Meeting transcript mode labels follow-ups as drafts. Each route keeps its own history.
The key entry is masked and labelled. Saving, checking and removing a key
shows only its status. Google Workspace setup appears separately in
Connections. Apply focus, minimum-window and assistive-technology checks
to the provider selection, the key editor and the pending request controls.

Gmail setup in Connections names the account and scopes the connection to
the active workspace. It opens Google consent in the system browser and
provides check, waiting, cancellation and error states. Consent and health
checks grant send-only access and operate on the connection itself.

### December 9 tool library and connection controls

- Tools shows seven groups and thirteen actions from the bundled library. Search group names, source, descriptions, requirements and action labels or IDs. The Google Workspace filter narrows the list to Docs, Calendar and Gmail. Each group opens a detail view with requirements, actions, and approval labels where applicable. Back and Escape return to the originating action and keep the library search.
- Connections groups account setup and tool dependencies into separate views. The account view shows the current workspace and attaches setup progress and results to the relevant service. Dependency rows come from the tool library. Account assignment, per-action readiness and execution from the Tools page remain pending. Showing an action grants no access.
- The [December 9 audit](DESKTOP-UI-AUDIT.md#december-9-tool-library-and-connection-controls) records the Windows render and interaction checks.

### Folder discovery and app assistant

- Tools, Skills, Agents and Automations rescan on page entry and list discovered resources with their registration status. Keep folder and manifest instructions in the README. Show empty or failed states where applicable. Keep the built-in assistant under Settings → App assistant.
- Tool cards use **Details** to open requirements and included actions. Artifacts imports from the user's chosen location and keeps the imported record in the active workspace.

### Native V2 handoff

- Keep the native palettes, wordmark and source of application state. Home uses a named dashboard, a quieter welcome surface and fixed feeds. Tools puts its filters beside search when space permits and gives every group a separate action-count and Details footer. Activity keeps timeline item identity tied to the event, including during details expansion. Model chat shows the destination and keeps credentials in a separate disclosure.
- Use [the native motion timings](../../apps/wayfinder/desktop/src/motion.rs) for route, rail, menu, dialog and event details movement. Scope Home input state by workspace and animate semantic changes without replaying effects on record refresh. Close dialogs through the native modal lifecycle and paint their exit separately. Honor Windows animation preference at launch and recheck it during the session. Keep light-to-dark swaps atomic so focus and text contrast are retained. Blend compatible background surfaces for same-mode selections.
- Importing or previewing a file stays in Artifacts. Dismiss the preview with Escape or Close and restore focus to the opening file tile. Use the existing workspace picker when the Library has no selected workspace.
- Track implementation dependencies and unresolved qualification in the [native V2 task list](NATIVE-V2-IMPLEMENTATION.md). [Observed verification](DESKTOP-UI-AUDIT.md#native-v2-verification)

## December 8 desktop redesign preview

This section preserves the original review proposal. The capture set covers 46 native views in both themes, for 92 screenshots from the Windows egui checkpoint at **5df8681**. The fixture uses synthetic workspace data. The separate offline HTML preview uses demo data. The native integration and the approved palette and card choices are recorded above.

| Surface | Current proposal |
| --- | --- |
| Home | Put the active workspace and its first action beside the greeting. Group Running tasks, Needs attention, Scheduled and Completed into one task-status list. Keep recent activity and the local composer easy to find. Put reserved shortcuts and companion slots behind a disclosure. |
| Shared pages | Use a consistent heading, visible scope, control hierarchy and focus treatment across the shell, workspace picker, Profile, Settings and library pages. Activity groups search, event filters, workspace scope and timeline or table controls. Feature stubs state availability and link to an existing action where one is available. |
| Sidebar | Group Agents, Skills and Tools under Resources. Keep their labels inline in the expanded rail and in an anchored flyout in the compact rail. Put the collapse and expand button at the top beside the sidebar. The divider supports direct drag, keyboard resizing and double-click reset. Expansion restores the last selected width. |
| Identity and themes | Use original SVG symbols throughout the preview. Paper & Olive uses warm paper surfaces and an olive accent. Charcoal & Brass uses charcoal surfaces and a muted brass accent. Give each theme its own selected, focus and semantic status treatments, with text or another visible cue alongside color. |
| Chat and workspace scope | Keep the Workspaces control and the active workspace readable. Demo workspace switching preserves each session's draft. Keep Chat and search local to the selected session and return focus to the invoking control after dismissal. |

The first preview explored the structure in the incumbent palette families. The sidebar revision introduced the Resources group, the independent light and dark palettes and 38 original SVG symbols. The source palettes below informed that revision. [Figma color combinations](https://www.figma.com/resource-library/color-combinations/) · [Visme website color schemes](https://visme.co/blog/website-color-schemes/)

### Motion for small interactions

Use brief motion in response to a control or a change of state. Keep labels readable, icon centers steady during rail transitions, and keyboard targets usable while the visuals settle. The timings below describe the HTML preview. Use the Windows animation preference when implementing the proposal in the native app.

| Interaction | Preview treatment | Acceptance check |
| --- | --- | --- |
| Sidebar toggle and resize | The top toggle eases the desktop rail width over 200 ms. Labels fade and shift slightly over 130 ms. The divider tracks the pointer directly and keyboard width adjustments act immediately. | Reverse a toggle mid-transition. Drag in both directions and use arrow keys, Home, End and double-click reset. Check the width, visible labels, focus and restored size at default and minimum windows. |
| Resources and Workspaces | Inline Resources opens over 155 ms. The compact flyout and Workspaces picker open in 155 ms and close in 110 ms, with a small movement from the trigger. The workspace chevron follows the open state. | Open from keyboard and pointer, dismiss with Escape or an outside click, and test near a viewport edge. Ensure folded rows stay out of tab order and Escape restores focus. |
| Chat | The dialog and scrim appear in 180 ms and fade out in 125 ms. The dialog uses a small shift and scale around its center. | Focus the editor on entry and return focus on dismissal. Close and reopen quickly with a draft and verify that the new dialog stays intact. |
| View history and dashboard return | Reveal the content inside the Home dashboard over 145 ms with a small fade and shift. Keep the composer reachable. | Open View history with a draft present, then return to the dashboard. Verify the draft, scope and focus on the original control. |
| Reduced motion | Apply final states immediately when the browser reports reduced motion. Keep open, selected and focus indicators visible. | Repeat the interaction paths with reduced motion and compare their final state and keyboard operation. |

Use SVGator and Tubik for control feedback, the Awwwards and Jitter examples for short reveals, and Motion's layout and exit examples for interrupted transitions. [SVGator animation examples](https://www.svgator.com/blog/website-animation-examples-and-effects/) · [Tubik on interface microinteractions](https://uxplanet.org/ui-animation-microinteraction-for-macroresult-668cd9e71101) · [Awwwards animation collection](https://www.awwwards.com/websites/animation/) · [Motion examples](https://motion.dev/) · [Jitter website templates](https://jitter.video/templates/websites/)

Offline checks exercised the preview's sidebar toggle, pointer and keyboard resizing, menu focus return, rapid chat reopen, and draft retention through View history and Back. The stylesheet check covered the reduced-motion rules. Live browser playback remains unverified for this revision.

Use paired default and 700×520 captures with synthetic records, keyboard and focus tests, and the Windows motion setting when reviewing the native application.

## December 10 task-centered design proposal

The [product design draft](WAYFINDER-WORK-DESIGN-DRAFT.md) and [offline prototype](wayfinder-work-preview.html) explore one scope-aware journey from task entry to exact approval, partial recovery, artifact and Activity. This is a review candidate under the existing founder decision authority. The approved native Home card layout, navigation, and palette catalogue continue to govern the native checkpoint.

Review whether users can distinguish preparation from execution, resume the same task after inspecting its output, explain the effect before approval, and recover only the remaining item after a partial failure. The preview uses sample data and keeps drafts in memory per workspace. Its sample file operations are simulated.

Chrome on Windows rendered the local HTML at 1200 × 800 in light mode and 700 × 520 in dark mode, at browser scale 1. The browser walkthrough verified keyboard entry to the review, safe initial focus, Escape focus return, approve, decline, stop, targeted retry, artifact and Activity return, scoped draft retention, and compact width. Visual inspection caught a rail overflow at 700 px, and the final render fit the labels and placed Retry in view. This evidence covers the prototype. Native Narrator, Windows contrast modes, durable restart recovery and representative user sessions remain open.

### Expanded navigation study

The [expanded product map](WAYFINDER-WORK-DESIGN-DRAFT.md#expanded-product-map) proposes five permanent destinations with 31 directly reachable capability views. Home leads into work, Activity owns supervision, Library owns inputs and outputs, Automations owns repeat work, and Manage groups setup by scope. The toolbar offers a feature finder. Desktop, worker and planned capabilities are labeled according to their source evidence. Navigation remains a proposal for founder review.

Chrome verified all 31 views, the finder, chat preview, workspace-scoped memory, browser handoff, research and meeting previews, schedule and run history, restore preview, and file approval through artifact return and targeted retry. Visual review used 1200 × 800 light and 700 × 520 dark layouts on Windows at browser scale 1. The HTML uses sample state only. Native integration, assistive technology, durable recovery, and comparative user testing remain open.

### Home, Assistant, Widget and companion study

The offline review preview now groups the workspace composer, pending decision, work list, shortcut Widget and companion on Home. The toolbar, Home and companion open the same workspace-scoped Assistant. The Widget exposes five editable links. Customize Home independently hides either accessory. The companion uses original ImageGen artwork and a brief hover response that respects reduced motion. The dark-first palette, robot identity and Home arrangement are preview proposals.

Chrome on Windows rendered the Home at 1440 × 900 dark, 1200 × 800 light and 700 × 520 light. The browser walkthrough verified the composer, Assistant launch off Home, workspace-isolated conversation and draft, direct approval navigation, Escape focus return, five editable Widget shortcuts, independent accessory visibility, artwork loading, all 31 feature routes and the partial file-work recovery. The compact capture was checked after refining the toolbar. Replies are scripted and state is in browser memory. Native Narrator, runtime integration, durable state and desktop companion behavior need separate evidence.

### App-wide visual system study

The [visual system draft](WAYFINDER-WORK-DESIGN-DRAFT.md#app-wide-visual-system-study) records the violet and slate palette, 4 px spacing base, Inter type ramp, control sizing and semantic states used across the browser review preview. Activity uses an event and task filter, Library a searchable record list and document preview, Automations a weekly schedule and run record, and Manage a category index. The current native interface and palette decisions retain their own evidence above.

Chrome on Windows rendered the five destinations at 1440 × 900 dark and 1200 × 800 light, plus compact Manage at 700 × 520. Browser checks covered compact width on five primary and 31 detail routes, Activity filters, Library search and preview return, schedule state, Manage category return, feature finder, Assistant, and keyboard dismissal and targeted retry on the file-work path. Six selected token pairs passed per theme. The lowest sampled text contrast was 6.07:1 and the lowest sampled focus-to-surface contrast was 6.41:1. This is prototype evidence. Native assistive technology and representative usability sessions remain open.

## Native integration of the app-wide design

The current Rust checkpoint uses the approved five-destination navigation. Library opens the existing workspace artifact store and supports filtering saved names. Manage groups the existing routes for workspace access, assistant capabilities, memory/data and application preferences. The two built-in palette IDs use the approved light and dark study colors. The other palette IDs, native file picker, workspace database and model route continue through their existing owners.

The toolbar Assistant and Robot card open the same workspace Home state in a native modal. Closing returns focus to the trigger and keeps the draft. The Widget expands to five editable session-local shortcuts. The dashboard uses existing task and Activity records. The [integration audit](WAYFINDER-BACKEND-INTEGRATION-AUDIT.md) identifies missing orchestration, provider wiring and storage contracts. The [browser reference](wayfinder-work-preview.html) continues to show target-only interactions with synthetic data.

The locked GNU Windows build regenerated the local shortcut. All 23 default Rust tests, both opt-in private-pipe tests with a synthetic loopback reply, and 42 Python tests passed. Formatting, Clippy with warnings denied and the UI fingerprint check passed. The egui fixture exercised navigation, the Widget and Robot entry points, compact layout, workspace behavior and artifact preview. A hidden-window capture returned only a helper-sized surface, so an interactive framebuffer and Windows Narrator remain unverified.

## Exact prototype in the Tauri WebView

The [Tauri preview](../../apps/wayfinder/webview/README.md) loads the approved HTML, Inter fonts and companion asset directly. The build preserves their relative paths and checks their hashes. It uses a separate identifier and launcher for the sample environment. The previous native adaptation remains the current owner's interface for workspace data and provider operations while the typed live-data bridge is pending.

Chrome comparison of the original and staged HTML matched the content region geometry, font and palette state on Home, Activity, Library, Automations and Manage at 1200 × 800 and 700 × 520. The staged page retains the original sample actions and all 31 detail routes.

The locked Windows GNU build succeeded with Tauri 2.13.0 and WebView2. The actual desktop WebView was compared with the reference at 1200 × 800 and 700 × 520. All five main destinations matched the sampled layout and palette checks, the local Inter and companion assets loaded, and the Assistant and approval review opened against the demo state. The shortcut points to the built executable. End-to-end live data and native assistive technology remain unverified.

## Native Home, Chats and Activity update

Home shows four task cards, a wider Workspace Overview and Connections. Task cards open their matching Activity tabs. A task row addresses the stored task ID. History retains its global and workspace feeds and timeline and table controls. Workspace creation and the ranked search results occupy the content surface. Enter opens a unique exact match or the only result. Appearance remains in Settings.

Chats opens a new draft in the active workspace. The project rail groups its session conversations. Project names and model preferences are saved locally. The searchable model picker is shared by Chats and Settings. Saved favorites, recent choices and a default use supported provider identifiers. Models can be overridden for a chat. Provider setup and remote permission checks use the existing adapter. Switching providers preserves the visible conversation and resets remote permission. The Connections card reports Gmail verification observed for the active workspace in the current session.

## Live Tauri desktop

### Batch file review

WF-FILE-06 applies to the Chats file picker. Within the eight-file and 1 MB selection limits, keep readable text and Markdown available when another input fails. Show the ready count, original selection numbers and actionable reasons. Include skipped names and reasons in the editable report and disclose that inclusion before adding to chat. With no readable inputs, show errors and leave the existing draft intact. Five source tests cover mixed and invalid batches, original positions, evidence and duplicate reports.

Follow-up on 12 December 2026, same Windows fixture. The file picker selected two differently named 25-byte files. Find duplicates matched the second to the first and displayed identical hashes. Review later followed by Decline showed the cancellation in Activity. A full app restart retained the test browser receipt. Singular duplicate count wording was corrected after this pass and checked by the source suite.

### Activity, deferred copies and browser test, 12 December 2026

**Review later** stores the exact name and text locally for the selected workspace. Show pending copies in **Activity → Needs Attention**. Reopening uses the same dialog with read-only fields. Cancel leaves the decision pending. Decline clears the pending name and body. Saving creates a verified document and links it from the completed task. Never put the body in the Activity summary. Plan mode completes when the proposed reply is saved. It grants no permission to execute it.

**Browser Sessions** offers a controlled local test only. Keep the separate practice window visibly identified. Use the fixed demo identity without credentials. Show the proposed action and account together before approval. After acceptance, **Needs reconciliation** offers a receipt check without a second submission.

Windows Tauri debug, dark theme, disposable Review fixture workspace. From Chats, a local recall response moved through Review later, Activity, Review copy and Save to Library. Library displayed the expected 35-byte Markdown. Ctrl+K opened Browser Sessions. The separate 622 × 602 WebView2 window displayed the account, slot and no-charge wording. Closing it after approval and reopening recovered the unverified state. Check receipt returned a single verified local receipt. This does not establish live website, real account, high-contrast or screen-reader support.

**Source review** also offers duplicate detection when multiple files are selected. Use exact original bytes, preserve originals, and include the UTC read time and SHA-256 in duplicate and phrase reports. Deterministic source tests cover renamed copies, different bytes, Unicode BOMs and line references. A digest identifies input bytes and does not validate model claims.

### Chat and Library review, 12 December 2026

In Chats, the plus menu opens **Review text files**. Show the active workspace, editable title, contents and explicit next actions. Keep original files intact. A local exact-phrase search identifies source number and line, reports missed sources and discloses the per-file limit. After manual edits, hide extraction controls to avoid overwriting the edits. **Add to draft** requires a separate Send. **Save to Library** creates a new Markdown document and opens the saved version. Responses also offer a reviewed copy. Never claim that generated citations are verified.

Windows Tauri debug, dark theme, 1202 × 831 window, temporary empty workspace. Ctrl+K, workspace creation, Chats, local recall, the review dialog with initial name focus and saving a reply to Library were exercised. The reopened copy showed Markdown, the correct workspace, the original text, History and Export. After restart the selected workspace and chat remained available. The file picker opened the webview README, exact phrase Tauri showed 3 of 3 matching lines and keyboard activation of Add to draft placed the numbered evidence into Message without a send. The final source tests passed for Unicode, invalid selections, duplicate names, line attribution and the per-file limit. Provider calls, screen reader output, high contrast, DPI transitions and remote browser actions were outside this check.

The Windows launcher opens the Tauri 2 frontend. It reuses the reviewed HTML layout, CSS tokens, and icons for the sidebar, toolbar, dashboard grid, and Chats panes. Workspace Overview spans two desktop columns. Connections displays the service, account, workspace, and last successful verification. Home cards route to scoped Activity tabs. Workspace creation, exact search results, and model selection use the main content region.

Tauri commands connect React and TypeScript to the Rust workspace store, durable project chats, Iron Web, and the private provider worker. The live app uses its own app-data root. The previous executable is retained for rollback with its existing data directory.

An isolated Windows WebView2 test exercised six Home cards and the original three-column grid, Activity tab navigation, workspace creation and isolation, project creation, a live Iron Web reply, reopening the stored chat after reload, model selection in Chats and Settings, theme switching, and opening the exact search result. The worker unit suite also passed. Native Narrator and live external-provider calls remain outside this evidence.

### December 11 contextual search, Quick Chat and Activity

- Ctrl+K opens search from the existing header, with type icons, result filters, keyboard selection, preview and contextual actions. Ctrl+Shift+K scopes search to app destinations. Show pins and aliases only for the selected workspace. An alias opens the same scoped route as its target.
- Quick Chat opens from Home, the toolbar or Ctrl+Alt+J while Wayfinder is focused. Reuse the Chats project rail, model controls, permissions, composer, draft and response state. Open in Chats keeps the active conversation and draft. Wayfinder references are staged locally by title. The existing provider request still sends the composed message through the existing permissions.
- Home keeps its existing card order and settings, adding Recent Activity and Widget for layouts saved before those cards existed. Each card links to the relevant Activity view. The Activity inspector displays recorded status, linked chat and task-specific history. Named filters and shortcuts use the selected workspace’s SQLite preferences. The current engine exposes recorded information and existing navigation; exact approval, retry, scheduler and artifact revision controls depend on their runtime owners.
- The Windows executable built with the checked-in frontend build. Chromium exercised the bundled UI at normal size and 700×520 with fixture IPC, including eight Home cards, task details, saved views, alias search, workspace switching, and a Widget-to-Chats draft handoff. Attachment staging and the response check used fixture IPC. A separate fixture against the compiled Rust core and SQLite verified selected-workspace enforcement, task history, and preference persistence on reopen. The isolated WebView2 debug endpoint did not expose a usable page inspection session in this verification.

### December 11 restored Tauri theme picker

Settings → General → Appearance includes a searchable **Browse themes** list with swatches, grouped by light and dark. It shows the 30 shared presets, Moonlight Silver, Royal Amethyst, and the two original Tauri palettes. Selection applies the theme immediately. The toolbar recalls the last palette for each mode. The Rust core stores the three appearance values together. The frontend uses the earlier Light or Dark preference until an appearance preference is saved.

The bundled frontend passed keyboard selection, compact grid, search, and per-mode recall in Chromium with fixture IPC. An isolated compiled Rust and SQLite fixture verified the catalog, rejection of invalid palette assignments, preservation of the earlier preference, and persistence across reopening. The Windows launcher points to the rebuilt executable. Windows Narrator and contrast-theme qualification remain separate.

The standalone Settings review pairs the built theme picker with an interactive proposal for Shortcuts and Layout. The current preview uses sample workspace data and the proposal edits local preview state. Chromium on Windows checked the review at 1280 × 930 and 700 × 520. It recalled separate light and dark palettes, resolved a shortcut collision, moved the Activity inspector below the list, toggled the sample sidebar, and reset the sample layout while preserving a draft.

### December 11 Settings implementation

Settings has a searchable category rail, an Edited filter, and results that focus their destination. General retains the existing 34 themes and adds System appearance and a reversible palette preview. Layout controls the sidebar, Activity inspector placement, and the remembered Quick Chat size. Reset Layout previews the default arrangement and preserves the chat draft. Shortcuts records keys, searches commands and bindings, displays the effective mapping, and previews replacement, removal, and reset. Toolbar hints follow the saved binding. App-wide changes use the Rust core and local SQLite. [Implementation plan and REA](SETTINGS-IMPLEMENTATION.md)

The Windows Tauri build and strict TypeScript check passed. Chromium rendered the built frontend in a standalone review with fixture IPC at 1320 × 930 and 700 × 520. The review exercised keyboard focus, System appearance, theme Apply and Cancel, independent palette recall, shortcut capture and dispatch, rejection of a reserved key, conflict replacement, reset, reload, real Activity placement, and preservation of a Quick Chat draft on layout reset. A separate compiled Rust and SQLite fixture verified validation, transactional replacement, stale revisions, and persistence on reopen. Narrator and Windows contrast themes still need native qualification. System-wide shortcuts and multi-step chords remain follow-up work.

### December 11 primary Preview launcher

Wayfinder Preview opens the live Tauri desktop. The regular Wayfinder shortcut opens the same executable and app-data profile. Settings, Quick Chat, Workspaces, and Library are available within that single interface. The legacy desktop build has its own launcher and retains its separate profile.

The locked Windows build passed and both shortcuts resolved to the same executable. Chromium with fixture IPC exercised Settings, four shortcut commands, a Quick Chat draft, search opening a Library document, and switching to Workspaces at 1280 × 850 and 700 × 520. A native Preview launch advanced a disposable copy of the live database from schema 2 to 3 while preserving workspace IDs and preferences. The verified pre-update database and executable were retained locally.

### December 11 Iron Web context in Chats

**Add to chat → Ask Iron Web** fills in `/ask-memory` in both Chats and Quick Chat. When that command is in the draft, show which workspace and model provider will supply and receive the context. Existing provider approval still applies. Wayfinder compiles matching saved notes for the requested turn so the user can ask for the same workspace memory after switching models. [Context integration and verification](IRON-WEB-MODEL-CONTEXT.md)

Chromium with fixture IPC verified the composer action, workspace and provider disclosure, and the approval gate. The live NVIDIA check verified ordinary same-chat context and fresh Iron Web recall after reopening and switching models. The Rust core and provider worker suites covered scope, forgetting, and remote denial.

### December 11 automatic memory and workspace NVIDIA approval

Move NVIDIA approval to **Settings → Providers**, with the active workspace and fixed destination visible. The first blocked chat send opens that setting and **Back to chat** returns to the preserved draft. With approval saved, NVIDIA chat uses the normal composer. Iron Web looks up matching notes and learns from eligible user statements. **Data** keeps the workspace memory control. Chromium verified the Settings and chat round trip. Live NVIDIA verified recall from an ordinary message in a different chat, continuity after a model switch, revocation, and memory opt-out. [Context integration and verification](IRON-WEB-MODEL-CONTEXT.md)

## Windows accessibility qualification

Keep Narrator, Windows contrast themes and monitor DPI as separate verification cases. Use the actual Windows desktop build and a disposable workspace. Record the Windows build, monitor DPI, active contrast scheme, and the controls and actions exercised.

- **Narrator.** Check the accessible name, role, state and focus for Home search, Workspaces, a workspace dialog and Activity. Verify the actual announcement and focus return through keyboard interaction, using Speech Recap for evidence. Record UI Automation tree inspection separately from Narrator speech. [Microsoft Narrator guide](https://support.microsoft.com/en-us/accessibility/windows/narrator/complete-guide-to-narrator)
- **Contrast themes.** For a Windows contrast theme, follow its system foreground, background, selection and focus colors. Check editable fields, disabled actions, validation, selected rows and modal focus in a dark and a light Windows contrast theme. When system contrast is turned off, show the user's saved Wayfinder theme. Capture the setting and app state together. [Microsoft Win32 contrast guidance](https://learn.microsoft.com/en-us/windows/win32/controls/supporting-high-contrast-themes)
- **Mixed DPI.** Move the same window between active monitors with different Windows DPI values, then move it back. Check the real client bounds, text and focus, popup anchoring, and draft or selection continuity. Record DPI per window and distinguish an app zoom fixture or a single-display render from a monitor transition. [Microsoft per-monitor DPI guidance](https://learn.microsoft.com/en-us/windows/desktop/hidpi/high-dpi-desktop-application-development-on-windows)

See the [current qualification status](DESKTOP-UI-AUDIT.md#windows-accessibility-qualification-status) for the baseline findings and evidence still needed.

### Activity task cancellation · 12 December 2026

Show **Stop response** in Activity for running chat replies and plan drafts. Bind it to the workspace and task shown in the inspector. A stale selection must never stop a later response in the same chat.

In headless Edge at 1200×800 and 700×520, pressing Enter on the focused button sent the expected workspace and task identifiers through simulated IPC. The button disappeared after the fixture returned a cancelled task. A separate Rust test rejected a different workspace and an older task in the same chat. Native WebView2, screen-reader output and live provider interruption remain unverified.

### Workflow review and intervention · 12 December 2026

Chats → Add to chat → Create workflow starts a multiline draft. Enter adds a line. Ctrl+Enter or Send opens Activity for review. Security can require this review for individual model requests in the selected workspace. Show the provider, instructions and recorded reply count before dispatch. Pause takes effect after the current step. Editing future steps requires fresh review. Saving a completed reply requires a separate Library decision.

The Windows WebView2 development build exercised keyboard approval, pause, editing, retry, cancellation, restart and Library review against a loopback model fixture. The 700×520 viewport check covered multiline keyboard entry, review and saving. Screen-reader and mixed-DPI results remain unmeasured. See the [desktop evidence](../engineering/evidence/desktop-2026-12-12.md).

### Desktop verification · 13 December 2026

- Security lists additional hosted destinations by workspace. In an isolated WebView2 profile, enabling and revoking OpenAI changed the stored list. The test sent no OpenAI request. The team review fixture observed three ordered calls to one local model. The core isolation test excluded unrelated messages and workspace memory.
- Chats → Add to chat → Review files accepted PDF, DOCX, PPTX, XLSX and saved HTML. The mixed fixture skipped a broken DOCX and detected a renamed PDF. Exact-phrase evidence preserved the saved page’s extracted line reference. The Windows Save dialog produced a verified DOCX from the saved Library report.
- Library added two selected documents to a collection in one operation. Back up saved the selected pair through the native picker. Restore rejected a wrong password. Preview and restore with the correct password produced four documents including the originals.
- Browser Sessions handed off to a local test account, accepted a changed reservation time, requested approval and verified its local receipt. Scheduled review moved to Needs Attention at the chosen time with zero model requests.
- These checks used synthetic documents, a loopback model fixture and separate application profiles. Screen-reader, contrast theme and mixed-display coverage remain open.

<!-- wayfinder-desktop-ui-source: c80417f614cd7604258f233eb55c51438e8696561dee97bf8961394c3eed776a -->
Windows Tauri debug, isolated Review fixture, 12 December 2026. Selected Alpha.txt, Empty.txt and Beta.md. The review identified the empty second file. Library displayed Saved with source 3 matching source 1 and the skipped file and reason preserved.

### Workspace permissions and review checks · 13 December 2026

Security exposes separate workspace choices for public pages and local schedules. Both default to off. An individual web request needs a native confirmation and a local run needs a separate schedule approval. Archive preview lets the user inspect document text before restoring copies.

Strict TypeScript checking and frontend bundling passed. Tests covered permission revocation during confirmation, schedule removal and restart, evidence provenance after filtering, and rejection of altered encrypted backups. The Windows smoke check covers launch and shutdown in a separate profile. It does not verify keyboard navigation, assistive technology or the new controls visually.

Windows development build, 13 December 2026. UI Automation opened Browser Sessions and Automations in a fresh profile. Read page, Open test session, Review workflows and Permissions were accessible. Run in background hid the main window while the process stayed alive. The hidden test window accepted a close request. Tray reactivation was not exercised.

### Development workspace checks · 13 December 2026

The staged Windows build exposed Files, Choose folder, Start local agent, Add action and Run reviewed actions in a populated synthetic profile. Settings → Data created a local snapshot through the native confirmation and displayed Verify and open copy. Browser Sessions opened and closed a private Python.org window in an isolated test profile. Browser matching, fill, password rejection and covered-element refusal used simulated DOM fixtures. Two headless checks against one approved two-step job produced exactly two model calls against a loopback fixture. A temporary Windows scheduler registration was queried and removed. Live model performance, arbitrary third-party forms and a complete accessibility review remain unverified.

## Stitch desktop adaptation, 13 December 2026

The 58 exported HTML views inform one shared workspace strip, an agenda on Home, speaker columns in Chats and semantic palette roles across routes. Use the existing Rust snapshot and preference commands. Keep full keyboard navigation, active workspace and local versus hosted scope visible when adapting a frame.

Compiled WebView assets were rendered in Edge with synthetic records at 1200 × 800 and Home at 700 × 520. The frontend fixture exercised preview, cancel and apply for 34 themes. The core appearance integration test separately saved both mode choices and reopened each palette in explicit and System mode. These checks do not establish complete visual parity across 58 exports, live provider behavior or native assistive technology support.
Home task summaries were verified as a two-by-two grid at 1200 × 800 in Dracula and 700 × 520 in Wayfinder Light with sample records. Below 580 px of available grid width they stack.

### SolidJS desktop migration, 2026-12-13

The Tauri application and practice window now use SolidJS. Retain the existing semantic CSS, themes and keyboard commands. For future shell changes, run the bundled shell test after building and exercise the Windows executable separately.

- The compiled shell in headless Edge used synthetic workspace data, mocked IPC and the default appearance. At 1200 × 800 it recovered from a simulated lock, preserved a chat draft across Activity navigation, closed Quick Chat with Escape, filtered and restored the model list, and added a reviewed text file to a draft. At 700 × 520 it navigated through Library, Files, Browser Sessions, Automations, Connections, Security, Settings and Home, and accepted a new workspace name.
- Isolated 1200 × 800 Edge fixtures exercised dark Settings search, keyboard focus, theme preview and application, failed layout persistence, shortcut editing and the practice approval receipt. Component tests without production styling exercised workspace changes, search, editor focus, Library autosave and late replies, browser address changes, backup and workflow editing.
- A Windows executable with a disposable profile passed startup, shutdown, failed scheduler write rollback, retry and two approved local steps across repeated checks. These checks leave native screen reader behavior, full visual parity, real provider connections and second-device qualification open.

## Backend integration checks

Find text searches a single supported file for a case-sensitive phrase. Read lines takes a one-based starting line. Both return up to 40 numbered excerpts with up to 400 characters per line. The agent sees a shorter excerpt within its existing evidence budget. Rust and agent fixtures verified a search followed by a targeted read. TypeScript and the shell tests passed. Word export tests checked outline levels, literal tabs and text round trips without launching Word.

The workflow Schedule panel separates review reminders from approval for one or repeated Ollama runs. Use explicit intervals on the approval button. Only fresh workflows can repeat automatically. A successful occurrence saves its replies and creates a separate queued task in the same chat. Missed intervals combine into one run. Failure, pause or cancellation stops the series. Disabling local schedules revokes pending approvals. These are fixed intervals, so local clock times can shift with daylight saving.

TypeScript, the desktop build and shell tests passed. Rust fixtures covered restart, distinct occurrences, failure and permission revocation. Browser fixtures checked field replacement and immediate value rejection. Google receipt tests used simulated responses. Live provider execution, external websites and visual review of the cadence controls remain unverified.

The desktop commands expose draft routing, fixed-interval review reminders, browser sequences, CSV and TSV previews and separate Google connection choices. TypeScript and the frontend build passed. Rust tests cover recurrence after restart, missed intervals, removal and routing. Worker tests used mocked Google connections. The packaged app opened an isolated workspace. Live OAuth, third-party browser workflows and signed updates still need qualification.
