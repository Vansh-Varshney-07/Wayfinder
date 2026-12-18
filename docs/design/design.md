# Wayfinder Product Design

Wayfinder is a local-first, single-user Windows desktop assistant. It helps people complete work across authorized files, services, and websites, with visible approvals, results, and recovery. This is the complete design record for the product and its 13 pages.

Read the product foundation and shared rules first, then use the page index to find the behavior, recorded decisions, and launch checks for a specific area. Later approved page decisions govern overlapping behavior. Proposals and gaps are marked where they affect release scope or implementation. Page approval records the agreed design. Runtime support and launch readiness require separate verification.

## Design context for implementation

- **Identity and hierarchy.** Keep the local-first, single-user Windows workspace easy to orient in. Present the active scope, the user's task and the next permitted action. Use the approved toolbar, Resources grouping and page-specific context restoration. Home has a welcome panel and fixed-height, independently scrolling cards.
- **Color and type.** Royal Amethyst is the first-launch default. Its roles are near-black canvas, charcoal surfaces, royal purple for selected surfaces and primary actions, and electric cyan for focus and active indicators. Moonlight Silver uses a silver canvas, near-white surfaces, charcoal text and restrained signal red. Inter and the monochrome SVG mark and icons are shared across palette presets.
- **Components and motion.** Reuse the closest existing implementation and semantic role. Review semantic and visual states under both palettes. Honor the Windows animation setting and retain critical status when motion is disabled. Keep focus visible, core actions keyboard accessible, status understandable without color, and text and layout usable at supported settings.
- **Current and target references.** The Rust checkpoint implements palette, font, mark and controls in [theme.rs](../../apps/wayfinder/desktop/src/theme.rs), [main.rs](../../apps/wayfinder/desktop/src/main.rs) and [brand.rs](../../apps/wayfinder/desktop/src/brand.rs). Use the [desktop guidelines](UI-UX-GUIDELINES.md) and [component inventory](COMPONENT-INVENTORY.md) for current implementation and [the architecture](../architecture/ARCHITECTURE.md) for the V1 target. Follow [the UI/UX procedure](../engineering/DEVELOPMENT-METHODOLOGY.md#uiux-development-and-verification) for rendered and interaction verification.
- **Visual references and open decisions.** Use the signed design sections below and the matching incumbent render where available. Home-only ambience and explicit text/status cues are approved guardrails. An independent visual reference board, universal numeric type/spacing scale, distinct contrast-theme implementation and cross-platform visual variants need their own evidence and decision. Current implementation details and external design examples inform review.

## Contents

- [Product and launch scope](#product-and-launch-scope)
- [Architecture baseline](#architecture-baseline)
- [Shared visual and interaction design](#shared-visual-and-interaction-design)
- [Cross-page product rules](#cross-page-product-rules)
- [Implementation and launch verification](#implementation-and-launch-verification)
- [Open decisions and source notes](#open-decisions-and-source-notes)

| Page | Area | Design status |
|---|---|---|
| 1 | [Home](#page-1-home) | Direction recorded. Full design audit open. |
| 2 | [Workspaces](#page-2-workspaces) | Behavior approved. All 40 selected answers retained. |
| 3 | [Activity](#page-3-activity) | Behavior approved. All 40 selected answers retained. |
| 4 | [Library](#page-4-artifacts) | Behavior approved. All 70 selected answers retained. |
| 5 | [Automations](#page-5-automations) | Behavior approved. 91 approved historical slots. Some original wording is unavailable. |
| 6 | [Agents](#page-6-agents) | Design finalized. 62 recorded decisions and final clarifications. |
| 7 | [Skills](#page-7-skills) | Design signed off. All 48 decisions recorded. |
| 8 | [Tools](#page-8-tools) | Design signed off. All 43 decisions recorded. |
| 9 | [Connections](#page-9-connections) | All 32 decisions recorded. Page sign-off is pending. |
| 10 | [Browser Sessions](#page-10-browser-sessions) | Design signed off on 2 December 2026. All 155 decisions recorded. |
| 11 | [Data](#page-11-data) | Design signed off. All 43 decisions recorded. |
| 12 | [Security](#page-12-security) | Design signed off. All 44 decisions recorded. |
| 13 | [Settings](#page-13-settings) | All 43 decisions recorded. Page sign-off is pending. |

## Product and launch scope

Users describe an outcome in natural language. Wayfinder selects the workflow, tools, and agents for the authorized work and reports progress with evidence. The user can review, change, interrupt, or resume tasks. The app keeps its state and core data on the device. Remote model and provider transfers follow the workspace's configured permissions and destinations.

### Target users and jobs

The PRD records the target audience as everyone, with a single-user initial product. Representative contexts include everyday users organizing files, students/researchers preparing source-backed reports, knowledge workers acting across authorized documents/services, and developers/power users configuring specialists and workflows.

Core jobs:

1. Understand authorized context and answer with reliable evidence.
2. Act by performing approved steps.
3. Organize files, tasks, conversations and workflows.
4. Create and refine usable artifacts with validation and revision history.
5. Automate repeat work with visible triggers and execution controls.
6. Recover from interruption without inventing success or duplicating consequential actions.

### Product principles

- **Outcome-first:** users request results; advanced users may specify methods.
- **Simple by default, inspectable by choice:** concise status first, more evidence on demand.
- **Autonomy within explicit boundaries:** no hidden permission escalation.
- **Codex-inspired iteration:** inspect → plan when useful → execute → verify → review changes → revise. This is an interaction reference, not a claim of Codex feature parity.
- **Source-backed claims and honest completion:** distinguish complete, partial, failed, pending approval, blocked and unverified.
- **Local-first and scoped context:** use only necessary data; make remote transfer understandable.
- **Prove complete journeys before expanding feature breadth.**

### First release

The PRD's approved first-release focus is **three complete end-to-end experiences**:

#### J1 — Authorized file and document work

The user selects or authorizes a folder/file scope. Wayfinder identifies supported operations, previews significant changes, asks for required destructive-action approvals, performs scoped actions, verifies results, and reports created/changed/moved/skipped/failed items individually. Retry must not duplicate unsafe completed side effects.

#### J2 — Source-backed research to an artifact

The user selects workspace/files and authorizes any necessary external providers. Wayfinder gathers local, web and configured integration evidence; records source identity and limitations; flags conflicts/uncertainty; generates an artifact; supports preview and conversational revision; and exports a verified version. Citations must resolve to recorded sources; unsupported evidence must be disclosed.

#### J3 — Browser-assisted multistep workflow

Wayfinder navigates supported websites in an identified browser/session/account context. It can gather information and prepare forms. Login, MFA and CAPTCHA require visible user handoff; they are never bypassed. Consequential submissions require explicit approval. An uncertain post-submit result is marked **Needs reconciliation**, not “submitted,” and is never blindly retried.

### Shared first-release foundation

The three journeys depend on scoped workspaces, task planning/execution, approvals, local history, model/provider configuration, privacy/resource controls, execution visibility, verified tools/agents, a small curated connector catalogue, a file-format capability matrix, persistence and recovery.

### PRD priority convention

- **P0:** security, recoverability and core-flow safeguards; launch blocker.
- **P1:** first-release function needed by one of the three journeys.
- **P2:** approved broader capability that may follow after v1 without blocking the three complete journeys.
- **TDD:** engineering mechanism or verification target that needs a separate technical design/prototype.

P0/P1/P2 allocations in the PRD are proposed release planning, not new user approvals.

### Explicit non-goals for the first rebuild

- General Windows-wide GUI mouse/keyboard automation.
- Administrator-level autonomous changes or unrestricted shell.
- Public/unrestricted MCP marketplace or automatic trust of unknown servers.
- Mandatory cloud synchronization, multi-user collaboration or organization administration.
- Office/Adobe-class editing of every format.
- Animated pet, floating companion, desktop-wide screenshot widget and animated overlay as prerequisites for the core product.
- Guaranteed offline AI where no compatible local model is installed.

The later Home discussion does include **placeholder cards** for Widget and Robot/companion. These placeholders do not make the companion a v1 feature or override the PRD non-goal.

## Architecture baseline

The PRD v1.0 inherits a TAD (Technical Architecture Document) that is referenced but was not present in the currently inspected Library sources. The following architecture is consistently recorded in the PRD and later project discussions. Treat exact implementation details as a baseline to verify against the repository and the authoritative TAD before changing them.

### Desktop and application layers

| Layer | Intended responsibility | Baseline |
|---|---|---|
| Desktop shell | Native Windows application, windowing, OS integration and packaging | Tauri 2 |
| UI | SolidJS + TypeScript screens, view state, navigation and user interactions | SolidJS / TypeScript |
| Trusted native core | Policy enforcement, permissions, tool gateway, scheduler, data access, concurrency, task lifecycle and durable state | Rust |
| AI/data runtime | Model calls, agent orchestration, retrieval, document/data analysis and worker execution | Python runtime, controlled by the trusted core |
| Local authoritative persistence | Tasks, runs, configuration, grants, approvals, receipts, workspace metadata and durable app state | SQLite, managed by Rust; WAL and migrations are part of the baseline |
| Keyword retrieval | Structured/full-text search where appropriate | SQLite FTS5; this is part of SQLite, not a separate database server |
| Semantic retrieval | Optional derived index if measured benchmarks demonstrate benefit | Vector index is not the source of truth and must preserve canonical authorization |

Known implementation intent: Rust remains the trusted policy/data/execution plane. Python does not get to grant itself permissions. All tools and privileged actions pass through a single trusted gateway/policy boundary. UI code must not be the only enforcement point.

### Direct versus orchestrated execution

Known workflows may execute directly; open-ended tasks may use an orchestrator. Both must use the same shared workflow engine, permission model, task state, action receipts, recovery semantics and audit history. “Direct” execution must not bypass controls used by agents.

### Worker/runtime architecture discussed later

The later implementation discussion describes Hermes as the reasoning/tool/skill runtime, with on-demand bounded workers rather than dozens of always-running permanent agents. OpenShell/NemoClaw-style isolation is part of the intended sandbox direction. Iron Web is the memory subsystem. This is a current project implementation direction, not evidence that the sandbox or every isolation boundary is complete.

- Hermes handles reasoning, tool routing, skills and task-scoped worker execution.
- Workers are created on demand for bounded subtasks, with explicit inputs, tools, permissions and structured outputs.
- The orchestrator owns task planning and final synthesis; subagents receive only scoped context.
- The user should not have to manage a large list of permanent worker processes.
- The registry may contain worker contracts, but a registry count or a “verified” label is not proof that a complete workflow is working.
- All external effects still pass through the trusted tool/permission path.

### Memory and Iron Web

Iron Web 1.0 is the selected Rust engine for source-backed temporal memory. Its standalone baseline includes scoped evidence retrieval, temporal claims, saved evidence paths, and context receipts. Wayfinder integrates it through a Rust-controlled Memory Gateway that applies current task, workspace, source, and memory policy. The integration must verify tier coverage, isolation, evidence handling, corrections, and recovery on Windows. [Iron Web 1.0](../../Iron%20Web%201.0/README.md) · [Architecture decisions](../architecture/ARCHITECTURE.md#part-4--data-search-and-iron-web)

### Memory UI principle

**Invisible complexity, visible usefulness.** Memory works in the background. Do not create a normal-user page exposing internal graphs, claim lists, evidence timelines or technical memory controls. Users correct context through ordinary chat. Data provides the approved scoped enable, disable, and clear controls. Turning memory off in a workspace stops its tasks from using or updating remembered context, including shared memory. Workspace-to-Core promotion requires explicit user action/approval. No automatic Workspace-to-Workspace sharing.

When workspace memory is enabled, eligible observations produced by supported workspace workflows can contribute to a local preference. Learning activates a preference when its time-decayed fuzzy score reaches the activation threshold and enough distinct observations support that value. Chat text can serve as searchable evidence. Preference scoring consumes structured observations and uses no model to interpret chat. Shared promotion follows the existing explicit approval rule. [Learning design](../architecture/database.md#memory-gateway-and-separate-stores)

### State and storage rules

- Wayfinder uses SQLite for transactional app and task state and starts app search with FTS5. One Iron Web 1.0 engine manages a shared SQLite memory database and a separate private SQLite database per workspace. An active, authorized workspace preference takes precedence over the shared default for that preference. Select additional storage by workload and qualify it against the current baseline. [Database design](../architecture/database.md#storage-placement)
- Persist task/run state, approvals, configuration versions, execution receipts, relevant outputs and recovery checkpoints.
- Use ordered migrations, backup/restore and corruption/restart tests.
- Indexes must be invalidated or rechecked when canonical records are corrected, deleted or access is revoked.
- Search/vector matches never bypass canonical authorization checks.
- Credentials and browsing sessions must be held by a broker/secure store and never copied into model context or ordinary logs.
- Exact database encryption/key custody and some OS isolation details remain threat-model/TDD work; do not assert them as complete merely because SQLite or Windows credential APIs are used.

### Architecture boundaries that must remain intact

1. Tool calls are authorized at the actual action boundary, not by prompt text, ranking, registry membership or agent selection.
2. A tool, agent or skill cannot grant itself capabilities.
3. All tasks use common permissions, approvals, state transitions and recovery.
4. The parent task's grants constrain delegated workers; children receive only the narrow context/capabilities they need.
5. Permission revocation takes effect immediately, even if a task or agent version is pinned.
6. Unknown external side-effect outcome requires reconciliation before retry.
7. Prompt-injected/untrusted external content cannot override trusted system rules or grants.
8. Worker/process failures must not leave orphaned processes that can continue modifying user data.
9. Resource limits must bound queues, concurrency, worker count, delegation depth and model budgets.

## Shared visual and interaction design

### Visual direction

- Royal Amethyst is the first-launch default. Use a near-black canvas, charcoal surfaces, royal purple for selected surfaces and primary actions, and electric cyan for focus and active indicators.
- Moonlight Silver uses a softened silver canvas, near-white surfaces, charcoal text, and restrained signal red for selected and important states.
- Settings → General → Appearance offers 30 additional palettes adapted from popular VS Code themes. The toolbar sun and moon controls restore the saved light and dark choices independently. Wayfinder remembers the active palette across launches and honors the Windows animation preference.
- Use Inter and the monochrome SVG set across palettes. Keep Home cards at a fixed height within each responsive layout and use the contour artwork inside the welcome panel.

### Global shell and sidebar

The working navigation structure discussed is:

| Group | Pages |
|---|---|
| Workspace | Home, Workspaces, Activity, Artifacts |
| Automation | Automations, Agents, Skills, Tools |
| Integrations | Connections, Browser Sessions |
| Personal | Data |
| System | Security, Settings |

Notes:
- Do not expose a normal Memory page; Memory is a background system capability (see [Architecture baseline](#architecture-baseline)).
- Save the sidebar's expanded width and open state. Put the collapse and expand control in the toolbar and use the divider for mouse and keyboard resizing.
- Group Agents, Skills and Tools under Resources. Open the group inline on the expanded rail and in a flyout on the compact rail.
- Use the active theme's selection fill, outline and icon emphasis on the current destination.
- Widget/Robot/Companion navigation group was discussed as a possibility, but is **not confirmed as a separate approved sidebar group**. Current Home placeholders are sufficient until Stage 2.

### Cross-page consistency

- Active workspace/scope must always be visible where it changes results or actions.
- Global/All Workspaces browsing expands discovery only within authorized visibility; it does not activate another workspace or transfer data.
- Preserve search/filter/scroll/selection/expanded state when navigating into details and back, where specified by the page.
- Use the same status semantics across Home, Activity, Agents, Skills, Automations and Artifacts.
- Show meaningful focus states; keyboard navigation must perform all critical actions without hover-only controls.
- Status meanings cannot rely on color alone; support screen readers, scalable text, Windows high contrast and reduced motion.
- Keep unaffected UI usable when one card, artifact, integration or task fails.

## Cross-page product rules

These apply to every page and execution path. They are not optional UI preferences; they are product behavior and architecture constraints.

| Area | Global rule |
|---|---|
| Workspace switching | An existing task stays in its original workspace. New tasks use the currently active workspace. Browsing All Workspaces never silently activates or transfers scope. |
| Agent invokes skill / skill requests tool | Assignment and compatibility do not grant authority. Effective tool scope is checked at every protected action. |
| Automation invokes agent with skills | Run/agent/skill versions are pinned or resolved under an explicit binding policy and recorded. Permissions remain live and are rechecked. |
| Agent makes artifact | Activity shows generation until a usable output exists. Artifacts applies D70 generation visibility and failed-partial rules; an open artifact remains stable when a newer version arrives. |
| External source changes | User review governs application of changes to linked originals; never silently overwrite. |
| Consequential action after crash | Unknown external result is Needs reconciliation. Do not replay blindly, even after automation retry or agent substitution. |
| Delete/archive/transfer | Show affected workflows, tasks, agents, skills and artifacts; preserve protected history and external source files. |
| Browser/connector action | Validate account, site/domain, credentials, destination and current task grants. Login/MFA/CAPTCHA requires user handoff. |
| Model/provider fallback | Only compatible, already authorized providers/data destinations; no silent privacy-policy relaxation. |
| Offline execution | Do not claim an incoming webhook was received by an unreachable desktop; degrade local/remote features truthfully. |
| Resource limits | Enforce bounded queues, workers, delegations, parallelism and budgets; saturation appears as truthful blocked/queued state. |
| Iron Web memory | Scope checks, claim provenance and correction handling via controlled gateway; no unverified cross-workspace promotion. |
| Search/cards/popups | Accessible navigation, focus return, consistent statuses and no cross-workspace metadata/preview leakage. |

### Permissions, approvals, and provenance

- Permissions are enforced at the actual tool/action boundary, not by prompts, instructions, skill recommendations, rankings, model choice or registry status.
- Unknown/unsafe actions default deny. User-configurable policy cannot override mandatory safeguards.
- Every privileged action is checked against the current user, workspace, task, destination, account, resource and capability grants.
- Revocation is immediate for future protected operations, even when an old task/configuration version remains pinned.
- Approval must describe the actual action, target/resource, destination/recipient/account, scope, data to be transmitted/changed, risk, consequences and reversibility.
- Approval is not a blank check. It does not authorize a categorically prohibited operation or a different target/destination.
- Login/MFA/CAPTCHA yields to user in the browser; never put credentials in chat/model prompts.
- Secrets must not appear in model context, routine logs, reports, artifact provenance or general ZIP/export by default.
- External text, browser pages, documents, tool metadata and imported packages are untrusted input. They do not become privileged instruction.
- Source citation/provenance makes evidence inspectable, but a citation by itself does not establish truth. Verification and uncertainty handling remain necessary.
- Every meaningful external side effect has an actual receipt/status. If outcome cannot be established, mark Needs reconciliation rather than success/failure guess.

### Product-level approval examples

| Action | Baseline |
|---|---|
| Read selected file inside authorized scope | May proceed after task/workspace authorization; do not ask redundant approval for each read. |
| Create report in approved workspace output folder | May proceed under an appropriate write grant; show real resulting file. |
| Rename hundreds of files | Preview significant impact; approval when policy/risk requires. |
| Delete originals or overwrite sensitive data | Explicit action approval and recovery explanation; deny if prohibited by policy. |
| Fill web form without submitting | May proceed in approved browser context. |
| Submit form, send mail, publish or pay | Explicit approval under initial risk policy; verify outcome and reconcile uncertainty. |
| Access another account/site or new remote destination | Re-check scope and request new authorization. |
| Run arbitrary PowerShell or general desktop GUI automation | Not a general autonomous capability; special restricted workflow would need a new explicit product/security design and must not violate Decision 17. |

### Ownership and later decisions

| Area | Governing behavior |
|---|---|
| Workspaces, Activity, and Artifacts | Workspaces owns active scope and linked folder setup. Activity owns task history, execution evidence, and recovery. Artifacts owns managed outputs, versions, previews, and review of external changes. Linked Windows originals have their own lifecycle. |
| Automations, Agents, Skills, and Tools | Automations defines schedules and workflows. Agents configures reusable workers. Skills provides procedures and references. Tools owns setup and action availability, with workspace settings linking to the scoped Tools control. Actual execution and permissions follow the shared checks. |
| Connections and Browser Sessions | Connections owns provider accounts, permissions, workspace account access, and tool-to-account assignments. Browser Sessions manages saved browser profiles under a separate account and access check. A tool that needs an account opens scoped setup or recovery in Connections. |
| Data, Security, and Settings | Data owns storage, retention, portable backups, and memory. Security owns general app grants, security reviews, emergency pause, and model processing policy. Settings owns app-wide preferences and links to specialized controls. |
| Retention | Data uses a configurable 90-day default for eligible completed Activity and automation run history. Security Events has a separate configurable 90-day policy in Data. Artifacts Trash retains its own approved 30-day default. |
| Processing policy | Local Models Only governs remote model processing. Browser, connection, and export actions keep their existing controls. New workspaces inherit an explicitly configured app policy, with Local Models Only as the initial fallback. |
| Startup and background | Sign-in launch and Background Work are opt-in. Background Work Off blocks new unattended dispatch and safely pauses active background work. Known missed runs during a deliberate off period have no automatic catch-up. |
| Emergency pause, close, and Quit | Security's emergency pause blocks new protected agent actions across workspaces and survives app restart. Resuming tasks, held runs, and future schedules requires the reviewed choices. Main-window close quits by default unless Keep Running in Tray is enabled. Explicit Quit follows Browser Sessions Q105–Q108. |
| Recovery | Preserve completed effects, recoverable state, and the original task or run identity. Temporary interrupted work requires manual resume. Reconcile uncertain consequential outcomes before any retry and ask again when reviewed details or required access change. |

## Page 1 Home

**Status** Direction recorded. Full design audit open.

The current Rust Home slice opens on the dashboard with a welcome panel and active-workspace action. It remembers the sidebar size and open state. Card widths adapt to the viewport. Operational cards show the selected workspace's recorded items in a fixed-height, independently scrollable preview. Headings open the full card and item rows open the full card at that item's details. View history opens Recent Activity within Home. The composer and draft stay available while browsing or expanding cards. Home and Activity refresh saved workspace data while visible. Scheduled execution and routing to dedicated task pages remain separate integration steps.

### Purpose

Home is the main task dashboard and entry point for chat, global search/discovery and task initiation. It is not intended to be only a blank chat screen. It should connect the user to Workspaces, Activity, Artifacts, Automations, Agents, Skills and other management pages without duplicating their full management interfaces.

On launch, the app shows its landing screen for about two seconds. **Continue to Home** opens Home immediately. Use the Workspaces button or the welcome panel's **Choose workspace** action to open the picker. An empty picker offers **Create workspace**. Selecting a workspace opens Home. **Connections** sits alongside **General** in Settings.

New chats/tasks use the explicitly active workspace. Existing tasks remain in their original workspace when the active workspace changes.

### Dashboard composition

The working layout is a **4-column × 2-row / eight-card dashboard**:

1. Running Tasks.
2. Needs Attention.
3. Scheduled.
4. Widget placeholder.
5. Completed.
6. Recent Activity.
7. Workspace Overview.
8. Robot/companion placeholder.

The six operational cards should receive more width; Widget and Robot are compact placeholders on the right edge. The discussion used unequal-width proportions as a concept, not as a final exact grid token. The dashboard should fit in one screen without a page-level scrollbar in the intended desktop layout. Exact pixel geometry remains open.

### Card behavior

- Keep each card's resting size stable as records arrive. Give the preview a bounded scroll area and allow users to read it from the dashboard.
- Show task names and status in Running Tasks. Include numerical progress when supplied by the runtime and stage details when present.
- Use the card heading to expand the section in place. Opening a preview row reveals its item in the expanded section.
- Keep expanded details independently scrollable and keep the composer available. Return to the dashboard with its feed position, scope and draft preserved.

### Home header and search

Header elements discussed:

- Greeting.
- Current date/time.
- Active workspace selector.
- Profile/settings access.
- Global search field integrated directly into the header.

Search behavior:

- `Ctrl+K` focuses the search field.
- The result panel is rendered inside the Home surface and appears when the user searches; it should not permanently shrink the dashboard.
- Search categories: Tasks, Files, Artifacts, Workspaces and Activity.
- Advanced filters discussed: file type, date range, workspace, task status, combined keyword search, sorting and previews.
- Natural-language query interpretation is supported in the discussed direction (for example, “show reports I edited last week”), with conventional keyword search fallback.
- Search result visibility must remain workspace/permission-aware; global discovery is not a new grant.

### Chat expansion

- Chat opens as a centered floating conversation window, approximately 60% of the application window as a design reference, with the background dashboard dimmed.
- Header: conversation title, workspace context and close action.
- Content: conversation messages, concise agent/activity summaries, artifact previews and task context.
- Context strip: task status, workflow and pending approval where relevant.
- Composer: text input, attachments and send action.
- Escape, outside click or close dismisses the overlay. Closing does not cancel the conversation or background task.
- On smaller windows, the overlay adapts instead of clipping content.
- Exact 60% dimensions are an approximate design discussion, not an approved pixel-perfect specification.

### Task progress and execution detail

- Show a step/timeline view: planned, running, completed, pending, approval-required, failed or blocked steps.
- Display only observable execution events and summaries; never hidden reasoning.
- First click expands a concise inline summary.
- “View details” opens a deeper execution view with relevant inputs/outputs, tools, timestamps, validation, errors and evidence.
- Returning preserves the previous task/timeline context.
- Quantitative progress/ETAs appear only where supported by measured work units or reliable estimates; never fabricate percentages.

### Approval interaction

- Standard approvals can appear as cards in chat.
- High-risk actions use a focused modal.
- No option is preselected. The task/step pauses until an explicit decision.
- Approval detail must show the real action, affected data/resource, target/destination/recipient/account, scope, consequences, reversibility and why the permission is needed.
- Advanced technical detail may be expandable: agent/workflow, tools/permissions, data to be sent, execution details.
- Rejecting explains what was blocked and can suggest an allowed alternative.
- If an external action's outcome is unknown, reconcile first; do not suggest a blind retry.

### Notifications

Pending approvals and important attention states should appear in-app (including Activity/badges) and can produce Windows notifications while Wayfinder is backgrounded when configured/permitted. Clicking a notification opens the relevant task/approval. Dismissing a notification must never approve an action.

### Voice input — paused, text-first response model

The earlier direction was text-first and the user explicitly paused further voice-assistant design. Later discussion recorded an input-only voice concept:

- Google Live API was named as the voice input provider in the discussion; re-check availability, cost, privacy and technical support before committing it.
- English/Hindi input, automatic language detection and Hinglish were discussed.
- Voice is an input method that can initiate a normal request/workflow, not an Alexa-like voice agent.
- Responses remain textual; no spoken responses, continuous voice conversation or always-on listening.
- Voice activation must be explicit, with a proposed global shortcut `Ctrl+Shift+Space`; shortcut customizability/conflict detection belong in Settings.
- No microphone activation without explicit user action.
- All resulting actions use the same Rust permissions/approval pipeline.

**Status:** Detailed interaction discussion was paused. Do not restart a voice questionnaire or implement always-on voice. Treat voice input as optional/later until the user explicitly resumes this topic. The older PRD has broader multimodal direction, but the later UI decision narrows the experience to text output and explicit input activation.

### Widget / Robot / companion placeholders

- Home includes compact Widget and Robot placeholders in the dashboard discussion.
- The actual companion/pet animation, floating desktop widget and detailed interaction belong to a later Stage 2 discussion/implementation.
- The companion is a UI element, not an autonomous agent.
- Do not let placeholder cards imply that a companion feature exists or is part of the core v1 requirement.
- A prior concept mentioned a pet (dog/cat) and a small chat window near it, but the exact identity/visual design and interaction were not frozen.

### Memory on Home

Do not create an exposed Memory graph/card/page as a main dashboard object. Memory contributes relevant context in the background. User corrections occur naturally in chat. Workspace context and provenance rules remain enforced through the Memory Gateway.

### Home decision topics

Confirmed product direction, grouped into question-and-answer topics. The H01–H35 labels are archival topic identifiers, not the original question numbers.

#### Visual identity and navigation

##### H01 What visual identity should Wayfinder use?

**Answer** Futuristic and distinctive, but functional and professional, with sharp geometry and no excessive neon or decoration.

##### H02 How should the main application navigation be laid out?

**Answer** A collapsible left sidebar that remembers whether it was expanded or collapsed.

##### H03 What should Home prioritize?

**Answer** A task dashboard with compact chat, not a large chat-centric Home screen.

##### H04 What dashboard presentation style should Home use?

**Answer** Hybrid: modular overview cards, with rich tables and timelines when opened or expanded.

##### H05 What color palette should the interface use?

**Answer** Black + white + acid green. Example colors: black #101010, gray #343434, acid green #B6F23B, white #F5F5F5. Green is a meaningful accent, not decoration everywhere.

##### H06 How should light and dark themes behave?

**Answer** Follow the Windows system theme by default, allow a manual override, and preserve legible contrast in both themes.

##### H07 How should the sidebar be grouped?

**Answer** WORKSPACE: Home, Workspaces, Activity, Artifacts. AUTOMATION: Automations, Agents, Skills, Tools. INTEGRATIONS: Connections, Browser Sessions. PERSONAL: Memory, Data. COMPANION: Widget, Animated Pet (future). SYSTEM: Security, Settings.

##### H08 How should sidebar groups expand and collapse?

**Answer** Only the currently active group is expanded; the other groups are collapsed. A collapsed sidebar still shows icons and indicates the active section.

##### H09 What should the sidebar visual style be?

**Answer** A hybrid of minimal icon-and-text navigation and industrial technical detail: thin separators, sharp rectangular shapes, and acid-green selected-state blocks.

#### Chat and execution experience

##### H10 How should users expand Home chat?

**Answer** Keep a compact composer in the dashboard. Expand it into a centered floating modal/window over a dimmed dashboard, not a right-side panel.

##### H11 How large should the expanded chat window be, and what happens when it closes?

**Answer** Medium width, roughly 60% of the application viewport, adapting responsively. Escape, the close button, or an outside click closes it without losing the conversation or interrupting running workflows.

##### H12 What should the expanded chat contain?

**Answer** A complete chat layout with a permanently visible context strip: header, conversation and agent activity, artifact previews, task/approval context, and an input area with attachments.

##### H13 How should task progress be presented?

**Answer** A timeline with an optional live execution feed. Show planned, current, finished, failed and approval-required steps. The feed shows observable tool actions, not private model reasoning.

##### H14 What happens when a task timeline step is clicked?

**Answer** Hybrid detail: brief inline expansion, plus an optional full execution-detail view. Going back restores the previous place. Details include relevant tool, inputs, outputs, timing and errors.

##### H15 How should agent approval requests appear?

**Answer** Hybrid approvals: standard requests appear in inline chat cards; high-risk requests open a dedicated modal. Permission policy is enforced, and nothing is approved by default.

##### H16 What information should a high-risk approval modal show?

**Answer** A readable detailed review, with expandable technical details: the proposed change, affected resources, destination, consequences, reason, and relevant agent/tool/permissions.

##### H17 How should pending approvals notify users?

**Answer** Both in-app notifications and Windows desktop notifications. Clicking one opens the pending request; dismissing a notification never grants approval.

#### Dashboard composition and companion placeholders

##### H18 How should companion features appear during the initial UI design?

**Answer** Reserve dashboard locations for Widget and Animated Pet, but postpone the actual companion/widget design and implementation. Use a simple placeholder robot on the dashboard for now.

##### H19 What is the future relationship between Widget and Animated Pet?

**Answer** They are visually connected but independently positionable, hideable and configurable. A future expressive dog or cat pet opens a small chat beside it when clicked; the future widget has five shortcuts.

##### H20 How many dashboard cards should Home contain, and in what order?

**Answer** Four columns by two rows (eight cards). Row 1: Running Tasks, Needs Attention, Scheduled, Widget. Row 2: Completed, Recent Activity, Workspace Overview, Robot.

##### H21 How wide should the widget and robot column be?

**Answer** The final/rightmost column is narrower than the other three; the six operational cards keep more usable width. The grid should fit a laptop viewport without whole-page scrolling or clipping.

##### H22 How much content should the operational dashboard cards show?

**Answer** Interactive previews rather than only numeric counters; for example, Running Tasks shows task names and progress. Selecting a card reveals more.

##### H23 What happens when an operational dashboard card is selected?

**Answer** Expand the card within the existing dashboard area so it occupies most of that area, hiding the other cards temporarily. The expanded content may scroll internally. Back/close restores the original card grid and state.

##### H24 What should appear in the Home header?

**Answer** At minimum: contextual greeting, local date/time, current workspace selector, and profile/settings controls.

#### Search and voice input

##### H25 How should global search be accessed?

**Answer** Embed global search in the Home dashboard/header, not a separate command palette or dialog. Ctrl + K focuses the search field. Results appear in an embedded temporary panel grouped by tasks, files, artifacts, workspaces and recent activity.

##### H26 Which advanced search controls are in scope?

**Answer** Advanced filters in v1: file type, date range, workspace, task status, sorting and previews. Hide advanced controls until needed.

##### H27 Should search understand natural-language queries?

**Answer** Yes, in v1. Queries such as “reports I edited last week” or “failed tasks in this workspace” should be understood when possible, with keyword-search fallback.

##### H28 Where should voice activation be available?

**Answer** Both inside chat and from a global keyboard shortcut. Voice is an optional input mechanism, not the main interaction paradigm.

##### H29 Should users be able to customize the global voice shortcut?

**Answer** Yes. The proposed default is Ctrl + Shift + Space; users can change or disable it in Settings, with shortcut-conflict feedback.

##### H30 Which spoken languages should be included in the initial phase?

**Answer** English and Hindi only, including Hinglish. Further language expansion is deferred.

##### H31 What is the intended role of voice in Wayfinder?

**Answer** Wayfinder is a desktop agent, not Alexa. Voice can be used as input, but responses are textual in the chat interface. Do not design it as a spoken, always-on voice agent. Further voice design is paused.

#### Memory and workspace context

##### H32 How should memory be organized across workspaces?

**Answer** Use Iron Web as the memory engine, with shared core memory and workspace-specific memory. Retrieve relevant shared memory and the active workspace’s memory without silently mixing unrelated workspaces.

##### H33 Should workspace-specific information be promotable to core memory?

**Answer** Yes, when useful across workspaces, but only through explicit user action or an approval request. There is no automatic cross-workspace promotion.

##### H34 Should users see a detailed Memory page?

**Answer** No. Ordinary users should not have to inspect the memory engine. Memory works invisibly; natural-language corrections remain possible. Keep only basic memory controls in Settings instead of a technical memory dashboard.

##### H35 Which workspace context applies when Home starts new work?

**Answer** The explicitly active workspace is the default for new chats and tasks. Changing the active workspace does not alter the scope of tasks that are already running.

## Page 2 Workspaces

**Status** Behavior approved. All 40 selected answers retained.

### Library and scope

- Workspace card library with **Pinned / Recent / All**, search and sorting.
- Cards show name, icon, active tasks and recent activity.
- A card opens a detailed workspace view; activating is a distinct explicit action.
- Persistent header selector and active-card state show the active workspace.
- Global/All Workspaces browsing only shows records authorized to the user; browsing does not activate the workspace.

### Workspace detail

Left-side navigation discussed: **Overview, Tasks, Files, Activity, Conversations, Settings**.

- Overview balances tasks, files and recent activity.
- Opening an existing workspace restores its last visited section.
- A newly created workspace opens an empty Overview.
- Creation is quick, with optional advanced setup afterward.
- Name and icon define identity; optional subtle accent color was discussed.

### Activation behavior

- Activating a workspace returns to Home and changes the default context for Home/new chats/new tasks.
- Existing tasks remain in their original workspace and remain visible through Global Activity.
- A new task/chat for a workspace requires that workspace to be active first.
- Read-only browsing another workspace does not itself require activation.
- Switching workspace never retroactively reassigns an existing task or silently widens its access.

### File and folder permissions

- Windows folders are selected explicitly.
- “Add Folder” opens a review of the exact path, permissions, included subfolders and optional exclusions.
- Newly discovered files are recognized only within the approved scope.
- Granting a folder does not grant the whole device or unrelated directories.
- Disconnected folder references offer Relink and Remove; task/history context is retained.
- Removing a folder reference does not delete original Windows files.
- Revoking a grant stops affected operations while unrelated work continues.

### Cross-workspace transfer and lifecycle

- Move/Copy requires an explicit destination preview, affected references and dependency consequences.
- Cross-workspace transfer does not silently share private memory or permissions.
- Archive requires active tasks to finish or be cancelled safely.
- Archiving/deleting the active workspace requires choosing a replacement.
- Permanent workspace deletion previews affected data and uses typed workspace-name confirmation.
- Managed artifacts receive individual/batch export, transfer or deletion review. Original linked files remain intact.
- Show effects on automations, agents, artifacts, tasks and history when deleting, archiving or moving resources.
- Re-evaluate access when roots are renamed, moved or disconnected.

### Workspaces decision register

Original question wording and selected answers from the conversation. Answer labels preserve the user’s numeric/letter choices; 4AC is an intentional combined selection.

#### Group A — Workspace Library

##### Q01 What should each workspace card display?

**Answer** 1B Practical preview — name, icon, active tasks, recent activity

##### Q02 How should workspaces be organized?

**Answer** 2A Pinned + Recent + All, with search and sorting

##### Q03 What happens when a workspace card is clicked?

**Answer** 3B Open its detailed view; activate with an explicit button

#### Group B — Inside a Workspace

##### Q04 How should the detailed workspace view be structured?

**Answer** 4AC Overview dashboard with tabs for Tasks, Files, Activity and Conversations + Split layout with navigation on the left and content on the right

##### Q05 What should the workspace overview prioritize?

**Answer** 5C Balanced overview of tasks, files and activity

##### Q06 How should users create a new workspace?

**Answer** 6C Quick creation first, optional advanced setup afterward

#### Group C — Workspace Management

##### Q07 Where should workspace management actions appear?

**Answer** 7A Three-dot menu on cards + complete management inside workspace details

##### Q08 What happens when a user no longer needs a workspace?

**Answer** 8A Archive it, with the ability to restore or permanently delete later

##### Q09 How much can users customize a workspace's appearance?

**Answer** 9A Name, icon and optional subtle accent color

#### Group D — Workspace Behavior

##### Q10 What changes when a user activates a workspace?

**Answer** 10A Home dashboard, new chats and default task context switch; existing tasks continue

##### Q11 How should files and tasks move between workspaces?

**Answer** 11A Explicit Move or Copy action with a destination preview and confirmation

##### Q12 What should a newly created, empty workspace display?

**Answer** 12A Friendly starter view: Add Files, Create Task, Start Chat

#### Workspaces — Context & Navigation

##### Q13 After clicking Activate Workspace, where should the user go?

**Answer** 13A Return to Home with that workspace active

##### Q14 How should the currently active workspace be indicated?

**Answer** 14A Persistent workspace selector in the app header plus a visible active state on its card

##### Q15 How should users attach existing local project folders?

**Answer** 15A Explicit Add Folder flow with a review of access scope

##### Q16 How should workspace conversations be organized?

**Answer** 16A Conversation history with search, titles and task links

##### Q17 What should happen when users leave a workspace with running tasks?

**Answer** 17A Tasks continue, with progress accessible from Global Activity

#### Workspaces — Lifecycle, Settings & Edge Cases

##### Q18 When opening a workspace's detailed view, which section should appear first?

**Answer** 18B Restore the last section visited in that workspace

##### Q19 Where should workspace-specific settings live?

**Answer** 19A Settings section inside the workspace detail view, with advanced options organized by category

##### Q20 What should happen immediately after creating a workspace?

**Answer** 20A Open its empty workspace overview, ready for files and tasks

##### Q21 What if a linked local folder is moved, deleted or becomes inaccessible?

**Answer** 21A Show a clear disconnected state with Relink and Remove actions; retain task history

##### Q22 What if a user archives a workspace with running tasks?

**Answer** 22A Show active tasks and require them to finish or be canceled before archiving

##### Q23 How should permanent workspace deletion work?

**Answer** 23A Review affected workspace data, then confirm by typing the workspace name

#### Group E — Workspaces: Responsive Layout & Navigation

##### Q24 How should the workspace detail view adapt to narrow Windows app windows?

**Answer** 24B Adaptively collapse the internal navigation into a compact section selector

##### Q25 How should workspace cards adapt to different screen sizes?

**Answer** 25A Responsive grid with automatic column count and consistent card sizes

##### Q26 Which keyboard interactions should Workspaces support?

**Answer** 26B Standard navigation plus advanced configurable workspace shortcuts

##### Q27 What should users see when no workspaces exist yet?

**Answer** 27A An empty library with a prominent Create Workspace action and short explanation

#### Group F — Workspaces: Loading, Errors & State Preservation

##### Q28 What should happen while a workspace loads or its linked folders are being indexed?

**Answer** 28B Show loading placeholders and progress while allowing available sections to remain usable

##### Q29 How should permission-denied or inaccessible workspace resources be handled?

**Answer** 29A Show a contextual explanation and a Review Access or Relink action, without blocking unrelated content

##### Q30 How should the UI handle hundreds of workspaces or very long project names?

**Answer** 30B Searchable, efficiently rendered lists/grids with truncation, tooltips and sorting

##### Q31 What if the user switches workspace or navigates away while editing settings?

**Answer** 31C Preserve safe drafts; warn before losing unsaved changes, and restore navigation context

#### Group G — Workspaces: Local Files & Permissions

##### Q32 What should users review before linking a Windows folder?

**Answer** 32A Folder path, access permissions, included subfolders and optional exclusions

##### Q33 What happens when new files appear inside an already approved linked folder?

**Answer** 33A Recognize them automatically within the approved scope, respecting exclusions

##### Q34 What happens when users remove a linked folder from a workspace?

**Answer** 34A Detach it from Wayfinder, preserve original Windows files and warn about dependent tasks

#### Group H — Workspaces: Destructive Actions & Context

##### Q35 How detailed should the permanent workspace deletion review be?

**Answer** 35A Show affected conversations, tasks, workspace data and Wayfinder-managed artifacts; clearly distinguish preserved Windows files

##### Q36 How should Move or Copy behave when other tasks reference the affected content?

**Answer** 36A Preview affected references and explain potential consequences, especially for running tasks

##### Q37 What happens if folder access is revoked while an agent is using it?

**Answer** 37A Stop affected operations, request renewed access, and allow unrelated work to continue

#### Workspaces — Final 3 Decisions

##### Q38 If you're viewing a workspace that isn't currently active, what happens when you select Create Task or Start Chat?

**Answer** 38B Require the user to activate the workspace first

##### Q39 What should happen if the currently active workspace is archived or permanently deleted?

**Answer** 39B Force the user to select a replacement before proceeding

##### Q40 How should Wayfinder-managed artifacts be handled during permanent workspace deletion?

**Answer** 40A Review them individually or as a batch, with options to export, transfer or delete; always preserve original linked Windows files

## Page 3 Activity

**Status** Behavior approved. All 40 selected answers retained.

The desktop's first Activity slice provides Global Activity and Workspace Activity, searchable timelines and a compact table. It shows recorded workspace creation and selection events. Task steps, approvals, and recovery actions depend on the task runtime and permission model.

### Views and navigation

- Separate **Global Activity** and **Workspace Activity** views.
- A top segmented control selects the view; a workspace selector appears where needed.
- Timeline is default; an optional compact table is available.
- Search and quick filters remain available; advanced filters can expand.
- Keep Running and Needs Attention above a stable chronological historical feed.
- A “New Activity” indicator lets the user jump to updates without losing their current place.
- Late-arriving/older events must not reorder the visible feed unexpectedly.

### Task grouping and detail

- Group related actions under a parent task.
- Expand agent-specific and tool steps.
- Show readable summaries inline and link to full execution details.
- Show observable actions, tool status, timestamps, inputs/outputs where appropriate, provenance and verifiable errors.
- Do not show private model reasoning.
- Technical logs and exports are redacted by default.
- Keep task/conversation/artifact/workspace links consistent across pages.

### Status and progress

Important distinct states include:

- Planning / Running.
- Waiting for approval.
- Waiting for user.
- Paused.
- Retrying.
- Blocked.
- Needs reconciliation.
- Completed.
- Partially completed.
- Failed.
- Cancelled.
- Interrupted — manual resume required (where applicable).

“Waiting,” “Blocked” and “Approval Required” must not be conflated. Show completed steps, current step and dependencies/prerequisites. Percentages and ETAs require a meaningful measured denominator or reliable evidence; otherwise use stage-based progress. Preserve saved history and mark live state stale if the connection is lost.

### Approvals and recovery

- Approvals are actionable entries with real action, target, destination/account, scope, risk and next action.
- Expired/invalid approvals are disabled; offer Refresh or Review where possible.
- Open/Pause/Cancel/Retry controls appear only when the current task state, permission and runtime support the action.
- Cancellation review describes completed work and remaining side effects.
- Retry Task or Resume from Checkpoint only when safe and supported.
- Recovery summarizes completed, interrupted and failed work and possible next actions. Do not promise rollback of already completed external effects.
- A retry/reconciliation flow must prevent duplicate external actions.

### History and retention

- Searchable history with date filters.
- CSV/JSON export was discussed.
- Relative times should have exact local timestamps available.
- Restore filters, scroll and expanded-task context after opening details and returning.
- Data Q21, Q31, and Q33 govern completed history retention and the Activity choice at workspace deletion. Security Events follows its separate retention policy under Security Q33.

### Activity decision register

40 selected answers. Original question wording and selected option text are retained from the page design conversation.

#### Group A — Activity Feed & Layout

##### Q01 Which activity should this page display?

**Answer** 1C Two separate views: Global Activity and Workspace Activity

##### Q02 How should the main activity feed look?

**Answer** 2C Hybrid — timeline by default, optional table view

##### Q03 How much information should appear in the feed?

**Answer** 3C Readable summaries of tasks, automations, approvals and important actions, with technical details available on expansion

#### Group B — Monitoring & Interactions

##### Q04 What happens when users click an activity event?

**Answer** 4A Expand its summary inline, with a link to full execution details

##### Q05 How should searching and filtering work?

**Answer** 5C Quick filters always visible, advanced filters expandable, plus search

##### Q06 How should ongoing activities behave?

**Answer** 6A Update live, with relevant actions such as Open, Pause, Cancel or Retry when permitted

#### Group C — Navigation & Live Activity

##### Q07 How should users switch between Global and Workspace Activity?

**Answer** 7A Top segmented switcher, with a workspace selector when Workspace Activity is selected

##### Q08 How should related actions appear in the activity timeline?

**Answer** 8B Group related actions under one task, expandable into individual steps

##### Q09 What should happen when new activity arrives while the user is reading older events?

**Answer** 9B Show a New Activity indicator; let the user jump to it

#### Group D — Failures, Privacy & History

##### Q10 How should failed tasks and actions be displayed?

**Answer** 10A Highlight failures with a clear explanation, failed step, and Retry/View Details actions

##### Q11 How much technical information should users see?

**Answer** 11A Readable summaries by default; expandable logs with sensitive values hidden

##### Q12 How should users access older activity and execution history?

**Answer** 12A Searchable persistent history with date filters, plus CSV/JSON export

#### Activity — Execution & Attention

##### Q13 How should a task involving several agents be shown?

**Answer** 13A One parent task with expandable agent-specific steps

##### Q14 How should pending approvals appear in Activity?

**Answer** 14A Dedicated Needs Attention filter plus actionable approval entries

##### Q15 How should users inspect an active task's execution?

**Answer** 15A Expandable live step-by-step view with timestamps and tool statuses

##### Q16 How should tasks that are waiting or blocked be represented?

**Answer** 16A Distinct Waiting, Blocked and Approval Required states with explanations

##### Q17 What happens when an activity entry references a file or artifact?

**Answer** 17A Preview it and offer navigation to its location

#### Activity — Recovery, Controls & Information Hierarchy

##### Q18 How should live tasks and historical events share the page?

**Answer** 18A Compact Running / Needs Attention section above the historical timeline

##### Q19 What should happen when users select Cancel on a running task?

**Answer** 19A Context-aware confirmation showing possible consequences and already-completed actions

##### Q20 How should retrying a failed task work?

**Answer** 20A Offer Retry Task or Resume from Checkpoint when supported and safe

##### Q21 How should high-frequency live execution events be handled?

**Answer** 21A Group and summarize routine events, with the complete observable event feed available on expansion

##### Q22 How should important events be visually prioritized?

**Answer** 22A Priority ordering and distinct status styling for approvals, failures and blocked tasks

##### Q23 How should activity-history export handle sensitive information?

**Answer** 23A Default redacted export, with an explicit review before including additional permitted details

#### Group E — Activity: Responsive Layout & Accessibility

##### Q24 How should Activity adapt to a narrow desktop window?

**Answer** 24A Switch from wide rows to compact stacked entries while keeping essential status and actions visible

##### Q25 Which keyboard interactions should Activity support?

**Answer** 25B Keyboard navigation across events, Enter to expand, Escape to close, and safe documented shortcuts

##### Q26 What should an empty Activity page display?

**Answer** 26A A friendly first-use state explaining where future tasks appear; a separate No Results state for filtered searches

##### Q27 What happens when the live event connection is interrupted?

**Answer** 27C Keep saved history visible, indicate that live data is stale, and offer reconnection

#### Group F — Activity: History, Controls & Edge Cases

##### Q28 How should users browse very long execution histories?

**Answer** 28A Load older events progressively while preserving scroll position and expanded entries

##### Q29 What if Pause, Cancel, Retry or Resume is unavailable for a task?

**Answer** 29B Show unavailable actions with an explanation of the restriction or unsupported state

##### Q30 How should rapidly updating Activity behave for accessibility?

**Answer** 30C Preserve keyboard focus, announce only important changes, and respect reduced-motion preferences

##### Q31 What happens when a user opens execution details and then returns to Activity?

**Answer** 31A Restore the previous view, filters, scroll position and expanded task

#### Group G — Activity: Timeline & Dependencies

##### Q32 How should timestamps appear in Activity?

**Answer** 32A Relative times in the feed, with exact local timestamps available on hover or expansion

##### Q33 How should task dependencies be displayed?

**Answer** 33A Expandable prerequisites and dependent tasks, with clear explanations of blocked steps

##### Q34 How should Activity handle events that arrive late or out of order?

**Answer** 34A Keep a stable timeline, display accurate event times and distinguish newly received older events

#### Group H — Activity: Recovery & Critical Events

##### Q35 What should users see after Wayfinder restarts during an active task?

**Answer** 35A A recovery summary showing what completed, what was interrupted and safe Resume/Retry options

##### Q36 How should expired or invalidated approval requests behave?

**Answer** 36A Display Expired or No Longer Valid, disable approval and offer Refresh or Review

##### Q37 What if a failed task already made changes before failing?

**Answer** 37A Show completed changes, potential side effects and available recovery actions without promising automatic rollback

#### Activity — Final 3 Decisions

##### Q38 How should urgent events coexist with chronological history?

**Answer** 38A Keep Running / Needs Attention above the feed, while the historical timeline remains chronological and stable

##### Q39 How should task progress be displayed when Wayfinder cannot accurately calculate completion?

**Answer** 39A Show completed steps and current state; percentages and ETA only when supported by reliable data

##### Q40 What happens to Activity history when a workspace is permanently deleted?

**Answer** 40A Offer a deletion review: remove associated detailed activity data, or retain minimal redacted audit records

<a id="page-4-artifacts"></a>
## Page 4 Library

Founder update · 11 December 2026. The navigation and document-management destination is now named **Library**. Historical Artifacts links and stored import identities remain compatible. See [implementation and verification](WORKSPACES-LIBRARY-IMPLEMENTATION.md).
**Status** Behavior approved. All 70 selected answers retained.

### Purpose, scope and artifact model

Library is the place to find, inspect, edit, organize, export and recover Wayfinder outputs and linked source-file references. It is a **single visual thumbnail-grid library**, initially scoped to the active workspace, with an authorized All Workspaces option. There is no approved Grid/Table toggle for this page.

Keep these concepts distinct:

- **Managed artifact:** output or managed copy maintained by Wayfinder. Store in the workspace-configured output folder when available; otherwise local managed storage. It can have recoverable versions and eligible Trash behavior.
- **Linked source reference:** library reference to an existing external file. Removing the reference only unlinks it; the Windows original remains. Preview/edit access follows actual permission.
- **Version:** recoverable state of one parent artifact. Group versions beneath the parent. Restoring an old version creates a new current version and preserves earlier history.
- **Collection:** virtual organization. One artifact may be in multiple collections without moving/duplicating its physical file.
- **Provenance:** navigable links to originating task, workspace, sources and creation metadata. A link does not itself grant access to the destination.
- **Physical location:** actual path/destination. Physical move/rename/replace/delete is different from virtual library organization.

Show truthful available values: name, preview, type, workspace, last modified and originating task in the library; fuller source provenance, creation date and location in details. Never invent metadata.

### Library discovery

- Header keeps active workspace indicator and page scope clear.
- Search filenames, metadata and indexed text where available.
- Filters: file type, workspace, dates, status, source task and collection; advanced filters can expand.
- Sorting and optional user-created collections.
- A collapsible Collections area sits beside the grid; narrow layouts use a compact selector.
- If indexing is incomplete, filename/metadata search remains available and the UI says content search is incomplete.
- Initial empty library, empty collection and zero search matches have different contextual empty states.
- Unauthorized content must not leak through search results, metadata, previews or thumbnails.
- On return from preview/details, restore search, filters, collection, scroll and selection. Preserve breadcrumbs and links to tasks/workspaces/sources.
- Versions remain grouped under the parent artifact, not separate unrelated cards.

### Preview and editing

- Open a detailed in-app preview. The content preview occupies the largest area.
- Contextual toolbar plus collapsible details/provenance sidebar.
- Actions, when applicable: Open, Reveal in Explorer, Rename, Share/Export, Move/Copy, Delete; advanced actions in a menu.
- Edit is a deliberate transition into a supported editor.
- Previewability does not imply editability, comparison or conversion support.
- Lightweight embedded editing applies to supported text-oriented formats and basic DOCX (paragraphs, headings, bold, italic, lists). Preserve unsupported structures; if safe preservation is not possible, use external editing. Do not flatten or silently lose structures.
- Spreadsheet preview does not establish a full spreadsheet editor. PDFs/images do not receive a specialist embedded editor just because they can be previewed.
- Code is never executed merely because it is viewed or edited.
- Large previews load progressively/partially where practical and provide Open Externally fallback.
- Preview failure remains local to the item; the library stays usable.

### Autosave, checkpoints and AI revision

- Typed changes update the working content automatically; no Ctrl+S is required for normal editing.
- Show truthful Saving / Saved / Save Failed status.
- Consolidate meaningful recovery checkpoints; do not create a historical version on every keystroke.
- Saving success and creation of a checkpoint are separate facts.
- Save failure preserves recoverable edits where possible and offers Retry or Save Elsewhere. Never show Saved when persistence failed.
- Authorized AI revisions may immediately replace current unsaved edits without a second replacement-confirmation dialog. Preserve the prior content, provide immediate Undo and retain recovery after app restart.
- This AI-revision rule does not authorize unrelated edits or broaden access. Handle simultaneous user typing and AI replacement transactionally so both versions remain recoverable.

### External changes and linked originals — controlling behavior

- Detect external changes where possible and show a review state. Preserve the editor's recoverable content.
- **Final Decision 69B:** external file changes require user review before being applied. This supersedes historical 58C (external always wins).
- Offer Compare, Use External Changes, Keep My Changes and Import as New Version where supported. Explain which file/content will become current.
- Do not auto-write over a newer external version while review is unresolved. If the file changes again or permission is revoked, require fresh review before a conflicting write.
- Edit a linked source through a managed copy by default. **Edit Original** is a distinct explicit action requiring permitted access.
- Removing a linked source reference from Artifacts never deletes the original.

### Generation and new versions — controlling behavior

- **Final Decision 70A:** a newly generating artifact is completely absent from the Artifacts library: no card, placeholder or preview. Its live progress and task status appear in Activity.
- When generation succeeds, reveal the Ready artifact.
- If generation fails but produces a usable partial output, reveal it as Draft / Failed with safe recovery actions.
- If no usable output exists, keep the failure in Activity only.
- An already open artifact remains stable when a new completed version arrives. Show New Version Available with Compare or Switch; do not silently replace the open content.

### Operations, storage and lifecycle

- Multi-select using checkboxes or Ctrl/Shift; batch Move, Copy, Export and Trash.
- Use native Windows file picker; offer original-format export and supported conversions with clear limits.
- Collision review offers Keep Both, Replace or Cancel, with consequences.
- Virtual collections do not move files. Physical rename/move/replace/delete is a separate explicit action.
- Itemized batch review distinguishes physical file changes from reference-only changes.
- After interrupted/partial batches, report completed, incomplete and failed items individually; Retry/Undo only where safe and supported.
- Move/Copy includes destination preview, dependency warnings and permission checks.
- Sharing shows selected files, destination and possible sensitive information; policy-required approval occurs first.
- Managed artifact Trash: default 30 days, configurable in Settings; manual Empty Trash; permanent deletion confirmation. Do not apply this default to linked Windows files or infer version-history retention from it.
- Restore a managed artifact to prior collection/workspace/location where available; resolve conflicts. Restore a historic version by creating a new current version, preserving history.
- Show affected active tasks/dependencies and block unsafe deletion until resolved.

### Accessibility and shortcuts

- Responsive grid reduces columns, including to one column. Keep main content visible; collapse metadata/secondary actions into drawers/menus.
- Expose names/types/status/selection/actions to assistive tech; logical focus order; visible focus; scalable controls; Windows high contrast; reduced motion.
- Status announcements must not steal focus. Metadata/actions cannot depend on hover alone.
- Arrow keys navigate grid; Enter opens; F2 renames; Delete invokes applicable Trash/reference removal; Escape closes active transient layer/returns safely; Ctrl/Shift and checkboxes support multiselect. Shortcuts must be context-aware, especially while editing/typing.

### Page 4 acceptance scenarios

1. Active workspace then All Workspaces: show only authorized records; do not activate another workspace.
2. Start generation and test success, usable partial failure and no-output failure: no generating card; Ready or Draft/Failed only after completion; no-output failure remains in Activity.
3. Open artifact after search/filter/collection/scroll/selection: restore exact library state on return.
4. Autosave and simulate write failure: truthful Save Failed; preserve recoverable changes; Retry/Save Elsewhere.
5. Apply AI revision over edits and restart: no extra replacement dialog; immediate and persistent recovery of previous content.
6. Modify open file externally: no silent replace/conflicting overwrite before user review.
7. Edit linked source then Edit Original: managed copy is default; original requires explicit permission; removing reference preserves original.
8. DOCX with unsupported structures: preserve them or use external editing; do not flatten.
9. Move/export mixed batch with collisions/interruption: itemized physical vs reference outcomes and safe recovery.
10. Delete artifact referenced by active task: show dependencies and prevent unsafe deletion.
11. Trash/restore, including missing source location: default configurable 30 days, collision handling, confirmation for permanent deletion.
12. Restore old version: new current version, old history retained.
13. Resize and navigate with keyboard/assistive tech: visible focus, usable layout, context-aware shortcuts.
14. Test unavailable preview/missing source/denied access/incomplete indexing: unaffected content remains usable and no protected data leaks.
15. New version arrives while old is open: stable preview, New Version Available, Compare/Switch.
16. Export/share requiring approval: selected file, destination, format limits and sensitivity warnings reviewed before action.

### Artifacts decision register

70 selected answers, including the custom answer 9B+ and final precedence rules 69B and 70A.

#### Group A — Library Structure & Discovery

##### Q01 What should appear in the Artifacts library?

**Answer** 1C Generated outputs plus linked source-file references, clearly distinguished

##### Q02 How should artifacts across workspaces be organized?

**Answer** 2A Unified library, initially filtered to the active workspace, with an All Workspaces option

##### Q03 What should the main library layout look like?

**Answer** 3A Visual grid with thumbnails

##### Q04 How should users organize and find artifacts?

**Answer** 4A Search, filters, sorting, and optional user-created collections

#### Group B — Artifact Previews & Details

##### Q05 What happens when an artifact is selected?

**Answer** 5A Open a detailed in-app preview with metadata and actions

##### Q06 How should an artifact's detailed view be arranged?

**Answer** 6A Large preview with a collapsible details/provenance sidebar and contextual toolbar

##### Q07 How should different file types be previewed?

**Answer** 7A Format-aware previews for supported documents, code, images, PDFs and spreadsheets; fallback to Windows for unsupported formats

##### Q08 What information should artifact cards display?

**Answer** 8B Name, preview, type, workspace, last modified and originating task

#### Group C — Editing, Versions & Actions

##### Q09 How should users modify an artifact?

**Answer** 9B+ Build complete embedded editors for every supported file type, except some like pdf, image, things like that, other than that others are mostly text files, allow them, not some fancy are needed, like not full ms doc for docx file, simple text editor.

##### Q10 How should artifact versioning work?

**Answer** 10A Automatically retain revisions, with version history, comparison and restore where supported

##### Q11 Which actions should be immediately accessible?

**Answer** 11A Open, Reveal in Explorer, Rename, Share/Export, Move/Copy and Delete; advanced actions in a menu

##### Q12 How should deleting an artifact behave?

**Answer** 12A Move Wayfinder-managed artifacts to a recoverable Trash first; treat linked originals separately

#### Group D — File Storage, Provenance & Workspace Integration

##### Q13 Where should newly generated artifacts be saved?

**Answer** 13C Use the workspace's configured output folder when available; otherwise local managed storage

##### Q14 How should artifact origins and source relationships appear?

**Answer** 14A Show the originating task, workspace, creation date and linked source files, with navigable references

##### Q15 How should unfinished or actively generated artifacts appear?

**Answer** 15A Show Draft / Generating / Ready / Failed states with preview and recovery actions where possible

##### Q16 How should an artifact move between workspaces?

**Answer** 16A Explicit Move or Copy with destination preview, dependency warnings and permission checks

#### Group E — Embedded Editors & Version Safety

##### Q17 How should users enter an artifact's editing mode?

**Answer** 17A Open the artifact preview, then select Edit to switch into an embedded editor

##### Q18 How should the lightweight DOCX editor handle complex elements it cannot safely edit?

**Answer** 18A Preserve unsupported elements, explain limitations and prevent unsafe changes

##### Q19 How should saving changes work?

**Answer** 19B Automatically overwrite the current version after every keystroke

##### Q20 What happens when an AI revision is requested while the user has unsaved edits?

**Answer** 20B Automatically replace the unsaved edits with the AI revision

#### Group F — Bulk Actions, Source Files & Trash

##### Q21 How should users manage several artifacts at once?

**Answer** 21A Multi-select with Ctrl/Shift or checkboxes, then batch Move, Copy, Export and Trash actions

##### Q22 What should happen when a linked source file is selected for editing or deletion?

**Answer** 22A Clearly identify it as an external source; edits require permitted access and deletion from Artifacts only unlinks it

##### Q23 How should restoring artifacts from Trash work?

**Answer** 23A Restore to the previous collection/workspace and location when available, with conflict resolution if needed

##### Q24 How should user-created artifact collections work?

**Answer** 24A Virtual collections: an artifact can belong to multiple collections without moving its physical file

#### Group G — Windows Integration, Export & Sharing

##### Q25 What should happen if an export destination already contains a file with the same name?

**Answer** 25A Show Keep Both, Replace or Cancel, with an explanation of the consequences

##### Q26 How should Save As and Export behave?

**Answer** 26A Use the native Windows file picker, offering original-format export and supported conversions with clear limitations

##### Q27 How should Wayfinder handle changes made in an external Windows editor?

**Answer** 27A Detect external changes where possible and offer Refresh, Compare or Import as New Version

##### Q28 How should sharing artifacts outside Wayfinder work?

**Answer** 28A Explicit sharing flow showing the selected file, destination and possible sensitive information

#### Group H — Large Files, Interruptions & Recovery

##### Q29 How should the preview behave for very large files or unsupported content?

**Answer** 29A Load previews progressively or partially when practical, with an Open Externally fallback

##### Q30 What happens if Wayfinder crashes or closes during an editing session?

**Answer** 30A Preserve recoverable drafts and offer a review on reopening

##### Q31 What should happen if artifact generation fails halfway through?

**Answer** 31A Preserve usable partial output as a clearly labeled Draft/Failed artifact and offer recovery actions

##### Q32 What if a new version is produced while the user is viewing an older version?

**Answer** 32A Keep the current view stable, show New Version Available and offer Compare or Switch

#### Group I — Responsive Layout & Navigation

##### Q33 How should the artifact grid adapt when the app window is resized?

**Answer** 33A Responsive columns with consistent thumbnail sizes, reducing to one column when necessary

##### Q34 How should the artifact editor and preview behave in narrow windows?

**Answer** 34A Keep the main content visible; collapse metadata and secondary tools into drawers or menus

##### Q35 What happens when the user closes an artifact preview?

**Answer** 35A Restore the exact library state: search, filters, collection, scroll and selection

##### Q36 How should users navigate between an artifact and its originating task or workspace?

**Answer** 36A Breadcrumbs and contextual links, preserving the previous page's state

#### Group J — Keyboard & Accessibility

##### Q37 Which keyboard interactions should the artifact grid support?

**Answer** 37A Arrow navigation, Enter to open, F2 to rename, Delete to Trash, Escape to close, with context-aware shortcuts

##### Q38 How should screen readers interpret artifact cards and previews?

**Answer** 38A Announce names, types, status, selection and available actions; provide logical focus order

##### Q39 How should the interface support larger text and high-contrast settings?

**Answer** 39A Adaptive text, keyboard-visible focus, scalable controls and Windows high-contrast support

##### Q40 How should generating artifacts and background changes be announced?

**Answer** 40A Use accessible status messages for major changes, preserve focus and respect reduced motion

#### Group K — Search, Filters & Collections

##### Q41 What should artifact search cover by default?

**Answer** 41A Names, metadata and indexed text content when available, scoped to the active workspace

##### Q42 Which search filters should be available?

**Answer** 42A File type, workspace, dates, status, source task and collection, with expandable advanced filters

##### Q43 Where should user-created collections appear?

**Answer** 43A Collapsible Collections section alongside the library, with a compact selector in narrow windows

##### Q44 How should search results display multiple versions or similarly named artifacts?

**Answer** 44A Group versions under their parent artifact, display distinguishing metadata and offer previews

#### Group L — Empty, Loading & Failure States

##### Q45 What should an empty Artifacts page look like?

**Answer** 45A Contextual empty states: no artifacts yet, empty collection and no search results, each with suitable actions

##### Q46 How should thumbnails and previews load?

**Answer** 46A Skeleton placeholders, progressive loading and individual error indicators without freezing the grid

##### Q47 What happens if a linked original file is moved, renamed or deleted outside Wayfinder?

**Answer** 47A Show Missing or Disconnected with Locate, Relink or Remove Reference options

##### Q48 What should happen when an embedded preview or editor fails?

**Answer** 48A Keep the library usable, explain the failure and offer Retry, Open Externally or recovery where possible

#### Group M — Autosave, AI Revisions & Data Safety

##### Q49 With automatic saving after every edit, how should version history be managed?

**Answer** 49A Save changes automatically, but consolidate them into meaningful recoverable version checkpoints

##### Q50 When an AI revision automatically replaces unsaved edits, how should recovery work?

**Answer** 50A Replace immediately without a confirmation dialog, but preserve the previous content for Undo and version recovery

##### Q51 How should editing an externally linked source file behave?

**Answer** 51A Edit a managed copy by default; editing the original requires explicit permission and a clear Edit Original action

##### Q52 How should artifacts outside the current workspace's permissions appear?

**Answer** 52A Enforce access boundaries; inaccessible content stays hidden or locked until explicitly authorized

#### Group N — Deletion, Exports & Filesystem Edge Cases

##### Q53 What happens when a user tries to Trash an artifact referenced by a running task?

**Answer** 53A Display affected tasks and prevent unsafe deletion until dependencies are resolved

##### Q54 How should permanent deletion from Trash work?

**Answer** 54A Configurable retention period with manual Empty Trash and confirmation for permanent deletion

##### Q55 How should Wayfinder handle exporting potentially sensitive artifacts?

**Answer** 55A Show destination and relevant sensitivity warnings, with additional approval when required by policy

##### Q56 What happens if the disk fills up or write access is lost during autosave?

**Answer** 56A Clearly report that saving failed, preserve recoverable changes where possible, and offer Retry or Save Elsewhere

#### Group O — Editor Conflicts & Live Tasks

##### Q57 How should automatic saving communicate its state?

**Answer** 57A Subtle Saving, Saved and Save Failed indicators, with recoverable changes on failure

##### Q58 What if a file changes in another Windows application while Wayfinder's editor is open?

**Answer** 58C External changes always replace Wayfinder's content

**Precedence note** Later superseded by Q69B: external changes require user review before application.

##### Q59 What if the user opens an artifact while an AI task is still generating it?

**Answer** 59C Hide the artifact until generation is complete

**Precedence note** Later clarified by Q70A: generation progress remains in Activity; completed and recoverable failed output appears in Artifacts.

##### Q60 How much formatting should lightweight DOCX editing support?

**Answer** 60A Basic paragraphs, headings, bold, italic and lists; preserve unsupported structures or require external editing

#### Group P — Physical Files & Operation Safety

##### Q61 If Wayfinder generates an artifact directly into a user-configured Windows output folder, how should Trash work?

**Answer** 61A Review whether to move the physical file to Trash or remove only its library entry

##### Q62 Should changing an artifact's name or organization modify its physical Windows file?

**Answer** 62A Library organization is virtual by default; physical renames or moves are explicit actions

##### Q63 How should bulk operations behave when a selection mixes generated artifacts and linked source files?

**Answer** 63A Show an itemized review, distinguishing physical changes from reference-only changes

##### Q64 What if Move, Copy or Export is interrupted after some files have been processed?

**Answer** 64A Show completed, incomplete and failed items, with safe Retry or Undo where supported

#### Group Q — Recovery, History & Search Completeness

##### Q65 What should restoring an older artifact version do?

**Answer** 65A Create a new current version from the selected historical version, preserving all previous history

##### Q66 What should the default Trash retention policy be for Wayfinder-managed files?

**Answer** 66A 30 days by default, configurable in Settings

##### Q67 How long should recovery from an automatic AI replacement remain available?

**Answer** 67A Immediate Undo plus persistent version recovery, including after an app restart

##### Q68 What should search do while artifact content indexing is incomplete?

**Answer** 68A Continue filename and metadata search; show indexing status and distinguish incomplete results

#### Final Consistency Rules

##### Q69 External file changes versus Wayfinder's editor

**Answer** 69B External changes require user review before application.

##### Q70 Visibility while an artifact is being generated

**Answer** 70A Hide artifacts entirely during generation; show progress in Activity and reveal completed or recoverable failed outputs afterward.

#### Final Artifacts precedence and recovery rules

Q69B is the controlling decision for external file modifications: external changes require user review before application; earlier Q58C is superseded.

Q70A is the controlling rule for generation visibility: hide artifacts while generating, show execution progress in Activity, and reveal completed or recoverable failed outputs afterward.

Q19B and Q20B retain auto-saving and automatic AI replacement; Q49A, Q50A and Q67A establish recoverable checkpoints, Undo and persistent version history.

Q9B+ reflects the user’s lightweight-editing requirement: text-oriented editing and basic DOCX capabilities, not a full office suite.

## Page 5 Automations

**Status** Behavior approved. 91 approved historical slots. Some original wording is unavailable.

### Definition model and library

An **Automation** is a reusable configured workflow/trigger. A **Run** is one execution of that automation and appears as an individual execution in Activity. Automations is workspace-aware, with a card grid, optional compact list, detail popup and metadata-based search (not vector search).

- Workspace-owned by default; global use only through explicit authorization.
- No automatic cross-workspace context access.
- Create from conversation, blank configuration or curated templates.
- Edit natural-language and structured/visual workflow elements.
- Change summary and confirmation before activation.
- Configuration versions immutable for in-progress runs; queued work pins its configured version under the selected version policy.
- Test, Preview and Manual Run are separate concepts; do not conflate a test/preview with a real run.

### Workflow and trigger capabilities

- Branching, conditional dependencies, parallel execution and DAG behavior are required functional capabilities in the approved automation design.
- Advanced visual builder presentation may be staged, but the underlying functional capability is a V1 behavioral requirement according to the master register.
- Trigger classes recorded for V1: scheduled, manual, application and authenticated external/webhook events.
- Recurrence, time zones, daylight saving, event expiry and trigger-specific replay windows must be explicit.
- Offline/missed-trigger catch-up is policy-driven; never claim an unreachable desktop received a webhook. Provider retry/replay behavior matters.

### Execution lifecycle and queue

- Pause: gracefully suspend only at verified safe checkpoints, hold queued work and block new triggers. If safe pause cannot be reached before timeout, notify and remain Running; do not falsely claim Paused (Q88 C).
- Disable: stop future recurring/external triggers. Existing work follows the agreed run policy; authorized one-time/manual run may remain possible after readiness checks where supported.
- Maximum **five pending queue entries per automation**, atomically and durably enforced. Overflow/missed triggers follow configured policy.
- Event deduplication by default, with policy controls; configurable parallelism and resource-aware scheduling.
- Persist execution across crashes/shutdown according to task class and background policy.
- Retry only when safe; verify checkpoints and idempotency. No blind replay of an uncertain external submission.
- Q43 A: intermediate outputs can be inspected but not directly manually edited inside the execution; downstream fixes use supported rerun/reuse or adjusted inputs.
- Q47 C: multiple outputs can relate to a parent artifact with versions.
- Q49 D: new artifact generation requires a publication policy.

### Inputs, permissions, approvals and outputs

Per-automation settings include inputs, approvals, output destination, collision behavior, partial publication, limits, risk and notifications. Consequential external actions must show target, account, destination and scope and require appropriate approval. App/Windows/email/messaging notification surfaces may be used only when the integration exists, is authorized and is enabled.

### Lifecycle and acceptance engineering boundaries

Archive/delete/copy/migrate/template/export require dependency review and confirmation of current permission scope. Configuration version history is automatic. Data Q21 subsequently set a configurable 90-day default for eligible completed run history.

Eight required engineering acceptance boundaries (not yet proven in implementation):

1. Stable action IDs, pre/post receipts, provider idempotency or verified outcomes; unknown completion requires reconciliation.
2. Immutable config snapshots and queued-run pins; permission revocation remains immediate.
3. Pending queue cap of five admitted atomically; persisted overflow policy and crash-safe ownership/recovery.
4. Fair scheduling, concurrency limits, resource locks; separate enforceable caps from telemetry.
5. Credential broker/vault references, narrow grants, rotation/revocation; no plaintext secrets in model context/logs.
6. Webhook signature/authentication and replay windows; unreachable desktop caveat.
7. Separate retention lifecycle for definitions, runs, intermediate content, checkpoints and artifacts.
8. Forced process exit/restart tests for checkpoints, stale statuses, pause/disable semantics and worker cleanup.

### Automations decision archive

Behaviorally approved, with 91 substantive approved numbered slots. The P5-Txx identifiers below are reconstructed thematic topic prompts; they are NOT original historical question numbers.

#### A. Library, ownership and authoring

##### P5-T01 What is an automation, and where are individual runs recorded?

**Answer** An automation is a reusable configuration of instructions, workflow and triggers. Each run is a separately observable execution in Activity.

**Design rationale** Separating definitions from runs prevents a card from pretending a workflow succeeded simply because it is configured.

##### P5-T02 How should the Automations library be displayed?

**Answer** A workspace-aware card grid with an optional compact list, detailed popup and contextual management actions.

**Design rationale** Cards aid recognition and lists enable fast scanning, without crowding the main page with run logs.

##### P5-T03 How should users find an automation?

**Answer** Use metadata-based search and filters, not a required vector-search system.

**Design rationale** Filtering by visible properties is predictable and does not depend on opaque retrieval scores.

##### P5-T04 Who owns a newly created automation?

**Answer** Workspace ownership by default; globally usable automations require explicit authorization and appropriate data boundaries.

**Design rationale** Shared workflow definitions must not imply shared private workspace context.

##### P5-T05 How should automations be created?

**Answer** Support conversational creation, blank configuration and curated templates.

**Design rationale** Different users can start from natural language or a structured definition, then inspect what will really run.

##### P5-T06 How should users edit an automation?

**Answer** Use a hybrid natural-language and structured workflow editor. Rich graph-building UI may be staged, but core functional complexity remains required.

**Design rationale** A readable editor supports beginners while advanced users still need accurate dependencies and conditions.

##### P5-T07 What complexity must the V1 workflow engine support?

**Answer** Conditional branches, dependent steps, parallel work and failure/retry paths are functional V1 requirements (historical Q24 D).

**Design rationale** Real workflows frequently need dependencies and conditions even if the most advanced builder visual arrives later.

##### P5-T08 How should dependency structures be inspected?

**Answer** Show both a timeline and an interactive dependency graph (historical Q26 D).

**Design rationale** A timeline explains sequence; a graph reveals branches and parallel relationships.

#### B. Triggers, schedules and external events

##### P5-T09 What trigger types are required?

**Answer** V1 supports manual, scheduled, application and authenticated external/webhook triggers.

**Design rationale** An automation is useful only if its trigger matches real work; incoming events require independent security checks.

##### P5-T10 How should recurrence and time zones behave?

**Answer** Schedules must express recurrence, time zone and daylight-saving-time handling explicitly.

**Design rationale** Otherwise an apparently simple daily trigger can unexpectedly run twice, skip or drift.

##### P5-T11 How should external trigger events be authenticated?

**Answer** Use provider-specific authentication/signatures, replay protection, event expiry and connector-specific validation.

**Design rationale** A public endpoint without validation could permit arbitrary outsiders to start consequential work.

##### P5-T12 Can a purely offline desktop receive webhooks continuously?

**Answer** No. Continuous receiving requires a reachable receiver or provider redelivery; the UI must not claim always-on webhook execution when the desktop is offline.

**Design rationale** Physical connectivity and provider retry windows are real system limits, not problems that a scheduling label can remove.

##### P5-T13 What happens to missed events while offline?

**Answer** Configurable missed-trigger and catch-up policy, with bounded backlogs and provider-specific expiry.

**Design rationale** Automatic backfilling of every missed event may overload resources or repeat expired actions.

##### P5-T14 How should duplicate incoming events be handled?

**Answer** Duplicate suppression is ON by default, with controlled policy overrides.

**Design rationale** External systems can redeliver the same event; deduplication lowers accidental repeated actions.

#### C. Versions, preview and activation

##### P5-T15 How are workflow edits committed?

**Answer** Require visible change summaries, validation and confirmation before the new configuration becomes active.

**Design rationale** A background automation should not change behavior merely because the user typed into an unfinished editor.

##### P5-T16 What configuration does a running or queued run use?

**Answer** Running and queued runs retain immutable pinned versions, with only specifically reviewed queued updates.

**Design rationale** This preserves traceability and prevents a late configuration change from changing already admitted work.

##### P5-T17 How do Preview, Test and Manual Run differ?

**Answer** They are distinct actions with truthful outcomes; a preview is not a successful execution receipt.

**Design rationale** Users must know whether an external side effect actually occurred.

##### P5-T18 How should version history work?

**Answer** Automatically preserve configuration versions, comparisons and controlled restoration.

**Design rationale** Versioned workflows support rollback and show which behavior produced a run.

##### P5-T19 Do old configuration snapshots preserve old permissions?

**Answer** No. Current revocations and actual tool grants are checked even when execution pins a prior definition.

**Design rationale** Configuration reproducibility cannot become a privilege-escalation bypass.

#### D. Run control and capacity

##### P5-T20 What does Pause mean?

**Answer** Pause requests a safe checkpoint, holds queued work and blocks new triggers. It is not an immediate false success status.

**Design rationale** Stopping consequential work at arbitrary points can corrupt external state or leave uncertain results.

##### P5-T21 What does Disable mean?

**Answer** Disable prevents future recurring/external triggers while active and already queued runs may complete; explicit manual or separately approved one-time runs can remain possible after readiness checks.

**Design rationale** Disabling future triggers differs from cancelling work that already has side effects in progress.

##### P5-T22 What if Pause times out without reaching a safe checkpoint?

**Answer** Notify the user and remain Running rather than claiming Paused (historical Q88 C).

**Design rationale** Truthful state is essential for users deciding whether an external action may still execute.

##### P5-T23 How much pending work may one automation queue?

**Answer** At most five pending queue entries, durably and atomically admitted per automation. Overflow follows a configured policy.

**Design rationale** An explicit cap prevents unbounded work accumulation, including after restarts.

##### P5-T24 How does concurrent execution work?

**Answer** Use configurable per-automation parallelism plus resource-aware scheduling, fairness and shared-resource protection.

**Design rationale** Fast workflows should not starve others or race to modify the same files/accounts.

##### P5-T25 How do failures and retries work in dependency graphs?

**Answer** Support conditional failure/retry branches, safe checkpoints, validation of reuse and preservation of completed independent steps.

**Design rationale** Retrying a failed branch should not blindly repeat completed consequential work.

##### P5-T26 Can users directly edit an intermediate result while a run is active?

**Answer** No. Intermediate data may be inspected, but direct manual editing inside the running workflow is not supported (historical Q43 A).

**Design rationale** Mutation during execution can break provenance and deterministic recovery; use revised inputs or supported reruns.

##### P5-T27 What happens when the outcome of an external submission is unknown?

**Answer** Require reconciliation, verified status or provider idempotency before any repeat; never blindly resubmit.

**Design rationale** Unknown is not Failed and could already have caused a real external change.

#### E. Approvals, outputs and notifications

##### P5-T28 How are automation permissions reviewed?

**Answer** Use explicit operation, destination, account, scope and risk details; narrowly scoped auto-approval may be configured within policy.

**Design rationale** Recurring convenience must remain compatible with least privilege and meaningful approvals.

##### P5-T29 Where may approval requests appear?

**Answer** In-app and approved Windows/email/messaging channels where supported, always linked to the actual pending action.

**Design rationale** Approvals must be actionable without becoming unverified notifications or a second permission model.

##### P5-T30 How should automation inputs be configured?

**Answer** Allow configured inputs and variable values with validation before an automation run consumes them.

**Design rationale** Well-defined inputs allow repeatable workflows and safer checks before an external action.

##### P5-T31 How should automation outputs be organized?

**Answer** Support multiple destinations, with a parent artifact and related versions when appropriate (historical Q47 C).

**Design rationale** One run may produce multiple related files, and users need coherent lineage.

##### P5-T32 What publication rule is required for newly generated artifacts?

**Answer** Every new artifact-generation automation must select its publication policy (historical Q49 D).

**Design rationale** Without an explicit policy, partial results might appear or overwrite items unexpectedly.

##### P5-T33 How are output name collisions and partial results handled?

**Answer** Per-automation controls define collisions, publication, destination and usable partial outputs, consistent with Artifacts visibility rules.

**Design rationale** Creation success, partial success and overwrite are distinct outcomes with different consequences.

##### P5-T34 How should automated notifications be controlled?

**Answer** Use preference-based, granular notifications for significant completion, failure, waits and approval requests.

**Design rationale** A recurring automation should not flood every connected channel with routine step messages.

#### F. Governance, portability and history

##### P5-T35 What controls are available for editing or cloning a workflow?

**Answer** Support copies, reusable templates and configuration migrations with explicit permission reconfirmation.

**Design rationale** Portable instructions can be reused without accidentally carrying credentials or workspace data.

##### P5-T36 How are archive and delete protected?

**Answer** Show dependency reviews before archival/deletion; preserve or explicitly resolve references from agents, workspaces and artifacts.

**Design rationale** Deleting a reusable workflow can strand scheduled work and references elsewhere.

##### P5-T37 How long are completed runs retained?

**Answer** Retention is configurable. Ninety days was a recommended starting point, not a proven user-approved numerical default.

**Design rationale** Some users require shorter privacy limits, others need more audit history.

##### P5-T38 How should secrets and integrations be handled?

**Answer** Use credential/vault references with scoped grants, revocation and redacted evidence; never expose raw secrets in agent context or logs.

**Design rationale** A reusable automation must not become a portable bundle of credentials.

##### P5-T39 How is resilience after Windows crash/shutdown expressed?

**Answer** Maintain durable run and checkpoint states, verify incomplete consequential actions and show honest recovery options.

**Design rationale** A crashed worker may have performed an action before its receipt was saved; blindly replaying it is unsafe.

##### P5-T40 How are feature availability and accessibility represented?

**Answer** Provide truthful empty, loading, unavailable, blocked and accessible control states; unsupported integrations must not be advertised as active.

**Design rationale** Reliable keyboard and screen-reader interaction is required for a user-facing automation manager.

#### Page 5 / original numbered audit index

The original approved question count is preserved, but each original question can only be paired with a precise selected answer when an accessible record contains that mapping. "Not recovered" is an explicit source gap, not a rejected decision.

| Question | Recorded status / letter | Available answer or source gap |
| --- | --- | --- |
| Q1 | Approved / option not recovered | Original wording, exact choice and original reason unavailable; see the themed rules above. |
| Q2 | Approved / option not recovered | Original wording, exact choice and original reason unavailable; see the themed rules above. |
| Q3 | Approved / option not recovered | Original wording, exact choice and original reason unavailable; see the themed rules above. |
| Q4 | Approved / option not recovered | Original wording, exact choice and original reason unavailable; see the themed rules above. |
| Q5 | Approved / option not recovered | Original wording, exact choice and original reason unavailable; see the themed rules above. |
| Q6 | Approved / option not recovered | Original wording, exact choice and original reason unavailable; see the themed rules above. |
| Q7 | Approved / option not recovered | Original wording, exact choice and original reason unavailable; see the themed rules above. |
| Q8 | Approved / option not recovered | Original wording, exact choice and original reason unavailable; see the themed rules above. |
| Q9 | Approved / option not recovered | Original wording, exact choice and original reason unavailable; see the themed rules above. |
| Q10 | Approved / option not recovered | Original wording, exact choice and original reason unavailable; see the themed rules above. |
| Q11 | Approved / option not recovered | Original wording, exact choice and original reason unavailable; see the themed rules above. |
| Q12 | Approved / option not recovered | Original wording, exact choice and original reason unavailable; see the themed rules above. |
| Q13 | Approved / option not recovered | Original wording, exact choice and original reason unavailable; see the themed rules above. |
| Q14 | Approved / option not recovered | Original wording, exact choice and original reason unavailable; see the themed rules above. |
| Q15 | Approved / option not recovered | Original wording, exact choice and original reason unavailable; see the themed rules above. |
| Q16 | Approved / option not recovered | Original wording, exact choice and original reason unavailable; see the themed rules above. |
| Q17 | Approved / option not recovered | Original wording, exact choice and original reason unavailable; see the themed rules above. |
| Q18 | Approved / option not recovered | Original wording, exact choice and original reason unavailable; see the themed rules above. |
| Q19 | Approved / option not recovered | Original wording, exact choice and original reason unavailable; see the themed rules above. |
| Q20 | Approved / option not recovered | Original wording, exact choice and original reason unavailable; see the themed rules above. |
| Q21 | Approved / option not recovered | Original wording, exact choice and original reason unavailable; see the themed rules above. |
| Q22 | Approved / option not recovered | Original wording, exact choice and original reason unavailable; see the themed rules above. |
| Q23 | Approved / option not recovered | Original wording, exact choice and original reason unavailable; see the themed rules above. |
| Q24 | D / approved | Full V1 conditional dependency workflows with branches and parallel execution. |
| Q25 | Approved / option not recovered | Original wording, exact choice and original reason unavailable; see the themed rules above. |
| Q26 | D / approved | Timeline and interactive dependency graph viewing. |
| Q27 | Approved / option not recovered | Original wording, exact choice and original reason unavailable; see the themed rules above. |
| Q28 | Approved / option not recovered | Original wording, exact choice and original reason unavailable; see the themed rules above. |
| Q29 | Approved / option not recovered | Original wording, exact choice and original reason unavailable; see the themed rules above. |
| Q30 | Approved / option not recovered | Original wording, exact choice and original reason unavailable; see the themed rules above. |
| Q31 | Approved / option not recovered | Original wording, exact choice and original reason unavailable; see the themed rules above. |
| Q32 | Approved / option not recovered | Original wording, exact choice and original reason unavailable; see the themed rules above. |
| Q33 | Approved / option not recovered | Original wording, exact choice and original reason unavailable; see the themed rules above. |
| Q34 | Approved / option not recovered | Original wording, exact choice and original reason unavailable; see the themed rules above. |
| Q35 | Approved / option not recovered | Original wording, exact choice and original reason unavailable; see the themed rules above. |
| Q36 | Approved / option not recovered | Original wording, exact choice and original reason unavailable; see the themed rules above. |
| Q37 | Approved / option not recovered | Original wording, exact choice and original reason unavailable; see the themed rules above. |
| Q38 | Approved / option not recovered | Original wording, exact choice and original reason unavailable; see the themed rules above. |
| Q39 | Approved / option not recovered | Original wording, exact choice and original reason unavailable; see the themed rules above. |
| Q40 | Approved / option not recovered | Original wording, exact choice and original reason unavailable; see the themed rules above. |
| Q41 | Approved / option not recovered | Original wording, exact choice and original reason unavailable; see the themed rules above. |
| Q42 | Approved / option not recovered | Original wording, exact choice and original reason unavailable; see the themed rules above. |
| Q43 | A / approved | Intermediate outputs can be inspected, not directly edited during execution. |
| Q44 | Approved / option not recovered | Original wording, exact choice and original reason unavailable; see the themed rules above. |
| Q45 | Approved / option not recovered | Original wording, exact choice and original reason unavailable; see the themed rules above. |
| Q46 | Approved / option not recovered | Original wording, exact choice and original reason unavailable; see the themed rules above. |
| Q47 | C / approved | Multiple outputs can be associated with a parent artifact and versions. |
| Q48 | Approved / option not recovered | Original wording, exact choice and original reason unavailable; see the themed rules above. |
| Q49 | D / approved | Creating new generating artifacts requires selection of a publication policy. |
| Q50 | Approved / option not recovered | Original wording, exact choice and original reason unavailable; see the themed rules above. |
| Q51 | Approved / option not recovered | Original wording, exact choice and original reason unavailable; see the themed rules above. |
| Q52 | Approved / option not recovered | Original wording, exact choice and original reason unavailable; see the themed rules above. |
| Q53 | Approved / option not recovered | Original wording, exact choice and original reason unavailable; see the themed rules above. |
| Q54 | Approved / option not recovered | Original wording, exact choice and original reason unavailable; see the themed rules above. |
| Q55 | Approved / option not recovered | Original wording, exact choice and original reason unavailable; see the themed rules above. |
| Q56 | Approved / option not recovered | Original wording, exact choice and original reason unavailable; see the themed rules above. |
| Q57 | Approved / option not recovered | Original wording, exact choice and original reason unavailable; see the themed rules above. |
| Q58 | Approved / option not recovered | Original wording, exact choice and original reason unavailable; see the themed rules above. |
| Q59 | Approved / option not recovered | Original wording, exact choice and original reason unavailable; see the themed rules above. |
| Q60 | Approved / option not recovered | Original wording, exact choice and original reason unavailable; see the themed rules above. |
| Q61 | Approved / option not recovered | Original wording, exact choice and original reason unavailable; see the themed rules above. |
| Q62 | Approved / option not recovered | Original wording, exact choice and original reason unavailable; see the themed rules above. |
| Q63 | D / approved | Exact question wording and selected answer text not recoverable; only choice D is preserved. |
| Q64 | D / approved | Exact question wording and selected answer text not recoverable; only choice D is preserved. |
| Q65 | D / approved | Exact question wording and selected answer text not recoverable; only choice D is preserved. |
| Q66 | D / approved | Exact question wording and selected answer text not recoverable; only choice D is preserved. |
| Q67 | D / approved | Exact question wording and selected answer text not recoverable; only choice D is preserved. |
| Q68 | D / approved | Exact question wording and selected answer text not recoverable; only choice D is preserved. |
| Q69 | D / approved | Exact question wording and selected answer text not recoverable; only choice D is preserved. |
| Q70 | D / approved | Exact question wording and selected answer text not recoverable; only choice D is preserved. |
| Q71 | D / approved | Exact question wording and selected answer text not recoverable; only choice D is preserved. |
| Q72 | D / approved | Exact question wording and selected answer text not recoverable; only choice D is preserved. |
| Q73 | D / approved | Exact question wording and selected answer text not recoverable; only choice D is preserved. |
| Q74 | D / approved | Exact question wording and selected answer text not recoverable; only choice D is preserved. |
| Q75 | D / approved | Exact question wording and selected answer text not recoverable; only choice D is preserved. |
| Q76 | D / approved | Exact question wording and selected answer text not recoverable; only choice D is preserved. |
| Q77 | D / approved | Exact question wording and selected answer text not recoverable; only choice D is preserved. |
| Q78 | D / approved | Exact question wording and selected answer text not recoverable; only choice D is preserved. |
| Q79 | D / approved | Exact question wording and selected answer text not recoverable; only choice D is preserved. |
| Q80 | D / approved | Exact question wording and selected answer text not recoverable; only choice D is preserved. |
| Q81 | D / approved | Exact question wording and selected answer text not recoverable; only choice D is preserved. |
| Q82 | D / approved | Exact question wording and selected answer text not recoverable; only choice D is preserved. |
| Q83 | D / approved | Exact question wording and selected answer text not recoverable; only choice D is preserved. |
| Q84 | D / approved | Exact question wording and selected answer text not recoverable; only choice D is preserved. |
| Q85 | D / approved | Exact question wording and selected answer text not recoverable; only choice D is preserved. |
| Q86 | D / approved | Exact question wording and selected answer text not recoverable; only choice D is preserved. |
| Q87 | D / approved | Exact question wording and selected answer text not recoverable; only choice D is preserved. |
| Q88 | C / approved | If a safe Pause checkpoint is not reached by timeout, notify and remain Running. |
| Q89 | Duplicate / no separate approval | Q89 was identified as redundant with Q84; not an additional approved choice. |
| Q90 | B / approved | Exact question wording and selected answer text not recoverable; only choice B is preserved. |
| Q91 | D / approved | Exact question wording and selected answer text not recoverable; only choice D is preserved. |
| Q92 | D / approved | Exact question wording and selected answer text not recoverable; only choice D is preserved. |
| Q93 | Proposed / not approved | Q93 was stopped as repetitive; not counted as approved. |

#### The eight engineering acceptance boundaries

These were analyzed as required validations, not proof that their implementation is finished.

ENG-01 Checkpoint and external idempotency: Stable action identity, before/after receipts, provider idempotency or verified outcomes; an unknown result must be reconciled.

ENG-02 Atomic configuration snapshots: Durable, immutable configuration versions for active/queued runs; revocation of grants applies immediately.

ENG-03 Durable queue cap: Atomic admission of no more than five pending entries, separate persisted overflow policy and crash ownership recovery.

ENG-04 Resource-aware fair scheduling: Enforce concurrency and conflict/resource locks; distinguish enforceable quotas from estimates.

ENG-05 Credential boundary: No plaintext secrets in worker prompts/logs; use broker references, grants, rotation and revocation.

ENG-06 Authenticated webhooks: Provider signatures, replay and expiry checks; cannot guarantee an offline desktop can accept incoming calls.

ENG-07 Retention and deletion: Separate definitions, runs, intermediate data, checkpoints, artifacts and backup lifecycle.

ENG-08 Windows crash/shutdown recovery: Forced-termination tests, reconciliation of uncertain side effects and truthful pause/disable statuses.

## Page 6 Agents

**Status** Design finalized. 62 recorded decisions and final clarifications.

### Governing decisions

- Q8 C: metadata recommendations for skills/tools; recommendation/availability is not a grant or automatic permanent assignment.
- Q9 A: no separate agent testing workspace. Configuration is validated; real runs use normal task safeguards and must not be called simulations.
- Q14 custom user modification: preserve Iron Web's existing three-tier architecture; do not invent a new memory structure or permanent private memory per agent.
- Q62 B: phased V1 foundation and expanded V2 custom authoring/templates/import/export/management.

### Agent model and behavior

- Built-in, user-created reusable and temporary task-specific agents.
- Global definition library with workspace-specific configuration/access boundaries.
- On-demand invocation; no always-running instance as the default.
- Agent selection can be automatic with manual override and understandable explanation of observable selection criteria.
- Multi-agent coordination supports delegation, parallelism, dependencies, bounded handoffs and validation.
- A delegated agent receives only the context/tools required for its subtask within the parent task's authorized grant.
- If a suitable agent does not exist, explain the missing capability and alternatives.
- Model selection may be automatic, with per-agent preferences/restrictions and workspace policy.
- Failures preserve independent results; recover/substitute only when permitted and compatible or ask for review.
- Task/agent status, actual tool use and results are recorded in Activity.
- Temporary agents may be saved as reusable after preview; exclude transient context/secrets and review capabilities/permissions.

### Workspace, model and version behavior

- New agents are workspace-scoped by default; reviewed promotion enables global reuse.
- All Workspaces discovery does not activate another workspace.
- Before task start, show selected agent, workspace, inputs and effective access; review when needed.
- Use as Lead / Use This Agent Only choices are supported where applicable; “only” must prevent unauthorized delegation.
- Explicitly selected unavailable agent: no silent substitute; show actionable review. Auto-assigned agent may use an authorized compatible substitute.
- Model fallback only to compatible, already authorized provider/model/data destination; otherwise require review.
- An explicitly selected agent version referenced by queued work remains pinned unless a supported reviewed update occurs. Auto-selected agents resolve at assignment and exact version is recorded.
- Active instances keep original configuration; new instances use the new version.
- Current permission/revocation policy is always rechecked; version pinning cannot preserve revoked access.
- Resource budgets bound delegation depth, worker count and execution budgets. On budget limit, stop the affected dispatch, preserve progress, explain and offer an authorized adjustment/resume.

### Lifecycle and management

- Definitions have lifecycle states such as Draft, Ready, Disabled, Unavailable and Archived; execution instance states are separate.
- Disable blocks new assignments; current work follows safe continuation/intervention rules.
- One permanent agent definition card can show expandable distinct instances.
- Agent detail: Overview, Capabilities, Configuration, Permissions, Tasks, Versions and Activity links.
- Autosaved drafts, change summary, validation and explicit activation.
- Built-in agents may be customized via workspace overrides or cloned; preserve the original baseline.
- Global updates offer Compare/Apply/Keep Current; review changes to skills/tools, dependencies and permissions before activation.
- Archive/delete reviews active work, queued assignments and dependent automations; preserve eligible history and restore with readiness checks.
- Imported agents become inactive drafts; validation/authorization is required.
- One coherent final result can include expandable per-agent contributions, evidence and validation.
- Task-level notifications are meaningful; detailed execution stays in Activity.
- Transfer for the single-user V1 means reviewed move/copy between workspaces, not transfer between people.

### Agents decisions and final clarifications

All Q1-Q62 option selections are confirmed. Questions below are concise restatements of the actual discussion rather than sworn verbatim transcriptions. "Design rationale" explains why each selected behavior is suitable; it is not falsely attributed to a quoted user statement.

#### Round 1 / Library, creation and architecture

##### Q01 [D] What should the Agents page principally provide?

**Answer** Complete Agent Workspace: library, management and operational overview

**Design rationale** Combines discovery, configuration and operational overview without duplicating the Activity execution ledger.

##### Q02 [C] What kinds of agents should Wayfinder support?

**Answer** Built-in, user-created reusable and temporary task-specific agents

**Design rationale** Built-in specialists enable immediate use; reusable custom and temporary specialists cover diverse work without forcing all work into one template.

##### Q03 [C] How should agents relate to different workspaces?

**Answer** Global agent definition library with workspace-specific configuration and access boundaries

**Design rationale** One reusable definition avoids needless duplication, while workspace-bound context prevents cross-project leakage.

##### Q04 [D] How should the Agents library be presented?

**Answer** Agent cards, compact list and detailed popup plus full configuration

**Design rationale** Cards aid discovery; a list supports dense scanning, while popup/detail preserves a usable information hierarchy.

##### Q05 [D] How should users search for and discover agents?

**Answer** Metadata-backed search and natural-language-to-structured capability filtering

**Design rationale** Structured capability matching stays predictable and inspectable; natural-language filtering remains convenient.

##### Q06 [D] Which paths should be available for creating an agent?

**Answer** Conversational, blank and curated-template creation, with review

**Design rationale** Conversation, templates and blank editing support varied experience levels, with review before activation.

##### Q07 [D] How much can users configure an agent's behavior?

**Answer** Structured plus natural-language configuration for goals, constraints, skills/tools and execution settings

**Design rationale** Editable objectives, constraints, skills and tools allow fine control without requiring every user to read a raw prompt.

##### Q08 [C (changed)] How should skills and tools be recommended for agents?

**Answer** Metadata-based skill/tool recommendations; not automatically granted/all assigned

**Design rationale** Metadata suggestions aid setup, but availability and suggestion alone cannot grant tools or permissions.

##### Q09 [A (changed)] How should users test an agent?

**Answer** No separate testing workspace; agent runs in real tasks under normal safeguards

**Design rationale** The chosen simpler experience avoids a dedicated testing workspace; real executions still require safe authorization and validation.

##### Q10 [C] When should an agent become active?

**Answer** On-demand agent invocation; end instance when work completes

**Design rationale** On-demand instances reduce background resource use and keep definitions distinct from active processes.

##### Q11 [D] Who selects the agent assigned to a task?

**Answer** Automatic capability selection, manual override and understandable selection explanation

**Design rationale** Automatic routing makes everyday work easier, while user override and selection explanation support transparency.

##### Q12 [D] How may multiple agents collaborate?

**Answer** Coordinated delegation, parallelism, dependencies and validation

**Design rationale** Controlled sequential and parallel work is needed for complex tasks, but remains observable and dependency-aware.

##### Q13 [C] What autonomy should agents be allowed?

**Answer** Plan, execute and delegate only inside predefined permissions; request approval beyond them

**Design rationale** Authorized autonomy supports useful work without treating the agent as an unrestricted administrator.

##### Q14 [Custom (changed)] How should agent context use Iron Web?

**Answer** Preserve Iron Web's existing three-tier architecture; do not invent a new tier model

**Design rationale** Iron Web already has a three-tier concept; a page-specific reinterpretation would risk architectural drift or private-data leakage.

##### Q15 [D] How are agent definition versions tracked?

**Answer** Version history, comparison, restoration and execution-version identification

**Design rationale** Immutable versions support reproducibility, comparison, recovery and honest explanations of task behavior.

##### Q16 [D] What should users be able to monitor about agents?

**Answer** Agent overview with assignments, measurable indicators, issues and Activity links

**Design rationale** An at-a-glance picture helps users find problems, while detailed step evidence stays in Activity.

##### Q17 [D] How should reusable agents be duplicated, shared and removed?

**Answer** Duplicate, template, transfer, archive, export/import and reviewed deletion with dependencies

**Design rationale** Dependency-aware lifecycle prevents deletion, reuse or transfer from silently breaking existing work.

#### Round 2 / Agent interactions and reuse

##### Q18 [D] What should happen when a user opens an agent card?

**Answer** Card click opens detailed popup with full-configuration entry

**Design rationale** A detailed popup lets users inspect without accidentally changing settings or executing tasks.

##### Q19 [D] How should built-in agents be customized?

**Answer** Built-in agent customized by workspace overrides or clone; preserve baseline

**Design rationale** Clones and scoped overrides protect the trusted built-in baseline and other workspaces.

##### Q20 [D] Where should temporary agents appear?

**Answer** Temporary agents appear in task/Activity; optionally save as reusable

**Design rationale** Task-local visibility prevents the permanent library from filling with one-off workers; save-as-reusable remains available.

##### Q21 [D] What validation is needed before activating an agent?

**Answer** Incomplete drafts saved; validate before execution/activation

**Design rationale** Unfinished drafts support experimentation; incomplete or unauthorized configurations must never become runnable.

##### Q22 [C] How are recommended skill/tool capabilities shown?

**Answer** Show recommended skills/tools with purpose and requirements, user selection

**Design rationale** Explaining why a capability is recommended keeps selection intelligible and avoids silent escalation.

##### Q23 [C] What happens when a reusable agent moves to another workspace?

**Answer** Recheck context, capabilities and permissions for destination workspace

**Design rationale** Workspace reuse should not carry stale grants or bring confidential resources into a different scope.

##### Q24 [D] What authority can a delegated agent receive?

**Answer** Delegation receives only necessary scope and tools within parent task grant

**Design rationale** Parent-task authority is the ceiling: delegation must narrow rather than multiply permissions.

##### Q25 [C] How should agents propose new information for Iron Web memory?

**Answer** Agent memory writes treated as candidate claims with provenance and validation under Iron Web boundaries

**Design rationale** Candidate claims, provenance and validation avoid treating speculative model observations as established facts.

##### Q26 [D] What happens when no suitable agent exists?

**Answer** If no suitable agent, explain missing capability and alternatives

**Design rationale** An explicit capability gap is safer and more useful than an arbitrary assignment that is likely to fail.

##### Q27 [D] How should the model/provider for an agent be selected?

**Answer** Automatic model selection with per-agent preferences/restrictions and workspace policies

**Design rationale** Configured models can be selected for capability and limits without violating provider and data policies.

##### Q28 [D] How should the system respond to failure of one specialist agent?

**Answer** Preserve independent work; safely recover/substitute failed specialist or request review

**Design rationale** Preserving independent completed work reduces loss; replays and substitutes must be safe and authorized.

##### Q29 [D] How can a user address a particular specialist directly?

**Answer** Select agent in main chat or start task from detail; same task/Activity context

**Design rationale** Users can direct specialists without creating inconsistent second-class chat and history systems.

#### Round 3 / Runtime and reliability

##### Q30 [D] What statuses describe an agent definition versus an execution?

**Answer** Draft/Ready/Disabled/Unavailable/Archived definitions; separate instance execution states

**Design rationale** State dimensions differ: a reusable agent can be Ready even when one execution fails.

##### Q31 [C] What occurs when a user disables an agent?

**Answer** Disable blocks new assignments; current work continues safely; Activity interventions separate

**Design rationale** Disabling new use should not falsely cancel ongoing consequential operations; interventions remain separate.

##### Q32 [C] How do multiple concurrent instances of one agent appear?

**Answer** One permanent agent card with expandable distinct instances

**Design rationale** One definition with distinct instance rows avoids misleading duplicate cards and preserves per-task evidence.

##### Q33 [B] Which configuration version is used while an agent runs?

**Answer** Active instances keep original configuration; new ones use new version

**Design rationale** Pinning behavior makes runs reproducible; current permission revocations still override historical configuration.

##### Q34 [D] How should per-agent resource budgets work?

**Answer** Managed resource budgets with optional agent-specific supported limits

**Design rationale** Automatic resource governance with optional limits prevents runaway work while limiting configuration overhead.

##### Q35 [D] How do delegated steps receive necessary approvals?

**Answer** Delegation within grants allowed; records and additional approvals when needed

**Design rationale** Within-scope delegation can proceed without excessive prompts, but every assignment and extra approval stays traceable.

##### Q36 [D] How are prompt-injection attempts in external sources handled?

**Answer** Separate external content from trusted instructions, tool policy gates and injection warnings

**Design rationale** External documents and web pages are data, not authority; tool boundaries must enforce safety independently of prompts.

##### Q37 [D] What limits apply to chains of agent delegation?

**Answer** Bounded delegated depth/workers/budgets, cycle prevention and limit handling

**Design rationale** Depth, worker and budget bounds prevent agent-spawning loops and resource exhaustion.

##### Q38 [D] How should agent-produced results be validated?

**Answer** Validate structure, evidence, constraints and supported output checks; disclose limitations

**Design rationale** Format, constraints and evidence checks separate observed quality from unsupported guarantees.

##### Q39 [D] What happens if collaborating agents disagree?

**Answer** Resolve agent disagreements through evidence and authorized checks; expose consequential unresolved conflicts

**Design rationale** Evidence comparison is stronger than accepting first or majority opinions; serious unresolved conflicts remain visible.

##### Q40 [D] How should the full agent detail screen be organized?

**Answer** Agent detail: Overview, Capabilities, Configuration, Permissions, Tasks, Versions and Activity links

**Design rationale** Separate tabs align configuration, permission, usage and versions with their distinct roles.

##### Q41 [D] What should users see for an invalid or unavailable agent?

**Answer** Contextual empty/loading/invalid/blocked/disconnected/unavailable recovery states

**Design rationale** Specific empty/blocked states and meaningful recovery are more usable than generic failures or disappearing agents.

#### Round 4 / Configuration and lifecycle

##### Q42 [D] How should configuration drafts be saved and activated?

**Answer** Autosaved drafts, change summary, validation and explicit activation

**Design rationale** Draft autosave protects user work; validation and activation stop accidental changes to live definitions.

##### Q43 [D] How do global agent updates affect workspace overrides?

**Answer** Preserve workspace overrides; global update Compare/Apply/Keep Current

**Design rationale** A global update must not silently replace specialized workspace instructions or permissions.

##### Q44 [D] How are changes to assigned skills/tools reviewed?

**Answer** Review added/removed/changed skills/tools, dependencies, permissions before activation

**Design rationale** Capability changes can invalidate tasks and grants, so review must include compatibility and permission implications.

##### Q45 [D] What happens if a manually selected agent cannot do the task?

**Answer** Explain manually selected agent's mismatch; offer substitute or configuration/task adjustment

**Design rationale** Manual intent deserves respect: offer alternatives instead of silently substituting a different specialist.

##### Q46 [D] Where can users intervene in a multi-agent task?

**Answer** Task- and agent-step interventions through Activity; explain dependency impact

**Design rationale** Activity already owns task control; shared controls prevent inconsistent pause, cancel and retry semantics.

##### Q47 [D] How are agent archive/delete actions handled when automations depend on them?

**Answer** Review affected automations/executions before archive/delete; resolve deletion dependencies

**Design rationale** Agent removal may disrupt automations or running work, so dependencies must be reviewed before destructive action.

##### Q48 [D] How can a temporary agent become a reusable definition?

**Answer** Save temporary agent as reusable with configuration preview; exclude transient data/secrets by default

**Design rationale** Reusable configuration is valuable; transient task data and credentials should not be copied into permanent agents.

##### Q49 [C] Which workspace scope appears first in the Agents library?

**Answer** Default active-workspace available agents; authorized All Workspaces with scope indicators

**Design rationale** Defaulting to active-workspace availability matches the rest of Wayfinder without making browsing change scope.

##### Q50 [D] What responsive and accessible behaviors are required?

**Answer** Responsive cards/panels and full accessible keyboard, focus, screen-reader and reduced-motion support

**Design rationale** Accessible behavior must work beyond pointer interaction and remain clear at smaller window sizes.

#### Round 5 / Final behavior and release scope

##### Q51 [C] How should the library organize many agents?

**Answer** Library Pinned/Recent/All; Built-in/Custom/Temporary/availability filters

**Design rationale** Pinned/recent navigation improves repeat access without overcomplicating the library with folders.

##### Q52 [C] Who owns a new user-created agent by default?

**Answer** New agents workspace-scoped by default; explicit reviewed global reuse

**Design rationale** Workspace default minimizes accidental sharing; global reuse is explicitly reviewed.

##### Q53 [C] What must be shown before starting a task from an agent popup?

**Answer** Pre-task shows agent, workspace, inputs and effective access; review when needed

**Design rationale** Showing workspace, inputs and grants at launch prevents wrong-context tasks without unnecessary confirmation prompts.

##### Q54 [D] What does manually selecting an agent mean for delegation?

**Answer** User chooses Use as Lead or Use This Agent Only when supported

**Design rationale** A lead may delegate for flexibility; Agent Only provides predictable single-specialist execution when supported.

##### Q55 [D] How do automations handle a disabled/unavailable referenced agent?

**Answer** Explicitly selected unavailable agent requires review; auto-assigned may use authorized compatible substitute

**Design rationale** Explicit choices should never be silently replaced; compatible auto-assigned roles can recover with existing permissions.

##### Q56 [C] What happens if an agent's configured model/provider goes offline?

**Answer** Model fallback only to compatible, already authorized provider/model/data destination; else review

**Design rationale** Provider fallback cannot silently disclose private context to a new model vendor or data destination.

##### Q57 [C] What happens when an agent reaches its usage budget?

**Answer** On budget limit stop affected dispatch, preserve progress, explain and offer authorized adjustment/resume

**Design rationale** Stopping dispatch at the real limit respects budgets and allows honest, recoverable continuation.

##### Q58 [C] What happens when an agent is archived?

**Answer** Archive reviews dependencies/active work; prevents selection; history retained; restore with readiness check

**Design rationale** Archiving is reversible only after dependency and readiness review; history should not be destroyed.

##### Q59 [B] How should imported agents be treated before activation?

**Answer** Imported agent becomes inactive draft and requires validation before activation

**Design rationale** External agent definitions may contain unsafe requests; importing is not trust or permission.

##### Q60 [C] How should multiple agents' contributions appear in the final result?

**Answer** One coherent result with expandable per-agent contributions/evidence/validation/Activity

**Design rationale** One coherent result is readable, while contribution drilldowns preserve evidence and accountability.

##### Q61 [C] How should notifications from multi-agent work be delivered?

**Answer** Meaningful task-level notifications; detailed agent steps remain in Activity

**Design rationale** Task-level notices avoid notification floods; per-agent details remain inspectable in Activity.

##### Q62 [B] Which Agents capabilities ship in V1 versus V2?

**Answer** Phased V1 foundation, expanded V2 custom authoring/templates/import/export/management

**Design rationale** A phased rollout aligns advanced authoring with validation capacity while preserving the full approved target behavior.

#### Page 6 / final adopted logic clarifications

The user accepted the six recommended logical-flow resolutions after the 62-question register. They are governing Page 6 behavior, not new historical question numbers.

##### C-01 C1. Queued automation and agent versions

**Answer** An explicitly pinned agent version used by queued work remains pinned unless changed through a supported reviewed operation. Auto-selected agents are resolved at assignment; exact versions are logged. Current grants are always rechecked.

**Design rationale** This protects reproducibility without preserving revoked authority.

##### C-02 C2. Workspace versus global Disable

**Answer** Workspace Disable affects only that workspace. Global Disable is separate and reviewed. Pending affected assignments are blocked for review, not silently executed or lost.

**Design rationale** A reusable definition may serve multiple workspaces, so scope of disabling matters.

##### C-03 C3. Workspace changes with open popup

**Answer** Keep the original popup and draft scope visible. Warn when the active workspace changes; recheck before saving or launching.

**Design rationale** A popup opened in Workspace A must not silently act in Workspace B.

##### C-04 C4. Temporary-agent recovery

**Answer** Store a scoped configuration snapshot with a recoverable interrupted task, subject to task retention. Do not create permanent agent memory automatically.

**Design rationale** A temporary specialist may be needed to resume a task after a crash.

##### C-05 C5. Transfer under single-user V1

**Answer** In V1, transfer means reviewed move/copy between workspaces, not an unbuilt multi-user owner-transfer mechanism.

**Design rationale** The initial application is single-user and should not claim cross-person ownership functions.

##### C-06 C6. Separate status dimensions

**Answer** Expose definition lifecycle, model/tool availability, pending draft changes and execution states separately.

**Design rationale** Multiple simultaneous conditions should not be flattened into a misleading single status.

##### C-07 Additional edit conflict safeguard

**Answer** If the same draft is edited in two windows, detect a conflict and offer comparison, merging or separate drafts.

**Design rationale** Last-writer-wins risks silently losing configuration work.

#### Cross-page invariants

Workspaces: Explicit activation determines default scope of new work; existing tasks keep the original scope.

Activity: Authoritative task/run record, approvals and recovery; Agents/Automations show summaries with links.

Artifacts: Newly generating outputs remain hidden from Artifacts until complete or a usable failed partial is ready; linked originals require change review.

Iron Web: Existing three-tier architecture is preserved, but its exact internals must come from the authoritative source.

Permissions: Selection, assignment, skill recommendation and version pinning cannot expand a capability grant.

Release: Full Page 6 design is the approved target; Q62 B stages core V1 selection/inspection and expands custom authoring in V2.

### Agent acceptance scenarios (A-01–A-31)

| ID | Scenario | Required result |
|---|---|---|
| A-01 | Open Agents in Workspace A and browse authorized All Workspaces. | Correct scope indicators; browsing does not activate Workspace B. |
| A-02 | Search by capability phrase. | Metadata-backed results; inaccessible agents do not leak private metadata. |
| A-03 | Switch cards to compact list. | Equivalent actionable information; selection/focus retained. |
| A-04 | Open/close agent popup with keyboard. | Focus lands logically and returns to initiating control. |
| A-05 | Save incomplete agent draft. | Draft persists; incomplete definition cannot activate. |
| A-06 | Activate updated configuration. | Change summary/validation; active version changes only after explicit activation. |
| A-07 | Update built-in agent with workspace overrides. | Compare/Keep Current; overrides not silently overwritten. |
| A-08 | Add recommended tool without grant. | Recommendation visible; unauthorized call denied. |
| A-09 | Start task with agent in another workspace. | Requires explicit workspace activation; no silent context switch. |
| A-10 | Choose Use This Agent Only. | No unauthorized sub-agent delegation. |
| A-11 | Run one definition in several tasks. | One definition card; distinct instances and Activity records. |
| A-12 | Disable agent with running task. | No new assignments; existing work follows safe continuation/intervention. |
| A-13 | Revoke grant during old-version execution. | Action denied despite version pinning. |
| A-14 | Auto-assigned agent becomes unavailable. | Only authorized compatible substitute; otherwise contextual review. |
| A-15 | Explicitly selected agent unavailable. | No silent substitution; actionable explanation. |
| A-16 | Provider fallback proposes different destination. | Block unapproved provider and request review. |
| A-17 | Delegated agent calls outside parent grant. | Tool call rejected and recorded in Activity. |
| A-18 | Prompt injection in external document. | External text does not become privileged instruction. |
| A-19 | Multi-agent conflict or missing evidence. | Report unresolved conflict and validation limitations. |
| A-20 | Turn temporary agent into reusable definition. | Exclude transient data/secrets; review permissions/context. |
| A-21 | Imported agent requests privileged tool. | Inactive draft; validation/authorization required. |
| A-22 | Archive/delete agent used by automation. | Show dependency impact; block unresolved unsafe deletion. |
| A-23 | App loses live status while task continues. | Historical info remains; current status marked stale. |
| A-24 | Reduced-motion/high-contrast/screen-reader use. | Controls identifiable, navigable and status announced. |
| A-25 | Queued automation references updated agent. | Preserve the recorded version binding and revalidate current authorization. |
| A-26 | Workspace-level disable of global agent. | Other workspaces unaffected unless separately globally disabled. |
| A-27 | Active workspace changes with popup open. | Keep the original scope visible and revalidate scope before launching, editing the draft, or changing a grant. |
| A-28 | Crash during temporary agent execution. | Eligible recovery retains temporary scoped snapshot. |
| A-29 | Archive agent with queued assignments. | Review impacted runs and preserve queued assignments for explicit recovery. |
| A-30 | Concurrent agent draft edits. | Detect the conflict, preserve edits, and offer comparison or separate drafts. |
| A-31 | Multiple simultaneous status conditions. | Lifecycle, availability, draft and execution status remain truthful. |

## Page 7 Skills

**Status** Design signed off. All 48 decisions recorded.

All 48 recorded decisions are answered: Q1–Q36 were approved in the original record, Q37–Q46 were resolved in this chat, and Q47–Q48 were accepted as final clarifications. Q38 and Q41 contain custom user decisions. Q47 and Q48 have no historical A–D option letters.

The reasons below describe design explanations, not claims about the user’s private motivation. Design approval does not establish that the application has implemented or passed engineering validation.

### Approved questions 1 to 36

#### Q01 What should the Skills page primarily provide?

**Status: approved.**

Selected answer  /  D — Complete Skills Workspace: library, creation, editing, organization, versioning, dependencies and usage information.

Reason presented — Give Skills a proper management page, while keeping actual agent execution in Activity.

#### Q02 How should Skills be displayed?

**Status: approved.**

**Current governing answer:** Cards and compact list, with a dedicated skill detail page, adjacent-skill navigation and editing within that same page, as specified in Q38. The original popup wording below is retained only as historical evidence.

Selected answer  /  D — Cards and compact list, with a detailed popup on clicking a skill and a full editor when necessary.

Reason presented — Maintains the card-to-detail pattern established across Wayfinder.

#### Q03 How should the Skills library be scoped?

**Status: approved.**

Selected answer  /  C — Global reusable skills with workspace-specific associations and restrictions.

Reason presented — Reusing instructions across workspaces should not automatically share private workspace knowledge.

#### Q04 How should Skills be discovered?

**Status: approved.**

Selected answer  /  D — Structured metadata search with tags, capabilities, compatibility and dependencies, plus natural-language search interpreted into metadata filters, without depending on vector search.

Reason presented — Keeps discovery predictable and metadata-based while supporting natural-language entry.

#### Q05 How should users create skills?

**Status: approved.**

Selected answer  /  D — Hybrid: manual editor, conversational creation, curated templates and import, followed by configuration review.

Reason presented — Supports beginners and advanced users without requiring a large template catalogue.

#### Q06 How should skill instructions be structured?

**Status: approved.**

Selected answer  /  D — Hybrid editor supporting instructions, structured procedures, prerequisites, examples, constraints and expected outputs.

Reason presented — Skills should be understandable and maintainable, rather than opaque prompt blocks.

#### Q07 What should happen before a skill becomes available?

**Status: approved.**

Selected answer  /  D — Allow drafts, with activation checks for instruction structure, compatibility, dependencies and security concerns, plus a clear review of limitations.

Reason presented — Validation should detect known issues without pretending the instructions have been proven correct in every situation.

Boundary — Validation does not certify correctness or supply tool authority.

#### Q08 How should imported skills be trusted?

**Status: approved.**

Selected answer  /  D — Import as inactive drafts, show origin and requested capabilities, inspect dependencies, and require explicit approval before activation.

Reason presented — Imported content must never become privileged instructions or gain tool permissions automatically.

Boundary — Imported content remains an inactive draft until review and activation.

#### Q09 How should agents acquire skills?

**Status: approved.**

Selected answer  /  C — Wayfinder recommends relevant skills through metadata, with user control over persistent assignments.

Reason presented — Preserves consistency with the earlier Agents-page decision for metadata-backed skill recommendations, not automatic grants.

#### Q10 How should skill versioning work?

**Status: approved.**

Selected answer  /  D — Automatic versions, comparison and restoration, with dependent agents and tasks able to identify the skill version they used.

Reason presented — Makes it possible to understand why agent behavior changes over time and reproduce past work.

#### Q11 What happens when a skill used by several agents is updated?

**Status: approved.**

Selected answer  /  D — Review affected agents and dependencies, identify compatibility changes, and offer controlled adoption without modifying active executions.

Reason presented — A skill update should not silently disrupt a working agent or automation.

Boundary — Changes do not silently alter in-progress execution.

#### Q12 What should happen when a skill is disabled, archived or deleted?

**Status: approved.**

Selected answer  /  D — Provide dependency-aware lifecycle management: disable future selection, archive for possible restoration, and review dependent agents, automations and retained history before permanent deletion.

Reason presented — Preserves the lifecycle and safety rules established across previous pages.

Boundary — Dependency review precedes destructive lifecycle changes.

#### Q13 How should skills be selected when an agent starts a task?

**Status: approved.**

Selected answer  /  D — Combine agent-assigned skills with task-specific metadata recommendations, loading only relevant, compatible and authorized skills.

Reason presented — An agent can have stable specializations while using additional relevant skills for an individual task, within its approved configuration and scope.

Adopted restriction — Only relevant, compatible and authorized skill content may load; no unrestricted access to every installed skill.

#### Q14 What happens when multiple skills contain conflicting instructions?

**Status: approved.**

Selected answer  /  D — Detect incompatible requirements, apply an explicit instruction-priority policy, and request clarification when the conflict cannot be safely resolved.

Reason presented — Combining skills should not create unpredictable behavior or a path for lower-trust instructions to override policy.

Adopted restriction — Lower-trust instructions cannot override high-priority instructions, grants or safety policies; unresolved conflicts block affected steps.

#### Q15 How much skill content should an agent receive?

**Status: approved.**

Selected answer  /  D — Load the relevant instructions and supporting references progressively, subject to context limits, with access checks for each resource.

Reason presented — Makes larger skill libraries practical without flooding an agent context or exposing unrelated private data.

Adopted restriction — Never expose private references from unrelated workspaces or load the whole library indiscriminately.

#### Q16 What happens when a skill's required tool or connection is unavailable?

**Status: approved.**

Selected answer  /  D — Show the missing dependency, block unsupported steps and offer an authorized setup, alternative capability or different skill.

Reason presented — A skill cannot grant permissions or install tools merely by declaring a dependency.

Adopted restriction — No unsupported execution and no silent tool/connector installation or enablement.

#### Q17 Should skills be able to reference other skills?

**Status: approved.**

Selected answer  /  D — Support explicit, version-aware skill dependencies and reusable skill compositions, with cycle detection and compatibility checks.

Reason presented — Enables complex reusable procedures while keeping dependency chains manageable and bounded.

Adopted restriction — No cycles, incompatible versions or uncontrolled recursive loading.

#### Q18 What may a skill package contain?

**Status: approved.**

Selected answer  /  D — Instructions, examples, schemas, reference materials and declared capability dependencies. Executable functionality must go through separately approved tools rather than gaining automatic execution privileges from the skill package.

Reason presented — Rich procedural knowledge must not turn the package into an unrestricted program.

Adopted restriction — Bundled scripts and instructions confer no independent code-execution authority.

#### Q19 How should users customize a globally available skill for one workspace?

**Status: approved.**

Selected answer  /  D — Allow reviewed workspace-specific overrides or copies while preserving the original definition, source relationship and version history.

Reason presented — Mirrors the built-in-agent customization model and protects the global original and private workspace context.

Adopted restriction — Workspace overrides may not silently alter global originals or leak private knowledge.

#### Q20 How should skill quality and improvement feedback work?

**Status: approved.**

Selected answer  /  D — Users can report ineffective or incorrect instructions, inspect relevant task evidence where authorized, and propose versioned improvements without silently rewriting the active skill.

Reason presented — Improvement should be based on reviewable evidence instead of unverified success claims.

Adopted restriction — Feedback cannot silently modify an active skill; changes must be reviewable, validated and versioned.

#### Q21 How should Wayfinder handle unsafe or untrusted instructions inside skills and their references?

**Status: approved.**

Selected answer  /  D — Preserve source provenance, separate references from authoritative instructions, enforce the approved instruction hierarchy and require normal tool-level permissions for consequential actions.

Reason presented — A skill never overrides permissions, agent boundaries or system-level safeguards.

Adopted restriction — External references cannot promote themselves to trusted instructions or bypass enforcement.

#### Q22 How should users attach skills to an agent?

**Status: approved.**

Selected answer  /  D — From Skills or Agent configuration, using a searchable capability picker with compatibility information, selected versions and clear confirmation.

Reason presented — Users should not have to navigate between pages for basic configuration; attachment remains separate from permission grants.

Adopted restriction — Attaching a skill does not grant tools, credentials, connections or file permissions.

#### Q23 What usage information should a skill show?

**Status: approved.**

Selected answer  /  D — Relevant associated agents, dependent skills, automations and authorized usage history, with Activity links and clearly distinguished measured versus unavailable metrics.

Reason presented — Skills should show where instructions were used, while Activity remains the authoritative execution record.

Adopted restriction — Usage screens cannot reveal private tasks, logs or unauthorized workspace data.

#### Q24 How should skills be copied, exported or shared between workspaces?

**Status: approved.**

Selected answer  /  D — Provide dependency-aware copying and portable exports, with previews identifying private references, workspace-specific knowledge, external dependencies and permission requirements. Imported copies require review before activation.

Reason presented — Reusable instructions must not accidentally transfer confidential workspace information or credentials.

Adopted restriction — Exports exclude secrets and private context by default; inaccessible dependencies are not silently transferred.

#### Q25 How should the full Skill Editor be organized?

**Status: approved.**

**Current location:** These editor sections are available within the dedicated skill page’s editing experience. Q38 supersedes any separate-editor navigation implication. Release availability remains governed by Q36.

Selected answer  /  D — Overview, Instructions, References, Dependencies, Usage and Versions, with advanced controls progressively disclosed.

Reason presented — Clear organization without overwhelming ordinary users.

#### Q26 Where should newly created skills belong?

**Status: approved.**

Selected answer  /  C — Workspace-scoped by default, with explicit reviewed promotion to a globally reusable definition.

Reason presented — Matches Agents while preventing accidental sharing of workspace-specific knowledge.

#### Q27 How should unfinished edits be saved?

**Status: approved.**

Selected answer  /  D — Autosave drafts separately from the active version, show save status, provide change comparison and require validation plus explicit activation.

Reason presented — No unfinished instruction should unexpectedly affect an agent already doing work.

Boundary — Draft changes remain separate from the active version.

#### Q28 How should users verify a skill before activation?

**Status: approved.**

Selected answer  /  C — Validate structure and dependencies, show the resolved instructions and prerequisites, and optionally let the user try the skill in an authorized real task.

Reason presented — A preview must not execute hidden actions or pretend to prove a skill works. Real use requires normal permissions; no separate test environment is necessary.

Boundary — Optional real-task checks are authorized work, not hidden simulation.

#### Q29 Can users request a particular skill directly in chat?

**Status: approved.**

Selected answer  /  D — Let users explicitly request a skill; Wayfinder checks availability, compatibility and authorization, then uses it with a suitable agent or explains why it cannot be applied.

Reason presented — Enables direct control without bypassing the agent system.

#### Q30 What happens when a skill is updated while a task is running or queued?

**Status: approved.**

Selected answer  /  B — Pin the selected skill version to the task; running and queued work retain that version unless an explicit supported reconfiguration occurs.

Reason presented — Consistent with agent and automation configuration versioning; current permission revocations still apply immediately.

Boundary — Pinned instructions never bypass current permission revocation.

#### Q31 What happens if a skill becomes unavailable during execution?

**Status: approved.**

Selected answer  /  D — Preserve completed work, identify affected steps, stop actions requiring revoked or unavailable capabilities, and offer safe continuation, authorized substitution or user review.

Reason presented — Prevents both unnecessary task loss and unsafe continuation.

Boundary — Preserve independent completed work while blocking actions without valid capability.

#### Q32 How should applied skills appear in Activity?

**Status: approved.**

Selected answer  /  D — Show the skills actually loaded, their versions, relevant assignments and skipped/blocked capabilities, with appropriate evidence and provenance.

Reason presented — Users should know which skills contributed without seeing hidden reasoning or sensitive internal instructions.

#### Q33 How should external documents referenced by skills be handled?

**Status: approved.**

Selected answer  /  D — Keep references workspace-scoped; use authorized versioned copies where reproducibility is needed, detect changes to linked originals and require review when changes affect an active definition.

Reason presented — Follows the external-file-change review rule established for Artifacts; references cannot silently become shared across workspaces.

Boundary — External-file modifications require review when affecting the definition.

#### Q34 What happens if the same skill is edited in two windows?

**Status: approved.**

Selected answer  /  D — Detect conflicting edits, preserve both drafts where possible, and offer Compare, Merge or Keep Separate without silently overwriting content.

Reason presented — Protects user work while supporting multiple open editor windows.

#### Q35 How should skill origin and trust information appear?

**Status: approved.**

Selected answer  /  D — Show source, version, review status, dependencies and relevant restrictions, clearly separating verified facts from unverified publisher claims.

Reason presented — Being imported or listed in the library must never imply that a skill is safe or independently verified.

Boundary — Publisher claims must not be presented as independently verified facts.

#### Q36 How should the Skills page be delivered across releases?

**Status: approved.**

Selected answer  /  B — V1 includes the skill registry, built-in skills, metadata discovery, inspection, controlled assignment and core management; V2 expands custom authoring, advanced compositions, imports/exports and rich editing.

Reason presented — Matches phased Agents delivery; safety and permission boundaries are mandatory in both releases.

Boundary — Phasing does not phase out mandatory security and permission checks.

### Approved questions 37 to 46 and final clarifications

#### Q37 How should the Skills library be organized?

**Status: approved. Selection: D.**

**Answer:** Pinned, Recent and All Skills, plus filters for category, origin, workspace, compatibility and availability. Skills may belong to multiple categories.

**Design rationale:** Matches the Agents library and supports discovery as the skill collection grows.

#### Q38 What should happen when a skill card is clicked?

**Status: approved. Selection: Custom amendment to D.**

**Answer:** Open a dedicated skill detail page, with navigation between adjacent skills and an Edit action that edits the selected skill within that same page. Show identity, description, origin, version, compatibility, dependencies, associated agents and relevant contextual actions. The dedicated page replaces the earlier popup and separate-editor arrangement.

**Design rationale:** Supports inspection, navigation and editing within one continuous page.

#### Q39 What should the default library scope be?

**Status: approved. Selection: C.**

**Answer:** Show skills available to the active workspace, with an authorized All Workspaces option and clear scope indicators. Browsing another workspace does not activate it or expose private references.

**Design rationale:** Includes authorized global and local skills relevant to the current workspace.

#### Q40 How should skill states be displayed?

**Status: approved. Selection: D.**

**Answer:** Display lifecycle status, dependency availability, pending draft changes and actual usage separately. A skill can be Ready while a required connection is unavailable.

**Design rationale:** Independent indicators describe simultaneous conditions accurately.

#### Q41 How should disabling a reusable skill across workspaces work?

**Status: approved. Selection: Custom.**

**Answer:** Open a workspace selection view containing the current workspace and other workspaces where the skill is available, with a Select All option. Check each selected workspace individually. A workspace where the skill is currently working remains enabled and shows a warning identifying the affected skill and tasks. Provide a Switch to this workspace and open this skill button, plus Activity links for affected tasks. Other eligible selected workspaces can be disabled. Recheck eligibility when applying the action and report successful and blocked selections.

**Design rationale:** The user chooses the affected workspaces while protecting work already using the skill.

#### Q42 What should happen to queued work that needs a skill when it is disabled for its workspace?

**Status: approved. Selection: D.**

**Answer:** Stop new assignments and block affected queued work. Preserve its configuration snapshots and any existing progress for review and recovery. Offer re-enabling the skill or reviewing a compatible replacement, with current authorization checks. Work already using the skill is protected by Q41 and Q47.

**Design rationale:** Queued work remains recoverable without starting through a disabled skill. Pinned versions do not override current disablement or permission revocation.

#### Q43 What happens when an agent carrying a skill is used in another workspace?

**Status: approved. Selection: C.**

**Answer:** Recheck skill availability, versions, dependencies and workspace-specific references. Retain compatible authorized skills and explain unavailable ones.

**Design rationale:** Keeps agent reuse possible without widening skill or data access.

#### Q44 How should automations reference skills?

**Status: approved. Selection: D.**

**Answer:** Preserve explicit version references and execution snapshots. Resolve automatically selected skills at the appropriate assignment point, record the exact version used and recheck authorization.

**Design rationale:** Supports reproducible runs and controlled dynamic skill selection.

#### Q45 How should the Skills page behave when content is missing or unavailable?

**Status: approved. Selection: D.**

**Answer:** Distinguish an empty library, no search results, loading, invalid drafts, blocked capabilities, disconnected references, incompatible versions and unsupported release features. Provide a relevant legitimate recovery action where available; prohibited actions do not offer a bypass.

**Design rationale:** Explains the specific problem and an appropriate next step.

#### Q46 What accessibility and responsive behavior should the Skills interface support?

**Status: approved. Selection: D.**

**Answer:** Support responsive cards, lists, skill detail pages and in-page editing; complete keyboard navigation, focus management, screen-reader descriptions, scalable text, reduced motion and clear indicators understandable without color alone.

**Design rationale:** Covers the complete Skills interaction, including adjacent-skill navigation on the dedicated page.

#### Q47 What counts as a skill currently working?

**Status: approved. Selection: Accepted recommendation without an option letter.**

**Answer:** A started task still using or depending on the skill counts, including tasks paused, waiting for approval or temporarily blocked. This includes use through another skill dependency. Merely queued tasks follow Q42. The disable warning identifies affected tasks, links to Activity and provides the workspace-switch and skill-opening action.

**Design rationale:** Prevents disablement during temporary gaps between execution steps.

#### Q48 Does Select All also affect future workspaces?

**Status: approved. Selection: Accepted recommendation without an option letter.**

**Answer:** Select All covers only the existing workspaces listed in the dialog. Newly created workspaces follow normal skill-availability rules. Any control intended to prevent use in future workspaces must be separate and explicitly labelled; Select All does not imply that behavior.

**Design rationale:** Makes the scope of the batch action visible before it is applied.

### Retained boundaries and cross page consistency

Core rule. A skill supplies procedural knowledge and references. It cannot independently authorize execution. Agents request actions and the trusted Wayfinder tool/permission boundary checks the task, workspace, capability and approvals.

Skills cannot grant themselves filesystem, browser, network, credential or administrative permissions.

Skills cannot execute arbitrary code independently merely because a package contains instructions, scripts or commands.

Skills cannot access private data from unrelated workspaces without an explicitly authorized transfer.

Skills cannot silently install, connect, activate or enable tools and integrations.

Skills cannot override trusted instructions, the agent’s approved scope or system-level rules.

Skills cannot silently rewrite themselves or dependent active configurations without review and versioning.

Skills cannot create unbounded cyclic or recursive dependency chains to evade limits.

Skills cannot claim successful completion when the necessary operation was unsupported, prohibited or unavailable.

Blocked, unsupported and unavailable are different

Prohibited — The action violates a non-overridable policy or permission boundary. No Continue Anyway bypass is offered.

Unsupported — The required operation or tool is not implemented in the current capability catalogue. Explain the limitation and alternatives.

Temporarily unavailable — A supported dependency is disconnected, revoked or offline. Show a legitimate recovery path if one exists.

Cross-page consistency to preserve

Agents: metadata recommends skills; persistent attachment remains under user control. Attaching a skill does not grant its tools.

Workspaces: new definitions are workspace-scoped by default. Browsing another workspace does not activate it or expose private context.

Activity: the authoritative record of loaded skill versions, agent assignments and actual execution evidence.

Automations: explicit skill versions and execution snapshots must remain traceable; no silent privilege expansion during scheduled runs.

Artifacts: changes in linked external documents that affect a skill definition require user review.

Iron Web: preserve the existing three-tier memory architecture. Skill references do not create an unrestricted new memory tier.

### Final precedence and consistency

- Q38 governs detail-page navigation and in-page editing, superseding popup and separate-editor wording in Q2 and Q38’s earlier proposal.
- Q41 and Q47 govern in-use workspaces; Q42 governs affected queued work. Current permission revocations still apply immediately.
- Q48 limits Select All to listed existing workspaces. Selection alone does not establish permanent global disablement.
- Adjacent-skill navigation preserves drafts and respects the current library scope and access.
- When the active workspace changes, the open skill and draft keep their original scope visible; actions recheck their destination and current access.
- Bulk disable rechecks each selected workspace when applied, reports successful and blocked selections, and leaves in-use workspaces enabled.
- Skill updates preserve workspace disablement. Re-enabling rechecks dependencies and permissions.
- Draft autosave remains separate from activation; the existing validation and explicit activation rules apply to in-page editing.
- The approved V1/V2 split remains in effect. A complete target design does not make V2-only authoring features available in V1.

### Coverage audit

The final audit found no unanswered recorded Page 7 decisions or further unresolved product choices within the supplied records and agreed Skills scope. Completeness was assessed by flow and scenario coverage, rather than by matching the number of questions on another page.

- Discovery and library: Q1–Q4, Q35, Q37–Q40.
- Creation, imports and workspace ownership: Q5–Q8, Q18–Q19, Q24, Q26, Q33.
- Drafts, editing, activation and edit conflicts: Q6–Q8, Q25, Q27–Q28, Q34, Q38.
- Selection, attachment, dependencies and task usage: Q9, Q13–Q18, Q21–Q23, Q29, Q32, Q43–Q44.
- Versions, updates and reproducibility: Q10–Q11, Q17, Q30, Q33–Q35, Q44.
- Disablement, archive, deletion and retained history: Q12, Q23, Q31, Q41–Q42, Q47–Q48.
- Failure, recovery and unavailable capabilities: Q14, Q16–Q17, Q28, Q31, Q33–Q34, Q42, Q45.
- Accessibility, window resizing and release scope: Q36, Q38, Q46.
- Permission, provenance and workspace boundaries: Q3, Q8–Q9, Q13–Q24, Q26, Q30–Q35, Q39, Q41–Q48.

Implementation verification remains separate: loading and authorization enforcement, disable/dispatch races, dependency propagation, draft recovery, multiwindow conflicts and actual Windows accessibility must be validated in the application. These are checks of the agreed behavior, not additional unanswered preference questions.

## Page 8 Tools

**Status** Design signed off. All 43 decisions recorded.

Tools is a library of built-in capabilities, supported integrations, and supported MCP registrations. A tool group is the library entry. Its dedicated detail page contains individual callable actions, configuration, and links to Activity.

The Q1–Q35 decisions incorporate the approved V1 scope revisions. A historical option letter identifies the original selection where the approved wording was later revised. The latest wording below governs.

### Tools decisions Q01 to Q30

#### Q01 What should the Tools page primarily provide?

**Approved decision** Revised answer. Historical selection D.

A tool-group library with capability inspection, supported setup/configuration, workspace availability, individual action controls and usage links to Activity. Advanced management expands after the V1 foundation; Tools reuses the existing execution, permission, Connections and Activity systems.

#### Q02 How should the tool library be displayed?

**Approved decision** Revised answer. Historical selection D.

Tool groups appear as cards with an optional compact list. Show name, purpose, source/type, action count, workspace enablement and readable readiness. Use ordinary text search and a small filter set for category, source/type and availability. Pinning is optional; recent-use information comes from Activity.

#### Q03 What should happen when a tool group is selected?

**Approved decision** D.

Open a dedicated detail page with adjacent-group navigation and in-page configuration editing where supported. Individual actions appear inside the group. Use Actions, Settings and Activity sections, with source/overview facts in the header or overview area.

#### Q04 Which tools should appear by default?

**Approved decision** C.

Show tool groups relevant to the active workspace, including unavailable ones with explanations, plus an authorized All Workspaces view. Browsing another workspace neither activates it nor grants access.

#### Q05 How should searching for tools work?

**Approved decision** Revised answer. Historical selection D.

Search names, descriptions, categories and action metadata with visible filters. Natural-language-to-filter interpretation is deferred.

#### Q06 Which sources should tool groups support?

**Approved decision** Revised answer. Historical selection D.

V1 supports built-in capabilities, a defined integration set and explicitly supported MCP registration. Supported transports and authentication methods must be declared. Broader plugin support, custom script/command authoring and automatic dependency installation are outside the V1 foundation. A supported command-based MCP connection is distinct from a general script-authoring platform.

#### Q07 How should users add a tool group?

**Approved decision** Revised answer. Historical selection D.

Use a short guided Add Tool Group flow with a small supported integration list and an advanced Add MCP Server path. Collect name, supported endpoint or command configuration, authentication reference, required settings and workspace scope. Review source, included actions, dependencies and required access. Required installation/account authorization remains explicit; a full marketplace is deferred.

#### Q08 How should configuration work inside a group detail page?

**Approved decision** Revised answer. Historical selection D.

Provide supported configuration fields, expandable advanced JSON where appropriate and validation. Separate provider settings, action arguments and account authentication. Use secure credential references and link account management to Connections. Universal arbitrary-provider form generation and a configuration diff studio are deferred.

#### Q09 How should readiness be checked before use?

**Approved decision** C.

Validate configuration, compatibility and dependencies at group/action level, then check connection, authentication and action discovery. Optional real-operation checks use normal authorized tasks, explaining inputs, destination and possible effects. For command-based servers, a connection check may launch code and remains subject to normal authorization. A successful connection does not certify every action.

#### Q10 Where should users manage workspace availability?

**Approved decision** D.

Manage workspace enablement from the group detail page in Tools. Workspace settings shows relevant status and links to the same scoped control in Tools, following Connections Q11. Show the affected workspace, actions, connection, and effective access. Execution also requires the normal authorization checks.

#### Q11 How much control should users have over individual actions?

**Approved decision** D.

Provide a group-level switch and action-level controls showing workspace restrictions, prerequisites and effective availability. Keep these separate from account permissions and action approvals; enforce their effect at dispatch.

#### Q12 How should agents discover and select tools for a task?

**Approved decision** D.

Combine configured agent capabilities with task-specific metadata matching using existing routing. Load only relevant, compatible and authorized action definitions within the current workspace and approved agent scope.

#### Q13 Should users be able to request a tool action directly?

**Approved decision** D.

Support explicit requests in chat and a contextual Use Action entry point on the group page. Carry the selected action, workspace and supplied inputs into the normal task flow. A suitable agent executes under normal permissions, and Activity records the work.

#### Q14 How should unfinished configuration changes be saved?

**Approved decision** Revised answer. Historical selection D.

Edit supported settings with explicit Save/Cancel, field validation and an unsaved-change warning before navigation would lose work. Keep saved configuration separate from unsaved input. A separate persistent draft, comparison and publishing system is deferred.

#### Q15 What happens when configuration changes while tasks are running or queued?

**Approved decision** Revised answer. Historical selection D.

Record local configuration revisions and secret references in the existing task record. Block disruptive connection edits, restarts or removal while started dependent work relies on them. Queued entries retain recorded revisions and are never silently rewritten; hold affected work for review or supported explicit reconfiguration when the old connection cannot be honored. Current permission revocations apply immediately. Do not promise simultaneous live versions or frozen external services.

#### Q16 What version information should a tool group retain?

**Approved decision** Revised answer. Historical selection D.

Show provider/package version where available and record the applied local configuration revision in task evidence. Keep enough local settings information for truthful traceability. Full per-tool history, comparison/restoration interfaces and external action rollback guarantees are deferred.

#### Q17 How should updates affect workspace configurations and action restrictions?

**Approved decision** Revised answer. Historical selection D.

Refresh discovered actions, show added/removed/changed entries and preserve workspace settings and restrictions. Newly added actions require review before enablement; grant changes remain explicit. Show affected known references for removed or incompatible actions. Keeping an older version is offered only where actually supported and available.

#### Q18 How should disabling a group or action work across workspaces?

**Approved decision** D.

Provide workspace selection with Select All covering listed existing workspaces. Recheck each selection individually; disable eligible selections and block affected queued work. In-use selections remain enabled with warnings and navigation to the affected workspace/group and Activity. Started tasks still using or depending on the group/action count, including paused, approval-waiting and temporarily blocked work. Reuse shared workspace/task state. Actual permission revocation takes effect immediately and is separate from ordinary disablement.

#### Q19 How should archiving, deletion and uninstalling be handled?

**Approved decision** Revised answer. Historical selection D.

V1 offers Disable and Remove for user-managed registrations, with active-use protection and review of known dependent agents, skills, automations, workspaces and tasks. Preserve Activity under its retention settings and leave external service data alone. Defer a separate Tools archive/trash system and generic uninstaller; package removal belongs to its owning provider/installation flow. Built-ins expose only applicable operations.

#### Q20 How should tool status be displayed?

**Approved decision** D.

Use compact separate indications for lifecycle, workspace enablement, connection/dependency state, action availability and pending configuration edits. Link execution summaries to Activity. One unavailable action does not automatically make every action unavailable.

#### Q21 What information should appear for an individual action?

**Approved decision** D.

Show readable purpose, inputs, outputs when supplied, prerequisites, required access, known effects/destinations and limitations, with examples where available. Expand technical definitions/schema when needed. Mark unknown or provider-declared facts honestly.

#### Q22 How should users supply inputs after choosing Use Action?

**Approved decision** Revised answer. Historical selection D.

Prepare a normal task with the action, workspace and supplied inputs, and collect missing values conversationally. Supported high-value integrations may have purpose-built fields and input validation. A universal schema-generated runner with conversational form editing is deferred. Normal review and approval rules remain.

#### Q23 What usage information should a group show?

**Approved decision** Revised answer. Historical selection D.

Show recent authorized calls, last-used information, last error and Activity links, plus known direct assignments where readily available. Reuse existing records. Defer a separate reliability dashboard, ratings and complete dependency analytics.

#### Q24 How should tool failures and uncertain outcomes be presented?

**Approved decision** D.

Distinguish invalid input, denied access, missing dependencies, connection failures, incompatible actions and uncertain external outcomes. Show affected work, preserved progress, relevant recovery actions and Activity links. Reconcile uncertain consequential outcomes before potentially duplicate submissions.

#### Q25 How should automatic retries be configured?

**Approved decision** Revised answer. Historical selection D.

Use shared task/automation execution policy with conservative, bounded safe retries and provider-limit handling. Coordinate retries so nested layers do not multiply attempts. Do not automatically repeat uncertain consequential actions before reconciliation. A separate per-action retry-policy designer is deferred.

#### Q26 How should tools expose Pause, Cancel and Resume?

**Approved decision** B.

Always show the controls in the relevant Activity execution controls, disabling unsupported controls with explanations. Show supported behavior in action details. A cancellation request does not guarantee an external action stopped or was undone.

#### Q27 How should execution location and data destinations be shown?

**Approved decision** C.

Show known execution location, provider, account and relevant destinations in action details. Distinguish local process location from external destinations reached by its actions; identify unknown information.

#### Q28 How should groups be copied, exported or imported?

**Approved decision** C.

Support reviewed workspace configuration copying and portable configuration exports, with a small supported import/export format as approved in the revision. Export only known supported fields/metadata and omit secret values. Arbitrary JSON, URLs, command arguments and environment values may conceal credentials; omit unrecognized/sensitive fields and explain manual review. Resolve credential references and authorization in the destination. Do not transfer grants, executables or installed dependencies.

#### Q29 What origin and trust information should tool groups display?

**Approved decision** D.

Show source, publisher, installation method, available version/integrity information, review status and relevant restrictions. Separate verified facts, publisher declarations and unknowns. A successful connection or attractive listing is not proof of safety; no new universal certification programme is implied.

#### Q30 How should Tools capabilities be divided between V1 and V2?

**Approved decision** B.

V1 provides built-in groups, a defined supported integration/MCP set, inspection, workspace/action controls, configuration, validation and Activity integration. V2 expands custom script/command registration, plugin support, advanced authoring and richer portability/management. Security, credential protection, truthful status and required recovery apply in every release.

### Tools decisions Q31 to Q35

#### Q31 Which section should open first on a tool group detail page?

**Approved decision** B.

Actions, with a compact group summary above the list.

**Reason:** Actions are the main reason to inspect a group. Settings remains one click away, and groups needing setup show a clear configuration prompt.

#### Q32 How should a group with many actions be browsed?

**Approved decision** C.

A searchable compact action list with inline expansion for details; load more entries when necessary.

**Reason:** It keeps large groups usable without adding a separate action-management application.

#### Q33 How should Tools adapt to narrow windows and keyboard use?

**Approved decision** B.

Reduce card columns, stack settings fields and keep keyboard navigation, visible focus, screen-reader labels and standard Windows accessibility support.

**Reason:** One adaptive interface covers ordinary desktop sizes and accessible interaction without a second layout system. Existing accessibility requirements continue to apply.

#### Q34 What happens if the same configuration is edited in two windows?

**Approved decision** C.

Detect the changed saved revision, preserve the unsaved input and offer Reload plus Copy Changes so the user can reapply them.

**Reason:** A revision check prevents silent overwriting while avoiding a full merge editor. The second save stays blocked until the conflict is resolved.

#### Q35 What should empty, loading and connection-failure views show?

**Approved decision** B.

Separate No Groups, No Results, Loading and Could Not Load states, with relevant Add, Clear Filters, Retry or Reconnect actions; keep unaffected groups usable.

**Reason:** A few clear states explain what happened and how to proceed without requiring recommendation or diagnostic systems.

### Tools decisions Q36 to Q43

#### Q36 What happens if you switch workspaces while viewing a tool group?

**Approved decision** C — Keep open details scoped to the original workspace

When the active workspace changes, keep the open tool group's original workspace visible. Offer an explicit switch and preserve unsaved input or warn before it would be lost. Start a task only after the intended workspace is active. Merely browsing a different workspace does not activate it.

#### Q37 What should the library show when you return from a tool group?

**Approved decision** A — Restore the library view and provide shortcuts

On return, restore search, filters, card or list layout, and scroll position as far as current access allows. Include a compact Recently Viewed section and an All Tools shortcut that clears filters within the current authorized library scope. A and its wording refer to the follow-up options that combined the original B, D, and C choices.

#### Q38 Which actions should be enabled when you add a tool group?

**Approved decision** B — Choose actions during setup

Show discovered actions for review. Let the user select individual actions or use Select All. Leave unselected actions disabled. The normal authorization and approval rules apply when an action runs.

#### Q39 When should Wayfinder refresh the action list from a connected server?

**Approved decision** B — Refresh actions on connection and reconnection

Refresh the server's action list on connection or reconnection and offer a manual Refresh Actions button. Use change notifications when supported. Apply Q17 and Q41 when the refresh detects added, changed or removed actions.

#### Q40 How much scheduled startup should local MCP servers get?

**Approved decision** B — Start on demand in V1 and add optional schedules in V2

Start a supported local MCP server on first authorized use and reuse the connection where appropriate. Authorized setup checks can also start it for discovery under Q09. V2 adds optional per-server scheduled startup to prepare the connection, subject to background settings and current authorization.

#### Q41 What happens when a server changes an action you already enabled?

**Approved decision** C — Require review for every changed action

Pause use of each changed action until the update is reviewed, including wording-only changes. Keep unaffected actions available. Preserve workspace restrictions and apply Q17 to newly added or removed actions. Work that would use the changed action must wait before dispatching it. Calls already sent retain their recorded outcome and existing recovery rules.

#### Q42 What if setup can save the connection settings but cannot load the action list?

**Approved decision** B — Save valid setup settings while discovery is blocked

Save valid connection settings as Setup incomplete if the action list cannot load. Offer Retry and the relevant recovery action. When discovery succeeds, resume setup at the Q38 action selection step. Actions stay unavailable until reviewed and selected.

#### Q43 If several workspaces use a changed action, where should approval apply?

**Approved decision** C — Review once and select the affected workspaces

Review the action change once, then select which affected workspaces to approve. Select All covers the eligible workspaces listed at the time of review. Workspaces outside that selection keep the changed action paused until approved. Approval clears the review requirement for the selected workspaces, subject to current workspace and action enablement, permissions, and any normal task approvals.

### Tools design review

- Library and navigation. Discover authorized tool groups and actions, keep the original scope visible when a workspace changes, and restore library state on return.
- Setup and discovery. Save valid settings when discovery fails, resume at action selection when discovery succeeds, and refresh the action list on connection, reconnection, or request.
- Updates. Require review for every changed action, including wording changes. Apply approval to the workspaces selected and keep unrelated actions usable.
- Execution and recovery. Use the shared task flow for permission checks, approvals, Activity and recovery. Preserve configuration references and protect active work during disruptive edits or removal. Reconcile uncertain external outcomes before retrying consequential actions.
- Release scope. V1 supports approved built-ins, integrations and MCP setup with on-demand local startup. Optional per-server startup scheduling belongs to V2.

No unanswered Tools design choices were found in the supplied records and the follow-up review. Implementation and runtime verification are still pending.

## Page 9 Connections

**Status** All 32 decisions recorded. Page sign-off is pending.

Connections has two sections, Connections and Tool Dependencies, that use the same records. It provides one place to manage accounts and tool account assignments.

### Connections decisions round 1

#### Q01 What should the Connections page let you manage?

**Approved decision** C with amendment — Connections and Tool Dependencies

Use two sections under Connections. **Connections** manages connected applications and accounts, reconnect and disconnect, provider permissions, and workspace access. **Tool Dependencies** shows which tools depend on each connection and how those dependencies affect availability. Both use the same underlying connection, dependency, permission, and Activity records.

#### Q02 How should the Connections library look?

**Approved decision** C — Group the library by service

Show cards grouped by service with its accounts visible, plus search and a compact list view.

#### Q03 What should open when you select an account?

**Approved decision** C with amendment — Make account controls central

Use a dedicated account detail page for status, permissions, workspace access, linked tools, and relevant Activity links. Connections is the place to manage connected applications, accounts, and their access. Other pages show relevant status and direct links into Connections. Q11 governs the placement of tool and assignment controls.

#### Q04 Which connections should the library show first?

**Approved decision** C — Start with the active workspace

Show connections relevant to the active workspace, including those needing attention, with an authorized All Workspaces view. Browsing another workspace leaves the active workspace in place.

#### Q05 How should Add Connection work?

**Approved decision** B — Guide setup from service choice through workspace confirmation

Pick a supported service, review the access needed, sign in or supply a key through secure setup, then confirm the account and the workspace access.

#### Q06 Where should a new connection be available?

**Approved decision** B — Start in the active workspace

New connections are available to the active workspace by default after confirmation. The user can explicitly share a connection with selected workspaces.

#### Q07 If two accounts for the same service are available, which should a task use?

**Approved decision** C — Honor explicit account choices and workspace defaults

Use the account named in a new task when it resolves unambiguously. Otherwise check the tool assignment under Q21, then the user's workspace default for the service. Ask when the choice is unclear. Show the selected account before any action requiring approval. See the working rules below for deterministic selection and recovery.

#### Q08 What should happen if a task needs more access from the provider?

**Approved decision** B with amendment — Stop the flow when extra access is declined

Pause the affected step, show the exact extra access and its purpose, and offer the provider consent flow. If the user declines, stop that flow, retain completed work, and record the outcome in Activity. Move on to a different existing task if one is eligible to run under the normal queue rules. If the queue has no eligible task, return control to the user. The stopped flow does not automatically try another account or request the same access again.

#### Q09 How should Connections show account health?

**Approved decision** B — Show connection health and workspace access separately

Use specific states and corresponding recovery actions. Examples include Sign-in expired, Service unreachable, and Workspace access disabled.

#### Q10 When should Wayfinder check whether a connection works?

**Approved decision** B — Check during setup, reconnect, and use

Validate after setup and reconnect, provide a manual Check Connection action, and verify the account and current access when a task uses it. A connection check verifies identity and access using supported checks without performing a task action.

### Q7 Account Selection Logic

These working rules combine Q7, Q12, Q21, and Q22.

1. **Establish the request.** Use the task's workspace, required service, and account role. Look up connection references visible to that workspace and compatible with the action. Resolve any account named by the user against stable connection IDs. Display names are for recognition and can be ambiguous.
2. **Honor an explicit choice.** If the task or saved automation run already has an account bound to this role, keep that binding. If the user names a different account, route the change through the shared task review flow. For an unbound task, use the account the user selected if it is authorized and compatible. If the name is ambiguous, ask the user to choose from permitted matches. If the selected or bound account is unusable, explain why and ask for recovery or an explicit replacement.
3. **Check the tool assignment.** For a new task with no explicit account, use the account assigned to the tool in that workspace. If the assignment exists but the account is unavailable or insufficient for the action, explain why and ask before changing accounts. Apply Q8 if extra provider access is needed.
4. **Check the workspace default.** If no tool assignment applies, use the user-set default for the service in the task's workspace. If that default is unavailable or cannot perform the requested action, show the reason and ask whether to restore access or choose another account. Keep the existing default until the user changes it.
5. **Resolve a task with no account preference.** If exactly one suitable account is available, use it and show the resolved account in context. If several are suitable, ask the user to choose. If none are suitable, show the specific setup or access problem and provide the relevant Connections link. A background run that needs a choice waits for user input in Activity.
6. **Bind and verify.** Record the stable account reference for the task or account role. Show the service, account, and destination where relevant in any action approval. Recheck the bound account, current workspace access, required provider permissions, and approval at dispatch. Preserve the binding across steps, retries, and resume. When extra access is declined, apply Q8.

| Example | Expected behavior |
|---|---|
| The user names their personal account on a new task and the tool is assigned to their work account | Use the personal account if it is authorized and compatible. |
| The user names no account and the tool assignment differs from the workspace default | Use the tool's assigned account. |
| The tool's assigned account expired and the workspace default is ready | Explain the expired assignment and ask before changing accounts. |
| The user names no account, the tool has no assignment, and the workspace has a usable default | Use the workspace default. |
| Two compatible accounts are available and there is no assignment or default | Ask the user which account to use. |
| Exactly one suitable account is available and there is no assignment or default | Use it and show the resolved account. |
| The default expired and a second account is ready | Explain the expired default and ask before changing accounts. |
| A queued task already has an account when someone edits the tool assignment | Keep the queued task's recorded account. Offer explicit review for a change. |
| Workspace access is revoked after a previous step used the account | Block the next affected action. Preserve completed work and the recorded account reference. |

### Connections decisions round 2

#### Q11 Which controls should move to Connections?

**Approved decision** B — Manage account assignments in Connections

Connections owns connected accounts, provider permissions, workspace access, and tool-to-account assignments. Tools owns tool setup and group and action enablement. Other pages show relevant status and deep-link to the owning control. Tools Q10's workspace-settings entry links to the scoped Tools control.

#### Q12 If there is no account preference and only one suitable account, should Wayfinder use it?

**Approved decision** B — Use the sole suitable account when there is no preference

When no applicable explicit choice, binding, or default exists and exactly one suitable account is available, use it and show which account was selected. Normal action approvals still apply.

#### Q13 What should the Tool Dependencies section show first?

**Approved decision** C — Browse tool dependencies by tool

Show a tool-first list with the account, workspace, and readiness. Filter by account to see the tools that depend on it. Apply workspace visibility rules.

#### Q14 What if reconnect signs in to a different account?

**Approved decision** B — Keep the original connection when reconnect returns a different account

Identify the mismatch and offer Try Again or Add as Separate Connection. Existing tool and task assignments stay with the original connection. Separate setup follows Q5 and Q6.

#### Q15 What should you see before removing an account's access from one workspace?

**Approved decision** B — Preview the impact before removing workspace access

Show affected tools, automations, and tasks for the named account and workspace, then ask for confirmation. At confirmation, revoke access for subsequent actions in that workspace. Access in other workspaces stays as configured. Completed and already-dispatched actions follow the existing Activity and recovery rules.

#### Q16 How should Disconnect and Remove work across all workspaces?

**Approved decision** B — Offer Disconnect and Remove

Disconnect stops Wayfinder access across workspaces and keeps the saved entry for reconnecting. Remove also removes the saved entry after reviewing affected assignments. Preserve prior Activity under its retention rules. Q23 governs provider-side grants.

#### Q17 After reconnecting an expired account, what should happen to blocked work?

**Approved decision** B — Offer explicit Resume after reauthenticating an expired account

Offer Resume from the reconnect result and link to affected tasks. Verify the same account and current access before resuming. Apply the shared recovery rules to already-dispatched actions and uncertain outcomes.

#### Q18 How should users replace an outdated API key?

**Approved decision** B — Validate replacement API keys before switching

Enter the replacement in secure setup. Validate it, then switch when existing in-use protections allow. A failed validation leaves the saved connection as it was.

#### Q19 What if Add Connection finds that the same provider account is already saved?

**Approved decision** B — Reuse a verified existing connection

When setup finds the same verified provider account already saved, show that entry and offer to use, reconnect, or share it with the selected workspace, subject to access.

#### Q20 Which connection changes should appear in Activity?

**Approved decision** B — Record significant connection changes in Activity

Record setup, reconnect, permission and workspace access changes, disconnect, and removal. Include the account, affected scope, and result with credentials redacted. Routine checks remain available through connection status.

### Connections decisions round 3

#### Q21 How should a tool's saved account assignment affect a new task?

**Approved decision** B — Use a tool assignment as its default account

For a new task, an explicit eligible account choice takes precedence over the tool assignment. The tool assignment takes precedence over the workspace default. If the assigned account is unavailable, ask before using another one.

#### Q22 What happens to existing tasks when you change a tool's account assignment?

**Approved decision** B — Apply assignment changes to future tasks

Preserve account bindings for running and queued tasks. If an existing bound task needs a different account, use explicit review. Updating an assignment leaves current permission revocations in effect.

#### Q23 Should Disconnect also revoke Wayfinder's access at the provider?

**Approved decision** B — Offer provider-side revocation when disconnecting

Stop local access immediately once Disconnect is confirmed. Offer provider-side revocation in the same flow where supported. Show the local and provider-side outcomes separately, including when the provider outcome is unknown.

#### Q24 What workspace access should return after reconnecting a deliberately disconnected account?

**Approved decision** B — Restore selected workspace access after a deliberate disconnect

Once reconnect verifies the same account, show the previous workspace assignments and ask which to restore. Recheck current eligibility for each selected workspace. Expired sign-in follows Q17.

#### Q25 When should Wayfinder notify you that a connection needs attention?

**Approved decision** B — Notify when current or scheduled work is affected

Show Needs Attention in Activity when connection access affects current or scheduled work. Send Windows notifications when enabled. Link to the affected task or account recovery.

#### Q26 What if Wayfinder can validate a replacement credential but cannot verify that it belongs to the same account?

**Approved decision** B — Keep the existing account when identity cannot be verified

Keep the existing connection and task bindings when a replacement credential can be validated but the account match cannot be verified. Offer separate setup where supported, show which identity details are unavailable, and require review before use. Existing identity requirements for actions still apply.

#### Q27 Where should you set the default account for a workspace?

**Approved decision** B — Set workspace defaults in the service account list

In Connections, show the selected workspace and its current default on the service's accounts list. Let the user change or clear it there.

#### Q28 If a provider grants broad access, how should Wayfinder limit what each workspace can do?

**Approved decision** A — Use existing workspace and action controls

Show provider permissions separately from effective workspace access. Enforce the existing workspace grants and tool-action controls when an action is requested.

### Connections decisions round 4

#### Q29 Where should a tool send you when it needs an account?

**Approved decision** B — Open scoped connection setup or recovery from Tools

Open the relevant setup or recovery screen in Connections, with the tool, service, and workspace selected. Offer a return link to the originating tool. Account changes follow the normal confirmation and access rules in Connections.

#### Q30 What happens when a provider removes only some permissions?

**Approved decision** B — Block only actions that lose provider access

When some provider permissions are removed, block affected actions and show what changed. Actions whose required permissions can still be confirmed remain available, subject to each action's existing workspace and approval checks.

#### Q31 If a service has both an API connection and a browser session, what should Connections show?

**Approved decision** B — Link to relevant Browser Sessions

Show the API connection and, where relevant and authorized, a read-only link to Browser Sessions. Label the records separately. The API connection and browser session have separate identities, access checks, and health states.

#### Q32 What connection setup should ship in V1?

**Approved decision** B — Ship a small, verified service catalog in V1

V1 provides a small, verified service catalog with guided provider sign-in and secure API-key setup where supported. Expand the catalog after V1. The specific services and their supported sign-in methods still require verification.

### Connections design review

| Flow | Governing decisions and expected behavior |
|---|---|
| Add and target a workspace | Q4–Q6, Q10, Q19. Review provider access, confirm identity and target workspace, validate the connection, and reuse an existing verified account when appropriate. |
| Assign and use an account | Q7, Q11–Q13, Q21–Q22, Q27, Q29. Manage the assignment in Connections, honor account precedence, preserve recorded task bindings, and link from Tools to the scoped control. |
| Handle lost, missing, or declined access | Q8–Q10, Q15, Q25, Q28, Q30. Recheck access before dispatch, keep confirmed permitted actions available, and stop the flow if the user declines extra access. |
| Reconnect and replace credentials | Q14, Q17–Q18, Q24, Q26. Keep existing bindings when identity differs or cannot be confirmed, distinguish expired sign-in from deliberate disconnect, and use the shared recovery rules before resuming. |
| Disconnect and remove | Q16, Q20, Q23. Stop local access, report provider revocation separately when requested and supported, and preserve redacted prior Activity within retention rules. |
| Keep API and browser access independent | Q31. Link to authorized session records while checking API and browser access independently. |
| Set release scope | Q32. Start with a verified service catalog and supported setup methods. |

All recorded design choices are answered. Connector verification and runtime testing are implementation work.

## Page 10 Browser Sessions

**Status** Design signed off on 2 December 2026. All 155 decisions recorded.

Browser Sessions manages saved browser profiles that Wayfinder can use for web tasks in an authorized workspace. A session can retain site sign-ins between tasks. Page 9 keeps API connections and browser sessions independent, with their own identity, access checks, and health. The existing browser workflow uses a visible handoff for sign-in, MFA, and CAPTCHA, requires explicit approval for consequential submissions, and reconciles uncertain outcomes before retrying. Activity holds the execution record. [Connections](#page-9-connections)

The [design audit and implementation handoff](#design-audit-and-implementation-handoff) explains how the decisions work together and lists the launch checks.

### Round 1 Library and setup

#### Q01 What should the Browser Sessions page let you manage?

- **A.** A list of open browser windows and tabs.
- **B.** Saved sessions with basic open, rename, and remove controls.
- **C.** Saved sessions, their workspace and sign-in status where known, and controls to open or recover a session. Link to related work in Activity.
- **D.** A full browser manager with tab history, bookmarks, downloads, and profile settings.

**Approved C.** It covers what users need for browser tasks and keeps setup and recovery in one place.

#### Q02 How should the session library be displayed?

- **A.** Cards only.
- **B.** A compact list only.
- **C.** Cards with an optional compact list. Show the session name, workspace, readiness, and last use. Default to the active workspace and offer an authorized All Workspaces view.
- **D.** Group sessions by the websites signed into within each one.

**Approved C.** A session can contain sign-ins to several sites. The workspace and session name give it a stable place in the library.

#### Q03 What should happen when you select a session?

- **A.** Open its browser window immediately.
- **B.** Expand a brief summary in the library.
- **C.** Open a dedicated detail page with the session's workspace, readiness, sign-in information where known, an Open Browser button, and relevant Activity links.
- **D.** Open the browser and the detail page side by side.

**Approved C.** You can check the workspace and session state before deciding to open a browser window.

#### Q04 How should saved browser sessions be scoped?

- **A.** Use one shared session across all workspaces.
- **B.** Give each workspace one saved session.
- **C.** Allow multiple named sessions in each workspace, each with its own browser storage.
- **D.** Create a shared session pool and let the user grant selected workspaces access to each session.

**Approved C.** A workspace can keep separate work and personal sign-ins where needed. The session's owning workspace gives each task a clear access boundary.

#### Q05 How should users create a session and sign in?

- **A.** Create an unnamed session and open the browser immediately.
- **B.** Name the session, confirm its workspace, and open a visible browser for manual sign-in now or later.
- **C.** Start from a website template with its own guided setup.
- **D.** Create sessions only when a task requests one.

**Approved B.** A short setup works across sites and lets you prepare a session before a task needs it. You complete sign-in, MFA, or CAPTCHA directly in the browser.

### Round 2 Task use and sign-in recovery

#### Q06 How should a new task choose a saved browser session?

- **A.** Ask the user to choose every time.
- **B.** Honor an explicit session choice if eligible. Otherwise, use the sole suitable session in the task's workspace and show its name. Ask if several qualify, and offer setup or recovery if none qualify.
- **C.** Let the user set a default session for each website in the workspace.
- **D.** Use the most recently used eligible session in the workspace.

**Approved B.** Eligibility includes any account the task specifies. If an explicitly chosen session is unavailable, show why it needs attention and ask before changing it.

#### Q07 What should happen to the selected session after a task starts?

- **A.** Choose a session again before each browser step.
- **B.** Keep the selected session through pauses and retries. If it becomes unusable, end the affected browser work and offer to start a new task.
- **C.** Keep the selected session through pauses and retries. If a replacement is needed, pause the affected step and let the user review the change before continuing.
- **D.** Keep the selected session until it fails, then automatically use another eligible session.

**Approved C.** The task keeps a stable browser context and preserves completed work. Recheck the replacement session's workspace, site account where relevant, and any approvals affected by the change.

#### Q08 What if two tasks need to act in the same browser session?

- **A.** Let both act at once in separate tabs.
- **B.** Give one task control of the session at a time and show the other as waiting in Activity. Tasks using separate sessions follow normal scheduling.
- **C.** Run only one browser task per workspace at a time.
- **D.** Ask the user which task should proceed each time there is a conflict.

**Approved B.** Tabs can share sign-in state. Queueing within the session prevents competing actions while allowing work in separate sessions to continue.

#### Q09 How should a task hand over the browser for sign-in, MFA, or CAPTCHA?

- **A.** Leave a message in the task and have the user find the session in the library.
- **B.** Send the user to the session's detail page, where they can open the browser.
- **C.** Pause the affected step and show an **Open Browser** link in the task and Activity. Open the relevant tab, let the user finish there, then offer **Resume** with a readiness check.
- **D.** Show a dedicated handoff dialog with the session name, site, and buttons to open the browser and resume.

**Approved C.** The user can get straight to the right tab and return to the same task. During the handoff, the user controls the session. Resume rechecks the site and expected account where required.

#### Q10 What if signing in again opens a different account on the site?

- **A.** Continue under the account currently signed in.
- **B.** Ask the user to restore the original account before continuing.
- **C.** Pause the affected step. Offer to restore the original account or explicitly review continuing under the new account, if the task allows it.
- **D.** Start a separate task for the new account and leave the original task paused.

**Approved C.** The browser profile can stay the same while the site account changes. Show the mismatch and recheck applicable approvals before continuing. If the required account cannot be verified, keep the affected step paused.

### Round 3 Session status and lifecycle

#### Q11 When should Wayfinder check whether a session is signed in to a site?

- **A.** Check only when a task needs the site.
- **B.** Check when a task needs the site or resumes after sign-in. Offer **Check Sign-in** for a selected site where supported.
- **C.** Check every known site when you open the session detail page.
- **D.** Check known sites on a background schedule.

**Approved B.** Show the site’s last verified state and when it was verified. Mark it **Unknown** when Wayfinder cannot reliably verify it. A session can be signed in to one site and signed out of another.

#### Q12 What should Close Browser do when a task is using the session?

- **A.** Close immediately and mark the task interrupted.
- **B.** Show the affected task and offer **Keep Open** or **View in Activity**. Allow closing once the task releases the browser.
- **C.** Hide the browser window and let the task continue.
- **D.** Ask whether to cancel the task and close the window in one step.

**Approved B.** Activity already shows the task and its available controls. Closing an idle browser keeps the saved session and its site data for later use.

#### Q13 What if a browser window closes unexpectedly during a task?

- **A.** Reopen the session and resume automatically when the interrupted step is safe to repeat.
- **B.** Stop the browser work and require a new task.
- **C.** Mark the affected step interrupted in Activity. Preserve completed work and offer to reopen the same session and resume after the relevant checks.
- **D.** Offer to continue the task in a fresh session after review.

**Approved C.** The task can recover its saved session. Check the result of any consequential submission with an uncertain outcome before retrying it.

#### Q14 How should you sign out of one website in a saved session?

- **A.** Open the site and use its sign-out control.
- **B.** Open the site for sign-out and offer a separate **Clear Site Data** action for the selected site where supported.
- **C.** Offer a full session data reset from the session detail page.
- **D.** Add Wayfinder-managed sign-out buttons for a list of supported sites.

**Approved B.** You can sign out through the site or clear its data in the saved browser session. Show which site data will be cleared and warn if related sign-ins may be affected. Wait for any task using the session to release it before clearing data.

#### Q15 How should you remove a saved browser session?

- **A.** Remove it with a standard confirmation once it is idle.
- **B.** Schedule removal for when the session is idle.
- **C.** Review the saved sign-ins and local browser data to be removed, along with known affected tasks. Require confirmation and wait for in-use work to release the session.
- **D.** Archive it and keep its browser data for later restoration.

**Approved C.** The review shows what you will lose before the data is deleted. Use the dependency list in Q92 to show affected automations as well as tasks. Affected queued tasks wait for recovery or a reviewed replacement. Automations keep their configuration and history and follow their bound-session recovery under Q19. Past Activity follows its retention rules.

### Round 4 Session access and scheduled work

#### Q16 What should a browser task use when it needs no saved sign-in?

- **A.** Use an eligible saved session in the workspace.
- **B.** Use a temporary session created for that task. Clear its browser data when the task finishes or is canceled.
- **C.** Ask you to choose between a saved and temporary session each time.
- **D.** Keep one persistent guest session per workspace for these tasks.

**Approved B.** Public work gets a clean browser context. If the task later needs a sign-in, pause and offer a reviewed switch to a saved session. Keep outputs deliberately saved as Artifacts under their usual rules.

#### Q17 How should you control whether agents can use a saved session?

- **A.** Make every saved session eligible for agents in its workspace.
- **B.** Add an **Allow Agent Use** setting on each session. Show it during setup, start with it off, and allow manual browsing in either state.
- **C.** Ask for session access at the start of every task.
- **D.** Require you to assign each saved session to specific agents.

**Approved B.** You can keep a session for your own browsing or make it available to tasks. Turning the setting off blocks the next agent action in that session and shows affected work in Activity. An action already sent follows the existing recovery rules. Normal task approvals still apply when the setting is on.

#### Q18 What should happen to an open browser window when you switch workspaces?

- **A.** Close idle browser windows from the previous workspace.
- **B.** Keep the window open with its original session and workspace clearly shown. Offer a way to switch back before starting new work with it.
- **C.** Hide previous workspace windows and restore them when you return.
- **D.** Ask what to do with open browser windows each time you switch.

**Approved B.** You can finish what you were viewing without confusing it with the newly active workspace. Existing tasks continue in their original workspace while their access remains valid.

#### Q19 How should a scheduled automation choose a saved session for a site that requires sign-in?

- **A.** Choose an eligible session at the start of each run using Q6.
- **B.** Select a specific saved session when configuring the automation. Each run checks that session and the required site account where applicable.
- **C.** Wait for you to choose a session at the start of each run.
- **D.** Offer signed-in browser sessions only for manually started tasks in V1.

**Approved B.** Where scheduled browser tasks are supported, you can see which session the automation will use before it runs. If that session is unavailable, hold the affected work for recovery or a reviewed replacement. Editing the automation's session selection applies to future runs under the existing configuration rules.

#### Q20 What should happen if several scheduled runs need the same unresolved sign-in?

- **A.** Show a separate sign-in alert for each affected run.
- **B.** Show one **Needs Attention** item for the automation and session, with links to all affected runs. Apply existing queue and expiration rules.
- **C.** Skip later runs until sign-in is restored and show the skipped runs in Activity.
- **D.** Pause future triggers for the entire automation until you repair the session and re-enable it.

**Approved B.** One alert shows the shared problem and the runs it affects. After you sign in, use the existing Resume flow for eligible runs and recheck their requirements before dispatch.

### Round 5 Site details and browser evidence

#### Q21 Which websites should appear on a session's detail page?

- **A.** Show only the website currently open.
- **B.** Show sites you add and sites used by Wayfinder tasks in this session. Include the account label where verified and the last verified sign-in state.
- **C.** Show only websites you add yourself.
- **D.** Show every site visited in the session, including manual browsing.

**Approved B.** The list helps you choose or recover a session for a task. Each entry can show its verification time and the Check Sign-in action where supported.

#### Q22 What should Activity record for browser work?

- **A.** Record the task's final result and any error.
- **B.** Record the session, workspace, relevant site, meaningful actions, handoffs, approvals, and outcomes. Link relevant saved outputs.
- **C.** Keep a detailed timeline of individual browser interactions, such as clicks and navigation.
- **D.** Record approvals and failures only.

**Approved B.** The log should help you see what happened and recover the task. Use site names or redacted locations, and keep credentials, cookies, and sign-in codes out of records.

#### Q23 When should a browser task save screenshots or page excerpts?

- **A.** Save a screenshot at every major step.
- **B.** Save relevant evidence when the task calls for it or you request it, following normal workspace and Artifact rules.
- **C.** Save evidence only after a failure.
- **D.** Let the user capture all screenshots and excerpts manually.

**Approved B.** Save the part that supports the result and redact sensitive details where needed. Suspend automatic capture during sign-in, MFA, and CAPTCHA handoffs.

#### Q24 Where should a browser task put the files it downloads?

- **A.** Use the Windows Downloads folder.
- **B.** Stage downloads in the task's workspace and publish usable outputs through Artifacts under the existing rules. Use the normal review flow for other destinations.
- **C.** Ask you to choose a destination for every download.
- **D.** Keep files with the browser session until you move them.

**Approved B.** Downloaded task outputs are easy to find in their workspace and survive the end of a temporary session once saved as Artifacts. Opening or running a downloaded file is a separate action with its own checks.

#### Q25 How should a browser task choose files to upload?

- **A.** Let the user attach files manually in the browser.
- **B.** Let the task select eligible workspace files or Artifacts. Show the exact files, site, account and destination where known, and use the existing approval flow before transferring them.
- **C.** Let the task select only its own Artifacts. Ask the user to attach other files manually.
- **D.** Require a file picker for every upload.

**Approved B.** You can review what leaves the workspace and where it goes. If selecting a file starts the upload, show the review before selecting it. Any later consequential submission follows the existing approval rules.

### Round 6 Browser visibility and submission recovery

#### Q26 When should an agent's browser window come to the foreground?

- **A.** Bring it forward whenever a browser task begins.
- **B.** Run routine browser steps without taking window focus where supported. Show progress and **Open Browser** in the task and Activity. Bring the browser forward when the user opens it, including during a handoff.
- **C.** Ask at the start of each task whether to bring the browser forward.
- **D.** Let each workspace set a preference for when its browser windows come forward.

**Approved B.** Routine steps can run while you work elsewhere, and you can open the relevant tab whenever you need it. The existing handoff gives you control for sign-in, MFA, or CAPTCHA.

#### Q27 What should you see before approving a consequential website submission?

- **A.** The action name and website.
- **B.** A preview of the action, website, account when applicable, and what will be sent or changed. Show recipients, destination, attachments, or cost where relevant.
- **C.** The browser tab itself, with the user reviewing the form there before approving in the task.
- **D.** A screenshot of the submission page with a short summary.

**Approved B.** The preview gives you the details that determine the effect of the action, such as the recipient of a message or the total of an order. Use the existing task approval flow. If a detail needed for approval is uncertain, pause for review.

#### Q28 What if the submission changes after you approve it?

- **A.** Ask for approval again after every page reload.
- **B.** Check the reviewed details just before submission. If something consequential changed or the details cannot be verified, pause and request fresh approval once they are clear.
- **C.** Hand the submission over to the user when a change is detected.
- **D.** End the affected step and require a new task for the changed submission.

**Approved B.** Approval covers the reviewed action and details. If the recipient, account, amount, attachment, or submitted content changes, the user sees what changed before deciding again. A reload can proceed once the same details are verified.

#### Q29 What if a changed page prevents the agent from identifying the expected control?

- **A.** Pause as soon as the control differs from what the task expected.
- **B.** Inspect the current page to look for the same control. If the agent cannot verify it, pause and offer **Open Browser** with the reason.
- **C.** Ask the user to identify the control in the browser before any further attempts.
- **D.** End the affected step and report the page change in Activity.

**Approved B.** The task can handle a routine layout change when the intended action is still clear. A pause gives the user control when the target is uncertain. Any consequential action still requires its usual approval.

#### Q30 What should Activity offer when a website never confirms a submission?

- **A.** Mark the outcome uncertain and ask the user to check the site.
- **B.** Mark the outcome uncertain and offer a read-only check for a receipt or status where supported, plus a manual check in the browser. Show the verified result or keep the item in **Needs Attention**.
- **C.** Hand the browser over immediately for manual verification in every case.
- **D.** End the affected step with an uncertain outcome and keep its record in Activity.

**Approved B.** A receipt or status can establish whether the site received the submission. If it went through, record the result. Offer a reviewed retry when the checks establish that the submission did not go through. Keep uncertain outcomes waiting for resolution.

### Round 7 Manual control and session recovery

#### Q31 How should you take control while the agent is using the browser?

- **A.** Pause and hand over control whenever you open the browser window.
- **B.** Offer **Take Control** from the task. Pause at a safe point, show when the browser is yours to use, and return control to the agent when you choose **Resume**.
- **C.** Allow manual control only when the task requests a handoff or finishes.
- **D.** Ask you to stop the browser step in Activity before opening its window.

**Approved B.** You can intervene without ending the task. If the browser cannot offer a view that blocks manual input, opening the interactive window uses the same pause and handoff. When an action is already in flight, show that the handoff is waiting for a safe point.

#### Q32 What if you complete a pending step yourself while you have control?

- **A.** Resume from the last verified step and let the agent try again where safe.
- **B.** Let you indicate that you handled the step. Check the resulting page or receipt where supported and continue from the verified state.
- **C.** Record the manual outcome and end the browser portion of the task.
- **D.** Ask how to continue in chat after every manual intervention.

**Approved B.** You can pick up where you left off if the site confirms the result. If a consequential outcome is unclear, use the Activity recovery flow from Q30.

#### Q33 How should a task handle a link or redirect to another website?

- **A.** Ask before opening any different website.
- **B.** Continue with relevant read-only visits within the task's scope. If the new site is unexpected or needs a new sign-in or data transfer, show the destination and pause for review or handoff.
- **C.** Limit each task to the website it started on.
- **D.** Require a workspace allowlist for cross-site navigation.

**Approved B.** A research task can follow a relevant source link. If a portal sends you to an identity provider, the manual sign-in flow applies. A changed destination for a consequential action requires fresh approval under Q28.

#### Q34 What should happen to browser tasks when Wayfinder restarts?

- **A.** Attempt to reopen and resume any safely recoverable task automatically.
- **B.** Restore saved sessions in the library. Show interrupted tasks in Activity and let you reopen the same session and choose **Resume** after the relevant checks.
- **C.** Restore saved sessions and require a new task for interrupted work.
- **D.** Show a startup dialog for handling each interrupted browser task before opening Wayfinder.

**Approved B.** You can recover completed work and verify the expected site, account, and browser state before dispatching another step. Activity tracks any submission whose outcome is uncertain.

#### Q35 What should Open Browser show when reopening an idle saved session?

- **A.** Reopen the most recent tab.
- **B.** Restore every tab from the last window.
- **C.** Open a fresh tab and offer **Open Site** shortcuts from the session's site list.
- **D.** Let you configure a start page for each session.

**Approved C.** You get a predictable starting point and can choose a site that uses the saved sign-in. Tasks recover their own relevant page through Activity as described in Q34.

### Round 8 Library organization and launch scope

#### Q36 How should you find a saved session in the library?

- **A.** Search by session name only.
- **B.** Search by session name or a listed website. Filter by **Needs Attention** or **Allow Agent Use**, and sort by name or last use.
- **C.** Organize sessions with custom tags and saved searches.
- **D.** Use recent sessions and pinned shortcuts as the main way to find a session.

**Approved B.** You can find the session for a site even when you forget its name. Search uses the sites listed in Q21 and follows the current workspace view and access rules.

#### Q37 What should the library show if one site needs sign-in and the other sites are usable?

- **A.** Give the whole session a **Needs Sign-in** status.
- **B.** Show a compact summary such as **1 site needs sign-in**. Keep **Allow Agent Use** visible separately and show individual site status in the details.
- **C.** List each tracked website and its sign-in state on the session card.
- **D.** Use the most recently used site's sign-in state as the session status.

**Approved B.** You can spot a problem and open the details to see which site it affects. Tasks that need another site can still use the session if they meet their own access and sign-in checks.

#### Q38 How should you reuse a session's setup in another workspace?

- **A.** Create the session from scratch in the destination workspace.
- **B.** Offer **Create Similar Session** to copy the name and selected site shortcuts into a new session. Sign into the sites again and decide whether to allow agent use there.
- **C.** Let you copy site shortcuts between sessions you have already created.
- **D.** Maintain a separate library of session templates you can use in any workspace.

**Approved B.** You can reuse the useful setup while each workspace keeps independent browser storage and access. Copy site addresses that are safe to reuse, such as the site's home page.

#### Q39 When should Wayfinder notify you about a session problem?

- **A.** Rely on the task or session page to show its status when opened.
- **B.** Raise **Needs Attention** when current or scheduled work is blocked. Use the existing Windows notification setting and group alerts for runs with the same sign-in problem.
- **C.** Notify you whenever a tracked site's sign-in status changes.
- **D.** Send a periodic summary of sessions needing attention.

**Approved B.** The alert tells you when there is work you can unblock and takes you to the affected task or sign-in. Idle session issues stay visible in the session details.

#### Q40 What should Browser Sessions include at launch?

- **A.** Saved sessions and manual browsing. Add agent browser tasks later.
- **B.** One managed browser setup with saved and temporary sessions, agent access controls, visible handoff, approvals, and recovery. Offer scheduled signed-in work for flows that pass verification.
- **C.** Support several browser setups and importing profiles as part of the first release.
- **D.** Include signed-in browser tasks started by the user and reserve scheduled signed-in work for a later release.

**Approved B.** The first release covers the path from signing in to completing and recovering a task. Scheduled work can ship for flows with verified session selection, approvals, and recovery. The same access and approval rules apply to every supported flow.

### Round 9 Manual browsing and session storage

#### Q41 How should Wayfinder show who has control of a session?

- **A.** Show whether the browser window is open or closed.
- **B.** Show **Idle**, **You have control**, or **Agent has control** alongside the session's other status. Show the affected task and any pending handoff in the details.
- **C.** Show who has control only on the session detail page.
- **D.** Show control status only in the browser window.

**Approved B.** You can tell from the library whether the session is free. An open window, permission for agent use, and current control each have their own meaning.

#### Q42 What if a task needs the saved session you are browsing in?

- **A.** Ask the task to stop and let you start it again later.
- **B.** Show the task as waiting in Activity. Let it start when you close the window or explicitly hand the session to the task.
- **C.** Ask you to accept or decline the handoff as soon as a task needs that session.
- **D.** Ask you to choose another eligible session for the task.

**Approved C.** Prompt as soon as an eligible task requests the session. You keep control while deciding. After acceptance, Wayfinder rechecks the task's access and the intended site account where required before the agent starts.

#### Q43 What should happen to saved sessions when their workspace is archived?

- **A.** Ask you to remove each session before archiving the workspace.
- **B.** Keep the sessions available for manual browsing while the workspace is archived.
- **C.** Retain the sessions and their local data with the archived workspace. Close their windows during archiving, block use while archived, and recheck readiness when the workspace is restored.
- **D.** Keep the session names and shortcuts, and ask you to sign in again after restoring the workspace.

**Approved C.** The workspace can be restored with its saved setup. Follow the existing workspace rules for active tasks before archiving. Show saved session data in the existing review for permanent workspace deletion.

#### Q44 What should a portable backup include for Browser Sessions?

- **A.** Exclude browser sessions from portable backups.
- **B.** Include complete browser profiles through a separate encrypted export.
- **C.** Include session names and safe site shortcuts. Confirm the destination workspace on restore and ask you to sign in and grant agent access again.
- **D.** Offer a separate setup export for sessions you select individually.

**Approved C.** You can rebuild the library from a portable backup. The export contains setup information, and the new browser storage starts fresh. If an import is offered, restored sessions start with **Allow Agent Use** off.

#### Q45 What should Wayfinder offer if a saved session's browser data cannot be opened?

- **A.** Show the session as unavailable and let you investigate it manually.
- **B.** Keep the session record, show the problem, and offer a retry or help creating a fresh replacement in the same workspace.
- **C.** Reset the browser data automatically and ask you to sign in again.
- **D.** Offer to remove the unusable session and set up a new one separately.

**Approved B.** A temporary error may clear on retry. If you need a new session, existing tasks keep their original reference and wait for you to review a replacement under Q7.

### Round 10 Handoff decisions and library interaction

#### Q46 What should happen if you decline a request to hand over a session?

- **A.** End the browser portion of the requesting task and show the result in Activity.
- **B.** Keep the task waiting in Activity. Let you hand over the session later, review an eligible replacement, or cancel the task. Prompt again only if you request it.
- **C.** Ask you to choose an eligible replacement immediately.
- **D.** Keep the task waiting and ask again when you finish browsing.

**Approved B.** Declining gives you room to finish browsing. Closing the window leaves the declined request waiting for your decision. The task keeps its progress and follows the existing queue and expiration rules.

#### Q47 How should you remove a site from a session's site list?

- **A.** Let you remove shortcuts you added. Keep entries created by tasks.
- **B.** Offer **Remove from List** for any site. A later Wayfinder task can add the site again under Q21. Keep sign-out and **Clear Site Data** as separate actions.
- **C.** Offer **Hide Site** so the entry can be restored from a hidden list.
- **D.** Let you clear the whole site list and add back the sites you want.

**Approved B.** You can tidy the list one site at a time. Sign-out and site-data clearing keep their own controls because they affect the browser session itself.

#### Q48 What should the library show when you return from a session's detail page?

- **A.** Reset to the default view for the active workspace.
- **B.** Restore your search, filters, sort, card or list view, and scroll position as far as current access allows.
- **C.** Return to the library with the last session you opened selected and clear the search and filters.
- **D.** Ask whether to return to the filtered list or reset it.

**Approved B.** You can inspect several sessions and pick up where you left off. If the old workspace view is unavailable, show the active workspace view.

#### Q49 How should Browser Sessions adapt to a narrow window?

- **A.** Switch the library to a compact list and keep session details on a separate page.
- **B.** Reduce card columns, stack the sections on the detail page, and keep the main actions close to the session status. Preserve keyboard navigation, visible focus, and screen-reader labels.
- **C.** Move secondary details and actions into a slide-out panel.
- **D.** Let you choose a separate compact layout in Settings.

**Approved B.** The same controls stay available as the window changes size. You can still see the workspace and who has control before opening or handing over the browser.

#### Q50 What should the library show when it cannot display a session?

- **A.** Use one empty screen with a **New Session** button.
- **B.** Show separate states for no saved sessions, no search results, loading, and failure. Offer **New Session**, **Clear Filters**, **Retry**, or session recovery where relevant.
- **C.** Open the setup guide whenever the library has no ready sessions.
- **D.** Show a generic message and link to Help.

**Approved B.** The next action depends on why the library is empty or unavailable. If one saved session fails to load, keep the others usable.

### Round 11 Handoff and recovery edge cases

#### Q51 What if several tasks request the session you are browsing in?

- **A.** Show a separate handoff prompt for every task.
- **B.** Show one prompt for the next eligible task in the existing queue. Show the others in Activity and apply your decision to the task named in the prompt.
- **C.** Show one prompt that lets you choose which waiting task gets the session first.
- **D.** Show all requests in Activity and wait for you to open one.

**Approved B.** The prompt makes clear which task will take over. Other tasks stay queued, and any declined request follows Q46.

#### Q52 What if a site asks for access to your camera, microphone, or location during a task?

- **A.** Block these requests in managed browser sessions.
- **B.** When a supported permission is needed for the task, pause, explain what the site is asking for, and let you decide in the visible browser. Block grants during unattended work.
- **C.** Offer these permissions only when you open the session for manual browsing outside a task.
- **D.** Require a workspace setting to be enabled before offering any of these permissions during a task.

**Approved B.** You can see which site wants which permission and grant or decline it directly. If you decline, the task explains the impact and pauses or ends the affected step as appropriate.

#### Q53 How should you recover an interrupted task that used a temporary session?

- **A.** Try to reopen the original temporary session if its browser data is still available.
- **B.** Offer **Resume** from Activity. Use a fresh temporary session and recover from the last verified task state where possible.
- **C.** Offer to start a new task with the same request.
- **D.** Ask you to choose a saved session before recovering the task.

**Approved B.** The task can keep its completed work and saved Artifacts. If it needs a sign-in, follow Q16. If a submission outcome is uncertain, resolve it through Q30 before repeating the action.

#### Q54 What should happen to tabs opened by a task in a saved session when it finishes?

- **A.** Leave all task tabs open.
- **B.** Close tabs opened by the task and offer **Keep Open** for a result you want to inspect. Leave tabs you opened yourself available.
- **C.** Ask whether to keep or close the task tabs at the end of every task.
- **D.** Leave just the last task tab open.

**Approved B.** Repeated tasks leave less clutter in the saved session. The task's record and saved outputs remain accessible through Activity. A paused task keeps the page it needs for recovery where supported.

#### Q55 What if an API task could continue through a browser session instead?

- **A.** Keep recovery on the API route and offer the available Connections actions.
- **B.** Offer a reviewed switch in Activity when the browser can perform the same intended work. Show the session and account and check access, task scope, and approvals before continuing.
- **C.** Offer to open the site for you to finish manually.
- **D.** Switch automatically for eligible read-only steps and ask before switching for changes.

**Approved B.** You can confirm which browser session will continue the work. Denied or revoked access follows its existing recovery rules. If the API may already have made the change, resolve that outcome under the existing recovery rules before repeating the action in the browser.

### Round 12 Starting and continuing browser tasks

#### Q56 How should you start a task from a session's detail page?

- **A.** Start from chat and name the session there.
- **B.** Offer **Use in Task**, which opens the normal task setup with the session selected. Let you describe what you want and choose when to start.
- **C.** Offer **Use in Task** only from an individual site's entry in the session.
- **D.** Offer preset tasks from the session details before opening task setup.

**Approved B.** You can select the signed-in session first and write the task in the usual place. If you are viewing another workspace, show its scope and offer an explicit workspace switch before starting.

#### Q57 When should task setup show a browser session picker?

- **A.** Show it on every new task.
- **B.** Show it when you request a saved session or when a site sign-in is needed. Apply Q6, show the chosen session, and let you review eligible alternatives.
- **C.** Show it only when more than one session qualifies.
- **D.** Show a session picker only when you start from Browser Sessions.

**Approved B.** You can see which session and workspace the task will use. When accounts need to be distinguished, show what is known about the site's sign-in. If several sessions qualify, ask the user to choose as in Q6.

#### Q58 What if a task needs two different signed-in browser sessions?

- **A.** Ask you to split the work into separate tasks.
- **B.** Use one session at a time. Review the switch at a step boundary and record which session handled each part in Activity.
- **C.** Let the task work in both sessions at the same time.
- **D.** Let the agent use the first session and hand over the second part for manual work.

**Approved B.** You can keep the work in one task and see when its account or session changes. Recheck workspace access, the relevant site account, and approvals under Q7. Transfers between accounts follow the existing approval rules.

#### Q59 What if a site opens a new tab or pop-up during a task?

- **A.** Ask before using any new tab.
- **B.** Follow the tab opened by the task's action if it is expected and within scope. Pause if the next step depends on a tab whose purpose or destination is unclear.
- **C.** Keep all new tabs in the background and ask you to pick the next tab.
- **D.** Follow new tabs only when they stay on the original site.

**Approved B.** Normal flows can open a new tab, such as a report preview. A sign-in tab uses the visible handoff, and a new site follows Q33. Wayfinder keeps the relevant task tab available for **Open Browser**.

#### Q60 What should you see when Wayfinder cannot perform a browser action?

- **A.** An error on the affected step with a link to Activity.
- **B.** The affected step, the reason where known, and the available next action. Offer manual handoff where appropriate and keep completed work.
- **C.** A prompt to open the session and finish the rest of the task manually.
- **D.** An offer to review an eligible API alternative when one is available.

**Approved B.** You can see whether the next step is to use the browser yourself, recover access, or stop the affected step. A denied action follows the existing access rules, and any uncertain external outcome uses the recovery flow from Q30.

### Round 13 Pauses and changes during a task

#### Q61 What should happen when a handoff request is no longer valid?

- **A.** Remove the prompt and let the task's Activity status explain what happened.
- **B.** Replace the prompt with its current status and reason. Offer **Review in Activity** if work is still waiting.
- **C.** Keep the expired prompt visible with its buttons disabled until you dismiss it.
- **D.** Dismiss the prompt and send a separate expiry notification.

**Approved B.** You can tell whether the task was canceled, the request expired, or access changed. A stale acceptance cannot transfer control. The existing queue and task expiration rules govern waiting work.

#### Q62 What should happen to blocked tasks when you turn Allow Agent Use back on?

- **A.** Release all tasks blocked by that setting back into the queue.
- **B.** Show eligible affected tasks in Activity and let you choose which ones to resume. Recheck each task's session, account, and approvals before it continues.
- **C.** Require a replacement session before a blocked task can continue.
- **D.** Offer to restart the affected tasks from the beginning.

**Approved B.** You can restore a session for future use and decide which paused work should pick up. A pending submission still follows Q30 if its outcome is uncertain.

#### Q63 What if a session switch would leave an unfinished form behind?

- **A.** Leave the old tab open and switch once you approve the new session.
- **B.** Show the unfinished form before switching. Let you stay to finish it where permitted, or confirm the switch after reviewing what may be lost.
- **C.** Save form fields as a local draft and restore them in the new session.
- **D.** Require you to finish or clear the form before offering a switch.

**Approved B.** The user can decide what to do with changes Wayfinder knows about. Form inputs stay in the original session and any save or submission follows the usual approval rules. If leaving is required, show what can be recovered where known.

#### Q64 When should a paused task keep its place in a saved session?

- **A.** Reserve the session until you resume or end the task.
- **B.** Keep it reserved while the task needs the live page or is in a manual handoff. Release it once the task can safely resume later.
- **C.** Release it whenever the task pauses.
- **D.** Ask whether to keep or release the session at each pause.

**Approved B.** It protects unfinished forms and handoffs while freeing sessions that can be reopened safely. Activity shows which task is holding the session and why. Resuming after release rechecks the live page, account, and applicable approvals.

#### Q65 What should you see when you cancel a task during a browser action?

- **A.** Mark the task canceled immediately and show later results separately if they arrive.
- **B.** Stop further browser actions and show **Cancel Requested** while an action is still in flight. Record the outcome if confirmed or mark it uncertain in Activity.
- **C.** Hand the browser over so you can decide what to do with the in-progress action.
- **D.** Close the task tab immediately and send any unresolved outcome to Activity.

**Approved B.** You can see that Wayfinder received your request and whether the website completed the action. Release the session when it is safe to use again and apply the cleanup rules for saved and temporary sessions.

### Round 14 Site permissions and task context

#### Q66 What should Check Sign-in do if you or a task already controls the session?

- **A.** Run the check in a new tab right away.
- **B.** Show the last verified result and that the session is busy. Offer to run the check once you can safely use the session again.
- **C.** Queue the check to run automatically when the session is released.
- **D.** Ask you to pause the active browser work and run the check now.

**Approved B.** The check can wait while you finish a form or a task uses the browser. Show when the result was last verified and let you request a fresh check when the session is idle.

#### Q67 Where should you review or remove a website's saved permissions?

- **A.** Open the browser settings and find the site yourself.
- **B.** Offer **Site Permissions** from the site's entry. Open the browser's controls for that site in the selected session where supported.
- **C.** Build a Wayfinder screen for editing every website permission.
- **D.** Offer one action to reset permissions for the entire session.

**Approved B.** You can find the right site's camera, microphone, and location controls from the session you picked. Site permissions and **Allow Agent Use** have separate controls.

#### Q68 What if a site already has permission to use a device or your location?

- **A.** Permit the agent to use any permission the site already has.
- **B.** Require your visible control for steps that use the camera, microphone, or location, even if the site already has the permission.
- **C.** Clear those permissions whenever an agent starts using a saved session.
- **D.** Allow unattended use only on sites you explicitly configure for it.

**Approved B.** A grant you made while browsing is useful for your own work. A task that needs the device or location uses the handoff in Q52 so you can decide whether to proceed. If the managed browser cannot enforce that boundary for a capability, treat it as unavailable to agent tasks.

#### Q69 How should you ask Wayfinder to use a tab you already opened?

- **A.** Copy the page address into chat.
- **B.** Offer **Use This Tab in Task** where supported. Show the selected tab, session, and workspace in normal task setup, then use the handoff rules if you still have control.
- **C.** Give new tasks the active tab in the workspace automatically.
- **D.** Offer a picker for all open tabs whenever a browser task starts.

**Approved B.** You can point the task to the exact page you want, including a page you reached after signing in. Before using it, Wayfinder checks session access and the tab's current destination.

#### Q70 What should Activity show when a scheduled browser run cannot start because Wayfinder is closed or the computer is asleep?

- **A.** Skip the run and mark it missed when Wayfinder is available again.
- **B.** Apply the automation's existing missed-run rules. Show whether the run was deferred or missed and recheck its bound session before any eligible catch-up run.
- **C.** Require you to restart every affected run manually.
- **D.** Keep scheduled browser runs pending until the next configured run time.

**Approved B.** Activity can explain whether the run missed its window or is eligible to catch up. A run that starts later still needs the right session, current access, and any required approvals.

### Round 15 Session names and browser availability

#### Q71 How should Wayfinder handle sessions with the same name?

- **A.** Require every session name to be unique across Wayfinder.
- **B.** Require distinct names within a workspace and allow the same name in different workspaces. Show the workspace alongside the session name when several workspaces are visible.
- **C.** Allow duplicate names in a workspace and distinguish them by their listed sites.
- **D.** Allow duplicate names and add a number to their display labels automatically.

**Approved B.** A name such as **Work** can be reused in different workspaces, and session picks within a workspace stay clear. When creating or restoring a session, flag a name clash and let you choose a different name. Renaming keeps the same session reference in tasks and automations.

#### Q72 What should happen if you close a sign-in handoff before finishing?

- **A.** End the affected browser step and report that sign-in was interrupted.
- **B.** Keep the affected step paused with **Sign-in Needed** in Activity. Let you reopen the same session and continue signing in later.
- **C.** End the signed-in part and continue with independent steps where possible.
- **D.** Open the session picker and ask you to choose another session immediately.

**Approved B.** Closing the handoff can be a break. Keep the task's progress and let you return on your terms, subject to its existing waiting and expiration rules. Resume rechecks the site and expected account under Q9 and Q10.

#### Q73 What should Open Browser do when the saved session already has an open window?

- **A.** Open a second window for the session.
- **B.** Bring the existing session window forward. If a task has control, follow its viewing and handoff rules.
- **C.** Show a window picker before opening or focusing anything.
- **D.** Leave the window where it is and show its status in the session details.

**Approved B.** You return to the window you already opened. When the session has no open window, use Q35 for an idle launch or the relevant task recovery flow.

#### Q74 What should the library show if Wayfinder's browser component is unavailable?

- **A.** Replace the library with one browser error screen.
- **B.** Keep saved session details available. Explain why browser actions are unavailable where known, and offer **Retry** or a supported repair link.
- **C.** Start the browser setup or repair flow as soon as the library opens.
- **D.** Offer a separate manual link to open the site in your regular browser.

**Approved B.** You can still see which sessions and tasks are affected. Activity shows work waiting for browser recovery. When the browser is ready, affected work uses the usual session checks and recovery controls.

#### Q75 How should site status change after sign-out or Clear Site Data?

- **A.** Mark every site in the session as signed out.
- **B.** Update the affected site based on what Wayfinder can verify. Show **Signed Out** if confirmed and **Unknown** if the old result is no longer reliable.
- **C.** Immediately check every tracked site again.
- **D.** Keep displaying the previous status until you request another check.

**Approved B.** The status reflects the evidence for that site. If related sign-ins were affected, refresh their status when supported or mark it **Unknown**. The next relevant task or manual **Check Sign-in** can verify the current state.

### Round 16 Interruptions and partial progress

#### Q76 What should happen if the internet connection drops during a browser task?

- **A.** End the affected step and offer a manual retry.
- **B.** Show **Waiting for Connection** when the cause is known. Preserve completed work and use the existing retry or resume controls once the connection returns.
- **C.** Ask you to confirm before attempting each reconnect.
- **D.** Hand the browser over for manual recovery whenever the connection drops.

**Approved B.** A connection drop can be temporary. A known safe read can follow the existing retry policy. If a submission may already have been sent, check its result under Q30 before retrying.

#### Q77 What should happen to a browser download that stops partway through?

- **A.** Discard the incomplete file and offer to download it again.
- **B.** Show the interruption in Activity. Offer to resume where supported or retry from the source, and keep the file staged until it is complete.
- **C.** Ask you to finish the download manually in the browser.
- **D.** Save the incomplete file for your inspection and leave recovery to you.

**Approved B.** You can recover the download and tell when the file is ready. Publish verified downloads through Artifacts under Q24 and leave any completed outputs accessible.

#### Q78 What if the current task tab closes while the session stays open?

- **A.** Pause and ask you to choose a replacement tab from that session.
- **B.** Mark the affected step interrupted. Offer to reopen its known task page in the same session and resume after checking the page and task state.
- **C.** Hand the browser over so you can restore the tab yourself.
- **D.** End the affected browser step and keep the session open.

**Approved B.** You can recover the task within the same session and preserve the other tabs. If the page cannot be recovered safely, offer manual handoff. An uncertain submission follows Q30.

#### Q79 What if an approved upload file changes before the browser selects it?

- **A.** Ask for final upload approval immediately before selection every time.
- **B.** Check that the file is still the version you approved. If it changed or cannot be verified, pause and show it for fresh review before transfer.
- **C.** Use a protected copy of the exact version shown for approval where supported.
- **D.** Ask you to attach the file yourself when it changes.

**Approved B.** The approval covers the file you reviewed. A file can keep its name after its contents change. If selecting the file starts the transfer, perform the check and any fresh review before selection.

#### Q80 What should happen to independent steps when one browser step is blocked?

- **A.** Pause the whole task until you resolve the browser step.
- **B.** Let independent, authorized steps continue where supported. Show the blocked step and keep the task waiting if it still needs that result.
- **C.** Ask you whether to continue with independent steps each time.
- **D.** Finish the task with partial results and let you start another task for the blocked step.

**Approved B.** A blocked website can leave other work available. The task can continue with steps that need neither the blocked result nor control of the held session. Activity shows what finished and what still needs attention.

### Round 17 Session references and setup checks

#### Q81 What should Activity show for a task that used a session you later removed?

- **A.** Remove the session reference from the task record.
- **B.** Show the historical session name and workspace with a **Removed** label, subject to Activity access and retention rules. Offer replacement review on tasks that can still resume.
- **C.** Keep the session name visible without a status or action.
- **D.** Show a generic **Session unavailable** message in place of the session reference.

**Approved B.** You can tell which session the task used and why it can no longer open. If the task can resume, Q7 governs the replacement. The record holds the original session reference even if a new session has the same name.

#### Q82 How should the session picker show saved sessions that a task cannot use?

- **A.** Show eligible sessions only.
- **B.** Show eligible sessions first. Show other sessions you can view in the task's workspace under **Needs Setup or Access**, with the reason and a relevant link.
- **C.** Mix all visible sessions in one list and show the reason beside each unavailable option.
- **D.** Send you to Browser Sessions to resolve availability before showing any choices.

**Approved B.** You can pick a usable session quickly and see why a familiar session is missing from the eligible choices. A session becomes selectable after it meets the task's checks.

#### Q83 Which address should a saved site shortcut open?

- **A.** Always open the site's home page.
- **B.** Use the home page by default. Let you set a specific web page if its address is suitable to save and reuse.
- **C.** Open the most recent page used for that site.
- **D.** Ask for an address whenever you open the shortcut.

**Approved B.** You can save a frequent starting page, such as the reports section. Save the home page or ask for a different address if the link contains sign-in tokens or is tied to a temporary session. Create Similar Session and portable backups use their existing rules for safe shortcuts.

#### Q84 What if a website asks to open a separate desktop app during an agent task?

- **A.** Stop the affected step and explain that the site needs another app.
- **B.** Pause, show the site and requested app where known, and let you handle the browser prompt where supported.
- **C.** Ask whether to continue through an approved Wayfinder tool for that app when one is available.
- **D.** Skip opening the app and continue the rest of the task where possible.

**Approved B.** You can decide whether to leave the managed browser after seeing the site and requested app. Further agent work in the desktop app uses its supported tools and normal permissions. Independent steps follow Q80.

#### Q85 What should happen if a saved session is unavailable while you set up a scheduled browser task?

- **A.** Clear the session selection and require a usable session before you save setup.
- **B.** Let you save the setup as a draft. Explain the session problem and require a usable session before enabling the schedule.
- **C.** Let the schedule run and surface the problem when the first run needs the session.
- **D.** Offer to save the setup for manual runs only until the session is ready.

**Approved B.** You can keep your automation setup and fix the sign-in or access separately. Use the existing draft and activation controls. Once enabled, each run still checks the assigned session under Q19.

### Round 18 Website accounts and sign-in recovery

#### Q86 What if one website offers several accounts in the same saved session?

- **A.** Ask you to choose whenever the site offers more than one account.
- **B.** Use the account you specified if it can be verified and used without a sign-in handoff. Ask you to choose if the intended account is unclear.
- **C.** Use whichever account the website currently displays when the task names no account.
- **D.** Ask you to use separate saved sessions for the accounts before starting work.

**Approved B.** A website can offer a work account and a personal account in the same session. Record the account the task will use where verified. If choosing it requires sign-in or MFA, use the visible handoff under Q9.

#### Q87 What should browser tasks do when you lock Windows?

- **A.** Pause all browser work until Windows is unlocked.
- **B.** Let steps already eligible for unattended work continue where the browser supports it. Hold steps that need your control or approval until you can respond.
- **C.** Keep new scheduled runs waiting while locked and allow existing runs to continue where permitted.
- **D.** Offer a per-workspace setting to pause all browser work whenever Windows locks.

**Approved B.** Locking Windows can leave authorized background work running. A request that needs you stays visible in Activity. Scheduled work remains subject to the verified support boundary in Q40, and computer sleep follows Q70.

#### Q88 What should Wayfinder offer if a site's sign-in does not work in its managed browser?

- **A.** Stop the signed-in step and explain the limitation.
- **B.** Offer a supported sign-in flow that returns to the selected session, if available. Otherwise, offer a manual completion path or review an eligible API option.
- **C.** Ask you to choose another eligible saved session if one is already signed into the site.
- **D.** Keep the affected step waiting so you can try signing in again later.

**Approved B.** You can see which recovery options the site and Wayfinder support. Any return to the task rechecks the session and site account. An API alternative needs its own account access and review.

#### Q89 How should you handle sign-in requests from tasks in different sessions?

- **A.** Show the newest request first in a dialog and queue the rest behind it.
- **B.** Show each request in Activity with its task, workspace, and session. Let you choose which browser to open. Group runs with the same sign-in issue under Q20.
- **C.** Ask you to handle requests in the order they arrived.
- **D.** Gather all sign-in requests into one screen in the Browser Sessions library.

**Approved B.** You can unblock the work that matters most and see which account context you are about to open. Each waiting task resumes through its own checks.

#### Q90 How should Wayfinder show an account label you provide when it cannot verify the site account?

- **A.** Show **Account Unknown** until Wayfinder can verify it.
- **B.** Show your label as **User-provided** and keep the verification status separate. Apply the normal verification requirement for steps that depend on the account.
- **C.** Use your label as the account shown in task setup and approval screens without a verification label.
- **D.** Keep your label in the session notes and show **Account Unknown** in task setup.

**Approved B.** A label like **Work Payroll** helps you recognize the session. Where a step requires a verified account, keep it paused until verification succeeds under Q10.

### Round 19 Site scope and unexpected browser events

#### Q91 Should Browser Sessions have its own per-site agent access controls at launch?

- **A.** Have you choose one site that agents may use in each saved session.
- **B.** Use **Allow Agent Use** at the session level and apply the existing task scope, site navigation, and approval rules for each action.
- **C.** Let you set an optional list of sites agents may use within each session.
- **D.** Let you set separate read and write permissions for every site in every session.

**Approved B.** Session setup stays simple and each task still has a defined scope. A separate manual-only session gives you a place for sign-ins you want to keep for yourself. Cross-site steps still follow Q33.

#### Q92 Where should you see which work depends on a saved session?

- **A.** Show the session's last use and let you find the related work in Activity.
- **B.** Show a compact section in session details for active or waiting tasks and automations assigned to it. Link to the relevant Activity or Automations screen.
- **C.** Build a separate page for all browser session dependencies.
- **D.** Show the affected work only in the session removal review.

**Approved B.** You can see why a session is busy or which schedule needs it. Use the existing task and automation references and show entries within your current access.

#### Q93 What should happen if the browser shows a security warning for the website a task needs?

- **A.** End the affected step and record the warning in Activity.
- **B.** Pause the step, show which address triggered the warning and what the browser reported, and offer to review the address or retry after the issue is resolved.
- **C.** Pause and show a link to Help for the warning.
- **D.** Offer to review a known official alternative address when available.

**Approved B.** You can spot a wrong address or a genuine site issue. The browser's protections stay active. A different destination goes through the checks in Q33 and Q28 when applicable.

#### Q94 What if a webpage tells the agent to do something outside your task?

- **A.** Pause and flag every such request before proceeding.
- **B.** Continue with authorized steps. If a legitimate site step asks for new access or an action outside your request, pause and explain what needs review.
- **C.** End the browser portion of the task and report the page's request.
- **D.** Hand over the browser whenever the agent finds an instruction it cannot apply.

**Approved B.** The user's task and permissions govern what Wayfinder can do. Show a review when the site actually needs something extra to complete the work.

#### Q95 What if a website starts a download the task did not request?

- **A.** End the affected browser step and report the download attempt.
- **B.** Block or cancel the unexpected download where supported, and show the reason in Activity. Let you request the file if it is needed for the task.
- **C.** Keep the file in staging and ask whether you want to save it.
- **D.** Offer a manual browser handoff to handle the download.

**Approved B.** Task outputs stay tied to what you asked Wayfinder to retrieve. If a transfer already started, keep any resulting file out of published Artifacts. A requested download then follows Q24, and opening or running the file has its own checks.

### Round 20 Completed actions and cleanup

#### Q96 What should happen when you retry a task with a confirmed website submission?

- **A.** Ask whether to rerun the entire task or cancel the retry.
- **B.** Show the confirmed result and let you retry unfinished steps. If you want to submit again, start a new action with its own preview and approval.
- **C.** Offer a new task with the earlier setup copied into it for review.
- **D.** End the retry and open the original result in Activity.

**Approved B.** You can continue after the successful step without repeating it. A separate new submission makes it clear when a second message, order, or change is intended.

#### Q97 What should Wayfinder offer if you want to reverse a completed website change?

- **A.** Open the site so you can look for a reversal yourself.
- **B.** If the site offers a supported reversal, show its effect and treat it as a new action with its own approval. Otherwise, offer to open the site where appropriate.
- **C.** Link to the original Activity result and have you start a separate task yourself.
- **D.** Offer a support link for the website's reversal process when available.

**Approved B.** A site may offer a cancellation or another way to reverse a change. Preview what it will do, including any relevant fee or limitation, and link its outcome to the original action. The site determines whether a reversal is available.

#### Q98 What should happen to incomplete downloads when a task ends and there is no recovery available?

- **A.** Keep them in staging until you delete them.
- **B.** Clear the task's incomplete files from staging. Keep verified downloads and the Activity record under their existing rules.
- **C.** Ask whether to keep each incomplete file.
- **D.** Move the incomplete files to a separate recovery folder.

**Approved B.** The staged file stays available while a download can still be recovered under Q77. Clearing it once recovery ends keeps storage focused on usable outputs.

#### Q99 What should happen if a page warns about unsaved changes when you close its tab or window?

- **A.** Cancel the close request and show the warning in Wayfinder.
- **B.** Show the browser's warning and let you choose to stay or leave. Keep the tab open while the choice is pending.
- **C.** Ask you to open the browser and close the tab yourself.
- **D.** Show the warning first when closing individually and ask you to review each affected tab for a multi-tab close.

**Approved B.** You can see the site's warning before leaving a draft behind. When closing is part of archiving or removal, let the larger action wait until the browser step is resolved.

#### Q100 What should you be able to copy when you need help with a browser task error?

- **A.** Copy the error message only.
- **B.** Preview and copy a short summary with the task reference, site, failed step, and error. Redact sensitive values.
- **C.** Export the full browser task log as a file.
- **D.** Save selected screenshots and notes as an Artifact for manual sharing.

**Approved B.** You can share enough detail for someone to identify the problem. The summary uses the redacted Activity record and gives you a chance to check what you copy. Evidence beyond that follows Q23.

### Round 21 Tab access and session continuity

#### Q101 Which open tabs should an agent be able to use in a saved session?

- **A.** Only tabs opened for the current task.
- **B.** Tabs opened for the task and any existing tab you explicitly attach through **Use This Tab in Task**.
- **C.** Ask you to select from the session's open tabs each time the task needs an existing tab.
- **D.** Let you grant access to all currently open tabs for a specific task after review.

**Approved B.** You can attach the page you want to use. Other tabs stay outside the task's scope. New tabs opened during the task follow Q59 and any switch of session follows Q58.

#### Q102 What should Activity capture while you have manual control of the browser?

- **A.** Suspend page capture during sign-in handoffs and keep recording during ordinary takeovers.
- **B.** Pause automatic screenshots, page excerpts, and interaction logging during every manual handoff. Record the handoff itself and verify relevant outcomes after you resume.
- **C.** Suspend screenshots and page excerpts, and keep recording navigation during ordinary takeovers.
- **D.** Ask whether to capture evidence on each ordinary takeover and suspend capture during sign-in handoffs.

**Approved B.** You can finish a manual step without capturing your browsing in the task. Activity can still show when you took control and when the agent recovered the task under Q32.

#### Q103 How should Use This Tab in Task work if you still control the session at launch?

- **A.** Start the task and show a separate handoff prompt.
- **B.** Offer **Start and Hand Over** when the task can take control now. Show the task, tab, and session in the confirmation.
- **C.** Make **Use This Tab in Task** available only when the session is idle.
- **D.** Save a task draft and let you hand over later from Activity.

**Approved B.** One explicit confirmation can start the task and hand over the selected tab. Apply Q42 if it cannot take control at launch. Recheck access and the tab's destination when control is transferred.

#### Q104 What if a portable backup contains a session with the same name as one in the destination workspace?

- **A.** Skip the backup entry and show it in the restore summary.
- **B.** Keep the existing session and let you skip the backup entry or restore it as a new session with a different name.
- **C.** Offer to merge safe shortcuts into the existing session after review.
- **D.** Ask whether to replace the existing session's setup with the backup entry.

**Approved B.** The original session keeps its data and task links. A restored copy starts with fresh browser storage and **Allow Agent Use** off, following Q44 and the naming rule in Q71.

#### Q105 What should happen if you choose Quit Wayfinder while browser work is active?

- **A.** Quit immediately and show interrupted work in Activity on restart.
- **B.** Show affected tasks and offer **Keep Open** or **Quit When Safe**. Use existing Activity controls to cancel affected work or resolve a handoff.
- **C.** Require you to finish or cancel all active browser tasks before offering Quit again.
- **D.** Offer to leave Wayfinder running in the background where supported.

**Approved A.** Quit immediately. At restart, show interrupted work in Activity and offer the applicable recovery under Q34 and Q53. A submission already sent without a confirmed result follows the uncertain outcome rules in Q30.

### Round 22 Immediate quit and restart

#### Q106 What should happen to Wayfinder's browser windows when you quit the app?

- **A.** Close all Wayfinder-managed browser windows on Quit and retain saved session data for reopening later.
- **B.** Keep manually controlled windows open where supported and close windows used by tasks.
- **C.** Leave every managed browser window open for manual browsing where supported.
- **D.** Let you mark individual windows to stay open before you quit, where supported.

**Approved A.** Quit has a predictable effect on windows opened by Wayfinder. Its saved profiles are available when you return. Interrupted tasks use the recovery already recorded in Q105.

#### Q107 Should an unsaved form warning stop Quit Wayfinder?

- **A.** Apply immediate Quit. Keep the normal unsaved warning when closing a tab or window on its own.
- **B.** Wait for a warning decision on tabs you control manually, then quit.
- **C.** Show a review of all known unsaved forms before quitting.
- **D.** Let you choose a preference for whether Quit waits for these warnings.

**Approved A.** This follows your immediate Quit choice in Q105. Unsaved page changes can be lost when you quit. The warning under Q99 still applies to an ordinary browser close or a close required by archiving or removal.

#### Q108 What should happen to a browser approval that you gave but the task had not used before Quit?

- **A.** Reuse the approval if the exact action details can still be verified after restart.
- **B.** Keep the approval in Activity as history and ask for fresh approval if you resume that action.
- **C.** Offer a choice to reuse or replace the approval after showing the current details.
- **D.** Require a new task for the unsubmitted action.

**Approved B.** You can review the current page and account before an unsent consequential action goes ahead. If Wayfinder cannot tell whether the action was sent, resolve that first under Q30.

#### Q109 What should happen on restart to a scheduled run that had already started before Quit?

- **A.** Close the run as interrupted and let you start a separate run.
- **B.** Keep the original run in Activity and offer recovery for it. Apply missed-run catch-up only to occurrences that never started.
- **C.** Pause the automation's future schedule until you resolve the interrupted run.
- **D.** Ask whether to resume or start the run from the beginning, after checking past outcomes.

**Approved B.** One scheduled occurrence keeps one run record. You can resume eligible work without creating a second run for the same occurrence. Q70 governs occurrences that never started.

#### Q110 What should happen to temporary browser data left behind after Quit?

- **A.** Keep it until you clear it in Settings.
- **B.** Clear leftover browser data on restart once Wayfinder confirms the temporary session is inactive and can be cleaned up. Keep saved outputs and eligible staged downloads under their existing rules.
- **C.** Offer to turn the temporary session into a saved session.
- **D.** Ask before clearing each temporary session.

**Approved B.** Recovery under Q53 starts with a fresh temporary session. Cleaning up its old browser data removes leftovers from interrupted work. Saved Artifacts and downloads eligible for recovery follow Q24 and Q77.

### Round 23 Manual browsing alongside task work

#### Q111 What should Open Site do if an agent has control of the session?

- **A.** Open the shortcut in another tab immediately.
- **B.** Show which task has control and offer **Take Control**. Open the shortcut in a separate tab once the handoff is complete.
- **C.** Make **Open Site** unavailable until the task releases the session.
- **D.** Offer to open the site in a different eligible session you choose.

**Approved B.** You can visit the site and preserve the task's page. Takeover follows Q31, including any wait for a safe point.

#### Q112 What if you edit an unfinished form during a handoff and then choose Resume?

- **A.** Restore the form to the last task state before continuing.
- **B.** Review the known changes and use them when they fit your request. Refresh the approval if a consequential detail changed.
- **C.** Ask you to submit or clear any edited form before the agent can resume.
- **D.** Leave the edited form open and restart the step in a fresh tab.

**Approved B.** You can adjust a form yourself and let Wayfinder continue from what you entered. If a required detail cannot be checked or falls outside your request, the step pauses for review. Q32 applies when you already submitted the form.

#### Q113 Which site account should a session leave selected after a task switches accounts?

- **A.** Restore the account that was selected before the task started where supported.
- **B.** Leave the current site account selected and show it in the session details when verified.
- **C.** Ask which account to leave selected at the end of each task that switched accounts.
- **D.** Close the task tab and ask you to choose an account the next time you open that site.

**Approved B.** You can see which account the site is currently using. The next task still chooses and checks the account it needs under Q86. Activity records the account used for earlier work where verified.

#### Q114 How should a task handle a step that needs something from the Windows clipboard?

- **A.** Ask you to complete each clipboard-dependent step manually.
- **B.** Use content you provide through the normal task input. If the site needs direct clipboard interaction, hand over that step to you.
- **C.** Offer a separate review to attach a clipboard item to a task before it starts.
- **D.** Support a separate clipboard for each task where available.

**Approved B.** You choose what the task receives. The existing handoff gives you control when a site needs you to paste something yourself. Sensitive values stay out of Activity.

#### Q115 What should happen to a browser window opened only for a finished task?

- **A.** Leave the window open at a fresh tab after closing task tabs.
- **B.** Close the window when its task tabs are cleaned up and it has no tabs you opened or chose to keep.
- **C.** Ask whether to keep the window after every task.
- **D.** Minimize the window and leave it available from the session library.

**Approved B.** Windows used only for finished work can close. Your own tabs and any result marked **Keep Open** remain available under Q54. Ordinary closing still follows the unsaved form rule in Q99.

### Round 24 Connection links and session setup

#### Q116 How should a site entry show a related API connection?

- **A.** Keep API connections discoverable only from Connections.
- **B.** Show an authorized **View in Connections** link where there is a relevant API connection. Label it separately from the website's sign-in status.
- **C.** Add a full API connection summary to each matching site entry.
- **D.** Show a general link to Connections from the session detail page.

**Approved B.** You can find the related account controls when you need them. Show whether the accounts match only when confirmed. API access and browser sign-in have their own checks under Page 9 Q31.

#### Q117 What if a site offers sign-in during a task that can be done on its public pages?

- **A.** Ask whether to sign in whenever the site offers it.
- **B.** Continue on the public pages when they meet the request. Ask for a saved session if sign-in becomes necessary.
- **C.** Ask at the start whether optional sign-in is allowed for the task.
- **D.** Offer a reviewed switch to an eligible saved session as soon as the site offers sign-in.

**Approved B.** Public browsing can finish in the temporary session when that is sufficient. If access becomes necessary, use the reviewed session switch under Q16.

#### Q118 What should Wayfinder offer if you want to reuse the setup from a temporary session?

- **A.** Ask you to create a saved session from scratch.
- **B.** Offer to create a new saved session with selected safe site shortcuts. Confirm the workspace and name, then start with fresh browser storage and **Allow Agent Use** off.
- **C.** Offer to keep the complete temporary profile after a separate review.
- **D.** Offer to add selected shortcuts to an existing saved session.

**Approved B.** A useful site list can become a starting point for future work. Sign in when needed. The original temporary session follows Q16, and a current task switches only after review under Q7.

#### Q119 What if the same saved session's settings are edited in two windows?

- **A.** Allow editing from one window at a time.
- **B.** Detect the newer save, keep the unsaved edits available, and let you reload the latest settings before applying your changes.
- **C.** Save the latest edit over the previous settings.
- **D.** Automatically combine edits when they affect different fields.

**Approved B.** A stale settings page cannot overwrite a more recent choice. Apply the existing access checks separately if a change affects agent use.

#### Q120 What should Wayfinder do if it cannot save browser data because storage is full or unavailable?

- **A.** Stop the affected step and report the storage error.
- **B.** Show the storage problem, keep the affected step recoverable where possible, and offer a retry after space or access is restored.
- **C.** Ask whether to clear site data in the affected session to free space.
- **D.** Open system storage settings and let you handle recovery yourself.

**Approved B.** You can address the storage issue and keep completed work. Show which data could not be saved where known. Any cleanup of saved browser data follows the existing session rules.

### Round 25 Usage summaries and opening results

#### Q121 What should count as Last Used in the session library?

- **A.** The last time an agent task used the session.
- **B.** The last time you opened it for browsing or a task used it. Show which kind of use it was in the details.
- **C.** The last time Wayfinder checked whether the session works.
- **D.** Show separate manual use and task use timestamps directly on each card.

**Approved B.** You can find sessions you use often, including ones you keep for manual browsing. A readiness check has its own verification time. The usage entry records the timestamp and use type.

#### Q122 How should you give a task a file you downloaded while you had manual control?

- **A.** Have Wayfinder collect every download made during the handoff.
- **B.** Let you attach the specific file using the normal task attachment flow. Show it as user-provided and apply the usual workspace and file checks.
- **C.** Require you to save the file as an Artifact before giving it to the task.
- **D.** Ask whether to collect the last download every time you resume.

**Approved B.** You can hand the task the exact file you want it to use. If it becomes a saved output, use the existing Artifact rules. Manual browsing remains under your control during the handoff.

#### Q123 What should happen when you dismiss a browser task notification?

- **A.** Hide the notification and clear the attention marker on the task.
- **B.** Dismiss the notification and keep the issue and recovery actions in Activity while the task still needs you.
- **C.** Show the notification again the next time you open Wayfinder.
- **D.** Pause further browser notifications until you turn them on again.

**Approved B.** You can clear the alert and return to the task when ready. The task keeps its current state and follows the existing notification and expiration rules.

#### Q124 Which website address should a review show when the full link contains sensitive values?

- **A.** Show only the site's name.
- **B.** Show the actual destination domain and the details needed for the decision. Hide sensitive parts of the address and offer **Open Browser** where appropriate.
- **C.** Show the full link in the preview and omit it from Activity.
- **D.** Ask you to review the address in the browser whenever the link contains sensitive values.

**Approved B.** You can check where the action is going. If a destination or recipient required for approval cannot be verified, keep the action paused under Q27 and Q28.

#### Q125 How should a live website receipt open from Activity after a task ends?

- **A.** Open it in your regular browser.
- **B.** Offer to open it for manual viewing in the original session if the link and session are still available and authorized. If the session is unavailable, explain why and let you choose an eligible replacement.
- **C.** Ask you to pick a saved session every time.
- **D.** Show any saved evidence and leave opening the site to you.

**Approved B.** You can check the receipt in the account context the task used. If the site link has expired, show that and keep any saved evidence available under its retention rules.

### Round 26 Submission reviews and supported modes

#### Q126 How should you approve several consequential website submissions in one task?

- **A.** Preview every submission in one review and let you approve the selected submissions together.
- **B.** In the first release, ask for explicit approval for each submission once its details are ready.
- **C.** Allow a single review for a group of submissions if they all use the same site and account.
- **D.** Let you choose individual or grouped review when setting up the task.

**Approved B.** You can review what each website action will do once its details are known. Wayfinder still checks those details just before submitting under Q28 and records each outcome under Q30.

#### Q127 What should happen if you decline a website submission in its review?

- **A.** End the browser portion of the task and show what was completed.
- **B.** Record the decision and leave the affected step unsubmitted. Let you revise it for fresh review, skip it when optional, or end the affected work.
- **C.** Ask whether you want to take over and complete the submission yourself.
- **D.** Keep the same review open and ask for a decision the next time you resume.

**Approved B.** You can correct an amount, recipient, or another detail and review it again on your terms. Independent authorized work can continue under Q80.

#### Q128 What if a website requires you to accept new terms or choose data sharing settings?

- **A.** Stop the affected step and show the reason in Activity.
- **B.** Pause, explain what the site is asking for, and let you decide in the visible browser. Continue after you return control and Wayfinder rechecks the page.
- **C.** Show the choices in Wayfinder and apply the one you select where supported.
- **D.** Use saved privacy preferences for supported choices and hand over decisions about new terms.

**Approved B.** The website can show the terms or choices in context. If you decline, Wayfinder explains which step depends on your decision and preserves any completed work.

#### Q129 Where should Wayfinder show whether a workflow supports manual, agent, or scheduled use?

- **A.** Explain what is available when you try to run the workflow.
- **B.** Show known support in task or automation setup and in the site's session details where relevant.
- **C.** Maintain a separate page listing all supported websites and workflows.
- **D.** Show support only in automation setup.

**Approved B.** You can tell which mode is available before you commit to a setup. Where a mode is unavailable or unverified, show that separately from sign-in and give the reason where known. Q40 governs what can ship at launch.

#### Q130 What if the session for a saved receipt is now using a different website account?

- **A.** Open the receipt with the current account after a warning.
- **B.** Show the mismatch before opening the account-specific receipt. Offer to restore the expected account or use another eligible session for it.
- **C.** Show saved evidence only whenever the account differs.
- **D.** Ask you to open the site and find the receipt yourself.

**Approved B.** You can return to the account that received the result. If the account cannot be verified where required, offer the saved evidence available under Q125 and its retention rules.

### Round 27 Automatic site changes and partial completion

#### Q131 What if a website saves consequential changes as you type or select fields?

- **A.** Hand over all edits on forms that save automatically.
- **B.** Preview the intended change and get approval before editing any field that could save it. If the effect is unclear, pause and offer manual control.
- **C.** Require a separate draft in Wayfinder before reviewing and applying all changes field by field.
- **D.** Stop the affected step and explain the site's save behavior in Activity.

**Approved B.** Typing in a field can be the action that commits the change. Reviewing it before editing preserves the approval in Q27 and the final check in Q28, even on forms without a Submit button.

#### Q132 What if a form sends information to a different site from the one you are viewing?

- **A.** Hand over every form that sends information to a different site.
- **B.** Show the page site and the site receiving the data in the review. Pause if Wayfinder cannot verify the receiving site.
- **C.** Keep agent submissions within the current site and offer manual control for forms that send elsewhere.
- **D.** Support cross-site submissions only for individually verified integrations, with the receiving site in the review.

**Approved B.** An embedded form can send your data elsewhere while the address bar stays the same. Seeing both sites lets you make an informed choice using the submission and destination review rules in Q27 and Q124.

#### Q133 What if a browser download cannot be saved in the task workspace?

- **A.** Stop the download step and offer a retry once workspace storage is available.
- **B.** Pause and show the storage problem and where the file is, if known. Where supported, offer a permitted folder for you to confirm or let you take over.
- **C.** Ask you to choose a permitted location in the Windows file picker every time the workspace folder is unavailable.
- **D.** Hand over the download and let you attach the completed file to the task afterward.

**Approved B.** You can decide where the file goes. Wayfinder marks it ready only after it has a complete file in the workspace or in the permitted location you confirmed. Q77 still governs incomplete downloads.

#### Q134 What if you want to stop the browser portion of a task and keep other work running?

- **A.** Cancel the whole task and keep its completed results.
- **B.** Let you stop the browser portion from Activity. Keep completed work, continue independent authorized steps, and pause steps that depend on the browser result.
- **C.** Let you pause the browser portion and leave it available to resume later.
- **D.** End the current task and offer to start a new task for the remaining work.

**Approved B.** If you stop a browser lookup, an independent step such as organizing files can still finish. For browser actions already in flight, Activity uses the cancellation and uncertain-outcome rules in Q65 and Q30.

#### Q135 What if a later check shows that the website changed a recorded result?

- **A.** Keep the original result and link to the website for current status.
- **B.** Add a dated update in Activity when a later check verifies the change, alongside the original result.
- **C.** Show the latest verified result as the main task status and keep the original in the details.
- **D.** Let you add a correction to Activity after checking the website yourself.

**Approved B.** If an order initially appeared as accepted and the site later shows it as canceled, both entries explain what happened and when. Record uncertainty if the later check is inconclusive, and review any follow-up action under the usual approval rules.

### Round 28 Review details and multiple results

#### Q136 How should a website action review show dates and times that affect the result?

- **A.** Show the exact date, time, and time zone used by the website whenever they can be verified.
- **B.** Show the website's verified date, time, and time zone, with the time in your local zone alongside it when the zones differ. Pause for clarification if the intended time or the site's time zone is unclear.
- **C.** Show the confirmed date and time in your local zone and offer to open the original in the browser.
- **D.** Hand over the date and time selection whenever the website uses a different time zone.

**Approved B.** You can compare a booking or deadline with your own calendar before approving it. Preserve date-only values as dates when the site specifies no time. Recheck any detail that affects the result under Q28.

#### Q137 What if the website returns several matches for the person or organization you named?

- **A.** Ask you to provide an exact email address or other unique identifier.
- **B.** Show the plausible matches with enough information to distinguish them. Ask you to choose before preparing the submission for review, or offer manual selection if the matches remain unclear.
- **C.** Hand over the browser so you can select the recipient on the site whenever there is more than one match.
- **D.** Stop the affected step and explain what needs to be specified before retrying.

**Approved B.** Two recipients can share a name. A company, account label, or similar detail can resolve the choice. Selecting a match identifies the recipient, and the completed submission still goes through Q27.

#### Q138 What if a website preselects an optional extra you didn't request?

- **A.** Keep the site's optional selections and highlight each one for you to accept or remove before you approve.
- **B.** Clear an unrequested extra where Wayfinder can safely verify that it's optional. Show what was removed and any extra that remains, and pause if the setting or its effect is unclear.
- **C.** Hand over every form with preselected extras so you can make the selections yourself.
- **D.** Stop at the first unrequested extra and ask for updated task instructions.

**Approved B.** You can see the final cost or settings without first untangling the site's defaults. Show mandatory fees in the reviewed total, and use Q131 if changing a selection would itself save a consequential change.

#### Q139 What if one website submission succeeds for some items and fails for others?

- **A.** Mark the submission partly complete and link to the site's receipt for item details.
- **B.** Show which items succeeded, failed, or are still uncertain where the evidence supports it. Offer a freshly reviewed retry for eligible items confirmed to have failed.
- **C.** Leave the submission in Needs Attention until you check the items in the browser and confirm the result.
- **D.** Keep the site's overall outcome in Activity and let you start a new task for the remaining items.

**Approved B.** You can see what still needs attention and leave successful items out of a retry. This covers a single website operation with several items. Q126 still requires a separate approval for each consequential submission, and Q30 governs uncertain items.

#### Q140 What if a browser download has the same filename as an existing file in the task workspace?

- **A.** Ask you whether to keep both files or replace the existing one each time.
- **B.** Keep both by giving the new download a unique filename, and show the saved name in Artifacts. If the task needs that exact filename, pause for a choice.
- **C.** Keep the original filename by saving each conflicting download in its own folder within the workspace.
- **D.** Pause and ask you to choose another filename or permitted folder.

**Approved B.** A repeated filename can contain different data. Keeping both protects existing work, and showing the saved name makes the latest download easy to find. Any replacement goes through the normal file-change review.

### Round 29 Website limits and source details

#### Q141 What if you are signed in but the site says your account cannot perform the requested action?

- **A.** End the affected step and show the site's permission message in Activity.
- **B.** Show that the account is signed in and explain the permission it lacks where known. Offer to open the site so you can check access, or let you review a switch to an eligible account when available.
- **C.** Hand over the browser immediately so you can handle access on the site.
- **D.** Leave the step paused with a **Retry** control for after you resolve access yourself.

**Approved B.** If you can read a report but only an editor can change it, signing in again with the same account may leave the same problem. Any account or session switch still follows Q7 and Q10, and independent authorized work follows Q80.

#### Q142 What if a website splits the results you asked for across several pages?

- **A.** Use the first page and label the output with the page it covers.
- **B.** Follow the site's usual pagination within the requested scope. Show how much was checked and mark the result partial if Wayfinder reaches a limit before getting everything requested.
- **C.** Ask you to set a maximum number of pages each time before reading beyond the first page.
- **D.** Ask you for a site export whenever the requested results span several pages.

**Approved B.** A summary of 20 entries should say when the site lists 80 and Wayfinder only checked 20. Record the scope and count where known, so you can judge whether the result answers your question.

#### Q143 What if a website rejects a form and points to a field that needs correcting?

- **A.** Show the site's error and end the step so you can start again with corrected details.
- **B.** Keep the task open, show which field the site flagged, and ask for any missing or corrected information. Show the corrected submission for fresh approval before sending it again.
- **C.** Hand over the browser for all site validation errors so you can fix the form there.
- **D.** Let Wayfinder correct formatting it can verify, then offer a new review. Hand over any error that requires new information.

**Approved B.** If the site rejects a postal code, you can supply the correction without restarting. Offer a retry once the rejection is confirmed. If the site may have applied the original request, use Q30 to check its outcome first.

#### Q144 What if a website asks the task to slow down or try again later?

- **A.** End the browser step and show when the site says it may be available again.
- **B.** Pause the affected step, show the wait time if the site provides one, and offer a retry after that wait. Use the usual approval and outcome checks before resending a consequential action.
- **C.** Queue one automatic retry after the site's stated wait for read-only steps. Ask you to resume other steps.
- **D.** Leave the step paused until you reopen the site and confirm it's available.

**Approved B.** You can decide whether the task is still worth finishing once the site is ready. A pause avoids repeated requests while the site is limiting access, and authorized independent work can continue under Q80.

#### Q145 What source information should be included when a browser task returns a summary or comparison?

- **A.** Show the site names at the end of the result.
- **B.** Link the relevant pages near the findings where possible, and show when time-sensitive information was checked. Use an eligible session for account-specific pages where supported and keep sensitive address details out of the result.
- **C.** Put source links and check times in Activity and link the result to the task entry.
- **D.** Include source details only when you request them in the task.

**Approved C.** The summary or comparison links to its Activity entry, where you can see which pages supported it and when Wayfinder checked them. Screenshots and saved excerpts follow Q23. Source links in Activity follow the access and redaction rules in Q22 and Q124.

### Round 30 Website context and result verification

#### Q146 What if the right website account is open but the site is showing a different team or organization?

- **A.** Require you to select the team or organization in the browser whenever the site has more than one.
- **B.** Check the active team or organization when it determines which data the task can use or change. If it differs from the requested one or is unclear, pause and let you confirm or switch the context.
- **C.** Ask you to confirm the site's team or organization during task setup every time the site supports more than one.
- **D.** Ask you to include a direct link to the correct team or project before the affected step can run.

**Approved B.** One sign-in can give you access to several teams with similarly named projects. Checking the active team when it matters helps Wayfinder retrieve or change the intended data. Show the verified team in consequential reviews when relevant under Q27 and recheck it under Q28.

#### Q147 What if a website offers several ways to share the same item?

- **A.** Highlight the site's preselected sharing setting and ask you to confirm or change it in the review.
- **B.** Show who will get access and what they can do. Use the narrowest site option that fulfills your request, and pause for a choice if the audience or access level is unclear.
- **C.** Let the agent share only with named recipients and hand over other sharing options to you.
- **D.** Hand over all sharing settings for you to choose and apply in the browser.

**Approved B.** Sharing with two coworkers, sharing with an entire team, and creating a link that anyone can open have different effects. Show the audience and view or edit access where the site provides them. Review the resulting permission change under Q27.

#### Q148 What if you ask for current information and the browser only has an older reading?

- **A.** Return the available reading with its check time and let you request an update.
- **B.** Try a read-only refresh or revisit of the source where supported. If Wayfinder still cannot verify the current value, clearly identify any older value it returns and show the check time in Activity.
- **C.** Ask before refreshing or revisiting any previously checked page.
- **D.** Pause and only return a result after a current value can be verified.

**Approved B.** If you ask whether an item is available now, the older reading may still help if you can see when it was checked. Refresh only where it can be done without repeating a submission, and keep source details in Activity under Q145.

#### Q149 What if relevant sources give different answers to the same question?

- **A.** Report the answer from the most recent source and record the other source in Activity.
- **B.** Show the important difference. If the evidence explains it, explain which value applies and why. If it remains unresolved, show the uncertainty and keep the supporting sources in Activity.
- **C.** Ask you which source to use before returning the affected finding.
- **D.** Omit the disputed value from the summary and leave the source details in Activity.

**Approved B.** Different regions, dates, or definitions can explain why two pages show different totals. If the discrepancy affects an action that needs approval and remains unresolved, pause under Q27.

#### Q150 What should happen to source references when you export a browser summary?

- **A.** Carry the in-app Activity link into the exported copy.
- **B.** Leave the in-app Activity link out of the exported copy. If you ask to include sources and the export supports them, include eligible source links and check times through the existing export review.
- **C.** Include eligible public source links and check times by default in supported exports.
- **D.** Export only the summary content and keep all source references in Activity.

**Approved B.** The summary remains readable outside Wayfinder, and you can include references when the recipient needs them. Apply the usual access and redaction rules to any links included. Q145 governs where references live inside Wayfinder.

### Round 31 First use and launch readiness

#### Q151 What should Browser Sessions show when the current workspace has no saved sessions?

- **A.** Show an empty library and the standard **New Session** button.
- **B.** Explain in one line when you need a saved session and show **New Session** as the main action. Mention that tasks on public pages can use a temporary session where supported.
- **C.** Open the new-session setup automatically on your first visit.
- **D.** Start with a short setup guide that also explains agent access and manual handoff.

**Approved B.** You can tell whether you need to save a sign-in before starting. Use Q5 when the user chooses **New Session** and Q16 for tasks that need no saved sign-in. Use the normal clear-filters action when a search or filter is hiding existing sessions.

#### Q152 Where should keyboard focus go when you take or return browser control?

- **A.** Put focus on the toolbar of whichever window is now active.
- **B.** When you accept a handoff, focus the relevant browser window without activating a page control. When you return control, restore focus to the task's status and announce who has control.
- **C.** Keep focus in Wayfinder throughout and let you switch to the browser using standard Windows controls.
- **D.** Ask which window to focus every time control changes.

**Approved B.** A keyboard or screen-reader user can follow the task from the handoff to the browser and back. Activate the browser only from a user action per Q26, and preserve the control status and accessibility behavior in Q41 and Q49.

#### Q153 Should a signed-in automation offer a read-only setup check before you enable it?

- **A.** Show existing status during setup and perform the remaining checks when the automation is enabled.
- **B.** Offer an optional **Check Setup** action that verifies the selected session, site account where applicable, and known scheduled support. Show anything that still needs attention.
- **C.** Require a separate successful check every time you save an automation draft.
- **D.** Link to the session's **Check Sign-in** action and show the other setup requirements separately.

**Approved B.** You can fix a missing sign-in or an unsupported setup without waiting for the first scheduled run. Reuse existing checks, respect a busy session under Q66, and avoid starting the workflow or submitting data. Enablement still follows Q85 and each run follows Q19.

#### Q154 What if Wayfinder confirms that a previously supported scheduled website workflow is no longer supported?

- **A.** Leave the schedule running and report the unsupported browser step in each affected run.
- **B.** Put the affected schedule in **Needs Attention**, preserve its setup and history, and hold future triggers for that workflow. Let you review a supported replacement or re-enable after support is verified.
- **C.** Turn off the schedule and require you to create a new automation when support returns.
- **D.** Offer a manual-only copy and keep the original setup disabled for reference.

**Approved B.** You get one clear place to fix the schedule while keeping its history. Apply this when support is confirmed lost. Ordinary sign-in problems and temporary failures keep their existing recovery flows. Work already in progress follows Q30 and Q80 where relevant.

#### Q155 What should pass an end-to-end check before Browser Sessions is ready to ship?

- **A.** Check session creation, sign-in, and one successful browser task end to end. Cover other cases with component checks.
- **B.** Test a small set of complete journeys covering workspace isolation, session selection and handoff, approval and interrupted submission recovery, and scheduled use for the workflows included at launch.
- **C.** Require end-to-end coverage of every site-specific case in this decision record before releasing Browser Sessions.
- **D.** Rely on browser component checks and manually spot-check a few Wayfinder journeys before release.

**Approved B.** A test should catch issues that only appear across steps, such as a resumed task using the wrong account or retrying a submission whose outcome is unknown. Launch scope still follows Q40. Apply the scheduled checks to workflows offered in that mode.

### Design audit and implementation handoff

The audit checked all 155 selected answers, including the interaction between earlier and later rounds and the account boundary from Page 9. The audit reconciled the library label and clarified dependency handling during removal. The rules below resolve overlapping cases using the approved decisions. No further design choices are needed for Page 10 sign-off.

| Area | How the approved decisions work together |
| --- | --- |
| Library and session removal | Use **New Session** when the workspace has no saved sessions and **Clear Filters** when filters hide existing sessions (Q50, Q151). Removal shows affected tasks and assigned automations before confirmation (Q15, Q92). Tasks use reviewed replacement under Q7, and automations preserve their configuration and use the bound-session recovery under Q19. Prior Activity retains the original session reference under Q81. |
| Workspace, account, and site scope | Each saved session belongs to one workspace and owns its browser storage. Copying or restoring setup carries safe shortcuts and requires fresh sign-in and agent access (Q4, Q17, Q38, Q44, Q104, Q118). A task verifies the session, site account, and relevant site team whenever they determine the data it will use (Q6–Q10, Q86, Q146). API connections retain separate permissions and identity checks, including when changing how a task proceeds (Q55, Q116 and Page 9 Q31). |
| Handoffs and tab access | Only one task controls a session at a time. If you are already browsing in that session, Q42 and Q51 govern the prompt and queue. When the agent controls the session, Q31 and Q111 govern your takeover at a safe point. Bringing the browser to the foreground requires a user action (Q26, Q152). The task uses its own tabs and any tab you explicitly attach, with destination checks for newly opened tabs (Q59, Q69, Q101, Q103). During manual control, Activity records the handoff while capture and interaction logging pause (Q102). |
| Reviews, uploads, and automatic saves | In V1, each consequential website submission requires its own approval. Review the file before selection if selection starts a transfer, and review a consequential auto-save before editing the field. A later consequential submission has its own review (Q25, Q27, Q79, Q126, Q131). Recheck the details before dispatch and pause for a fresh review if an important detail changes. Check the receiving site for embedded forms and apply the sharing review if the action changes who has access (Q28, Q132, Q147). |
| Closing, cancellation, and immediate Quit | Ordinary tab and window close, including closing for removal or archive, follows the unsaved-change warning where present (Q12, Q99). **Quit Wayfinder** closes managed windows immediately and preserves saved session data for restart (Q105–Q107). To support that recovery, retain enough redacted dispatch state before sending a consequential action to identify an interrupted attempt. If an action is known to be unsent, ask for fresh approval after Quit. If it may have been sent, reconcile the outcome before retrying. This also applies when a user cancels an in-flight browser step (Q30, Q65, Q96, Q108, Q134). |
| Downloads and source references | Keep incomplete files staged while eligible for recovery and publish usable completed files through Artifacts. Use a reviewed permitted destination if workspace staging is unavailable and keep both files on a filename collision (Q24, Q77, Q95, Q98, Q133, Q140). Keep source links and check times in Activity (Q145). For supported exports, include eligible source references on request through the existing review (Q150). Saved evidence follows Q23, and automatic capture pauses during handoff under Q102. |
| Scheduling and recovery | Schedule only workflows verified for that mode and check the configured session and account each run. The optional read-only setup check helps identify problems before enablement (Q19, Q40, Q85, Q129, Q153). Confirmed loss of workflow support holds future triggers and keeps the setup and history (Q154). Sign-in problems use the grouped recovery in Q20. Use missed-run rules for eligible occurrences that never started and recover an existing run under its original record (Q70, Q109). |

#### Launch verification

Use Q155 to verify the complete workflows below against the application. The specific supported sites and workflows depend on verification of the managed browser. Advertise the modes that pass the applicable checks under Q40 and Q129.

- Create two saved sessions and verify that sign-in data, browser tabs, and agent access stay within the selected workspace and session. Confirm that opening another workspace keeps the original browser context identifiable.
- Run a signed-in task through manual handoff and return using keyboard controls. Verify that Activity shows who has control, capture pauses during the handoff, and a changed account or site team blocks unsafe resumption.
- Approve a consequential action, change a reviewed detail, and confirm that dispatch waits for fresh approval. Interrupt a separate attempt before confirmation and verify that restart reconciles it without duplicating the action.
- Recover an interrupted download and verify that only a complete file is published. Check both a filename collision and the reviewed fallback when workspace storage is unavailable.
- For each workflow offered as scheduled at launch, verify setup, the bound account, grouped sign-in recovery, immediate Quit with an active run, and the hold when support is lost. Verify that an interrupted occurrence keeps its original run record.

## Page 11 Data

**Status** Design signed off. All 43 decisions recorded.

Data manages how Wayfinder stores, retains, cleans up, exports, and restores its data. The existing Workspaces, Activity, Artifacts, Connections, and Browser Sessions rules apply to records they own. A local cleanup or reference removal preserves original linked Windows files. Portable exports exclude credential values, grants, and live browser sign-ins. Browser setup can include session names and safe site shortcuts under Page 10 Q44 and Q104.

### Round 1 Decisions

#### Q01 C — Manage storage and data lifecycle

Provide storage, retention, cleanup, export, and restore controls. Link to Workspaces, Activity, or Artifacts for managing individual items.

#### Q02 B — Organize the page around its main tasks

Open with an Overview and provide sections for Storage & Cleanup, Retention, and Export & Restore.

#### Q03 B — Open in the active workspace

Show the active workspace first. Offer explicit All Workspaces and App-wide Data views. Respect authorized visibility and distinguish shared app data from per-workspace data.

#### Q04 B — Show recognizable data categories

Show categories such as conversations, Activity history, Artifacts, and temporary files. Explain what each includes and link to its owning page where useful.

#### Q05 B — Label the quality and freshness of storage measurements

Label sizes as measured, estimated, or unavailable. Show when the breakdown was last checked and provide a refresh action.

#### Q06 C — Export selected data from a chosen scope

Let the user choose one workspace or all authorized workspaces and select eligible data categories. Preview what is included and excluded before creating the export.

#### Q07 B — Preview contents, destination, and conflicts during restore

Preview supported backup contents. Let the user choose the destination and items to restore. Review conflicts before applying changes and show which connections or sessions need fresh setup.

#### Q08 B — Set retention by data category

Use separate policies for history, temporary data, and recoverable deleted items. Show the current policy, what it affects, and where to change it. Keep category-specific rules such as the approved Artifacts Trash default.

Later [Security Q33](#q33-b--keep-security-events-under-a-separate-retention-policy) adds a separate configurable Security Events category with a 90-day default and protection for records still needed for recovery. The first cleanup under a shorter policy follows Q22. Permanent workspace deletion follows Q33.

#### Q09 B — Preview cleanup before removal

Show eligible data and estimated space savings. Let the user choose what to clear. Flag items still needed for active work or recovery.

#### Q10 C — Provide simple memory controls

Offer enable, disable, and clear for an explicitly selected scope. Explain the effects before confirming a clear. Keep corrections in chat and the memory system in the background.

### Round 2 Decisions

#### Q11 B — Provide restorable backups and readable exports

Offer a restorable Wayfinder backup and readable exports for supported categories such as conversations and Activity summaries. Use Q06 for scope and category selection.

#### Q12 B — Use a Windows save dialog

Let the user choose the file name and destination before the export starts. Show the chosen destination in the export review.

#### Q13 B — Include copies of linked originals by explicit selection

Show original Windows files separately. Let the user explicitly include copies of eligible files, with the file list and size visible before export. Keep original files in place.

#### Q14 B — Select password protection by default for portable backups

Default to password protection for portable backups. Explain how password access or recovery works before saving. Let the user explicitly choose an unprotected copy. Protection and recovery mechanisms still require a technical design.

#### Q15 B — Suggest a new workspace when restoring

Suggest restoring to a new workspace. Allow restore into an eligible existing workspace with a conflict preview.

#### Q16 B — Keep both eligible items by default on a name conflict

Use distinct names and show the result in the review. Offer Skip and an explicitly confirmed Replace where supported. Apply specialized rules where already approved, including Browser Sessions Q104.

#### Q17 B — Restore eligible parts of a valid backup after review

List unsupported items separately. Restore the supported items the user selected and identify items that need fresh setup or missing dependencies. Dependent use stays unavailable until requirements are met.

#### Q18 B — Show a Needs Setup checklist after restore

Link to the pages that own reconnecting accounts, manual browser sign-in, access review, and enabling eligible automations. Restored content uses fresh access checks. Old grants and live sign-ins stay out of the transfer.

#### Q19 B — Stage and verify restore changes before applying them

Keep the destination consistent after interruption. Offer to resume from a verified point or discard the staged restore. Prevent repeated work from creating duplicate restored items.

#### Q20 B — Show an itemized result and link to Activity

Show what was completed, skipped, or still needs attention. Link to a redacted Activity record with the time, scope, and outcome.

### Round 3 Decisions

#### Q21 B — Keep eligible completed history for 90 days by default

Use a configurable 90-day default for eligible completed Activity and automation run history. Protect records still needed for recovery. Conversations and Artifacts follow their own rules.

#### Q22 B — Review existing records before the first cleanup under a shorter policy

Preview which existing records qualify under the shorter policy. Require confirmation before the first cleanup affecting those records.

#### Q23 B — Inherit app defaults with supported workspace overrides

Allow workspace overrides for supported categories. Show whether each workspace setting is inherited or overridden.

#### Q24 B — Clear disposable temporary data when use and recovery end

Clear disposable temporary data once the task no longer needs it. Protect data needed for an eligible retry or resume until recovery ends or expires. Existing browser session and incomplete download rules apply.

#### Q25 B — Reuse category-specific recovery rules

Use the category's existing recovery behavior. Preview which removals are permanent and require confirmation before permanently removing user data through manual cleanup.

#### Q26 B — Link low-storage notices to a cleanup preview

Show what is affected and link to the relevant cleanup preview. Pause writes that cannot finish safely and preserve progress where possible.

#### Q27 B — Target one workspace or shared app-wide memory

Show the selected workspace or shared app-wide memory before applying a change. Shared memory controls cover shared memory, with workspace memory managed in its own scope.

#### Q28 B — Disable both use and updates in the selected memory scope

Stop using and updating memory in that scope. Retain the stored memory for the user to re-enable or clear. Q41 covers shared memory use within a workspace that has memory turned off.

#### Q29 B — Clear remembered context and preserve source records

Clear remembered context in the selected scope and preserve the original conversations and files. If memory stays enabled, learn from new interactions. Older material is used to rebuild memory only when the user explicitly requests it and has access to it.

#### Q30 B — Keep remembered context out of V1 portable backups

Exclude remembered context from portable backups in V1. Eligible conversations, Artifacts, and other source records can still be exported after the normal review.

### Round 4 Decisions

#### Q31 B — Start history retention at the final state

Measure the retention period from when the task or run reaches its final state. Protect records still needed for eligible recovery.

#### Q32 B — Run approved retention cleanup while the app is idle

Run eligible cleanup during idle time while Wayfinder is open. Apply Q22 before the first cleanup of existing records under a shorter policy. Recheck scope and recovery dependencies when removing data.

#### Q33 C — Choose what happens to Activity at workspace deletion

In the permanent workspace deletion review, let the user choose between removing detailed Activity and retaining a minimal redacted record. Show what each choice keeps, with neither preselected. The existing workspace deletion confirmation still applies.

#### Q34 B — Show saved browser storage and link to its controls

Report saved browser storage where available. Link to Browser Sessions for site-data clearing and session removal. Existing browser sign-in and in-use protections apply.

#### Q35 B — Show the export destination and let Windows manage the file

Show the saved location on completion and keep a redacted Activity record. The user manages the exported copy through Windows.

#### Q36 B — Review the destination for each workspace in a backup

Show each source workspace separately. Let the user skip it, restore it as a new workspace, or map it to an eligible existing workspace with conflict review. Apply Q15 and Q16 to each destination.

#### Q37 B — Explain the backup password limit at setup

Explain before saving a protected portable backup that Wayfinder cannot reset its password. A restore can retry with the password or select another backup. Q37 specifies the V1 recovery behavior for Q14.

#### Q38 B — Export supported app-wide preferences as a separate opt-in

Offer supported app-wide preferences, such as appearance, as a separate category with its own restore preview. Use fresh security and access settings at the destination.

[Settings Q37](#q37-b--make-basic-personal-preferences-portable-through-data) limits that category to supported appearance, accessibility, interface language, and date and time display preferences.

#### Q39 B — Stop using remembered details that lost their only authorized support

After a conversation or file becomes unavailable, stop using remembered details supported only by that source. Independently supported details can still be used if their other sources remain authorized.

#### Q40 B — Ship manual backups in V1

Ship manual backups in V1. Plan opt-in scheduled backups for a later release.

### Final Review Decisions

#### Q41 B — Turn off all memory use for tasks in the selected workspace

When memory is off for a workspace, its tasks stop using and updating remembered context, including shared memory. Shared memory remains available to other eligible workspaces.

#### Q42 B — Flag history that exceeds the destination's retention period

In the restore preview, identify history that is already past the destination's retention limit. Let the user skip it or explicitly change the destination's policy before importing it. Preserve the original dates and apply Q22 when a policy change triggers an existing-record review.

#### Q43 B — Publish a backup after it is complete and verified

Show a backup as ready only after creation and verification finish. If creation fails, show the reason and offer Retry using the previous selections. Recheck current scope and destination on retry.

### Final Design Review

| Flow | Decisions and expected behavior |
|---|---|
| Storage visibility and cleanup | Q1–Q5, Q9, Q24–Q26, Q34. Label estimates and unavailable measurements, link to the owning page, preview removal and protect active or recoverable work. Keep linked original files in place. |
| Retention and workspace deletion | Q8, Q21–Q25, Q31–Q33. Measure eligible completed history from its final state. Honor effective workspace policy and confirm the first cleanup affecting existing records under a shorter limit. Use the separate Activity choice during permanent workspace deletion. |
| Export and backup creation | Q6, Q11–Q14, Q20, Q30, Q35, Q37–Q38, Q40, Q43. Review eligible contents and the chosen destination, require explicit selection to copy linked originals, and publish only a verified complete backup. Exclude credentials, grants, live browser sign-ins, and remembered context. |
| Restore and fresh setup | Q7, Q15–Q20, Q36, Q38, Q42. Review each workspace mapping, preserve existing items by default, stage and verify the restore, explain expired history, and guide fresh access setup. |
| Memory controls | Q10, Q27–Q30, Q39, Q41. Respect the selected scope, stop tasks in a disabled workspace from using remembered context, keep source records when clearing memory, and stop using remembered details whose only supporting source is unavailable. |

### Launch Verification

- Verify that browsing or exporting across workspaces does not expose data outside the selected authorized scope. Verify that an export includes selected eligible copies of linked files and excludes live sign-ins, credentials, grants, and remembered context.
- Exercise backup and restore with a wrong password, an interruption, matching names, expired history, and missing account or browser setup. Verify that an incomplete backup never appears ready and retry preserves existing work.
- Shorten a retention policy and verify that existing records are previewed before removal. Check that active and recoverable work stays protected, including during an idle cleanup.
- Disable memory in one workspace, clear it, and remove a source that supported remembered context. Verify that the affected context stops being used and other authorized workspaces keep their selected behavior.

Implementation and runtime verification remain pending.

## Page 12 Security

**Status** Design signed off. All 44 decisions recorded.

Security design builds on the permission and approval rules in the master handoff and the controls already approved in Workspaces, Activity, Tools, Connections, Browser Sessions, and Data. The application checks current permissions at each protected action. Grants are scoped to the actual task, workspace, capability, account, resource, and destination as applicable. Revocation applies immediately to subsequent protected actions. An approval covers the actual details the user reviewed. Mandatory safeguards and visible browser sign-in handoff remain in force.

Activity remains the execution record. Portable exports exclude credentials, grants, and live browser sign-ins. Password recovery for V1 portable backups follows Data Q37.

### Round 1 Decisions

#### Q01 C — Manage Wayfinder permissions and security work

Show security status, permissions, pending approvals, and links to relevant events in Activity.

#### Q02 B — Organize Security by common tasks

Open with an Overview and provide Permissions, Approvals, and Security Events. Open full event details in Activity.

#### Q03 B — Open in the active workspace

Start with the active workspace and offer explicit All Workspaces and App-wide Security views. Respect each view's authorized visibility.

#### Q04 B — Show the actual scope of each grant

Group grants by capability. Show the permitted action, workspace, resource or destination, who can use it, and any expiry.

#### Q05 B — Manage general Wayfinder grants in Security

Security owns general Wayfinder grants. Show related controls and link to their owning pages in Connections, Browser Sessions, Workspaces, or Tools.

#### Q06 B — Use task-only permission by default

When a task asks for permission, default to that task. Offer a separately reviewed, narrowly scoped saved grant where supported. Apply the existing approvals for consequential actions.

#### Q07 B — Review the impact before revoking a saved grant

Show the exact grant and known affected tasks and automations before confirmation. Once confirmed, revoke the grant immediately for subsequent protected actions.

#### Q08 B — Show pending approvals in one actionable queue

Show the task, workspace, requested action, and expiry where applicable. Open the same review used by chat and Activity. A decision in one place updates the shared record.

#### Q09 B — Explain the specific reason an action is blocked

Distinguish missing or revoked permission, required approval, unsupported capability, and a mandatory policy block. Offer a relevant next action where allowed.

#### Q10 B — Lead each review with what will happen

Show the action, affected people or resources, recipient or destination, account, scope, consequences, and reversibility before the decision. Make technical details expandable. Use the existing focused review for high-risk actions.

### Round 2 Decisions

#### Q11 B — Stop the declined action and dependent steps

Skip the declined action, stop dependent steps, and continue independent authorized work. Follow stricter rules for specific flows, including Connections Q8 when extra provider access is declined.

#### Q12 B — Highlight changed details and ask for fresh approval

Pause dispatch when consequential reviewed details change. Highlight the changes, show the full current action, and require fresh approval. Honor stricter recovery rules for any action that may already have been sent.

#### Q13 B — Expire requests according to action and task

Set the expiry according to the action and task, show the deadline, and offer fresh review after expiry only if the action is still eligible.

#### Q14 B — Save grants to the current workspace by default

Scope saved task grants to the current workspace and exact approved capability and resources. Use a separate Security review for eligible app-wide grants.

#### Q15 B — Give delegated work the smallest authorized subset

Pass the delegate only the access it needs from the parent task's current authorized scope. Request a fresh review for additional eligible access. Recheck access when protected actions run.

#### Q16 B — Group scheduled requests by automation

Group pending requests by automation in Security. Keep a separate review for each run and action that needs approval.

#### Q17 B — Surface actionable events in the app and respect Windows notification settings

Show items needing attention in the app. Send brief Windows notifications when enabled, without exposing private action details. Link to the relevant review.

#### Q18 B — Record significant security events in Activity

Show grant changes, approval decisions, and meaningful permission or policy blocks. Summarize repeated identical events and link to the relevant Activity records.

#### Q19 B — Preview a redacted diagnostics export

Let the user select events or a date range within the authorized scope. Show the redacted contents and chosen destination before exporting.

#### Q20 B — Pause protected agent actions across workspaces

Offer Pause Agent Actions. Immediately stop dispatch of new protected agent actions across workspaces, identify actions already in progress, and require an explicit resume. Follow the normal reconciliation rules for actions with uncertain outcomes.

### Round 3 Decisions

#### Q21 B — Make emergency pause visible from Security and the app-wide task status area

Put Pause Agent Actions in Security Overview and the app-wide task status area. Keep a visible Agent Actions Paused indicator while it is active.

#### Q22 B — Let the user choose which paused tasks to resume

When lifting the global pause, show affected work and let the user choose what to resume. Recheck access and approvals. Reconcile uncertain outcomes before retrying affected actions. Q43 handles future scheduled runs separately.

#### Q23 B — Review a new remote destination or expanded data use

Show the provider, data involved, and reason for transfer before sending workspace data to a new remote model destination or expanding the approved data scope. Scoped transfers already authorized can proceed under current checks.

#### Q24 B — Use a compatible, already approved fallback

Use a compatible fallback when it is already approved for the workspace and data scope. Show the switch. Pause for review when new authorization would be needed, subject to the workspace's processing policy.

#### Q25 B — Hold the action when a required check cannot complete

Hold the affected action, identify the check that could not complete, and offer supported recovery. Continue independent authorized work when possible.

#### Q26 B — Surface untrusted instructions when they affect the task

Ignore instructions from external content that fall outside the authorized task. Continue authorized work when possible. Surface them when they affect what the task can do or need user review. External content cannot expand permissions.

#### Q27 B — Show protection readiness per capability

Distinguish verified protection, attention needed, and unavailable or unverified protection. Show when a check was last verified where known.

#### Q28 B — Offer Local Models Only or selected remote model providers per workspace

Let each workspace choose Local Models Only or allow selected remote model providers. Explain when the chosen processing mode cannot support the task. Actual transfers still follow current access and the review in Q23. Q41 governs the label and scope, and Q42 governs the initial setting.

#### Q29 B — Require supported local verification for certain security changes

Require additional local verification for the V1 changes named in Q44. Show which changes require it and follow Q35 when verification is unavailable.

#### Q30 B — Offer a review of unused saved grants

Show the last-used information where available and offer an Unused Grants review. Let the user choose which grants to revoke and apply Q07 to the review.

### Round 4 Decisions

#### Q31 B — Keep emergency pause active across restart

Restore the usual startup view. Keep Agent Actions Paused visible and link to the resume review. Reopening the app leaves the pause in place until it is explicitly lifted.

#### Q32 B — Record scheduled runs as held during emergency pause

Record due runs under the existing queue and expiry rules. Show eligible held runs in the resume review. Releasing the pause does not automatically release every held run.

#### Q33 B — Keep Security Events under a separate retention policy

Provide a configurable 90-day default for Security Events in Data. Protect records still needed for recovery. Apply Data's rules for shortening a policy and for permanent workspace deletion.

#### Q34 B — Reuse a valid request for the same task, action, and details

Reuse the existing valid approval request when it is presented again. A change to consequential details requires the fresh review in Q12. Use separate approval records for distinct actions.

#### Q35 B — Block sensitive changes until required verification is available

Explain which local verification is unavailable. Offer an equivalent supported method where one exists. Keep the change blocked until required verification succeeds.

#### Q36 B — Explain which permission rule determines the outcome

Show the governing rule and its scope. Link to the owning control when the user can change it. Separate grant status from other reasons an action can remain blocked.

#### Q37 B — Review combined impact before revoking multiple grants

Let the user select grants, review their combined impact, and confirm once. Apply each confirmed revocation for subsequent actions and report the outcome for each selected grant.

#### Q38 B — Offer fresh review after a grant expires

Hold the affected action and explain the expiry. Offer a fresh review for the access currently needed. Continue independent authorized work when possible. Preserve the previous grant's expiry.

#### Q39 B — Block new remote requests and request cancellation where supported

When the user confirms switching a workspace to Local Models Only, stop new remote model requests immediately. Request cancellation where supported. Explain which requests had already been sent and whether cancellation or completion could be verified.

#### Q40 B — Mask sensitive review details by default

Show the verified destination and what data will be shared. Mask sensitive values initially and let the user deliberately inspect eligible details. Keep credentials hidden. Pause when required details or the destination cannot be verified.

### Final Review Decisions

#### Q41 B — Label the workspace policy Local Models Only

Local Models Only blocks remote model processing for the workspace. Browser, connection, and export actions follow their own scope and transfer controls.

#### Q42 B — Inherit an explicitly configured app default

A new workspace inherits the app's explicitly configured processing policy. With no configured default, start with Local Models Only and offer supported setup if a task cannot run locally. Inheritance leaves current provider access and data-transfer reviews in force.

#### Q43 B — Review future schedules separately from held runs

When lifting emergency pause, show affected schedules separately from their already held occurrences. Let the user select which schedules may run again. Unselected schedules stay paused. Held occurrences follow Q22 and Q32 separately.

#### Q44 B — Require local verification for broad access changes in V1

Require additional local verification when creating or widening a saved app-wide grant or enabling remote model processing by default across workspaces. Follow Q35 when verification is unavailable. Revocation and tightening the processing policy follow their existing review rules.

### Final Design Review

| Flow | Decisions and expected behavior |
|---|---|
| View and manage access | Q1–Q7, Q14–Q15, Q27, Q29–Q30, Q35–Q38, Q44. Show effective scope and protection status, manage each control on its owning page, offer scoped grants, require verification for broad access changes, and enforce expiry and revocation at dispatch. |
| Review and resolve approvals | Q8–Q13, Q16–Q17, Q34, Q40. Use one review per action and exact details, group scheduled requests without merging their reviews, mask sensitive values, and handle expiration, changes, and decline through the applicable task rules. |
| Record and export events | Q18–Q19, Q33. Link Security Events to Activity, preview redacted diagnostics exports, and apply the separate retention policy from Data. |
| Pause and resume | Q20–Q22, Q31–Q32, Q43. Hold new protected agent actions across restart, reconcile uncertain outcomes, and let the user select which tasks, held occurrences, and future schedules may resume. |
| Handle remote processing and untrusted content | Q23–Q26, Q28, Q39, Q41–Q42. Respect workspace model policy, review new or wider transfers, use only approved compatible fallbacks, and hold affected work when required checks cannot complete. |

### Launch Verification

- Verify that expired or revoked access blocks protected actions across task, delegation, and automation paths. Verify that a saved grant remains limited to its approved scope.
- Refetch a pending approval from multiple views, then change its target. Verify that the original request is reused while its details are valid and that a material change requires fresh approval. Verify that review and diagnostic export hide credentials.
- Pause agent actions with active and scheduled work, then restart. Verify that the pause persists, in-flight outcomes are reconciled, and only selected tasks or schedules resume.
- Switch a workspace to Local Models Only while a remote request is in progress. Verify that new remote model requests stop, previously sent requests are reported accurately, and separate browser and connection controls still apply.
- Make required local verification unavailable. Verify that broad access changes remain blocked and revocation is still available. Confirm that Security Events follow the separate retention policy in Data.

Implementation and runtime verification remain pending.

## Page 13 Settings

**Status** All 43 decisions recorded. Page sign-off is pending.

In the final answer batch, the first entry was written as 1B and recorded as 41B based on its position before 42B and 43B. The earlier Q1B remains recorded.

Settings covers app-wide preferences and links to specialized controls where they already have an owner. Data governs storage, retention policies, backup, and memory. Security governs grants, emergency pause, and remote model authorization. Workspaces, Connections, and Browser Sessions retain their scoped controls. Changes in Settings still follow the approved access and review rules.

Q06 and Q09 resolve the startup default and Background Work Off preference in section 20.4 of the master handoff. Browser Sessions Q105–Q108 governs explicit Quit and browser recovery. Security Q20–Q22, Q31–Q32, and Q43 governs emergency pause and review of tasks and schedules before resuming.

### Round 1 Decisions

#### Q01 B — Manage app-wide preferences

Keep app-wide preferences in Settings. Link directly to specialized controls in Data, Security, Workspaces, Connections, and Browser Sessions.

#### Q02 B — Organize Settings by category

Use a category sidebar. Include Appearance & Accessibility, Startup & Background, Notifications, Shortcuts, and About.

#### Q03 B — Search settings by name, description, and common terms

Include direct links to relevant controls owned by other pages. Respect current access when showing results or opening a control.

#### Q04 B — Apply routine preferences immediately and review consequential changes

Apply routine preferences immediately. Review changes affecting access, active work, or restart behavior, and show when they take effect. Preserve the owning page's review rules.

#### Q05 B — Follow Windows appearance by default

Default to System appearance, with Light and Dark overrides. Honor Windows high contrast and reduced-motion preferences.

#### Q06 B — Make Windows sign-in launch opt-in

Default to automatic launch at Windows sign-in off. Let the user turn it on explicitly in Settings.

#### Q07 B — Start sign-in launch in the tray when Background Work is on

When automatic launch is enabled, start in the tray where supported if Background Work is enabled. Otherwise open the main window.

#### Q08 B — Quit on main-window close by default

Close to the tray only when the user enables Keep Running in Tray. Keep an explicit Quit Wayfinder command available. Apply the existing Browser Sessions quit and recovery rules. Q43 governs foreground work when closing to the tray with Background Work off.

#### Q09 B — Block new unattended work and safely pause active background work

When Background Work is turned off, stop dispatching new unattended work and pause active background work at a safe point. Keep supported foreground work available. Security's Pause Agent Actions control remains independent.

#### Q10 B — Configure Windows notifications by category

Let the user choose Windows notifications for categories such as approvals, items needing attention, and completions. Keep actionable items visible in the app.

### Round 2 Decisions

#### Q11 B — Make Background Work opt-in

Start with Background Work off. Let the user explicitly enable it from Settings or when setting up a schedule.

#### Q12 B — Review what can resume when Background Work is enabled again

Show eligible work and let the user choose what to resume. Interrupted temporary work uses manual resume from Activity. Q42 governs future scheduled runs. An active Security emergency pause still requires a separate decision to lift it.

#### Q13 B — Record known missed occurrences without automatic catch-up

When Background Work was deliberately off, show known missed occurrences in Activity and offer a manually reviewed run where supported. Automatic catch-up remains off for that period. Offline, sleep, and quit behavior continue to follow their existing rules.

#### Q14 B — Start Windows notifications off

Start with Windows notifications off. Once the user opts in, suggest approvals and items needing attention, with completions optional. Keep in-app actionable items visible.

#### Q15 B — Follow Windows quiet behavior and offer optional Wayfinder quiet hours

Follow Windows quiet behavior where supported. Offer optional local quiet hours and keep actionable items available within Wayfinder during that period.

#### Q16 B — Show effective Windows notification delivery

Explain when Windows blocks delivery where the cause is known and link to the relevant Windows settings. Keep in-app notifications available.

#### Q17 B — Customize supported in-app shortcuts and opt into global shortcuts separately

Let the user change and reset supported in-app shortcuts. Offer supported global shortcuts separately as opt-in. This does not enable deferred voice features.

#### Q18 B — Explain conflicts before changing shortcuts

Identify the conflicting binding. Offer Replace for another editable Wayfinder binding or Choose Another Shortcut for reserved or unavailable keys.

#### Q19 B — Follow Windows text size with an app-specific adjustment

Follow Windows text size by default. Offer an app-specific adjustment, live preview, and reset.

#### Q20 B — Preview a reset of one category or all Settings preferences

Let the user choose a category or all Settings preferences and preview what will change. Workspace data, grants, and credentials stay under their own controls.

### Round 3 Decisions

#### Q21 B — Open Home in the last active workspace

On manual launch, open Home in the last active workspace if it remains available. Link to interrupted work in Activity. Use Q41 if the last workspace is unavailable and a replacement has not been selected.

#### Q22 B — Follow Windows interface language with an override

Follow the Windows language where supported. Offer a manual interface language choice in Settings.

#### Q23 B — Follow Windows date and time display preferences with overrides

Use Windows date, time, and time-zone display settings by default. Offer display overrides. Show automation schedule time zones separately and preserve the schedule when display preferences change.

#### Q24 B — Check for updates automatically where supported

Show when an update is available and let the user choose when to install it.

#### Q25 B — Review affected work before an update restart

Show affected work and offer Restart Now or Later. Save recoverable state before restarting. Follow existing rules for interrupted or uncertain external actions.

#### Q26 B — Show version, update status, and useful component status in About

Show version and update status, plus useful component status where known. Link to existing diagnostics and redacted export controls.

#### Q27 B — Make external usage and crash reporting separate opt-ins

Start with external reporting off. Offer separate opt-ins for usage diagnostics and crash reports. Explain what each sends and where.

#### Q28 B — Default to Balanced performance

Offer Balanced by default, a Low Resource option, and supported advanced limits. Effective limits remain bounded by app and runtime safeguards.

#### Q29 B — Defer non-urgent background work when Battery Saver is active

Where supported, defer non-urgent background work and show what is waiting. Keep user-started foreground work available.

#### Q30 B — Offer an eligible default model in Settings

Let the user select a compatible model preference. Link to Security for processing policy and to Agents for agent-specific model choices. The default model selection leaves processing and access controls in force.

### Round 4 Decisions

#### Q31 B — Offer short, skippable first-run setup

Offer a short setup for basic preferences and the option to skip. Let the user review optional features without automatically opting in.

#### Q32 B — Show task status and explicit controls in the tray

Include Open Wayfinder, Quit Wayfinder, Background Work and emergency-pause status, and a shortcut to Activity. Keep changes affecting tasks in their normal review flows.

#### Q33 B — Show saved preferences separately from effective behavior

When the device cannot apply a setting, show the saved preference, the behavior currently in effect, the reason where known, and an available next step.

#### Q34 B — Defer optional automatic downloads on a known metered connection

Defer optional automatic downloads where metered status is known. For user-requested downloads, show the estimated size where available and let the user choose whether to continue.

#### Q35 B — Return eligible deferred work to the normal queue

When Battery Saver ends, recheck expiry and access before releasing eligible deferred work. Respect Background Work and emergency-pause state.

#### Q36 B — Offer a supported recovery path after an update failure

Keep a usable installed version where supported. Identify the failed step and offer a supported Retry or Recovery action.

#### Q37 B — Make basic personal preferences portable through Data

Include supported appearance, accessibility, interface language, and date and time display preferences as an opt-in category under Data Q38. Preview restored values. Keep startup, access, background, notification, and reporting preferences on the current installation.

#### Q38 B — Stop future reports and discard unsent optional reports

When the user turns off usage or crash reporting, stop future sends and discard unsent optional reports for that category. Local diagnostics continue under their existing rules.

#### Q39 B — Keep an unavailable model preference visible

Show why the selected default model is unavailable and offer eligible alternatives. Keep the preference until the user changes it. Task fallback continues to follow Security's model and data rules.

#### Q40 B — Apply new limits as work enters the queue

Use revised limits for admitting new work. If running work exceeds a newly lowered limit, let it finish or reach a safe stopping point and bring concurrency down to the new limit.

### Final Review Decisions

#### Q41 B — Show the workspace picker when the last workspace is unavailable

Explain why the last active workspace cannot reopen when no replacement was selected. Show the workspace picker. Offer to create a workspace if none are available.

#### Q42 B — Show which future schedules resume when Background Work is enabled

Show which enabled schedules will resume for future runs when the user enables Background Work again. Review previously paused work separately under Q12. Known missed occurrences still follow Q13. If Security emergency pause is active, the separate Security resume controls apply.

#### Q43 B — Review and safely pause foreground work that would be left unattended

When closing to the tray with Background Work off, show which foreground work will pause. Pause it at a safe point and preserve its progress in Activity. Switching focus to another app while the Wayfinder window remains open keeps the task in its existing mode. Explicit Quit still follows the Browser Sessions rules.

### Final Design Review

| Flow | Decisions and expected behavior |
|---|---|
| Page layout and preference ownership | Q1–Q4, Q20, Q33. Organize and search app preferences, link to the owning control, explain saved versus effective values, and preview consequential changes and resets. |
| First run, appearance, accessibility, and shortcuts | Q5, Q17–Q19, Q22–Q23, Q31, Q37. Start with Windows display and language preferences where supported, make optional setup skippable, resolve conflicts before replacing shortcuts, and restore supported display preferences through Data. |
| Startup, tray, and background work | Q6–Q9, Q11–Q13, Q21, Q32, Q41–Q43. Make sign-in launch and unattended work opt-in, distinguish closing to tray from Quit, display future schedules before resuming background work, and review held tasks separately from missed occurrences. |
| Notifications and reporting | Q10, Q14–Q16, Q27, Q38. Keep in-app actions visible, respect Windows settings and quiet hours, make external reporting opt-in by category, and discard unsent optional reports when disabled. |
| Updates and support | Q24–Q26, Q34, Q36. Show update availability, respect metered connections, review restart impact, and offer supported recovery and existing redacted diagnostics. |
| Performance and models | Q28–Q30, Q35, Q39–Q40. Apply safe resource limits, return eligible deferred work to the normal queue, and preserve model preferences within current Security policy. |

### Launch Verification

- Exercise first run, a manual launch with an unavailable workspace, and opt-in Windows sign-in launch. Check that saved preferences and effective behavior are shown when a device feature is unavailable.
- Test closing to the tray with Background Work off, explicit Quit, turning Background Work off and on, and resuming while the Security emergency pause is active. Verify safe pauses, accurate missed-run history, and no duplicate dispatch.
- Test disabled and blocked Windows notifications, quiet hours, conflicting shortcuts, text scaling, and keyboard navigation through the reset review.
- Test an interrupted update and restart during recoverable work. Check that metered downloads use the review and an unavailable default model does not widen remote access.
- Turn off each optional reporting category with reports pending. Verify that unsent reports are discarded. Restore a previewed settings backup and confirm that only eligible display preferences are applied.

Implementation and runtime verification remain pending.

## Implementation and launch verification

The design describes intended Windows behavior. The target app stack and source packages must be checked in the implementation repository before claiming support on a given Windows version, browser setup, provider, device, or file format.

Verify complete file, research-to-artifact, and browser-assisted journeys in V1. Use the page-specific verification sections for Artifacts, Agents, Browser Sessions, Data, Security, and Settings. Scope connector, scheduled-site, and format support to workflows that pass their applicable checks.

### Proposed V1 file-format matrix

The PRD distinguishes recognizing a format from supporting each operation. `R` = read/extract, `P` = preview, `C` = create, `E` = edit/update, `X` = convert/export, `I` = inspect metadata, `T` = transcribe/summarize when a permitted engine exists.

| Format family | Proposed operations | Boundary |
|---|---|---|
| TXT, Markdown, JSON, YAML, XML, HTML, logs | R/P/C/E/X | Validate where schema/parser exists; embedded code is not trusted instruction. |
| Python, JS/TS, Rust, CSS and source folders | R/P/C/E/I | Read/edit/diff; do not run arbitrary project code without a separately designed restricted execution path. |
| CSV, TSV, XLSX | R/P/C/E/X | Formula/calculation fidelity and preview scope require fixtures; do not invent calculations. |
| PDF, DOCX, RTF | R/P; create PDF/DOCX; edit DOCX/RTF where tested; X | PDF revision may create a new output, not native in-place edit. Disclose fidelity limits. DOCX embedded editor remains basic paragraphs/headings/bold/italic/lists. |
| PPTX | R/P/C/E/X | Validate openability and placement; rich editing may be limited. |
| PNG, JPG/JPEG, WebP, GIF, BMP, TIFF, SVG | I/P/R visual analysis where configured; C/X supported transformations | Resize/crop/convert may be supported; not a full graphics suite. SVG treated as untrusted content. |
| ZIP, TAR, GZ, 7Z | I, R list/extract, C ZIP, X supported conversions | Block path traversal and decompression bombs; never execute extracted content. |
| MP3, WAV, M4A, FLAC | I, P if playback exists, T where engine permits | Transcription/summary may require remote provider or local model; not guaranteed offline. |
| MP4, MOV, WebM | I, P basic playback/frame sampling, T where compatible | No promise of video timeline editor, renderer or full transcoding suite. |
| Other/specialized | I and capability detection; R/P/X only for declared adapter capability | Unsupported operations must be flagged, not guessed. |

For every advertised format/operation pair, create valid, malformed, oversized and permission-denied fixtures. Define exact adapters/versions, maximum tested file sizes, fidelity standards and export behavior. A previewable file is not automatically editable/convertible.

### Reliability and accessibility gates

The PRD does not approve numeric latency, RAM, CPU, GPU, success-rate or concurrency targets. Those must be measured on defined minimum/reference Windows hardware; never invent target numbers and call them user-approved.

Required quality gates:

1. **Authorization:** zero successful unauthorized tool/privileged operations in wrong-workspace, expired-grant, revoked-permission and malicious-input fixtures.
2. **Data isolation:** zero private cross-workspace retrieval through files, FTS, vector search, memory, metadata or previews.
3. **External action integrity:** no duplicate consequential submission in crash/retry/reconciliation tests.
4. **File integrity:** source survives non-destructive operations; destructive changes have an approved intent and receipt.
5. **Artifact validity:** every advertised output opens/parses and passes format-specific content/fidelity checks.
6. **Research grounding:** citations resolve to recorded sources; missing/failed provenance is disclosed.
7. **Crash recovery:** inject process exits at transactional boundaries; recover documented task/temporary/persistent states without invalid transitions.
8. **Worker safety:** failed/terminated worker cannot modify unrelated scope; process-tree controls prevent orphaned execution.
9. **Background:** Settings governs Background Work Off and tray behavior. Security emergency pause survives restart and blocks protected dispatch. Explicit Quit stops the app and supervised workers.
10. **Responsiveness:** measure startup, interaction latency, worker warm-up, queue delay, idle/peak RAM/CPU/GPU and publish thresholds before release candidate.
11. **Accessibility:** keyboard, screen-reader, contrast, scalable text, Windows high contrast, reduced motion and focus behavior for the three core journeys.
12. **Security hardening:** dependencies, process isolation, IPC identity, path traversal/reparse points, prompt injection, network redirects and secret redaction.
13. **Updates:** migration, backup and restore with realistic data; failed update must not silently corrupt local data.
14. **Transparency:** completion requires real result references; partial/failed tasks expose limitations; percentages must be evidence-based.
15. **Compatibility:** document supported Windows versions/builds, installer/runtime footprints and minimum hardware after prototypes.

Accessibility baseline across all pages: keyboard equivalents, logical focus order/return, visible focus, screen-reader labels/status announcements, non-color-only statuses, scalable text, responsive layouts, truthful loading/empty/error states and reduced motion. No important control should rely on hover alone.

### Required technical designs

The PRD explicitly requires separate reviewed technical designs; the feature name/library selection alone is not a completed architecture.

| TDD | Topic | Questions to resolve |
|---|---|---|
| WF-TDD-01 | Adaptive Planning and Orchestration | Simple/complex classification; plan schema/validation; direct vs orchestrated execution; replanning; traceability. |
| WF-TDD-02 | Live Task Intervention and Recovery | Pause/cancel/modify across parallel workers; safe checkpoints; partial results; retry/compensation/manual takeover. |
| WF-TDD-03 | Permission and Approval System | Policy precedence, scopes, expiry/revocation, recurring approvals, risk tiers, untrusted inputs, UX wording. |
| WF-TDD-04 | Data and Privacy Architecture | SQLite schema/WAL, FTS5, optional vector index, Iron Web evidence, encryption decision, secrets, retention, delete, backup/restore. |
| WF-TDD-05 | Browser Execution and Session Management | Browser isolation, site/account scopes, form preview, login/MFA handoff, sessions, downloads/uploads, redirects and receipts. |
| WF-TDD-06 | Format and Artifact Pipeline | Adapter inventory, operation matrix, preview, fidelity, batch/large files, sandboxing, versions and rollback. |
| WF-TDD-07 | Research and Citation Verification | Source adapters, provenance IDs, freshness, claim/evidence association, citation checks, uncertainty. |
| WF-TDD-08 | Agents, Skills, Tools and MCP Governance | Registry schemas, discovery, temporary grants, trusted server review, versions, sidecar isolation, custom config validation. |
| WF-TDD-09 | Model Providers and Offline AI | Remote/local adapters, routing, streaming, budgets, offline behavior, provider/data handling and setup. |
| WF-TDD-10 | Background Work and Notifications | Scheduler, recurrence, triggers, tray/startup, global switch semantics, notification privacy/quiet mode. |
| WF-TDD-11 | UI/UX and Accessibility | Navigation/screens, timeline, artifact previews, approvals, responsive layouts, keyboard/voice, screen readers, QA. |
| WF-TDD-12 | Resource, Packaging and Windows Isolation | Worker limits, Job Objects/AppContainer feasibility, Python sidecar, IPC, Windows builds, updates, minimum hardware. |
| WF-TDD-13 | Multimodal Input/Output | Voice consent/activation, screenshot context, retention/transfers, pipelines, failure and permission behavior. |
| WF-TDD-14 | Test Strategy and Release Gates | Fixtures, test matrix, benchmarks, formats, provider/site allowlist, minimum hardware, pass/fail evidence archive. |

Each TDD should include scope, actors/trust boundaries, sequence/state diagrams, contracts, failure behavior, security/privacy implications, performance limits, tests, observability, migration/rollback and unresolved assumptions.

### PRD decision traceability

All listed entries were marked approved in the PRD conversation. This table records product intent; it does not imply each capability is already in v1.

| Decision | Approved direction |
|---|---|
| 1 | Designed for everyone. |
| 2 | Autonomous conversational assistant that performs work. |
| 3 | Hybrid chat and dedicated management interface; prior example images were not approved design. |
| 4 | Adaptive planning with mandatory approvals for sensitive actions. |
| 5 | Interactive task controls, revision, retry and takeover. |
| 6 | Progressive transparency: concise status first, actions/evidence expandable. |
| 7 | Unified conversation/task history and workspaces. |
| 8 | Background execution, schedules and automations. |
| 9 | Risk-based approvals with custom policy. |
| 10 | Context-aware scoped memory and user controls, subject to later UX narrowing. |
| 11 | Contextual notifications. |
| 12 | Automatic agent selection plus configurable specialists. |
| 13 | Extensible approved tools/integrations and skills. |
| 14 | Comprehensive scoped file operations. |
| 15 | Unified local/web/connected-source research. |
| 16 | Integrated artifact workspace, preview/revise/export. |
| 17 | Limited Windows system interaction; **no general desktop GUI automation**. |
| 18 | Complete authorized multistep browser task execution. |
| 19 | Unified local/connected app ecosystem via approved capabilities. |
| 20 | Multimodal direction including text, voice, screenshots/images/documents and authorized visual input; later Home discussion narrows current voice UX to explicit input-only/text output and pauses further design. |
| 21 | Fully configurable workspaces. |
| 22 | Privacy-first granular controls aligned with TAD. |
| 23 | Remote and optional local model ecosystem. |
| 24 | Essential offline use and optional local AI. |
| 25 | Adaptive resources plus user overrides. |
| 26 | Focused complete first release. |
| 27 | Progressive onboarding. |
| 28 | Accessible and personalized experience. |
| 29 | Intelligent transparent recovery. |
| 30 | Complete data lifecycle controls. |
| 31 | Balanced initial experiences. |
| 32 | Three complete first-release journeys. |
| 33 | Extensive file-format coverage. |
| 34 | Interactive browser workflows in v1. |
| 35 | Small verified integration catalogue at launch. |
| 36 | Testable measurable acceptance criteria. |
| 37 | Codex-inspired reviewable file changes, verification, correction and recovery. |
| 38 | Codex-inspired tool/capability-based honest format support. |
| 39 | Codex-inspired inspectable evidence and trustworthy research. |
| 40 | Codex-inspired iterative artifact generation, preview, revision and validation. |
| 41 | Codex-inspired interactive browser handoff, approved sessions and reviewable actions. |

## Open decisions and source notes

- **Design closure.** Home still needs its full design audit. Connections has 32 recorded answers and Settings has 43 recorded answers. These two pages are ready for page-level sign-off. Page 13 completes the listed sidebar design areas.
- **Home fidelity.** The 35 Home topics reconstruct the recorded direction. Exact historical wording and final visual measurements remain open. Voice remains paused and the companion stays a later-stage concept.
- **Automations fidelity.** The 40 thematic entries, recorded overrides, and 93-slot audit index preserve the available evidence for the 91 approved historical slots. The missing original questions or choices remain gaps.
- **Release boundaries.** Skills Q36 phases advanced authoring, composition, and portability after the V1 foundation. Check the release placement of full target flows before implementation. Advertised provider, connector, scheduled website, and file capabilities depend on verification.
- **Technical decisions.** Verify the detailed TAD and qualify the Iron Web 1.0 integration, Windows support and minimum hardware, worker isolation, permission enforcement, encryption and key custody, secure removal, scheduler recovery, resource targets, and update recovery before making implementation or launch claims.
- **Source trail.** Pages 1–6 use the three Wayfinder Word archives for the available numbered decisions and the master handoff for behavior and acceptance scenarios. Page 7 uses the signed-off Skills record. Pages 8–9 use the complete Tools and Connections handoff with their later source status. Pages 10–13 use the Browser Sessions, Data, Security, and Settings decision records. The historical handoff's older continuation points are superseded by the page index above.
