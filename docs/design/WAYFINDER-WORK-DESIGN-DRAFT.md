# Wayfinder product design draft

**Proposal for review · 10 December 2026**

Wayfinder should open onto the user's work. In the first few seconds, a person should be able to name their workspace, see whether Wayfinder needs a decision, and either continue a task or start one. They should be able to leave a task and come back to the same request, decision, and result.

[Open the interactive prototype](wayfinder-work-preview.html)

## Where the current design gets stuck

The December 8 preview already proposed consolidating task cards into a status list. The native direction kept the eight Home cards, including two reserved slots. Both decisions are worth retaining as evidence. The unresolved question is what Home needs to help someone do first. The current layout gives empty Scheduled and reserved Widget space at the same level as Needs Attention. It also separates the composer from the tasks it would start. Those choices become harder to defend as the user accumulates active work across multiple workspaces.

The code gives us more useful ingredients than the page layout suggests. Home already has scoped snapshots, expandable status content, search, and a composer. Model chat already distinguishes workspace, provider, and model and checks whether remote sending is allowed. Artifact, Activity, and approval concepts already have separate ownership in the product design. The proposal connects these into a journey with a clear return path. It also keeps a distinction between asking a question, preparing work, and authorizing an effect. In the current checkpoint, the existing composer and provider behavior must continue to be described accurately. [Current Home code](../../apps/wayfinder/desktop/src/home.rs) · [Provider chat](../../apps/wayfinder/desktop/src/provider_chat.rs) · [Native audit](DESKTOP-UI-AUDIT.md) · [Previous preview](UI-UX-GUIDELINES.md#december-8-desktop-redesign-preview)

## Give each surface one job

| Surface | User's question | Proposed placement and contents |
| --- | --- | --- |
| Home | What needs me, and where do I start? | Active workspace in the toolbar. Start and resume in one reading column. At wide widths, a distinct decision area beside it. At compact widths, move an actionable decision above the composer. Empty workspaces lead with an example and a clear start action. |
| Task | What is happening, and what can I do now? | One stable destination reachable from Home, Activity, and the artifact. Current state and next action lead. Progress, steps, and evidence remain attached to the same request. Keep scope, inputs, and outputs adjacent at wide widths and inline at compact widths. |
| Review | What exactly am I authorizing? | Reach review from the task. Lead with the actual change, target and consequence. Back leaves the request pending. Decline records the choice and keeps completed work. The core must recheck exact action identity and scope at dispatch. |
| Artifacts | Where is the thing I can use? | Open the output directly from its task. Show version, source, limitations, and a link back to the task. Keep past revisions available when supported. |
| Activity | What happened, and where is the evidence? | Workspace history by default, with explicitly chosen broader scope if supported. Link into the task, artifact, or receipt. Record actual changes, including completed subsets. |
| Automations | What will run again? | Keep a stable navigation destination for definitions and runs. Each run should return to the same task and review model. Keep empty states brief. |
| Management | Where do I set access and configure capabilities? | Keep tools, skills, agents, connections, and workspace policy discoverable from management and at the point of need. Preserve app-wide Settings and Profile as distinct scopes. Any change to their approved navigation needs a founder decision. |

## Walk through the work

Use a set of three sample meeting notes. In **Fieldnotes Studio**, pick up a pending review. Read which notes would move, where they would go, and what changes. Back closes the review and returns focus. Decline preserves the index and leaves the source paths intact. Approve, then simulate a destination failure after the first two moves. Open the surviving index, return to the task, and retry only the remaining file. Activity should account for each known outcome. In **Personal**, use the example to start from an empty workspace. While editing, switch away and back to check that the draft follows its workspace.

| State | What the person needs to see | Acceptance observation |
| --- | --- | --- |
| No task or interrupted draft | Workspace, what can start here, retained text | Switch away and back. Each workspace shows its own draft. |
| Proposed work | Intended outcome, input scope, and what requires a decision | A plan can produce a draft before any move is approved. |
| Awaiting approval | Exact files, origin, destination, and consequence | Explain what changes before deciding. Escape closes the review and returns to its trigger. |
| Running or stopping | What is underway and what Stop can still prevent | Stopping before the simulated moves preserves the index and gives zero moves. In production a stop request and a confirmed stop need distinct states. |
| Partial outcome | Completed effects, failed item, reason, retained output | Show two of three moves and let the user retry Review.md only. A genuinely uncertain write would instead require reconciliation before any retry. |
| Completed | Verified effects, result and work record | Open the index and trace it back to its task. Only verified results count as done. |
| Stale review, lost service or restart | What changed, what survived, and how to regain control | In the production slice invalidate changed proposals, wait for fresh approval, and recover state from durable records. These paths need runtime evidence. |

## Why the layout is arranged this way

- **Put context where a decision happens.** The toolbar anchors scope throughout the session. The review repeats it beside the actual sources and destination, so the person can check it without remembering where they started.
- **Use location to communicate priority.** Home gives start and resume stable positions. The task detail has one current next action and a persistent record. Related secondary controls stay beside their task or output.
- **Let interruptions be resumable.** Draft, state, outcome, and history belong to a task in a workspace. An approval can wait while the person opens the draft. The artifact returns to that same task.
- **Make consequential choices deliberate.** The review uses concrete action verbs and a safe initial focus. Incomplete work gets a plain explanation and the narrowest useful recovery.
- **Use a restrained operating surface.** Quiet rail, warm light surfaces, layered dark surfaces, readable status words, one accent, and consistent controls let the work supply the visual detail. The colors are prototype choices and the approved native visual and navigation decisions remain the reference for any integration.

These are design hypotheses. Evaluate them through observable behavior, including whether people identify the workspace, infer the correct effect of an approval, and recover from the partial result without repeating the successful moves. [Wayfinder UI/UX research synthesis](../research/synthesis/ui-ux-synthesis.md)

## How to stop the add-and-rearrange cycle

Before making a new screen or adding a control, write the user job, the state that makes the control relevant, its owner, its entry and return paths, and the behavior that demonstrates success. Use a real workflow fixture with a failure. If the addition has no distinct job, fold it into the surface that already owns that job. If it does, put it at the decision point and preserve the existing paths that still apply. For example, a new model selector belongs alongside model-dependent scope or provider preferences. A task awaiting approval needs the affected data and destination next to the review.

Use the same walkthrough for each proposed change. Observe first clicks and wrong turns, time to find the next step, and whether participants can explain scope and effects in their own words. Include a person unfamiliar with automation, a frequent user resuming interrupted work, and keyboard-only operation. Compare against the incumbent with equivalent sample records. Evaluate navigation and trust before spending time refining themes.

## Build order after review

1. Prove one J1 file-work slice from Home through exact approval, execution, verification, partial recovery and Activity. Bind task and workspace in the trusted Rust core and render its decisions via the approved Tauri/React path. Use the current artifact and ledger ownership in the architecture. Hold adoption of materially changed navigation, Home hierarchy, and identity for founder review.
2. Run J2 research-to-artifact through the same destination, with sources and revision history. Do the same for J3 user takeover and uncertain submission. Add new structure only when a journey demonstrates a missing role.
3. Extend the task model to scheduled runs. Qualify restart, expired or changed approval, interrupted dispatch, narrow viewport, Windows Narrator and appearance settings before calling the experience ready.

The browser prototype is an offline simulation with in-memory fixture state, one sample file task per workspace, and two concept palettes. The expanded product map below adds the other entry points and sample interactions. Production search, multiple active tasks, account setup, persistence, native dialogs, and platform accessibility need separate implementation and qualification. [PRD journeys](../product/Wayfinder_PRD_v1.0.md#4-primary-user-journeys-and-acceptance-scenarios) · [V1 architecture](../architecture/ARCHITECTURE.md#v1-architecture-plan) · [Data model](../architecture/database.md)

## Expanded product map

The first prototype tested how a task stays coherent through approval, partial execution and retry. This revision tests how people find the rest of Wayfinder. The permanent rail has five destinations. The active workspace stays in the toolbar, along with **Find features**. The feature finder searches the same named destinations shown in the interface and serves as a fallback when the user guesses a different category.

| Permanent destination | Reason to visit | What belongs one level in |
| --- | --- | --- |
| Home | Start something or resume a task that needs attention. | Ask, organize, research, browser work, meeting work and format support. Start cards lead to the relevant task or input. |
| Activity | Find out what Wayfinder is doing and intervene. | Tasks, decisions, history, receipts, recovery and notifications. A review always returns to its owning task. |
| Library | Find an input or a deliverable. | Source roots and imported files, outputs, revisions, export, collections and trash. An artifact links back to the task. |
| Automations | Set up or supervise repeat work. | Draft definitions, schedules and triggers, runs and background eligibility. A run links into Activity. |
| Manage | Set up capabilities, access or preferences. | Four visible groups for workspace access, assistant capabilities, local data and app preferences. Dedicated views remain available for resources, connections, browser sessions, security and data. |

Five is a proposal to compare against four destinations that fold Automations into Activity and six destinations that split workspace access from settings. Repeat work has a distinct definition/setup journey, while Activity answers what already happened or needs action now. Keeping Manage grouped can help occasional setup stay discoverable. It may also cost expert users a step. Test first clicks for connecting an account, changing a schedule, finding an output and correcting a remembered note. If users repeatedly confuse Library with Manage for the same job, fix the label or offer a contextual entry from the relevant record.

## Capability coverage

The status column concerns source evidence, not the HTML's simulated actions. A mixed status means the area contains both existing and planned behavior. Desktop discovery means the app can list a record, while registration or execution has a separate contract. The capability rows cover documented areas and inspected code paths. They do not establish a complete count for undocumented plans.

| Destination | Capability | Evidence status | Source route |
| --- | --- | --- | --- |
| Home | Ask the assistant | Desktop | PRD §5.1 / Home |
| Home | Organize files | V1 plan | PRD §5.4 / J1 |
| Home | Research and cite sources | Worker + V1 plan | PRD §5.5 / research_tool.py |
| Home | Work on a website | V1 plan | Design Page 10 / J3 |
| Home | Process a meeting | Desktop + worker | Googleagent README / provider_chat.rs |
| Home | File formats and operations | V1 plan | PRD §6 |
| Activity | Tasks and progress | V1 plan | PRD §5.2 |
| Activity | Approval inbox | V1 plan | Design Page 12 |
| Activity | Activity history | Desktop | activity.rs / Design Page 3 |
| Activity | Recovery and receipts | V1 plan | Architecture Part 3 |
| Activity | Notifications | V1 plan | Design Pages 1, 13 |
| Library | Source files and roots | Desktop + V1 plan | Design Pages 2, 4 / meeting_artifacts.rs |
| Library | Outputs and previews | Desktop + V1 plan | Design Page 4 / PRD §5.5 |
| Library | Revisions and export | V1 plan | Design Page 4 |
| Library | Collections and trash | V1 plan | Design Page 4 |
| Automations | Automation library | Desktop discovery + V1 plan | Design Page 5 / resource_library.rs |
| Automations | Schedules and triggers | V1 plan + later | Design Page 5 / docs/architecture/database.md |
| Automations | Run history | V1 plan | Design Page 5 |
| Automations | Background work | V1 plan | Design Page 13 / Architecture Part 8 |
| Manage | Workspace management | Desktop + V1 plan | Design Page 2 / workspaces.rs |
| Manage | Agents | Desktop discovery + later | Design Page 6 / resource_library.rs |
| Manage | Skills | Desktop discovery + V1 plan | Design Page 7 / resource_library.rs |
| Manage | Tools and MCP | Desktop catalogue + V1 plan | Design Page 8 / tool_library.rs |
| Manage | Connections | Desktop + worker | Design Page 9 / Googleagent README |
| Manage | Browser sessions | V1 plan | Design Page 10 |
| Manage | Models and providers | Desktop | provider_chat.rs |
| Manage | Memory and provenance | Desktop commands + V1 plan | README / Iron Web workspace_memory.md |
| Manage | Storage and retention | Desktop counts + V1 plan | Design Page 11 / docs/architecture/database.md |
| Manage | Backup and restore | V1 plan | Design Page 11 / docs/architecture/database.md |
| Manage | Permissions and security | V1 plan | Design Page 12 |
| Manage | Settings and profile | Desktop + V1 plan | Design Page 13 / main.rs |

### What to store, and where users find it

| Record | Where it appears | Ownership and continuity |
| --- | --- | --- |
| Workspace, linked root and access | Toolbar, Library sources, Manage workspace and security | The Rust core binds tasks to the workspace and authorized root. Switching the view leaves existing task scope intact. |
| Conversation, task, decision and receipt | Home and Activity | One durable task reference ties the draft request, plan, exact approval, steps and verified effects together. Restore from committed state after restart. |
| Source, artifact and revision | Library and task results | Canonical source references and artifact metadata keep task and revision identity. Managed files hold artifact content. An exported copy is a separate operation. |
| Automation, trigger, occurrence and run | Automations, with individual work records in Activity | A definition can have several triggers. One qualifying occurrence creates its own eligible run. Held, expired and duplicate events must remain distinguishable from successful execution. |
| Account, browser session and secret | Connections, Browser Sessions and Security | Show verified identity and access details in the UI. Credential values belong to the credential broker. Uncertain effects link to reconciliation. |
| Remembered note and provenance | Memory and local data | Iron Web stores workspace and shared memory separately. The Gateway controls scope and authorized source use. Correcting or removing a source changes what remains eligible. |
| Portable backup, exclusions and restore | Manage → Backup and restore | Show the selected records and conflicts before committing. Keep portable data separate from credentials, temporary data and general project exports. |
### How to extend the map

Record the user outcome, owner, inputs, stored results, scope, permission and recovery. Place a new capability under the destination where someone already does the related job. Add a permanent destination only if a repeated, distinct job consistently fails the existing navigation. For example, Google Docs creation lives in task execution and review. The account setup belongs in Connections. The saved result belongs in Library. Each can link to the others using the same task and artifact identity.

Track undocumented ideas as open rows with a source or owner when available. Meeting capture, cloud transcription, Google writes, standalone Iron Web behavior and the native checkpoints are separate bodies of evidence. The shell should show their actual readiness and eligibility. The Home redesign below explores the Widget and companion within the existing navigation. Voice input remains paused in the documented direction.

[Product requirements](../product/Wayfinder_PRD_v1.0.md#5-functional-requirements-catalogue) · [Thirteen product design areas](design.md) · [Technical architecture](../architecture/ARCHITECTURE.md) · [Storage and recovery](../architecture/database.md) · [Current UI inventory](COMPONENT-INVENTORY.md) · [Desktop checkpoint](../../README.md) · [Worker capabilities](../../apps/wayfinder/Googleagent/README.md#tool-inventory-and-connector-contract) · [Workspace memory](../../Iron%20Web%201.0/workspace_memory.md) · [Open engineering work](../engineering/TASKS.md)

### Review these routes

1. Open a pending file decision from Home or Activity. Inspect its output in Library and return to the same task.
2. Start with a goal such as research, meeting follow-ups or website work. Follow the contextual links into sources, connections or sessions, then return to work.
3. Change the sample schedule and find its held occurrence. Use Manage to inspect background settings separately from the schedule.
4. Search for Memory or Backup without knowing where they live. Inspect scope, disable sample workspace memory, and switch workspaces to verify independent state.
5. Simulate browser sign-in handoff. Inspect the saved session and return control. Review the form-ready state and the recovery example for an uncertain write.

The HTML includes example source inspection, model routing, meeting output, browser handoff, schedule controls, memory and restore preview alongside the existing file journey. Some views show placement, readiness and related routes only. No persistence, external dispatch or provider setup is performed.

## Home, app-wide Assistant, Widget and companion

Home uses a workspace heading, a contour-backed composer, a work list and an attention area. The work list draws the sample task status, result, schedule and latest event from the same state as their full views. Approvals keep a direct route to the task.

| Surface | Prototype interaction | Production boundary |
| --- | --- | --- |
| Assistant | Open from any page or submit from Home. See the workspace and page you came from. Ask about approvals, files or schedules and follow the returned link. The conversation and unsent draft stay with the workspace while the preview is open. | A model-backed implementation needs scoped context retrieval, a disclosed model route and verified task state. Responses cannot grant permission or record effects. |
| Widget | Five configurable links to existing destinations. Open Customize Home or Edit to swap a link or hide the widget. | Desktop placement and persistence require an approved Windows design. |
| Companion | An original robot concept with a short hover response. It reflects the pending-review state and opens the same Assistant. It can be hidden independently. | This browser study explores the slot reserved in H18 and H19. A movable desktop companion and a full animation set remain separate design work. |

Retain the five-destination navigation. Keep the assistant and Widget as entry points into the same app records. In production, returning from a task or artifact to the Assistant should recover its workspace conversation. A consequential action retains its own task review.

[Design Home decisions H18–H21](design.md#dashboard-composition-and-companion-placeholders) · [Human–AI interaction requirements](../engineering-knowledge/requirements/ui-ux.json)


## App-wide visual system study

The second visual pass uses a violet and slate identity in both appearances. It applies the same roles to the shell, workspace surfaces, task detail, dialogs and assistant. The warm-green Home study remains earlier review evidence. This proposal uses the existing Inter font, Wayfinder mark, and five-destination navigation.

| Rule | Applied design |
| --- | --- |
| Spacing | Use a 4 px base. Place labels and values 4–8 px apart, group controls at 12–16 px, separate major sections at 24 px, and give wide pages 32 px margins. |
| Typography | Use Inter 12/16 for supporting labels, 14/20 for working text, 16/24 and 20/28 for sections, and 32/40 for desktop page titles. |
| Controls | Use a 40 px standard control and 56 px minimum record row. Use filled emphasis for the current primary action, a border for standard actions, and a quiet treatment for navigation and utilities. Preserve text for status and visible keyboard focus. |
| Color | Assign canvas, rail, raised surface, separator, text, muted text, selected, warning, success and focus distinct semantic roles. Verify role pairings in both modes. |
| Reflow | Keep reading and work regions separate at desktop widths. Place supporting content below the main region at compact widths. Keep the workspace, search and assistant reachable. |
| Motion | Use short motion for transient panels and interaction feedback. Reduced-motion preferences remove companion hover animation and entrance motion. |

Home uses an asymmetric workspace overview. Activity puts work, pending decisions and history behind three filters within one record surface. Library uses a filtered record list and an adjacent output preview, with a full document view reachable from task results. Automations puts schedule cadence and an observed run outcome in their own regions. Manage uses a category index and restores the highlighted category on return from a detail. The Assistant, feature finder and approval review share the same palette and control roles.

References consulted for this proposal were Fluent's proximity and spacing guidance, Carbon's proportional grid, Spectrum's action-button treatment, and Radix's color scale roles. Adapted measurements are Wayfinder preview decisions. [Fluent layout](https://fluent2.microsoft.design/layout) · [Carbon 2x Grid](https://www.carbondesignsystem.com/building-blocks/foundations/2x-grid/overview) · [Spectrum action button](https://spectrum.adobe.com/web/rsp/components/action-button) · [Radix Colors](https://www.radix-ui.com/colors/docs/palette-composition/understanding-the-scale)
