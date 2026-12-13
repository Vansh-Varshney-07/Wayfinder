# Wayfinder Architecture

**Status** · V1 architecture plan complete · Runtime and release qualification pending

Wayfinder is a local-first, single-user Windows desktop assistant. This plan defines the rebuild's component boundaries, repository layout, execution and data flow, and release qualification. The numbered decisions below preserve the agreed choices and their rationale.

## Sources

- Product goals, first-release journeys, inherited architecture constraints, and the technical design register. The referenced Wayfinder PRD v1.0 is absent from this workspace.
- Approved page behavior, cross-page rules, and later product decisions. [Wayfinder Product Design](../design/design.md)
- The Windows preview documents the previous application. Iron Web has its own architecture and predates the Wayfinder app. Desktop preview (historical reference, absent from this workspace) · [Iron Web 1.0](../../Iron%20Web%201.0/README.md)

## V1 architecture plan

### Scope and dependencies

Build a fresh Tauri 2, SolidJS, and TypeScript desktop app with a trusted Rust core and a supervised Python runtime for Hermes and qualifying parsing or analysis jobs. Integrate the existing Iron Web 1.0 Rust library into the core process behind the Memory Gateway and keep it independently testable. Start V1 with separate app data and a fresh Iron Web store. The Electron preview serves as historical reference.

The release must complete J1 authorized file and document work, J2 source-backed research through artifact export, and J3 browser-assisted work with visible user handoff and verifiable outcomes. Qualify support per file format and operation, site workflow, provider, and Windows environment. The product design governs scope and exclusions. Design normal use for local-first operation with standard Windows user privileges. Approved remote services remain subject to workspace policy and authorization. New workspaces use the explicitly configured app processing policy, with Local Models Only as the initial default when none is set. [V1 journey acceptance](../design/design.md#first-release) · PRD constraints

### Components and communication

~~~mermaid
flowchart LR
    UI["Tauri desktop shell and SolidJS UI"]
    CORE["Trusted Rust core"]
    WORKER["Supervised Python and Hermes jobs"]
    APPDB[("App SQLite")]
    FILES["Managed artifact files"]
    MEMORY["Memory Gateway and Iron Web 1.0"]
    STORES[("Shared and per-workspace Iron Web SQLite")]
    ADAPTER["Rust-owned action adapters"]
    SECRET["Credential broker"]
    BROWSER["Managed browser sessions"]
    SERVICES["Approved providers, connectors, and MCP"]

    UI <-->|"Typed commands and scoped events"| CORE
    CORE <-->|"Versioned worker messages"| WORKER
    CORE --> APPDB
    CORE --> FILES
    CORE --> MEMORY
    MEMORY --> STORES
    CORE --> ADAPTER
    ADAPTER --> SECRET
    ADAPTER --> BROWSER
    ADAPTER --> SERVICES
~~~

| Component | Responsibility and boundary |
| --- | --- |
| Desktop shell and frontend | Render scoped views, task progress, attachments, and shared approval reviews. Use typed desktop commands and scoped events through the shell. Fetch large stored results on demand. The desktop command path has no local listening endpoint. |
| Trusted Rust core | Own workspace binding, authorization, approvals, plan verification, scheduling, dispatch, durable state, recovery, resource limits, and worker supervision. Known workflows and agent-led plans use this same path. |
| Python and Hermes | Run on-demand, task-scoped reasoning and bounded analysis. Receive only eligible tool definitions and job-bound references or authorized input. Return proposed actions and results. Rust enforces required user approvals and authorizes dispatch of protected operations. |
| Action adapters and credential broker | Validate the reviewed target, operation, account, destination, and current grant at dispatch. A Rust-owned adapter performs the action or sends its exact authorized command to a managed runtime. Credential values stay behind the broker or their authorized adapter. |
| Managed browser | Own profile storage and user handoff within a saved or temporary session. The core controls which task may act, stops agent input and capture for handoff, and verifies the expected site and account on resume. API account identities are held separately. |
| Memory Gateway and Iron Web | Apply task, workspace, source, and memory policy before reads or writes. Use Iron Web 1.0 as the comparison baseline and qualify memory behavior through the gateway. |

Use one authoritative versioned definition per interface and contract tests across Rust, TypeScript, and Python where applicable. Private inherited worker pipes are the first transport. Prove that the transport and supervision work through the managed isolation route before choosing the packaged implementation.

### Repository layout

All rebuild source and rebuild-specific tests live under `apps/wayfinder/`. Shared documentation stays at repository level. Directory names below are the V1 layout targets.

~~~text
apps/wayfinder/
├── frontend/                   SolidJS and TypeScript
├── src-tauri/                  Windows shell and desktop command bindings
├── crates/
│   ├── wayfinder-core/         Permissions, execution, storage, and adapters
│   └── iron-web/               Independently testable Rust memory library
├── worker/                     Supervised Python and Hermes runtime integration
├── contracts/
│   ├── desktop/                Desktop command and scoped event definitions
│   └── worker/                 Worker message definitions
└── tests/
    ├── contracts/              Cross-language compatibility fixtures
    └── windows/                Packaged journey and recovery checks
~~~

### App instance, data ownership, and persistence

One Rust core owns each per-user Wayfinder app-data root. Acquire exclusive ownership before mutable stores are opened for writes or migrations or the scheduler starts. A second launch focuses the owning instance where available or exits cleanly. An update hands ownership over after the running core stops. After interrupted shutdown, a new owner takes the same guard and passes startup recovery before dispatch. Keep the rebuild app-data root separate from the preview.

| Store | Authority and contract |
| --- | --- |
| App SQLite with WAL | Rust owns workspace metadata, current task and step state, Activity, grants, approvals, receipts, automation occurrences, and artifact references. Commit task state and related Activity changes together. App search starts with full-text indexes and structured filters, with canonical scope checks before display. |
| App-managed artifact files | Format adapters stage and validate bytes. The shared Rust publisher records verified versions and their content references. Recovery must repair or discard interrupted staging without publishing an incomplete version. Linked originals keep their existing location and follow reviewed edits. |
| Research source records | Store scoped sources once and keep a citation map for each artifact version. Recheck current source and destination access before display or export. |
| Browser profiles and credentials | Keep browser profile data in its session boundary and provider secrets in protected credential storage subject to B06 qualification. Keep ordinary logs and portable backups free of credentials, live sign-ins, and grants. |
| Iron Web durable stores | One Iron Web 1.0 engine owns a shared SQLite database and one SQLite database per workspace. Each holds its own sources, claims, knowledge graph, search indexes, and context receipts. The Memory Gateway enforces current source eligibility and coordinates resumable cleanup. |

Disabling memory for a workspace stops both use and updates of remembered context for its tasks, including shared memory. Moving information to shared memory requires explicit user action or approval. Portable backups omit remembered context. Stage consistent selected app data under the brief write hold in D07 and verify it before publishing. Select storage per workload and keep one authority for each record family. Qualify specialized stores against the current baseline before adoption. The Database workstream owns the detailed schema, migrations, and restore contracts. [Database design](database.md) · [Data design](../design/design.md#page-11-data)

### Execution, access, and recovery

1. Bind each task to its original workspace. The active workspace supplies the default for new work. An authorized All Workspaces view has its own display scope and leaves task ownership intact.
2. Validate the task outline or known workflow in Rust. Resolve eligible agents, skills, and model routes, then issue narrowly scoped worker jobs. Pin versions for traceability and check current authority on every protected operation. Delegation stays one level deep.
3. Resolve the exact target, account, and destination. A current grant must cover each protected invocation. Use an immutable action intent for required review and require fresh approval when material details change. Pause an enabled MCP action for review after any definition change.
4. Before consequential dispatch, persist enough redacted attempt information to identify it independently of the step checkpoint. Apply current revocation, pause, scope, and queue checks at the action boundary. Keep one state-changing step in flight per run and allow verified independent reads to run in parallel.
5. Record the outcome and relevant evidence. Resume from verified checkpoints. Persist an uncertain external action as **Needs reconciliation** and use supported authorized read-only verification where eligible. Keep the hold if the result stays uncertain. Temporary work requires manual resume.
6. On restart, load durable safety state and classify all unfinished runs locally before enabling new dispatch. Eligible provider verification follows separately. Reuse the started occurrence's run identity and enforce the five-pending-entry limit per automation. Background Work and Security keep separate hold and release rules.

The scheduler runs in the core and uses durable occurrence identities. Use verified event sources with online delivery or authorized replay. Preserve explicit Quit semantics and report only events actually received. Bound worker lifetime, concurrent reads, queue admission, and provider use. Measure numeric limits on the target Windows environments.

### Build and qualification plan

These are planned increments. The implementation plan will break them into tasks once the project documents are ready. Each increment has evidence to capture against the exact code or packaged build being evaluated.

| Increment | Planned work | Exit evidence |
| --- | --- | --- |
| Foundation | Lay out the app, introduce the trusted core and worker contract, enforce exclusive app-data ownership, and build the workspace, grant, approval, and recovery path. | A second launch leaves the active core as sole owner. Wrong-workspace use and revoked permissions are blocked at dispatch. Restart restores holds before new work. |
| J1 · Authorized file work | Prove a small set of file operations through the desktop, exact reviews, approved folder handling, staged writes, and Activity receipts. | Verify actual file changes and per-item failures. Exercise changed folders or targets, refused approval, and restart during a change. |
| J2 · Research to artifact | Qualify authorized retrieval, provider and model rules, citation mapping, shared publication, revision, and export. | A selected version opens correctly and its citations resolve or disclose unavailable evidence. A failed or interrupted revision preserves the previous version. |
| J3 · Browser-assisted work | Qualify a managed session, site and account scope, visible sign-in handoff, exact submission review, and operation-specific receipt. | Demonstrate the workflow in a controlled site case. Interrupt after submission and show reconciliation without duplicate submission. |
| Windows release | Qualify the candidate installer and update path, background behavior, data recovery, accessibility, and resource usage on the measured Windows matrix. | All three packaged journeys and mandatory safeguards pass. The support catalog names the verified capabilities and environments. |

| Prototype or release check | Evidence to collect before claiming support |
| --- | --- |
| Managed worker isolation and IPC | Verify bounded filesystem and network scope, the private worker channel, process-tree cleanup, timeout, cancel, and Quit through the OpenShell and NemoClaw candidate route. |
| Credential storage and app database encryption | Verify credential types and background access. Verify protected keys, journal and recovery coverage, full-text search, migrations, and recovery during realistic failures. |
| Iron Web 1.0 integration | Compare the standalone crate and the packaged gateway on retrieval, provenance, temporal corrections, source revocation, context delivery, and interrupted recovery. Qualify Windows embedding and document coverage and gaps for hot context, context cards, and durable evidence. |
| File handling and publication | Verify opened-object identity and folder isolation on Windows, input size limits, independent format fixtures, and references to published files after interruption. |
| Managed browser and provider identity | Verify session isolation, delayed-command handoff, fresh account evidence when required, profile recovery, and reliable receipts for each supported operation. |
| Scheduler and Windows lifecycle | Verify expiry, recurrence and daylight saving, event authentication and replay, resume after sleep, Security holds across restart, explicit Quit, quiet behavior, and no duplicate dispatch. |
| Installer and updates | Verify package authenticity, clean setup, worker runtime delivery, interrupted update, compatible rollback, and preservation of newer data where possible. Set Windows, hardware, and performance targets from measured builds. |

The release requires all three launch journeys and mandatory safeguards. Disable or omit isolated failing optional capabilities, verify that alternate entry points cannot enable them, and rerun affected checks. Keep the exact schema, API contracts, implementation tasks, and test fixtures in their respective project documents. Complete those documents before creating per-feature Spec Kit packages. PRD release gates · [Documentation roadmap](../engineering/documentation-roadmap.md)

## Parts

The decision records below cover all ten parts.

| Part | Topic | Decisions covered | Status |
| --- | --- | --- | --- |
| 1 | System and process boundaries | Rebuild scope, desktop shell, trusted core, runtime boundaries, and project structure | A01–A13 decided, isolation prototype pending |
| 2 | Workspaces, permissions, and approvals | Identity and scope, capability checks, grants, exact action review, revocation, and secrets | B01–B07 decided, credential prototype pending |
| 3 | Tasks, orchestration, and recovery | Direct and agent-led execution, plan and run state, checkpoints, receipts, retries, and reconciliation | C01–C07 decided |
| 4 | Data, search, and Iron Web | Application and memory stores, scoped retrieval, provenance, retention, encryption, deletion, backup, and restore | D01–D07 recorded. Database design in progress. |
| 5 | Agents, skills, tools, and models | Worker lifecycle, capability registry, MCP controls, provider routing, local execution, and fallback | E01–E06 decided |
| 6 | Files, research, and artifacts | File access, format adapters, source verification, publishing, versions, and export | P6-Q1–Q6 decided, Windows file handling qualification pending |
| 7 | Browser sessions and connections | Browser and API account boundaries, credentials and session storage, manual handoff, and verified submissions | P7-Q1–Q6 decided, browser prototype pending |
| 8 | Background work and Windows lifecycle | Scheduler, triggers, tray and startup, pause and resume, notifications, and resource limits | P8-Q1–Q6 decided, Windows lifecycle and source qualification pending |
| 9 | Desktop interface and input | UI contracts, state updates, accessibility, and supported multimodal input | P9-Q1–Q6 decided |
| 10 | Packaging, migration, and release verification | Installation, Windows isolation, updates and rollback, end-to-end acceptance, and supported environments | P10-Q1–Q6 decided, packaged verification pending |

## Part 1 — System and process boundaries

The inherited architecture baseline in PRD §1.2 included Tauri 2, React and TypeScript, a trusted Rust core, and a Python AI and data runtime. A03 records the migration to SolidJS.

### A01 — What carries forward into the rebuild?

**Decision** · Build the Wayfinder frontend and backend from scratch using the product and architecture documents we develop together. Treat the Electron preview and its backend as historical reference.

**Iron Web** · Carry forward the existing Iron Web 1.0 Rust crate. A02 records its runtime boundary. Part 4 covers behavior qualification, storage, and data migration.

### A02 — Where should Iron Web 1.0 run?

Both options put memory access behind Wayfinder's Memory Gateway, which controls what the app can read and write for each workspace and task. [Design · Memory and Iron Web](../design/design.md#memory-and-iron-web)

| Option | Approach | Trade-off |
| --- | --- | --- |
| A | Integrate the existing Iron Web Rust library into the trusted core. | Keeps the library independently testable and simplifies packaging and calls. Iron Web shares the core's process lifetime and address space. |
| B | Run Iron Web as a separate local Rust process supervised by Wayfinder. | Allows independent restart and a process boundary. Adds local IPC, supervision, and more recovery cases. |

**Recommendation** · A for the first release. Keep the gateway interface explicit so we can revisit a separate process if memory workloads materially affect app stability or responsiveness.

**Decision** · A for V1. Iron Web is a Rust library loaded into Wayfinder's trusted core. Wayfinder accesses it through the Memory Gateway.

### A03 — Which stack should we use for the new desktop frontend?

| Option | Approach | Trade-off |
| --- | --- | --- |
| A | Confirm the PRD baseline of Tauri 2, React, and TypeScript for the fresh frontend. | The architecture and packaging work can proceed against a defined stack. Windows integration still needs validation. |
| B | Prototype a Windows-native shell and UI stack before deciding. | Gives us evidence about native integration at the cost of prototype work before the frontend stack is set. |
| C | Keep Tauri 2 and TypeScript and use SolidJS for both the main and trial windows. | Existing JSX and styles can be reused. State, effects, event handling and focus restoration require conversion and regression testing. |

**Decision** · C for V1, revised 13 December 2026. The requested framework migration supersedes the React choice in the inherited PRD baseline. SolidJS uses signals for view state. Rust retains authority over persistent state, commands and approvals. Verify both windows on Windows before release and measure startup and memory on the target machines before claiming a performance improvement.

### A04 — How broad should the Python runtime be in V1?

| Option | Approach | Trade-off |
| --- | --- | --- |
| A | Run Hermes in a supervised Python process. Allow bounded parsing or analysis jobs there when a supported workflow calls for them. | Gives us flexibility for document and AI workflows. Adds to the code and dependencies that require isolation and packaging checks. |
| B | Use the Python process for Hermes only and implement document and data adapters in Rust. | Keeps the Python boundary narrower. Requires Rust adapters for each supported document and data operation. |

**Recommendation** · A. Keep access, approvals, storage ownership, and protected actions in Rust. Qualify individual Python jobs only as needed.

**Decision** · A for V1. Run Hermes in a supervised Python process. Allow bounded parsing or analysis jobs where a supported workflow needs them. Rust owns access checks, approvals, durable application state, and authorization of protected actions.

### A05 — How should the frontend communicate with the trusted core?

| Option | Approach | Trade-off |
| --- | --- | --- |
| A | Use typed desktop commands and scoped events between the frontend and the Rust core. | Fits a single desktop client and keeps the core off a listening port. Requires a separate runtime interface for the Python process. |
| B | Run an authenticated local API that the desktop UI and potential future local clients can call. | Provides a shared client interface. Adds endpoint security, startup, and lifecycle work to V1. |

**Recommendation** · A. Use the desktop command path for the V1 UI and decide the separate worker communication protocol when we design the runtime boundary.

**Decision** · A for V1. The frontend uses typed desktop commands and scoped events to communicate with the trusted Rust core. The frontend path requires no local listening endpoint.

### A06 — How should the Rust core communicate with Python workers?

| Option | Approach | Trade-off |
| --- | --- | --- |
| A | Give each core-launched worker a private stream over inherited pipes. Exchange versioned messages for jobs, progress, cancellation, and results. | Ties the communication channel to the worker lifecycle. Logs need a separate stream and a restarted worker opens a new channel. |
| B | Use a restricted Windows named pipe with authentication for each runtime session. | Supports reconnection and a separately hosted worker. Adds endpoint permissions, session authentication, and cleanup. |

**Recommendation** · A for the first local-worker prototype. Validate the same message contract across the isolation boundary before committing to a production transport.

**Decision** · A. Use private inherited pipes for versioned job, progress, cancellation, and result messages between Rust and the Python workers it launches. Validate that the worker channel can be carried through the managed isolation route in A08.

### A07 — Who should start and stop the worker processes?

| Option | Approach | Trade-off |
| --- | --- | --- |
| A | Have the Rust core launch and supervise on-demand, task-scoped worker processes directly. | Gives one owner for startup, timeout, and cancellation. Each worker launch pays runtime startup costs. |
| B | Have the Rust core supervise one Python runtime manager that starts and stops the task-scoped workers. | Can share runtime setup and runtime-specific launch logic. Adds a process and another failure boundary. |

**Recommendation** · A initially. Measure startup costs and revisit a runtime manager if qualification shows it is needed.

**Decision** · A. The Rust core directly launches and supervises on-demand, task-scoped workers. The core owns timeouts, cancellation, and worker shutdown.

### A08 — Which worker isolation route should we prototype first?

The product design names OpenShell and NemoClaw as part of the intended isolation direction. A prototype should show that the selected packaged runtime can execute an authorized job within its scope, block access beyond that scope, and stop all associated work at cancellation or Quit. [Design · Worker runtime](../design/design.md#workerruntime-architecture-discussed-later)

| Option | Approach | Trade-off |
| --- | --- | --- |
| A | Prototype a Windows-native worker boundary first, then evaluate a managed runtime if the native route cannot meet the requirements. | Tests the intended desktop deployment with fewer setup components. Hermes compatibility and isolation still need evidence. |
| B | Prototype a managed OpenShell and NemoClaw route from the Windows app first. | Tests the product's intended sandbox direction early. Windows installation, runtime connectivity, and lifecycle still need evidence. |

**Recommendation** · B first to test the named sandbox direction. Keep Windows-native as a candidate if the managed route does not meet the Windows installation or lifecycle requirements.

**Decision** · B. Prototype the managed OpenShell and NemoClaw route from the Windows app first. Production isolation remains open until the prototype verifies scope enforcement, worker communication, cancellation, and shutdown.

### A09 — Where should the fresh Wayfinder source live?

Both options use a fresh frontend and backend and carry forward the Iron Web 1.0 Rust crate. The old preview remains a historical reference.

| Option | Approach | Advantage | Disadvantage |
| --- | --- | --- | --- |
| A | Put the new source in a dedicated directory in the current repository, for example `apps/wayfinder/`, and give it its own build entry points. | Keeps the decisions, source references, and team work in one place. The preview remains easy to inspect when needed. | The repository contains two app generations. Build, test, and setup paths must clearly target the new app. |
| B | Start a new repository for the fresh app and bring over the agreed documentation and relevant Iron Web reference material or fixtures. | Gives the new app a clear root and a clean boundary for build and release automation. | Requires a separate repository setup and a deliberate handoff of docs, provenance, and collaboration history. |

**Recommendation** · A if the team wants to keep working from this repository. B is a good fit if the rebuild will have a separate ownership or release lifecycle.

**Decision** · A. Put the fresh Wayfinder source in a dedicated directory in the current repository, with separate build and test entry points. `apps/wayfinder/` is the proposed path.

### A10 — How should we organize the trusted Rust core?

Both options keep Iron Web as an independently testable library inside the core process. The Tauri shell calls the core using the agreed desktop interface.

| Option | Approach | Advantage | Disadvantage |
| --- | --- | --- | --- |
| A | Start with one core crate and explicit modules for permissions, execution, storage, and adapters. Keep the shell and Iron Web library separate from the core crate. | Gives the two developers fewer crate interfaces to change while the application is taking shape. Modules can be tested independently. | The team must enforce module boundaries through visibility, tests, and review. A growing module may need to be extracted later. |
| B | Split permissions, execution, and storage into separate Rust crates from the start. Keep them in the same application process. | Makes dependency boundaries explicit and allows crates to be tested separately. | Adds public interfaces and cross-crate coordination early, while some responsibilities and signatures are still changing. |

**Recommendation** · A for V1. Agree on module ownership first and extract a crate if its reuse or dependency boundary calls for it.

**Decision** · A for V1. Use one trusted Rust core crate with explicit modules for permissions, execution, storage, and adapters. Keep the Tauri shell and the Iron Web library in separate crates.

### A11 — How should Rust, TypeScript, and Python keep their interface types aligned?

This covers the typed desktop commands and events in A05 and the versioned worker messages in A06. The API document will describe the concrete contracts and errors.

| Option | Approach | Advantage | Disadvantage |
| --- | --- | --- | --- |
| A | Keep one authoritative versioned definition per interface. Generate or mechanically check the matching language types and exercise representative messages in contract tests. | Gives both halves a shared reference and catches accidental drift before integration. | Requires schema tooling, build integration, and conventions for how generated types are used. |
| B | Define the interfaces in Rust and maintain the TypeScript and Python types by hand. Use shared message fixtures and contract tests to check compatibility. | Starts with fewer build tools and gives each language idiomatic types. | Each interface change takes coordinated edits. Drift can persist until a contract test catches it. |

**Recommendation** · A for the shared boundary. Keep validation and compatibility rules explicit in the API document.

**Decision** · A. Keep one authoritative, versioned definition per interface. Generate or mechanically check the matching Rust, TypeScript, and Python types as applicable, and verify representative messages with contract tests. Choose the schema tooling in the API document.

### A12 — Where should reusable rebuild code live in the repository?

Both options put the fresh app in `apps/wayfinder/` and keep Iron Web independently testable. The choice determines where the shared Rust library and cross-language contracts live.

| Option | Approach | Advantage | Disadvantage |
| --- | --- | --- | --- |
| A | Keep the shell, frontend, core crate, Iron Web crate, Python worker, and shared contracts together under `apps/wayfinder/`, in separate component directories. | Gives the rebuild one source root and makes its build, test, and setup paths easy to find. | A future consumer outside the app may need to reference an app-owned path or move a shared component later. |
| B | Keep app-specific code under `apps/wayfinder/` and put Iron Web and shared contracts in separate repository-level package directories. | Makes independent reuse and release of shared components easier to organize. | Adds repository-level tooling and more paths to coordinate while Wayfinder is the main consumer. |

**Recommendation** · A for V1. Separate the crates and interface definitions within the rebuild root so their boundaries stay clear.

**Decision** · A for V1. Keep the shell, frontend, Rust core, Iron Web crate, Python worker, and shared contracts in separate component directories under `apps/wayfinder/`. Keep Iron Web independently testable.

### A13 — Which app instance owns an app-data directory?

**Decision** · One trusted Rust core owns each per-user app-data root in V1. Require exclusive ownership before writes, migrations, and scheduler startup. A second launch focuses the existing app or exits cleanly. Updater handoff and restart recovery must preserve exclusive ownership.

**Rationale** · One owner gives the write coordinator, migrations, and scheduler a shared concurrency boundary. Separate developer or test instances can use distinct roots.

## Part 2 — Workspaces, permissions, and approvals

The trusted Rust core checks permission at the final protected-action boundary. The design defaults to task-only access, allows narrowly reviewed saved grants where supported, and requires fresh approval when consequential details change. The first round defines how the core represents scopes and binds approval to a specific action. [Workspaces design](../design/design.md#page-2-workspaces) · [Security design](../design/design.md#page-12-security)

### B01 — How should Rust represent the scope of a grant?

| Option | Approach | Trade-off |
| --- | --- | --- |
| A | Use one grant record with typed scope fields for each capability family, such as a Windows folder, a browser session and site, or a provider account and operation. | Gives each family clear matching rules and review fields. A new family needs its own scope definition and tests. |
| B | Use a common resource-and-constraints format, with a validated schema and matcher registered per capability. | Lets families share a consistent format. Requires runtime validation of every capability's schema and matcher. |

**Recommendation** · A. Start with explicit scope types for the capabilities we intend to qualify in V1.

**Decision** · A. Use one grant record with typed scopes and matching rules for each supported capability family. Keep the scope fields explicit for review and final authorization.

### B02 — How should a worker refer to delegated access?

| Option | Approach | Trade-off |
| --- | --- | --- |
| A | Give the worker opaque references bound to its job and the selected resources. Rust resolves each reference and rechecks the current parent scope and action policy. | Keeps track of the precise subset issued to each job. Requires the core to manage and invalidate the references. |
| B | Give the worker resource descriptors and bind the worker's private channel to its job. Rust resolves each proposal against a job allowlist it owns. | Simplifies the payload handed to the worker. Every proposal needs resource normalization and allowlist matching. |

**Recommendation** · A. A worker's reference identifies the resource it was given. The core remains responsible for deciding whether that worker can use it for the proposed action.

**Decision** · A. Issue opaque job-bound resource references to workers. Rust resolves them and rechecks the current parent scope and action policy at use.

### B03 — How should an approval bind to the exact action?

| Option | Approach | Trade-off |
| --- | --- | --- |
| A | Make the reviewed action intent immutable. Store the approval against its ID and a fingerprint of the consequential details. Recheck the current target, account, destination, and permissions before dispatch. | Makes the link from review to dispatch explicit. Material changes create a new action intent and review. |
| B | Keep one versioned action record with an immutable snapshot of each approved revision. Dispatch only the reviewed revision after checking current details and permissions. | Keeps revisions under a single action ID. Requires the dispatch path to handle version checks and preserve older approvals accurately. |

**Recommendation** · A. Keep task identity stable while giving each materially changed review a distinct action intent.

**Decision** · A. Bind approval to an immutable action intent and a fingerprint of its consequential details. Keep the task identity stable. Material changes create a new intent and require fresh approval. Recheck the resolved details and permissions before dispatch.

### B04 — Can grants combine to cover a protected action?

Suppose one grant allows sending from the finance account to the billing team and a second allows sending from the support account to a vendor. The question is whether parts of those grants could authorize a new account and recipient combination. A workflow can still use separate grants for separate operations, such as reading a file and sending an email.

| Option | Approach | Advantage | Disadvantage |
| --- | --- | --- | --- |
| A | Require one live grant to cover the full scope of each protected capability invocation. Check any separate prerequisites and required approval as well. | Easy to show which grant covers the action. Preserves the relationships between accounts, resources, and destinations within a grant. | A legitimate combination absent from the available grants needs a new scoped grant. |
| B | Allow selected scope dimensions to combine under explicit, capability-specific composition rules. | Can reduce repeat reviews in workflows that intentionally manage permission dimensions separately. | Requires careful rules and tests to prevent grants from yielding a combination the user never authorized. |

**Recommendation** · A for V1. A single covering grant makes the action's scope easier to explain and test.

**Decision** · A for V1. Require one current grant to cover the full scope of each protected capability invocation. Check separate prerequisites and required approvals independently.

### B05 — When should queued work react to grant revocation?

Both options revoke the grant immediately in the trusted core and recheck current access at dispatch. The choice is when to update affected tasks and reviews.

| Option | Approach | Advantage | Disadvantage |
| --- | --- | --- | --- |
| A | After the revocation is recorded, proactively find known affected tasks and pending reviews and re-evaluate their status. | The user sees the impact sooner and can recover before a queued task reaches dispatch. | Requires tracking dependencies, coordinating status updates, and resuming any updates interrupted by a restart. |
| B | Re-evaluate each affected item when it is next opened or reaches dispatch. | Less coordination and a simpler queue implementation. | Unopened work may keep an older status until the next evaluation, which delays recovery cues. |

**Recommendation** · A. Re-evaluate the affected work so valid alternatives remain available and items that actually lost access show it promptly.

**Decision** · A. Revoke access immediately in Rust and proactively re-evaluate known affected tasks and pending reviews. Keep final access checks at dispatch.

### B06 — Where should the credential broker store provider secrets?

The Rust broker resolves credentials only for authorized operations. Both options keep raw secrets out of worker context, logs, and portable backups.

| Option | Approach | Advantage | Disadvantage |
| --- | --- | --- | --- |
| A | Store individual secrets in Windows-protected credential storage. Keep credential IDs and account metadata in Wayfinder. | Leaves protection of each stored secret to the platform. Wayfinder has no vault file format to maintain. | Storage limits and runtime availability must be tested with the provider credentials and Windows lifecycle we intend to support. |
| B | Keep secrets in a Wayfinder-managed encrypted vault and protect its encryption key through Windows. | Gives Wayfinder more control over entry format, updates, and rotation. | Wayfinder owns the vault format, key lifecycle, crash-safe updates, and recovery logic. |

**Recommendation** · A as the first prototype. Confirm that it supports the required credential types and that the broker holds the action when a secret is unavailable.

**Decision** · A for the first prototype. Store provider secrets individually in Windows-protected credential storage. Keep credential references and account metadata in Wayfinder. Verify supported credential types, storage limits, and availability during authorized background work before release.

### B07 — Who should dispatch a protected action after Rust approves it?

Both options require Rust to check current permissions and the exact reviewed action before dispatch. Reasoning workers can propose actions. The decision here concerns the trusted adapter that actually sends a provider request, modifies a file, or directs a browser to submit.

| Option | Approach | Advantage | Disadvantage |
| --- | --- | --- | --- |
| A | Keep dispatch under a Rust-owned adapter. It performs the action or sends the exact authorized command to a managed service or browser process. | Keeps the final access check, dispatch record, and revocation behavior together. | Specialized runtimes may need more integration work to expose the narrow operation Rust needs. |
| B | Let a qualified, supervised adapter process execute a single approved action through a short-lived, action-specific authorization. Recheck live permission at use and report the attempt to the core. | Accommodates specialized adapters that need their own runtime or process. | Adds cross-process checks and cleanup for expiration, revocation, duplicate dispatch, and lost receipts. |

**Recommendation** · A for V1. Qualify a separate execution adapter only when a concrete workflow needs it.

**Decision** · A for V1. A Rust-owned adapter performs the protected action or sends its exact authorized command to a managed browser or service. The core checks current permission and reviewed details at dispatch and records the attempt.

## Part 3 — Tasks, orchestration, and recovery

Known workflows and agent-led tasks share one trusted execution engine. Rust validates each step against the task scope, current grants, and any required exact-action approval before dispatch. The first round covers plan detail, durable state, and where to resume. [Direct and orchestrated execution](../design/design.md#direct-versus-orchestrated-execution) · [Activity design](../design/design.md#page-3-activity)

### C01 — How complete must an agent-led plan be before work starts?

| Option | Approach | Advantage | Disadvantage |
| --- | --- | --- | --- |
| A | Validate the goal, scope, and initial plan outline. Add execution-ready steps as earlier results become available and validate every new step before dispatch. Known workflows can supply a complete plan upfront. | Lets research start while later steps still depend on what it finds. Avoids filling in details without evidence. | The user sees less detail upfront. The engine must keep plan revisions and their reasons clear. |
| B | Require a complete initial plan with steps and dependencies before starting. Replan when new findings change the route. | Gives the user a clearer initial view of the work and its dependencies. | Open-ended tasks may require speculative steps and larger rewrites after early discoveries. |

**Recommendation** · A. Use a clear initial outline for open-ended work and validate the actual steps as details become available.

**Decision** · A. Validate the goal, scope, and initial outline for agent-led tasks. Add detailed steps as results become available and validate each before dispatch. Known workflows can supply a complete plan upfront. Both use the shared execution engine.

### C02 — How should Rust store task state and Activity history?

| Option | Approach | Advantage | Disadvantage |
| --- | --- | --- | --- |
| A | Store current task and step state in SQLite. Write each meaningful transition to Activity in the same transaction as the state update. | Gives the app fast current-state reads and a durable history. Restart can load the latest state directly. | Every transition must keep the current records and history entry consistent. |
| B | Use an append-only event log as the authoritative task record. Derive current state from those events and cache snapshots for fast reads. | Lets the system rebuild task state from recorded changes and inspect how it reached a state. | Adds event replay, versioning, and snapshot logic. History retention also needs rules that preserve recoverable state. |

**Recommendation** · A for V1. Keep current state easy to read and commit its Activity transition atomically.

**Decision** · A for V1. Keep current task and step state in SQLite. Commit each meaningful Activity transition in the same transaction as the associated state change.

### C03 — How often should a resumable task save its progress?

Both options durably record consequential action dispatch and outcomes. An uncertain outcome needs reconciliation before retry. The choice here concerns saving progress for the rest of the workflow.

| Option | Approach | Advantage | Disadvantage |
| --- | --- | --- | --- |
| A | Save a compact checkpoint after each completed step whose result can be reused. Verify the result and current access before reusing it. | Restarts can resume close to where work stopped. Useful for slow research and multi-step tasks. | Adds storage and writes, plus checks that saved results are still eligible for reuse. |
| B | Save named checkpoints at workflow milestones. After restart, repeat eligible read-only work from the last milestone and check individual action records for consequential effects. | Fewer checkpoints to store and reason about. | May repeat more read-only work after a crash, and external sources may have changed in the meantime. |

**Recommendation** · A. Store state and references to reusable results. Keep large outputs in their owning stores and recheck access before reuse.

**Decision** · A. Checkpoint each completed step with a reusable result using compact state and output references. Verify result validity and current access before reuse. Record consequential dispatch and outcomes independently of step checkpoints.

### C04 — Which independent steps should run in parallel in V1?

Both options run eligible independent read-only steps in parallel. The choice is how to schedule steps that change files, send requests with external consequences, or otherwise change state. Every step still needs current access and any required approval.

| Option | Approach | Advantage | Disadvantage |
| --- | --- | --- | --- |
| A | Allow effectful steps in the same run to overlap only when a qualified adapter can identify their resource conflicts and show the steps are independent. | Finishes large batches faster where different actions can safely overlap. | Requires reliable conflict detection and more tests for ordering, cancellation, and simultaneous failures. |
| B | Run one effectful step at a time within each run. Keep eligible read-only steps parallel and enforce shared resource conflicts across runs. | Makes ordering, cancellation, and receipts easier to follow. | Independent changes in a large run may take longer. |

**Recommendation** · B for V1. Keep read-only parallelism and qualify concurrent effects separately when the benefit warrants it.

**Decision** · B for V1. Run one step that changes state at a time within each run. Keep eligible independent read-only steps parallel and enforce shared resource conflicts across runs.

### C05 — How should Wayfinder decide when to retry automatically?

Both options give the Rust engine control of retry budgets, current authorization, and restart rules. A consequential action with an uncertain outcome enters reconciliation.

| Option | Approach | Advantage | Disadvantage |
| --- | --- | --- | --- |
| A | Define shared retry categories in Rust. Adapters report the observed outcome and supported retry safeguards. The engine applies a policy based on those facts. | Keeps retry behavior consistent across files, browser work, and connections. It is easier to test which failures may be retried. | The shared categories need enough detail to handle important differences between adapters. |
| B | Let each qualified adapter propose a retry rule for each operation and error. The engine validates the proposal against its safety limits and decides whether to schedule it. | Can make better use of provider-specific signals and recovery rules. | Requires more per-adapter testing and makes retry behavior harder to predict across workflows. |

**Recommendation** · A. Use shared policy and let adapters supply evidence and any stricter constraints the engine needs.

**Decision** · A. The Rust engine applies shared retry rules, budgets, and live authorization checks. Adapters report outcomes, retry safeguards, and any stricter constraints. An uncertain consequential action enters reconciliation before retry.

### C06 — Who should initiate verification when an action's outcome is uncertain?

Suppose Wayfinder submitted a form but lost the connection before it could verify the result. Activity shows **Needs reconciliation**. A missing confirmation leaves the outcome unresolved. Neither option repeats the submission without reconciliation.

| Option | Approach | Advantage | Disadvantage |
| --- | --- | --- | --- |
| A | During an eligible execution or resume, automatically run a supported, authorized read-only check. If it cannot establish the outcome, keep the action held for user review. | Can recover quickly when the service exposes a reliable receipt or activity record. | Requires operation-specific proof rules and current read access to the correct session, account, and destination. |
| B | Hold the action and wait for the user to start verification or supply evidence, including when Wayfinder has a supported read-only check. | Gives the user control of when verification happens and makes the initial recovery flow simpler. | More interruptions and slower resolution for outcomes Wayfinder could confirm safely. |

**Recommendation** · A where a supported check can verify the specific action. Respect the task's resume rules and keep the hold when the evidence is inconclusive.

**Decision** · A. During an eligible execution or resume, Wayfinder may automatically run a supported, currently authorized, read-only check for the specific action. Keep **Needs reconciliation** when the evidence is inconclusive and offer user review. An automatic check does not override the task's resume, account, or access rules.

### C07 — What should Wayfinder recover before dispatch resumes after restart?

Both options load durable pause and background policy first. Temporary tasks still need manual resume. Uncertain consequential actions stay held until they are reconciled, and verification follows C06.

| Option | Approach | Advantage | Disadvantage |
| --- | --- | --- | --- |
| A | Restore safety settings, then recover local records task by task. Let independent work proceed once the engine verifies that it cannot conflict with unresolved tasks. | A large or blocked task is less likely to delay unrelated work. | Requires strong dependency and conflict tracking even before every interrupted task has been inspected. |
| B | Run a local startup pass over all nonterminal runs before enabling new dispatch. Classify interrupted work, recover its holds, and leave provider verification or user review for later. | Gives the engine and scheduler a consistent view of interrupted work before they dispatch. | A large backlog can delay dispatch during startup. The UI should show recovery progress. |

**Recommendation** · B for V1. Keep the startup pass local, then let eligible work proceed while external reconciliation continues separately.

**Decision** · B for V1. Load durable safety policy and scan all unfinished runs locally before enabling new dispatch. Classify interrupted attempts and restore any holds. Provider verification and user review occur separately under C06 and the task's resume rules.

## Part 4 — Data, search, and Iron Web

Wayfinder owns application state. Iron Web 1.0 owns its separate memory store and runs inside the Wayfinder core behind the Memory Gateway. [Iron Web 1.0](../../Iron%20Web%201.0/README.md) · [Memory design](../design/design.md#memory-and-iron-web) · [Data design](../design/design.md#page-11-data)

### D01 — What should the Iron Web 1.0 integration prove?

**Decision** · Use the standalone Rust crate as the behavior baseline. Run equivalent fixtures through the Wayfinder Memory Gateway for scoped retrieval, evidence and provenance, temporal corrections and retractions, source revocation, context packets and receipts, and restart recovery. Record intentional differences where the gateway adds policy. Verify support for hot context, context cards, and durable evidence against the current code and record integration gaps before relying on any tier.

### D02 — What storage should each workload use?

**Decision** · Use SQLite in WAL mode for transactional app state. One Iron Web 1.0 engine in the core manages a shared SQLite database and a separate SQLite database per workspace, using the crate's existing relational graph, FTS5, and exact vector retrieval. An active, authorized workspace preference takes precedence over a shared default for the same preference. Keep managed artifact bytes in files and credentials in the qualified Windows credential store. A specialized vector, graph, search, or other store may take on a defined role if measured evidence supports it and its authority, scope enforcement, migrations, and recovery are qualified. Keep canonical writes with the owning component and make derived indexes rebuildable. [Storage placement](database.md#storage-placement)

### D03 — Should V1 carry over data from an existing Iron Web installation?

This is a one-time local migration decision. The product's V1 portable backups continue to exclude remembered context.

| Option | Approach | Advantage | Disadvantage |
| --- | --- | --- | --- |
| A | Qualify an explicit, opt-in migration of supported existing Iron Web records. Preview scope mapping, preserve provenance and corrections, and verify the destination before using it. Keep the original store intact. | Existing users can keep supported memory they already accumulated. | Adds migration work and cases for incompatible records, scope mapping, deletion history, and interrupted imports. |
| B | Start V1 with fresh memory. Keep the existing store intact and revisit import after the integration is qualified. | Simplifies qualification and gives the new app a clean starting point. | Existing remembered context is unavailable in V1 unless recreated through normal use. |

**Recommendation** · A if carrying existing memory into V1 matters. Use B if the first release can start with fresh memory.

**Decision** · B. Start Wayfinder V1 with a fresh Iron Web store. Keep the existing store intact and revisit local import after the integration is qualified.

### D04 — What should power search across Wayfinder app records?

This covers search in app-managed records such as Activity and artifact metadata. Iron Web keeps its own retrieval design. Every search result must pass current workspace and resource checks before its details or preview can be shown.

| Option | Approach | Advantage | Disadvantage |
| --- | --- | --- | --- |
| A | Start with SQLite full-text search and structured filters. Evaluate additional semantic search only if representative queries reveal gaps. | Keeps the first implementation small and makes matches easier to explain. | Keyword search can miss results when people use different words for the same idea. |
| B | Prototype a derived semantic index for app records alongside keyword search from the start. | Tests meaning-based discovery and mixed ranking earlier. | Adds embedding, storage, rebuild, and access-invalidation work before search quality has been measured. |

**Recommendation** · A. Measure real app searches first and use the results to decide if a semantic index would help.

**Decision** · A. Start app-record search with SQLite full-text search and structured filters. Enforce current workspace and resource access before showing details or previews. Consider a derived semantic index if representative queries reveal gaps.

### D05 — How should Iron Web handle a source that becomes unavailable?

Both options stop using a remembered detail as soon as it loses its only authorized supporting source. Details with independently authorized support can still be used. The choice is how to enforce that rule while updating the graph, vectors, and caches.

| Option | Approach | Advantage | Disadvantage |
| --- | --- | --- | --- |
| A | Record the eligibility change durably at the Memory Gateway. Check source eligibility before returning memory, then update affected stores and caches through a resumable cleanup job. | Access changes can take effect promptly even when cleanup spans several stores. Interrupted cleanup can resume. | The gateway needs reliable source-to-claim links and consistent checks on retrieval. Cleanup can remain pending and needs visible status where it affects the user. |
| B | Temporarily hold affected results and update all required stores and caches before reporting the change as fully applied. | Keeps the source records and derived stores aligned when the operation finishes. | A slow or unavailable store can delay completion. Recovery must keep affected results held if an update stops midway. |

**Recommendation** · A. Separate immediate access enforcement from physical cleanup, and report cleanup completion only after it is verified.

**Decision** · A. Record the source eligibility change durably at the Memory Gateway and enforce it on retrieval. Update affected stores and caches through resumable cleanup and report completion after verification. Independently authorized supporting sources can still qualify a remembered detail.

### D06 — What encryption boundary should we prototype for the app database?

Both options use Windows-protected key storage. Provider credentials follow B06. Managed files, browser profiles, Iron Web stores, and portable backups have their own protection decisions.

| Option | Approach | Advantage | Disadvantage |
| --- | --- | --- | --- |
| A | Store the database in a protected per-user location and encrypt designated sensitive fields in the app. | Keeps ordinary fields easier to search and debug. Lets the app apply stronger protection to selected values. | Requires ongoing classification of fields and care that plaintext copies do not enter search indexes or diagnostics. Other metadata receives less coverage against a copied database. |
| B | Prototype encryption for the entire app database, including its journal and recovery files. | Gives broader protection to app records and metadata if the files are copied while the key remains protected. | Adds packaging, key recovery, migration, and performance work. Temporary files and exports still require separate checks. |

**Recommendation** · B as the first prototype if the threat model includes someone obtaining a copy of the local database. Verify journal coverage, search, performance, and recovery before choosing the production implementation.

**Decision** · B for the first prototype. Test encryption of the whole app database, including its journal and recovery files, with Windows-protected key storage. Verify search, key recovery, migration, and performance before selecting the production implementation.

### D07 — How should a portable backup capture data while Wayfinder is in use?

Both options follow the Data page's scope review and verify the completed backup before publishing it. The backup includes only the selected, eligible records and files. [Data design](../design/design.md#page-11-data)

| Option | Approach | Advantage | Disadvantage |
| --- | --- | --- | --- |
| A | Capture a consistent database snapshot and pin the selected managed file versions while the packager reads them. Recheck any explicitly selected linked original and report if it changed. | The user can continue working while the backup is staged. | Requires version pinning and more coordination across database and files. Pinned data may temporarily take more space. |
| B | Briefly hold writes to the selected app data while capturing a consistent staged copy. Release the hold before packaging and verification. Recheck any explicitly selected linked original and report if it changed. | Gives V1 a simpler way to keep selected records and managed files consistent. | Writes to the selected scope can be delayed during staging, especially when the selection contains large files. |

**Recommendation** · B for V1. Measure staging time and make any write delay visible. Consider A if backups regularly interrupt active work.

**Decision** · B for V1. Briefly hold writes to the selected app data while taking a consistent staged copy. Reopen writes before packaging and verification. Recheck any explicitly selected linked original and report if it changed. Publish the backup after verification.

## Part 5 — Agents, skills, tools, and models

The approved design supports automatic agent and model selection, manual agent override, compatible fallbacks, and scoped tool discovery. Rust owns final authorization and records the versions and effective choices used at runtime. Part 5 defines the architecture. The MCP and Integrations documents will hold their detailed contracts. [Agents design](../design/design.md#page-6-agents) · [Tools design](../design/design.md#page-8-tools) · [Security design](../design/design.md#page-12-security)

### E01 — How should Wayfinder choose an agent automatically?

| Option | Approach | Advantage | Disadvantage |
| --- | --- | --- | --- |
| A | Use explicit capability rules for known work. For open-ended tasks, let Hermes rank only the profiles Rust has already found eligible. Rust validates the final choice. | Handles familiar requests predictably and gives ambiguous requests more flexibility. | Ranking adds a model call when needed and can vary. The selection reason needs to be recorded. |
| B | Use deterministic capability and preference rules for all tasks. Ask the user or offer a permitted general agent when the rules cannot find a suitable match. | Easier to test, explain, and run without a model call for routing. | More ambiguous or mixed requests may need user input or broader general-agent handling. |

**Recommendation** · A. Use rules first and limit model ranking to eligible candidates when the request needs it.

**Decision** · A. Use explicit capability rules for known work. For open-ended tasks that need ranking, Hermes ranks only profiles Rust has found eligible. Rust validates the final selection and records the reason. The user can still choose an eligible agent directly.

### E02 — How should Wayfinder store a reviewed tool contract?

Built-in and MCP actions both require final authorization. MCP discovery can report available actions and schemas. Tools Q41 requires review for every change to an enabled MCP action, including wording-only changes. [Tools Q41](../design/design.md#tools-decisions-q36-to-q43)

| Option | Approach | Advantage | Disadvantage |
| --- | --- | --- | --- |
| A | Keep explicit contracts for built-in actions and save an approved contract snapshot per enabled MCP action. Compare live metadata against that snapshot when verifying readiness. | Makes it clear what was reviewed and what changed. Supports a small qualified V1 catalog. | Requires managing snapshots, compatibility checks, and invalidation when a server changes. |
| B | Use one declarative contract format for both built-in and MCP actions. Each executable binding refers to a validated, reviewed contract version. | Gives all action types the same versioning and review machinery. | Adds a shared schema and registration layer before the first actions can ship. |

**Recommendation** · A for V1. Use the same authorization path for both sources while keeping their contract registration simple.

**Decision** · A for V1. Define built-in action contracts explicitly and save an approved contract snapshot for each enabled MCP action. Check live metadata against the snapshot during readiness checks. Hold each changed enabled MCP action until its update is reviewed, including wording-only changes. Apply the shared authorization path to both sources.

### E03 — When should Wayfinder choose a model route?

Both options enforce workspace processing policy, agent restrictions, current authorization, and the data destination. Show a compatible authorized fallback when used. A new destination or wider data scope needs the applicable review.

| Option | Approach | Advantage | Disadvantage |
| --- | --- | --- | --- |
| A | Choose and record a model route when an agent is assigned. Keep using it while eligible, with a visible fallback when needed. | Makes cost, provider, and behavior easier to follow across an agent's work. | A later step that needs a different model capability can require another route decision. |
| B | Choose the best eligible model route for each step that calls a model. Record the chosen route with that step. | Handles mixed tasks that need different model capabilities more flexibly. | Adds routing and traceability work and can make provider use harder to predict at the start. |

**Recommendation** · A for V1. Keep route use easy to explain and qualify targeted switches for work that needs a different model.

**Decision** · A for V1. Choose and record the model route at agent assignment. Keep using it while eligible. Show any compatible, already authorized fallback and apply the required review for a new destination or wider data scope.

### E04 — How should a run preserve the agent and skill versions it used?

Both options record the exact versions used. Explicitly pinned versions follow the approved queue and reconfiguration rules. Effective access is rechecked when a run resumes or takes an action. [Skills design](../design/design.md#page-7-skills)

| Option | Approach | Advantage | Disadvantage |
| --- | --- | --- | --- |
| A | Record immutable agent and skill version references, plus the resolved bindings needed to reproduce the run. Keep required versions available while eligible work depends on them. | Stores shared definitions once. Changes and dependencies are easier to trace across multiple runs. | Resume depends on the referenced versions still being available. Retention and removal must account for those dependencies. |
| B | Store a run-local copy of the effective agent and skill configuration, with the original version references. Revalidate access to any referenced resources when used. | A run can recover its exact configuration without loading the shared version records. | Adds duplicate configuration and more copies to redact, retain, or remove when access or content rules change. |

**Recommendation** · A. Retain small execution records with exact version references and keep the versions needed for recovery.

**Decision** · A. Store immutable agent and skill version references in the run, along with its resolved bindings. Keep required versions available for eligible recovery. Recheck current access when resuming or acting.

### E05 — When should a worker receive its shortlist of tools?

Rust filters action definitions to the current job and workspace. The existence of a tool on the shortlist grants no permission to invoke it. [Tools design](../design/design.md#page-8-tools)

| Option | Approach | Advantage | Disadvantage |
| --- | --- | --- | --- |
| A | Give the worker a scoped shortlist at assignment. If the task changes materially, refresh the shortlist through Rust at a validated plan revision. | Limits context while allowing an agent-led task to adapt to discoveries. | Requires a refresh path and a record of what tool definitions changed during the run. |
| B | Fix the shortlist when each worker job starts. If the task needs other tools, start a new scoped job under the updated plan. | Makes each job's tool exposure easier to inspect and reason about. | Adds handoffs or restarts when research changes which tools are useful. |

**Recommendation** · A. Refresh only when an authorized plan revision changes what the worker needs, and keep dispatch checks live.

**Decision** · A. Give each worker a scoped tool shortlist at assignment. Refresh it through Rust when a validated plan revision changes the tools the worker needs. Record changes to the exposed definitions and keep authorization checks at dispatch.

### E06 — How deep should agent delegation go in V1?

Both options use on-demand workers and a task-wide budget. Rust validates each child's scope and owns worker launch, cancellation, and budget enforcement.

| Option | Approach | Advantage | Disadvantage |
| --- | --- | --- | --- |
| A | Let the lead agent delegate directly to workers. A worker can propose more work to the lead, and the lead can request another direct job. | Keeps parallel subtasks available with a simpler cancellation and audit trail. | The lead handles more coordination when a subtask itself needs several specialists. |
| B | Allow workers to delegate further within explicit depth, scope, and budget limits. | Lets a specialist break a complex subtask into smaller jobs. | Adds nested scope checks, budget accounting, and more cases for partial failure and cancellation. |

**Recommendation** · A for V1. Keep one delegation level and review concrete workflows before qualifying nested delegation.

**Decision** · A for V1. Limit delegation to one level. The lead agent can request direct worker jobs. Workers can propose follow-up work to the lead. Rust validates scope and enforces the shared task budget, supervision, and cancellation controls.

## Part 6 — Files, research, and artifacts

J1 covers authorized file and document work. J2 covers source-backed research through artifact generation, revision, and export. Both use the Rust-owned dispatch and recovery path. Support is declared per format and operation. Editing a linked original requires the applicable scope and review, and a managed artifact version is available only after it passes verification. [V1 journey acceptance map](../design/design.md#first-release) · [Artifacts design](../design/design.md#page-4-artifacts)

### P6-Q1 — How should we select the first supported file formats?

| Option | Approach | Advantage | Disadvantage |
| --- | --- | --- | --- |
| A | Start with the smallest format and operation set that completes J1 and J2. Qualify each format-operation pair before expanding. | Proves complete workflows early and keeps compatibility and recovery testing focused. | V1 starts with fewer supported formats. Some useful adapters may arrive later. |
| B | Prototype a wider set of formats first, then choose the operations to support using the results. | Exposes compatibility and fidelity problems across formats earlier. | Spends more time on format breadth before either journey is proven end to end. |

**Recommendation** · A. Build a first-pass format and operation matrix, then expand it when fixtures demonstrate reliable behavior.

**Decision** · A. Start with the smallest format and operation set that completes J1 and J2. Verify each advertised format-operation pair with fixtures before expanding.

### P6-Q2 — Who should publish an artifact version?

| Option | Approach | Advantage | Disadvantage |
| --- | --- | --- | --- |
| A | Use one Rust-owned publication flow. A format adapter stages and validates its output. The shared flow verifies the result and records the published version and evidence. | Gives each format the same rules for availability, recovery, and version history. | Requires a shared contract flexible enough for each format's validation and output needs. |
| B | Let each format adapter own publication under a shared artifact contract and Rust authorization. | Gives each adapter more control over format-specific output and storage. | Adds per-adapter recovery tests and makes consistency across formats harder to verify. |

**Recommendation** · A. Keep format validation with the adapter and make version history and recovery shared.

**Decision** · A. Format adapters stage and validate their outputs. One Rust-owned publication flow verifies the result and records the published version and evidence, with shared availability and recovery rules.

### P6-Q3 — How should citations survive revisions and export?

Both options validate citations against evidence captured for the task and enforce current access when Wayfinder shows source details or exports them. Inaccessible or missing evidence is disclosed.

| Option | Approach | Advantage | Disadvantage |
| --- | --- | --- | --- |
| A | Store scoped source records once and give each artifact version its own citation map. Export the cited references allowed for that version and destination. | Avoids copying source records for each revision and gives access changes one place to take effect. | Version, source, and citation references must remain traceable across retention and export. |
| B | Save each version's approved citation metadata and supporting references in a version-local provenance snapshot. Recheck access when opening or exporting it. | Preserves a clear record of which evidence supported each version at the time it was generated. | Duplicates source details and requires more work to suppress or remove them when access changes. |

**Recommendation** · A. Use stable source records and record the citation mapping for each version so a revised artifact can be verified independently.

**Decision** · A. Store scoped source records once. Record a separate citation map for each artifact version and verify it against captured evidence. Recheck current access when showing sources or exporting cited references, and disclose missing or inaccessible evidence.

### P6-Q4 — How should Rust keep file operations inside an approved Windows folder?

Both options recheck the actual opened object and current grant at use time. A changed folder identity or an unexpected resolution outside the approved root holds the action for review. The Windows implementation must verify that it handles junctions, links, and folder changes safely.

| Option | Approach | Advantage | Disadvantage |
| --- | --- | --- | --- |
| A | Use a verified directory handle as the starting point for resolving targets within the approved folder where supported. Reopen and revalidate the folder after resume. | Gives a batch a consistent root and reduces reliance on repeatedly resolving a path that can change. | Needs careful Windows qualification and handle lifecycle management, including resume and unavailable drives. |
| B | Reopen the configured folder for each operation and verify its identity. Validate the resolved target and continue through the verified handle. | Keeps each operation self-contained and avoids retaining a root handle across a batch. | Repeats resolution checks. Folder changes during a batch may hold more items for review. |

**Recommendation** · A for the first supported Windows path. Qualify that approach before advertising folder operations.

**Decision** · A. Resolve targets from a verified directory handle for supported folder operations. Check the actual opened target and live grant at use time. Reopen and revalidate the folder on resume. Qualify the Windows handling of links, junctions, and folder changes before advertising support.

### P6-Q5 — How should Rust give Python a document to parse?

Both options use a supervised job with narrow input scope and size limits. Rust authorizes and reads the selected file. The worker receives the job input through the approved handoff.

| Option | Approach | Advantage | Disadvantage |
| --- | --- | --- | --- |
| A | Send bounded document bytes or the approved excerpt over the private worker channel. | Avoids creating an extra on-disk copy and suits small supported inputs. | Large documents or parsers that require a file can need a different adapter or a tested handoff. |
| B | Stage a copy in job-private scratch storage and let the worker read only that copy. | Supports file-based parsers and avoids sending large document bodies through the message channel. | Uses extra disk space and requires protected staging, expiry, and cleanup after a crash. |

**Recommendation** · A for the first supported formats. Qualify a separate staging path when a required parser or file size calls for it.

**Decision** · A for the first supported formats. Rust reads the authorized file and sends bounded document bytes or an approved excerpt through the private worker channel. Qualify a separate handoff if a required parser or input size needs one.

### P6-Q6 — Where should Wayfinder store verified managed artifact versions?

This choice applies to Wayfinder-owned output. Linked originals stay in the user's chosen location. Both options use the shared publication flow in P6-Q2.

| Option | Approach | Advantage | Disadvantage |
| --- | --- | --- | --- |
| A | Keep artifact bytes as app-managed files. Store the version, verification record, and content reference in SQLite. | Fits file-oriented preview and export, and keeps large outputs out of ordinary database transactions. | Publication, cleanup, recovery, and backup must keep filesystem bytes and database references consistent. |
| B | Store verified artifact bytes in SQLite alongside the version record. Stage and validate output before committing it. | The database can commit the artifact bytes and their metadata together. | Larger versions can grow the database and its backup and increase the cost of writes and maintenance. |

**Recommendation** · A. Give the shared publisher a recoverable staging and commit sequence. Verify that published versions still resolve after an interruption.

**Decision** · A. Keep verified artifact bytes as app-managed files and store their versions, verification records, and content references in SQLite. Use the shared publisher to coordinate staging, publication, and interrupted-operation recovery. Linked originals remain in their existing locations.

## Part 7 — Browser sessions and connections

Browser Sessions owns managed browser profiles. Connections owns provider accounts and their API assignments. Their identities, authorization, and health remain separate. Rust-owned adapters apply the final scope and approval checks. Browser sign-in, MFA, and CAPTCHA use visible user handoff. Each consequential submission requires its own review, and uncertain outcomes follow C06 and C07. [Connections design](../design/design.md#page-9-connections) · [Browser Sessions design](../design/design.md#page-10-browser-sessions)

### P7-Q1 — Which browser host should we prototype first?

| Option | Approach | Advantage | Disadvantage |
| --- | --- | --- | --- |
| A | Prototype a managed browser process with Wayfinder-managed profiles isolated by saved session. | Gives user handoff a familiar browser surface and makes the browser lifecycle a clear process boundary. | Adds process supervision, browser packaging or installation, and coordination when switching between the app and the browser. |
| B | Prototype a browser surface embedded in Wayfinder with isolated session storage. | Keeps the task and user handoff in the same window and gives Wayfinder more control of the layout. | Embedded browser sign-in, site compatibility, profile isolation, and recovery still need qualification. |

**Recommendation** · A first. Verify that handoff, site and account isolation, and recovery work before choosing the production host.

**Decision** · A for the first prototype. Use a Wayfinder-managed browser process with profiles isolated by saved session. Verify handoff, site and account isolation, and recovery before selecting a production host.

### P7-Q2 — How should we qualify the first browser workflows?

| Option | Approach | Advantage | Disadvantage |
| --- | --- | --- | --- |
| A | Prove one representative site workflow end to end using a controlled test case. Cover sign-in handoff, exact review, and interruption after submission before expanding. | Exposes problems across the whole flow early and gives later sites a repeatable acceptance test. | One workflow provides limited evidence about other sites or account setups. |
| B | Prototype several representative site workflows first, then choose the first one to qualify end to end. | Finds different browser and sign-in constraints earlier. | Spreads effort across several incomplete flows and can delay proving recovery on the first one. |

**Recommendation** · A. Qualify one full workflow and expand the supported site and operation list only after each additional workflow passes its checks.

**Decision** · A. Qualify one representative site workflow in a controlled test case. Cover visible sign-in handoff, exact-action approval, an interruption after submission, and reconciliation without duplicate submission. Expand support after additional workflows pass their own checks.

### P7-Q3 — How should API connections verify which provider account a task uses?

Both options bind the task to its selected provider account and check current workspace access and operation permissions at dispatch. Credentials stay behind the broker. A provider account that cannot be verified when required leaves the action held.

| Option | Approach | Advantage | Disadvantage |
| --- | --- | --- | --- |
| A | Verify the provider identity at setup or reauthentication. Reuse a current verification only while it is bound to the same credential and provider account. Verify again if the binding changes, the verification expires, or the operation requires freshness. | Avoids an identity lookup for every request and works where provider identity can be tied reliably to the credential. | Each supported adapter needs clear freshness and invalidation rules. Weak or ambiguous bindings still require a fresh check. |
| B | Perform a fresh provider identity check before every protected dispatch. | Makes account changes easier to detect at the point of use. | Adds network latency, provider requests, and rate-limit exposure. Operations may be blocked where a fresh identity check is unavailable. |

**Recommendation** · A for supported, verifiable account bindings. Require a fresh check wherever the provider contract or operation calls for it.

**Decision** · A. Verify provider identity at setup and reauthentication. Reuse current verification only while it is tied to the same credential and provider account. Verify again after a change or expiry, or when the operation requires it. Check live workspace and operation access at dispatch.

### P7-Q4 — How should Wayfinder keep saved browser session data between runs?

Saved sessions keep their separate identities and profile data. Temporary sessions have their own lifecycle. Both options keep live sign-ins and profile data within the managed browser boundary and exclude them from portable backups.

| Option | Approach | Advantage | Disadvantage |
| --- | --- | --- | --- |
| A | Give each saved session its own protected profile directory. The managed browser opens that profile directly when the session is in use. | Keeps one working copy and uses the browser's own profile persistence. | Wayfinder must verify exclusive access, crash recovery, site-data clearing, and safe profile removal. |
| B | Keep a protected saved profile and stage it into a temporary browser context while in use. Save allowed updates back to that same profile at a verified boundary. | Makes the working context easier to discard after a failure and provides an explicit save boundary. | Creates extra copies of sensitive session data and adds storage, synchronization, and crash cleanup work. |

**Recommendation** · A for the first managed-browser prototype. Verify the saved and temporary session lifecycle before relying on it.

**Decision** · A for the first browser prototype. Store each saved session in its own protected profile directory and let the managed browser open that profile directly. Verify exclusive access, crash recovery, site-data clearing, and safe removal. Keep live sign-ins and profile data out of portable backups.

### P7-Q5 — How should browser control transfer between the agent and the user?

The design allows one task to control a session at a time. A user handoff pauses agent input and capture. Resuming checks the current site, expected account, and relevant approval again. [Browser handoff decisions](../design/design.md#page-10-browser-sessions)

| Option | Approach | Advantage | Disadvantage |
| --- | --- | --- | --- |
| A | Make the Rust core the single owner of session control. Stop new commands and confirm that agent input and capture have stopped before handing control to the user. Track any already-sent request under the normal recovery rules. | Gives one place to enforce ownership and record who controls the session. | Handoff can wait for a busy operation. The browser adapter must reliably confirm when it has stopped acting. |
| B | Keep ownership in Rust and have the browser adapter reject commands issued under a previous ownership state. Transfer control at the same safe boundary. | Adds a check close to the browser so stale queued commands cannot take effect after handoff. | Requires both processes to agree on ownership changes across timeouts, disconnection, and restart. |

**Recommendation** · A for the first prototype. Test interrupted handoff and delayed commands before deciding whether the adapter needs the additional ownership check.

**Decision** · A for the first prototype. Rust owns session control. Stop new agent commands and confirm that agent input and capture have stopped before giving control to the user. Track already-sent requests through the normal recovery rules. Recheck site, account, and applicable approvals on resume. Test interrupted handoff and delayed commands.

### P7-Q6 — What evidence should confirm a consequential browser submission?

Both options tie evidence to the reviewed action and expected site, session, and account. Inconclusive evidence leaves the action in **Needs reconciliation**.

| Option | Approach | Advantage | Disadvantage |
| --- | --- | --- | --- |
| A | Define what proves success or failure for each supported site operation. Record the result in a common receipt format. | Explicit about what counts as proof for each workflow. Easier to test changes to a supported site. | Each new operation needs a verification rule and fixtures before it can be qualified. |
| B | Build a reusable set of receipt matchers for common confirmation IDs, status pages, and account activity records. Configure and qualify them for each supported operation. | Can reuse verified evidence patterns across sites and reduce future adapter work. | Adds a matcher system up front. Each configuration still has to prove it identifies the actual submission. |

**Recommendation** · A for the first workflow. Keep the stored receipt format common and extract reusable matchers when the evidence patterns repeat.

**Decision** · A. Qualify what counts as proof for each supported site operation and record the result in a common receipt format. Tie the evidence to the reviewed action and expected site, session, and account. If the evidence is inconclusive, leave the action in **Needs reconciliation**.

## Part 8 — Background work and Windows lifecycle

Sign-in launch and Background Work both start off. Explicit Quit stops supervised work. Security's emergency pause persists across restart, and enabling Background Work preserves Security holds. The scheduler must run under the startup recovery gate in C07. An interrupted occurrence keeps its original run record, and each automation has a maximum of five pending queue entries. [Automations design](../design/design.md#page-5-automations) · [Security design](../design/design.md#page-12-security) · [Settings design](../design/design.md#page-13-settings)

### P8-Q1 — Where should the scheduler run?

| Option | Approach | Advantage | Disadvantage |
| --- | --- | --- | --- |
| A | Run the scheduler in the Rust core. The core owns schedule state, admission, and dispatch. | Keeps recovery, pause policy, queue limits, and dispatch in one process. | Scheduling shares the core's lifecycle and resource budget. The app must be running to schedule work. |
| B | Run a local timing helper supervised by Rust. It reports due work, and the core owns policy, admission, and dispatch. Explicit Quit stops the helper. | Isolates timing logic and gives the helper an independent restart path while the app is running. | Adds IPC and duplicate-notification recovery. The core still must be running to dispatch. |

**Recommendation** · A for V1. Keep timing and dispatch policy together and measure scheduler work under load.

**Decision** · A for V1. Run the scheduler in the Rust core. The core owns durable schedule state, queue admission, and dispatch, subject to startup recovery and current policy.

### P8-Q2 — What should the scheduler persist for recovery?

Both options deduplicate occurrences, keep one run record per started occurrence, and obey the missed-run policy. Known occurrences during a deliberate Background Work Off period are ineligible for automatic catch-up.

| Option | Approach | Advantage | Disadvantage |
| --- | --- | --- | --- |
| A | Give each observed occurrence a stable ID and persist its current state when it is evaluated. Reconstruct eligible missed occurrences from the schedule and its recorded progress. | Makes held, missed, and started occurrences easy to trace. Restart can resume assessment from durable records. | Uses more rows and writes. The scheduler must bound catch-up and apply retention to old records. |
| B | Keep a durable schedule cursor and write an occurrence record when it is admitted or reported as missed or held. | Reduces intermediate writes and occurrence history. | Recovery depends more on reconstructing decisions from the cursor and current policy. Cursor and occurrence changes must stay consistent. |

**Recommendation** · A. Prefer a durable occurrence trail for V1, with bounded reconstruction and explicit expiry.

**Decision** · A. Persist each observed occurrence with a stable ID and lifecycle state when evaluated. Reconstruct eligible missed occurrences within the bounded replay and expiry policy. Resume a started occurrence under its existing run record, and enforce the deliberate Background Work Off rules.

### P8-Q3 — How should the scheduler wake when work becomes due?

Both options recheck the calendar, expiry, current permissions, and pause state before dispatch. Startup and Windows resume must re-evaluate eligible work.

| Option | Approach | Advantage | Disadvantage |
| --- | --- | --- | --- |
| A | Set a timer for the next due occurrence. Recompute on schedule changes, startup, and supported Windows signals for sleep resume or clock changes. Keep a bounded fallback check. | Reduces repeated checks while idle and can respond promptly when a schedule changes. | Timer cancellation, clock changes, and missed OS signals need dedicated tests. |
| B | Poll for due work at a bounded interval. Run an immediate check on startup and resume. | Gives V1 a simpler wake loop with fewer timer and signal paths. | Causes regular idle wakeups and can delay some runs by up to a polling interval. |

**Recommendation** · A. Verify restart, sleep, and clock-change behavior on supported Windows builds and measure the fallback interval.

**Decision** · A. Set a timer for the next due occurrence, recompute on schedule changes and startup, and use supported Windows resume and clock-change signals. Keep a bounded fallback check. Recheck expiry, access, and pause state before dispatch.

### P8-Q4 — How should application and webhook events reach the scheduler?

The design includes qualified application and authenticated webhook events in V1. Both options authenticate the source, deduplicate event identities, and honor expiry and current authorization before dispatch. An event is recorded as received only when Wayfinder actually receives it.

| Option | Approach | Advantage | Disadvantage |
| --- | --- | --- | --- |
| A | Use verified event sources that can deliver while Wayfinder is reachable or offer authorized replay when it returns. Qualify each delivery path. | Keeps event intake within the existing local app and approved provider boundaries. | Sources without a verified delivery or replay path may miss offline events or remain unsupported until qualified. |
| B | Offer a separately authorized relay that receives and holds supported events while Wayfinder is offline. Retrieve only eligible events when the app returns. | Can support offline event delivery for senders that cannot replay events themselves. | Adds a service and its own consent, retention, security, and operational responsibilities. |

**Recommendation** · A for V1. Start with a narrow catalog of verified event sources and show each source's actual offline behavior.

**Decision** · A for V1. Use verified sources that can deliver while Wayfinder is reachable or offer authorized replay. Show what each source supports while the app is offline. Authenticate received events and check deduplication, expiry, and current authorization before dispatch.

### P8-Q5 — How should the scheduler combine overlapping pause rules?

Background Work, Security emergency pause, schedule holds, and Battery Saver retain their approved behavior. A Settings change cannot lift a Security hold. Held work and future schedules keep their distinct resume rules.

| Option | Approach | Advantage | Disadvantage |
| --- | --- | --- | --- |
| A | Use one Rust dispatch eligibility check that combines current policy and durable hold decisions. Return the active reasons to Activity and the scheduler. | Gives the queue and UI a consistent answer about what is blocked and why. | The central policy needs a clear rule for overlapping reasons and coverage of each resume path. |
| B | Let each control record its own holds on affected runs or schedules. Use one final dispatch check to evaluate all active holds. | Lets each feature maintain its own hold and release behavior. | More paths to keep in sync when work arrives while paused or when several controls change in succession. |

**Recommendation** · A. Keep the final decision and its reasons together, while preserving the separate controls and their release rules.

**Decision** · A. Use one Rust dispatch eligibility check for current Background Work, Security, schedule, and Battery Saver policy and durable hold decisions. Return the active reasons to the scheduler and Activity. Preserve the separate controls and release rules, including Security holds when Background Work is enabled.

### P8-Q6 — What should happen if a Windows notification cannot be delivered?

Activity keeps the actionable item available under either option. Windows notifications are opt-in, redacted, and subject to category rules, Windows preferences, and quiet hours.

| Option | Approach | Advantage | Disadvantage |
| --- | --- | --- | --- |
| A | Attempt Windows delivery when eligible and keep the item in Activity if delivery is blocked or fails. Report the reason when known and avoid automatically replaying old notifications. | Keeps restart and quiet-hour behavior simple and avoids bursts of outdated alerts. | A brief delivery failure can mean the user sees the item only when they open Wayfinder. |
| B | Keep an expiring delivery queue for selected categories. Retry only while the item remains actionable and delivery is permitted. | Can recover from a temporary delivery failure for important alerts. | Adds retry, expiry, deduplication, and quiet-hour checks. A delayed alert can still interrupt the user. |

**Recommendation** · A for V1. Keep Activity authoritative and verify the delivery status shown to the user.

**Decision** · A for V1. Attempt Windows notifications when eligible under opt-in, category, and quiet-hour rules. Keep actionable items in Activity when delivery is blocked or fails, and explain the cause when known. Avoid automatically replaying old alerts.

## Part 9 — Desktop interface and input

SolidJS and TypeScript render the desktop interface in Tauri. Typed desktop commands and scoped events connect it to the Rust core under A05. Rust owns workspace, task, and approval state. The product design governs visual and interaction behavior, including keyboard operation, focus return, scalable text, reduced motion, and screen-reader announcements. [Shared visual and interaction design](../design/design.md#shared-visual-and-interaction-design) · PRD user experience

### P9-Q1 — How should the frontend stay in sync with the core?

Both options use typed commands and scoped events. Rust owns current state. Each update uses the authorized scope of its view and retains the original workspace of its task or record.

| Option | Approach | Advantage | Disadvantage |
| --- | --- | --- | --- |
| A | Load a scoped snapshot, subscribe to task and approval events, and refresh from Rust after a gap, reconnect, or scope change. | Progress and approval changes can appear promptly without frequent polling. | Requires sequencing, gap detection, and tests for workspace switching and missed events. |
| B | Refresh scoped snapshots at intervals and after user actions. Use a separate event stream for long-running output where needed. | Simpler to recover from a dropped state update. | More repeated reads, and task or approval changes can appear late between refreshes. |

**Recommendation** · A. Keep snapshots authoritative and use scoped events to keep them current.

**Decision** · A. Load a scoped snapshot from Rust and subscribe to task and approval updates. Refresh from Rust on an event gap, reconnect, or view scope change. The active workspace is the default for new tasks. Existing tasks retain their original workspace, and authorized All Workspaces views use their own display scope.

### P9-Q2 — How should chat, Activity, and Security show approvals?

Both options use the same immutable action intent and approval record. Rust verifies their current state and scope before accepting a decision.

| Option | Approach | Advantage | Disadvantage |
| --- | --- | --- | --- |
| A | Use one shared approval review component. Chat, Activity, and Security open it through their own entry points. | Gives the user consistent details, masking, keyboard behavior, and focus handling. | The shared component must support each entry point and enough room for advanced reviews. |
| B | Let each surface render its own approval review against a common record and view contract. | Each surface can adapt the review to its layout. | Multiple views need independent accessibility tests and can drift in what they show or emphasize. |

**Recommendation** · A. Share the full review and use lightweight entry points on each surface.

**Decision** · A. Use one shared approval review component, opened from chat, Activity, or Security. All surfaces use the same immutable action intent and approval record. Rust rechecks the current state and scope before accepting the decision.

### P9-Q3 — When should Rust validate user-selected attachments?

Both options let the user inspect and remove selected files or images before sending the task. Processing and provider transfer follow the normal scope and review rules.

| Option | Approach | Advantage | Disadvantage |
| --- | --- | --- | --- |
| A | Let Rust validate the selection as it is added and return a scoped draft reference. Recheck that reference when the task is sent. | Shows unsupported or inaccessible inputs earlier and keeps file handling with the core. | Requires expiring or removing draft references when the user detaches a file, switches scope, or discards the draft. |
| B | Keep the explicit selection in the UI draft until Send. Ask Rust to validate and bind the inputs when creating the task. | Keeps the draft lifecycle simpler for the core. | Some access and format problems surface only at Send. Workspace switching and changed files still need explicit handling. |

**Recommendation** · A. Validate the selection early and show actionable errors while the user can still update the draft.

**Decision** · A. Rust validates each user-selected attachment as it is added and gives the draft a scoped reference. Recheck the reference at Send. Invalidate draft references when attachments are removed, the draft is discarded, or its scope changes. Apply the normal approvals to processing and provider transfers.

### P9-Q4 — Which view state should survive a restart?

Both options keep the approved startup behavior, persist required preferences such as sidebar state, and restore page state during ordinary navigation as specified in the design. When restoring a selection or a view, check current workspace and resource access before displaying anything scoped.

| Option | Approach | Advantage | Disadvantage |
| --- | --- | --- | --- |
| A | Persist the preferences and workspace navigation markers the design explicitly requires. Keep other transient view state, such as a temporary scroll position, for the current app session. | Keeps restart behavior predictable and limits the number of stale references to handle. | Users may need to reapply temporary filters or selections after restarting. |
| B | Also persist allowlisted view state by workspace so the user can restore more filters, lists, and selections after restart. | Helps users pick up where they left off in complex workspaces. | Requires more checks for expired access, deleted records, and obsolete filters, plus rules about which state is safe to save. |

**Recommendation** · A for V1. Keep view restoration on navigation and add restart persistence only where the design requires it or users need it.

**Decision** · A for V1. Persist only the required preferences and workspace navigation markers. Keep other transient view state in the current app session. Preserve the design's restoration behavior during ordinary navigation and recheck current access before showing restored items.

### P9-Q5 — How should the UI load large task results and previews?

Both options keep progress distinct from completion and require current access to the requested result. Generated artifacts follow the publication and visibility rules in Part 6.

| Option | Approach | Advantage | Disadvantage |
| --- | --- | --- | --- |
| A | Send small status events and authorized result references. Load a large preview, result, or Activity history in bounded reads when the user opens it. | Keeps the state channel responsive and avoids moving large results into views the user never opens. | Preview or detail may need an extra read and loading state on open. |
| B | Open a scoped result stream when the view needs one and push bounded chunks while the view is subscribed. | Can progressively display large results as data arrives. | Adds stream lifecycle, cancellation, memory limits, and reconnect handling for each supported result type. |

**Recommendation** · A for stored results and artifacts. Keep the separately needed live-text behavior in its own scoped output contract.

**Decision** · A for stored results and artifacts. Send small scoped status events and authorized result references. Load large previews, results, and Activity history in bounded reads when opened. Keep live text in its own scoped output contract where needed.

### P9-Q6 — Where should screen-reader status announcements be coordinated?

Both options keep focus stable during task updates and announce meaningful changes without reading every progress event aloud. Pages retain responsibility for their own labels, keyboard order, and focus return.

| Option | Approach | Advantage | Disadvantage |
| --- | --- | --- | --- |
| A | Use one announcement coordinator in the desktop shell for task status, actionable review changes, and errors. Pages provide the message and its priority. | Reduces duplicate announcements when the same task is visible in more than one surface. Keeps status priority consistent. | Requires consistent message and priority rules and testing across navigation and dialogs. |
| B | Let each page announce its own changes using common accessibility rules. Announce only from the active surface. | Gives each view more control over local context and wording. | Shared task events can be handled differently across views, and navigation can delay or lose an announcement. |

**Recommendation** · A for shared task events. Keep field-specific errors and focus decisions with the owning page.

**Decision** · A. Coordinate announcements for shared task status, reviews, and errors in the desktop shell. Pages supply message and priority and own their local field errors, labels, keyboard order, and focus return. Keep focus stable during ordinary updates.

## Part 10 — Packaging, migration, and release verification

V1 must prove the three launch journeys on supported Windows environments. A05 and A06 govern communication. A08, B06, D06, and Part 7 record prototype choices whose production support still needs evidence. The installer and updater need to preserve recoverable work and leave a supported recovery path after failure. PRD quality gates · PRD release verification · [Settings design](../design/design.md#page-13-settings)

### P10-Q1 — How should V1 handle data from the old preview?

D03 starts V1 with a fresh Iron Web store. This choice concerns other preview app data. Any import needs explicit user selection and a verified destination. Imported data uses current access rules and leaves credentials, old grants, and live sign-ins out of the transfer.

| Option | Approach | Advantage | Disadvantage |
| --- | --- | --- | --- |
| A | Qualify a clean V1 install with its own app data. Scope a preview import separately once the supported data categories are understood. | Keeps first-release setup and recovery focused on the rebuild. The preview's stored data remains available in its original location. | Preview users start over in V1 unless a separate supported transfer path is qualified. |
| B | Include a reviewed export-and-import path for selected preview records and settings in V1. | Preserves eligible work for users switching to the rebuild. | Adds old-format compatibility, access mapping, conflict review, and interrupted-import tests to the release. |

**Recommendation** · A. Qualify the clean install first and treat a preview import as a separate compatibility decision.

**Decision** · A for V1. Qualify a clean installation with its own app data. Keep the old preview data in its existing location. Treat any future preview import as a separate compatibility decision. D03 continues to govern the fresh Iron Web store.

### P10-Q2 — How should the installer deliver the worker runtime?

Both options use a pinned, verified private runtime for the supported jobs. Browser and isolation prerequisites still need their own qualification. Local worker installation does not establish offline model or provider capability.

| Option | Approach | Advantage | Disadvantage |
| --- | --- | --- | --- |
| A | Prototype a single installer with the worker runtime needed for verified V1 journeys. | Reduces separate worker setup steps and can make installation possible without a worker download. | Increases installer size and ties worker packaging and repair to the app release. |
| B | Have setup download, verify, and install the pinned private runtime separately. | Keeps the main app installer smaller and gives setup an independent worker repair path. | Requires a reliable download or separate offline package and more handling for partial setup failures. |

**Recommendation** · A for the first packaging prototype. Measure installer size, first launch, upgrade, and repair before committing to the production package.

**Decision** · A for the first packaging prototype. Bundle the pinned worker runtime with the installer for the verified V1 journeys. Measure installer size, first launch, upgrade, and repair before choosing production packaging. Qualify browser and isolation prerequisites separately.

### P10-Q3 — How should we verify the packaged app for release?

Both options cover J1, J2, and J3, clean installation, supported upgrade and recovery, access boundaries, and accessible operation on the supported Windows environments. Verification uses the candidate package and records evidence for each supported scenario.

| Option | Approach | Advantage | Disadvantage |
| --- | --- | --- | --- |
| A | Build repeatable packaged smoke tests for each journey as it becomes available. Combine them into a release suite and use focused manual Windows checks where human observation is needed. | Catches installer and worker regressions early. Each journey can be checked independently before the combined run. | Needs reliable fixtures and packaged test infrastructure while the app is still evolving. |
| B | Start with scripted manual checks against the packaged builds. Automate stable scenarios as they mature and keep a combined release review. | Gives early feedback before the harness is ready and accommodates changing UI or installer flows. | Takes more repeat effort and can make comparisons between builds harder to reproduce. |

**Recommendation** · A. Start the smoke tests with one complete journey, and keep manual checks for tasks such as screen-reader use and visible browser handoff where needed.

**Decision** · A. Add repeatable packaged smoke tests by journey and combine them into a release suite. Run focused manual Windows checks where human observation is needed. Record evidence against the exact candidate package and supported environment.

### P10-Q4 — How should Wayfinder recover from a failed app update?

Both options verify update authenticity and compatibility, review affected work before restart, preserve recoverable task state, and provide a usable recovery path. Database migrations and a return to a compatible data state follow their own verified recovery contract.

| Option | Approach | Advantage | Disadvantage |
| --- | --- | --- | --- |
| A | Stage and verify the update before switching versions. Retain a known-good package and a verified data recovery point where supported. Offer recovery to a compatible app and data pair if the update fails. | Catches some failures before replacing the running app and gives recovery a known baseline. | Uses extra disk space and needs testing for interrupted switches, version compatibility, and data written after an upgrade. |
| B | Apply the verified update through the installer. If it fails, offer a supported retry or repair with an approved installer and the matching data recovery procedure. | Keeps the installation flow simpler and avoids maintaining two ready-to-run versions. | Recovery may take longer and depend on the user having access to the installer and recovery instructions. |

**Recommendation** · A for V1. Verify that recovery preserves newer user data where possible and explains any recovery point before restoring it.

**Decision** · A for V1. Stage and verify the update before switching app versions. Retain a known-good package and a verified data recovery point where supported. Recover to a compatible app and data pair. Verify interruption handling and explain the effect on newer user data before restoring an older recovery point.

### P10-Q5 — How broad should the first Windows support matrix be?

Both options measure the three launch journeys against defined minimum and reference hardware. Publish Windows builds, hardware expectations, and measured thresholds after the prototypes provide evidence.

| Option | Approach | Advantage | Disadvantage |
| --- | --- | --- | --- |
| A | Start with a narrow candidate matrix. Qualify installation, worker isolation, the browser, updates, and the three journeys there before adding more environments. | Makes early failures easier to isolate and gives the team a realistic set of environments it can verify repeatedly. | Some Windows and hardware combinations will wait for later qualification. |
| B | Qualify a wider set of candidate Windows builds and hardware classes in parallel before the first release. | Finds environment-specific failures earlier and could reach a wider audience at launch. | Needs more fixtures, devices, and verification time before any support claim can be made. |

**Recommendation** · A. Base the initial support list on measured packaged behavior and expand it as environments qualify.

**Decision** · A. Start with a narrow candidate Windows and hardware matrix. Qualify the installer, worker isolation, browser, updates, and all three launch journeys on it. Publish the supported builds, hardware expectations, and measured thresholds from the verified results.

### P10-Q6 — What should happen when an optional capability fails release verification?

Both options block release if a mandatory safeguard or a required launch journey fails. Every capability advertised as supported must pass its applicable checks.

| Option | Approach | Advantage | Disadvantage |
| --- | --- | --- | --- |
| A | Disable or omit the failing optional format, site, provider, or operation. Document the limitation and rerun the affected release checks with the remaining capability set. | Lets the verified release proceed when an optional capability is isolated from the three complete journeys. | The released catalog can be smaller. Optional capabilities need controls and tests that prevent use through alternate entry points. |
| B | Keep the planned optional capability list as a release commitment. Fix a failing capability or obtain an explicit scope change before shipping. | Keeps planned launch coverage predictable and requires a visible decision before narrowing it. | An optional integration issue can delay otherwise working core journeys. |

**Recommendation** · A for V1. Keep the three journeys and safety gates fixed and publish the verified capability catalog for each release.

**Decision** · A for V1. Disable or omit an isolated optional capability that fails verification. Document the limitation, verify that alternate entry points cannot enable it, and rerun affected release checks. Block release if a mandatory safeguard or required journey fails.
