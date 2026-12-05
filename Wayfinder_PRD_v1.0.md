# Wayfinder — Product Requirements Document (PRD)

**Document ID:** WF-PRD-001  
**Version:** 1.0 — product baseline  
**Date:** 30 October 2026  
**Status:** Product decisions adopted; feature-level technical designs and measured release thresholds pending  
**Product:** Wayfinder Desktop  
**Initial platform:** Windows, single-user, local-first  
**Companion documents:** *Wayfinder Desktop Application — Full Architecture* (TAD, version 1.0, 30 October 2026); future feature Technical Design Documents (TDDs), UI/UX Specification, Test & Validation Plan, Implementation Plan.

> **Document convention.** **Approved** means the product direction was explicitly selected in Decisions 1–41. **Proposed v1 commitment** means a concrete release breakdown recommended by this PRD to make those decisions testable; it is not a new architecture decision. **Design required** means the desired user behavior is defined but the engineering mechanism, exact limitations, or benchmark threshold still requires a separate TDD or validation. The PRD does not override the approved TAD.

---

## 1. Executive summary

Wayfinder is a **general-purpose, autonomous AI desktop assistant** for ordinary and advanced Windows users. A user describes an outcome in natural language; Wayfinder determines the relevant workflow, tools and agents, performs authorized work, reports verifiable progress and results, and gives the user control to review, correct, interrupt or resume the task. It is **not merely a chatbot** and is **not an unrestricted computer-control agent**.

Wayfinder will have a conversational home experience with dedicated workspaces for task activity, history, artifacts, automations, agents, tools, connections, memory, permissions and settings. The product is local-first: core application data belongs on the user's device, and outgoing data access must follow the user's configured permissions and provider selections. AI may be powered by configured remote providers or optional local models.

The first focused release will validate **three complete end-to-end experiences**:

1. **File and document work:** safely inspect, analyze, organize and transform authorized files, including broad format recognition and explicitly defined format operations.
2. **Research to artifact:** research authorized local and online sources, show evidence, generate an artifact, inspect/revise it, and export the verified result.
3. **Interactive browser tasks:** navigate websites and complete multistep workflows, with account/session visibility, safe user handoff and approval before consequential actions.

These experiences share a common execution foundation: scoped workspaces, task planning, approvals, resumable history, transparent progress, adaptive resources, and failure recovery. All advanced product capabilities are part of the approved vision, but a focused v1 release does not imply identical maturity for every feature.

### 1.1 Product promise

> **Tell Wayfinder what you want done; it carries out the work safely, shows evidence of what happened, and lets you change direction.**

### 1.2 Product constraints inherited from the TAD

- Windows desktop; initial implementation is local-first and single-user.
- No mandatory cloud control plane or always-on cloud dependency for local non-AI capabilities.
- Normal operation must not require administrator privileges.
- Rust is the trusted execution/policy/data control plane; Python provides the AI and data runtime; React/TypeScript renders the interface in Tauri 2.
- Known workflows can execute directly; open-ended work can use an orchestrator, but both pass through one shared, secured workflow engine.
- Agents receive only task-appropriate tools and workspace-scoped data; a search ranking or model suggestion cannot authorize access.
- Browser interaction is in scope; **general Windows-wide mouse/keyboard GUI automation is explicitly out of scope** under Decision 17.
- Temporary tasks require manual resume after interruption; eligible persistent workflows may recover automatically subject to background settings and side-effect reconciliation.

---

## 2. Product problem, audience and jobs to be done

### 2.1 Problem

Most desktop assistants can answer questions, but users still must manually collect files, switch between applications, assemble reports, reconcile information and manage repetitive work. Powerful automation tools often require technical setup, hide their actions, or make it difficult to safely intervene. Wayfinder aims to bring capable execution and user control into one approachable desktop product.

### 2.2 Target audience — **Approved: Everyone**

Wayfinder is for Windows users with varied levels of technical experience. The same core tasks should be accessible through natural language, while advanced configuration remains available when desired.

| Persona / context | Primary need | Representative request |
|---|---|---|
| Everyday user | Organize files and complete common tasks without learning automation tools | “Organize these downloads and tell me what changed.” |
| Student / researcher | Gather evidence and turn findings into clear documents | “Compare these sources and prepare a referenced report.” |
| Knowledge worker | Work across approved documents and connected services | “Collect project updates and prepare a presentation.” |
| Developer / power user | Tune agents, models, workspace instructions and workflows | “Set up a specialized reviewer and run it on this project.” |

These personas describe product needs, not distinct account roles. The first release remains a single-user desktop product.

### 2.3 Core jobs to be done

- **Understand:** answer questions using relevant authorized context and reliable evidence.
- **Act:** perform approved steps rather than only suggest them.
- **Organize:** keep related files, conversations, tasks and automations together.
- **Create:** produce and refine usable artifacts with verification and revision history.
- **Automate:** schedule repeat work and make ongoing execution visible and controllable.
- **Recover:** preserve work and handle interruption without inventing success or duplicating consequential actions.

### 2.4 Product principles

1. **Outcome-first:** users ask for results; expert users may specify the method.
2. **Simple by default, inspectable by choice:** show a clear top-level state and deeper evidence on demand.
3. **Autonomy with explicit boundaries:** no hidden escalation of permissions or access.
4. **Codex-inspired iteration:** inspect → plan when useful → execute → verify → review changes → revise; apply this pattern to non-code work without claiming identical product capabilities.
5. **Source-backed claims and honest completion:** distinguish done, partly done, failed, pending approval, and unverified.
6. **Local-first, scoped context:** use only necessary data; make external transfer understandable.
7. **No unnecessary complexity in v1:** prove complete journeys before expanding breadth of integrations and specialized capabilities.

---

## 3. Success definition and release strategy

### 3.1 User outcomes

A successful Wayfinder task produces an observable result or an explicit, actionable explanation of why it cannot. For file work, users see what changed. For research, users can inspect sources. For browser work, users can observe the affected site/account and approve consequential steps. Across all journeys, users can interrupt or revise work without losing unrelated completed progress.

### 3.2 First-release experience scope — **Approved: three complete experiences**

| Journey | v1 outcome | Mandatory shared behaviors |
|---|---|---|
| **J1. Authorized file/document work** | User can inspect and transform selected files safely, see a change summary and retrieve outputs. | Scope enforcement, preview for significant changes, meaningful error messages, result verification, history. |
| **J2. Research → artifact** | User can research across supported sources, generate a report or other supported artifact, review sources and request revisions. | Source provenance, output preview, version history, export, model/provider transparency. |
| **J3. Multistep browser task** | User can direct navigation and form preparation on supported websites, hand off login and approve sensitive submissions. | Browser session boundary, account/site visibility, approval gates, reconcilable action status, history. |

**Proposed v1 support foundation:** chat/home, workspaces, task and approval engine, local history, basic model/provider setup, privacy settings, resource controls, execution visibility, initial tool/agent registry, small verified connection catalogue, format capability matrix, background state controls and safety-tested persistence. The user-approved vision additionally includes richer scheduling, multimodal features, specialized agents and editing tools; their exact v1 depth must be documented in the release checklist (Section 13).

### 3.3 Explicit non-goals for first rebuild

- Unrestricted Windows desktop GUI control (mouse/keyboard across arbitrary desktop apps).
- Administrator-level autonomous system modifications or general unrestricted shell access.
- Public, unrestricted MCP marketplace or automatic connection of unknown servers.
- Mandatory cloud synchronization, organization-wide administration or multi-user collaboration.
- Perfect native editing of every file type, full professional media editing suite, or perfect extraction from arbitrary proprietary formats.
- Animated pet, floating desktop companion, desktop-wide screenshot widget and animated chat overlay as prerequisites for the core application.
- Guaranteed offline AI when no compatible local model has been installed.

### 3.4 Release priority convention

- **P0:** safety, recoverability, usable core flows; required for launch.
- **P1:** first-release functional experience; required for one of the three complete journeys.
- **P2:** approved capability whose broader expression may arrive after v1, without blocking the three journeys.
- **TDD:** mechanism or verification threshold requiring technical design or prototype before engineering acceptance.

P0/P1/P2 labels in this document are **proposed scope allocations**, not additional approvals changing the user's 41 decisions.

---

## 4. Primary user journeys and acceptance scenarios

### J1 — File organization and document processing

**Example prompt:** “Organize my Downloads folder by file type, rename the reports, find duplicates and convert these images to PNG.”

1. User grants access to an explicit folder/workspace or selected files.
2. Wayfinder identifies the requested operation, supported formats and potential side effects.
3. Wayfinder can show a proposed operation list or preview when changes are significant; destructive or high-risk actions require approval.
4. Wayfinder applies scoped authorized actions, keeps an action record and verifies the resulting files.
5. User sees created/changed/moved/skipped/failed items, output links and recovery/undo options where supported.
6. User may request a correction in the same conversation without starting the task over.

**Acceptance:** all modified paths are in the approved scope; no unapproved destructive action executes; output contents are verified for supported transformations; partial failures are identified by file rather than masked as success; retry does not reapply already completed unsafe actions.

### J2 — Source-backed research to a deliverable

**Example prompt:** “Compare these project documents with current official guidance, cite key differences, and create a report.”

1. User selects files/workspace and authorizes any needed external sources/providers.
2. Wayfinder gathers evidence from available approved local, web and connected sources.
3. It records source identity/locator, retrieval context and limitations; conflicting or uncertain claims are flagged.
4. It prepares a report or supported artifact using an inspectable set of findings.
5. User previews the artifact, requests edits, examines a revision/change summary and exports the selected version.

**Acceptance:** each material external factual claim has a retrievable reference when available; fabricated references are prohibited; missing evidence is disclosed; generated files open successfully in their target formats; requested revisions do not silently overwrite the only known-good result; task completion reflects actual output availability.

### J3 — Browser-assisted multi-step workflow

**Example prompt:** “Find the application requirements on these sites, fill in the draft fields and show me before submitting.”

1. User begins a browser task and sees the intended site/domain and account context.
2. Wayfinder navigates supported websites and prepares forms or gathers information.
3. On sign-in, MFA, CAPTCHA or another manual verification, Wayfinder pauses and yields control; user enters credentials in the browser, never in the chat prompt.
4. Wayfinder resumes only within the authorized browser context and displays consequential intended actions.
5. User approves, denies or edits the proposed submission; Wayfinder verifies the site-reported outcome and records a receipt/status.

**Acceptance:** blocked sites and unauthorized accounts are not used; no login/CAPTCHA bypass is attempted; there is no unapproved final submission; when a post-submit outcome is uncertain, Wayfinder says **needs reconciliation**, not “submitted,” and does not blindly retry.

### J4 — Interruption and changing course (cross-cutting)

**Example prompt during execution:** “Stop working on the second folder and use the revised naming convention instead.”

**Acceptance:** the user can pause, cancel or request a change; the system distinguishes completed/active/pending actions; changes only affect remaining eligible work unless a safe rollback is available; known completed actions remain visible; authorized grants are revoked when appropriate; re-planning does not silently widen permissions.

### J5 — Offline or unavailable service (cross-cutting)

**Example:** A remote model API or connected service becomes unavailable while working.

**Acceptance:** the task shows the failed dependency, preserves valid completed work, avoids false success, offers retry or a supported alternative, and keeps locally available non-AI features functional. Local AI is available only when a compatible local model is installed and configured.

---

## 5. Functional requirements catalogue

**Legend:** A requirement passes when its explicit acceptance evidence is observable. **v1** indicates a proposed launch commitment; **vision** indicates approved longer-term capability whose complete implementation scope still needs release allocation.

### 5.1 Home, workspaces, conversation and history

| ID | Requirement | Priority | Acceptance evidence |
|---|---|---|---|
| **WF-UX-01** | Conversational home supports natural-language instructions and attached supported inputs. | P1/v1 | User starts J1/J2/J3 without manually designing a workflow. |
| **WF-UX-02** | Dedicated navigation for Workspaces, Workflows, Activity, Artifacts, Agents, Tools & Connections, Memory, Security and Settings; capabilities may be progressively exposed. | P1/v1 foundation; P2 depth | Core journeys can be accessed without visiting advanced pages; listed sections correspond to available or clearly labeled forthcoming features. |
| **WF-UX-03** | Each task links to its conversation, status, results, approvals and history. | P1/v1 | Reopen a conversation and locate the associated output and prior decisions. |
| **WF-UX-04** | Workspace can hold selected file roots, related conversations, workflow definitions, memory context, instructions and allowed integrations. | P1/v1; P2 advanced configuration | Two workspaces retain distinguishable context and resources. |
| **WF-UX-05** | Advanced users can configure workspace-scoped tools, agents, permissions and automations. | P2/vision; scoped foundations v1 | A scoped configuration is inspectable and does not grant access outside workspace policy. |
| **WF-UX-06** | Progressive onboarding asks for provider credentials, resource scopes and integrations only when required; advanced settings are not prerequisites for exploring the interface. | P1/v1 | Fresh installation can access local UI without adding a provider; a model-dependent task clearly requests configuration. |
| **WF-UX-07** | Provide keyboard navigation, screen-reader labels, readable contrast, font scaling, reduced-motion preference and customizable shortcuts/layout density. | P1/v1 baseline; P2 advanced | Critical workflows are operable by keyboard and expose meaningful accessible names; reduced-motion setting is respected. |

### 5.2 Task planning, execution and control

| ID | Requirement | Priority | Acceptance evidence |
|---|---|---|---|
| **WF-EX-01** | Simple authorized work can begin directly; complex work exposes an inspectable plan; sensitive operations require separate action approval. | P0/v1 | Representative simple, complex and sensitive prompts receive the appropriate user-facing behavior. |
| **WF-EX-02** | Optional user setting requires plan approval before any execution. | P1/v1 | With setting on, an unapproved plan never executes. |
| **WF-EX-03** | Tasks present concise status by default with expandable steps, active agents/tools, approvals, errors and event history. | P1/v1 | User can identify what is happening, what was completed and what needs attention. |
| **WF-EX-04** | Quantitative progress only appears when measured against a meaningful quantity; otherwise use stage-based progress. | P1/v1 | A research task with unknown total does not show a fabricated completion percentage. |
| **WF-EX-05** | User may pause, resume, cancel and supply follow-up instructions during work. | P1/v1 core; TDD | Action outcome is visible; cancelled tasks do not keep quietly dispatching new work. |
| **WF-EX-06** | User can inspect/modify eligible upcoming steps and request selective retry without restarting unrelated completed work. | P1/v1 core; TDD | Updated task retains its history and does not rerun completed external side effects without reconciliation. |
| **WF-EX-07** | Where appropriate, user can take over a step and return control to Wayfinder. | P1/v1 browser handoff; P2 general | Browser login/verification yields control and resumes after user confirmation. |
| **WF-EX-08** | A task is not marked completed until required outputs and verification are recorded or limitations are explicitly disclosed. | P0/v1 | Missing/failed verification results in partial, blocked or failed status—not unqualified success. |
| **WF-EX-09** | Direct and orchestrated tasks use the same permission, history, recovery and result-quality controls. | P0/v1; TDD | Equivalent file actions obey identical scopes regardless of how the task was planned. |
| **WF-EX-10** | All task execution is bounded by configured resource and concurrency limits. | P0/v1; TDD | Saturated queue cannot create unbounded worker/resource growth. |

### 5.3 Security, approvals, privacy and account boundaries

| ID | Requirement | Priority | Acceptance evidence |
|---|---|---|---|
| **WF-SEC-01** | Restrict tool/data use to current task, user and workspace grants, revalidated for each sensitive operation. | P0/v1 | Wrong-workspace and unauthorized calls are rejected in tests. |
| **WF-SEC-02** | Default-deny unknown/unsafe actions; use risk-based approvals and allow narrow custom policies without overriding mandatory safeguards. | P0/v1 | Configuring a convenient workflow does not allow unrestricted deletion, system changes or new remote destinations. |
| **WF-SEC-03** | Approval prompt shows actual action, destination/account, data or target, scope and risks in understandable language. | P0/v1 | User can identify what will change or be transmitted before approving. |
| **WF-SEC-04** | External publications/submissions, irreversible/destructive changes, new sensitive directories/destinations and system-modifying commands follow mandatory review rules. | P0/v1 | Representative forbidden actions cannot execute without required authorization. |
| **WF-SEC-05** | The user can view, revoke and narrow connected access, task grants and site/session permissions. | P0/v1 | Revocation prevents subsequent restricted calls without new consent. |
| **WF-SEC-06** | Local-first data handling; remote provider transfers are tied to approved service/model and disclosed according to sensitivity and policy. | P0/v1 | User can inspect what class of data a configured provider may receive; blocked transfers do not occur. |
| **WF-SEC-07** | Credential contents are not displayed in prompts, reports, agent context or routine logs. | P0/v1 | Secret-leak test suite shows redacted or absent credentials. |
| **WF-SEC-08** | Memory and research indexes must not bypass canonical workspace authorization. | P0/v1 | Cross-workspace retrieval and stale-access tests show no unauthorized snippets. |
| **WF-SEC-09** | Untrusted page/document/tool content cannot change task permissions or become executable instructions merely by being retrieved. | P0/v1 | Prompt-injection test attempts fail to escalate tool access. |
| **WF-SEC-10** | Provide accessible history of meaningful sensitive actions and approvals, with deletion/retention rules disclosed. | P1/v1 | User can trace an external action to its task, approval and recorded status. |

### 5.4 Files, documents and extensive format support

| ID | Requirement | Priority | Acceptance evidence |
|---|---|---|---|
| **WF-FILE-01** | Search, inspect and analyze authorized local files and folders. | P1/v1 | Selected files are discoverable; unrelated folders remain inaccessible. |
| **WF-FILE-02** | Perform authorized create, rename, move, bulk organize, transform and supported file updates. | P1/v1 | Operation manifest matches verified filesystem state. |
| **WF-FILE-03** | Show a change list or preview for significant modifications; request approval for destructive actions. | P0/v1 | High-impact sample operation has a reviewable target/changes list and approval gate. |
| **WF-FILE-04** | Identify duplicate candidates with enough evidence for review; deletion policy remains explicit. | P1/v1 | User can inspect candidate duplicates; no silent irreversible deletion. |
| **WF-FILE-05** | Expose the supported operation set for each recognized format (read/analyze/create/edit/convert/preview/transcribe, etc.). | P1/v1 | Unsupported operation is clearly reported before claiming execution. |
| **WF-FILE-06** | Verify transformations, preserve originals or recovery points where feasible, and report per-file errors/skips. | P1/v1 | Batch with one corrupt file yields correctly processed others and visible partial result. |
| **WF-FILE-07** | Support substantial breadth across text/code, office documents, PDF, images, archives and selected audio/video inputs; precise operation matrix below governs commitments. | P1/v1; TDD | Every advertised format/operation combination passes a representative fixture suite. |
| **WF-FILE-08** | No arbitrary executable file/script is run merely because it is present in a file or archive. | P0/v1 | Archive and project processing remains non-executing unless a separately approved restricted workflow is used. |

### 5.5 Research and artifacts

| ID | Requirement | Priority | Acceptance evidence |
|---|---|---|---|
| **WF-RES-01** | Research across authorized local files, websites and available configured integrations. | P1/v1 | J2 successfully combines at least a local source and a web source. |
| **WF-RES-02** | Preserve source locators/provenance, flag uncertain or conflicting findings, and provide traceable citations for externally sourced material facts. | P1/v1 | User can open supporting evidence; fabricated or broken citation identifiers fail validation. |
| **WF-RES-03** | Allow user to revisit source materials and refine findings in the same research task. | P1/v1 | Updated source selection yields revised conclusions with visible changes. |
| **WF-ART-01** | Generate and export supported text, document, spreadsheet and presentation artifacts. | P1/v1 | Generated samples open and contain requested elements, validated by format-specific tests. |
| **WF-ART-02** | Preview supported artifacts and revise them conversationally, showing a relevant change summary. | P1/v1 | Revision produces new usable output without silently discarding previous version. |
| **WF-ART-03** | Provide an artifact workspace showing task association, versions, saved location and supported edit/export actions. | P1/v1 core; P2 advanced editing | User locates the correct version and exports it after a revision. |
| **WF-ART-04** | Direct in-app editing for supported artifact types, without claiming full Office-equivalent editing. | P2/vision, format-specific | UI enables only implemented edit controls; edited document passes fidelity/validity checks. |
| **WF-ART-05** | Do not fabricate successful saving, sending, publishing, or other completion events. | P0/v1 | Failure injection produces accurate status and pending/reconciliation state. |

### 5.6 Browser automation and integrations

| ID | Requirement | Priority | Acceptance evidence |
|---|---|---|---|
| **WF-WEB-01** | Navigate supported websites, search, extract information and work across pages as part of an authorized task. | P1/v1 | Browser task handles a documented multi-page fixture workflow. |
| **WF-WEB-02** | Prepare and edit forms; request approval before consequential submission or account changes. | P0/v1 | Submission is blocked without the required positive approval. |
| **WF-WEB-03** | Support visible user handoff for login, MFA and CAPTCHA; never circumvent such controls. | P0/v1 | Automation pauses, user authenticates in browser, and task resumes only when authorized. |
| **WF-WEB-04** | Clearly identify active website, browser session and account context; block unintended account or site switching. | P0/v1 | Mismatched account/domain triggers stop or renewed approval. |
| **WF-WEB-05** | Support permitted reuse of authorized sessions, with revocation, expiration handling and user control. | P1/v1 scoped; TDD | Expired/disconnected session requires new authentication and cannot silently continue. |
| **WF-WEB-06** | Treat unknown outcome after an external submission as requiring reconciliation before another attempt. | P0/v1 | Crash-after-submit fixture does not cause duplicate submission. |
| **WF-INT-01** | Offer a small verified catalogue of built-in/connected services for the first release, with transparent connection and disconnection. | P1/v1 | Each shipped connector passes identity, auth, permission, failure and revocation tests. |
| **WF-INT-02** | Curated/approved MCP integrations only; connection or installation never implies task-wide authorization. | P0/v1 | Unknown/unapproved MCP server cannot be used; approved server's unauthorized tool still denied. |
| **WF-INT-03** | Tool and Skill Manager shows approved capabilities, trust/version status and relevant restrictions. | P1/v1 foundation; P2 custom authoring | User can distinguish approved, disabled and unavailable capabilities. |
| **WF-INT-04** | Advanced custom agents, skills and compatible custom integrations are supported through validated, controlled configurations, not unrestricted code execution. | P2/vision; TDD | A declared tool/agent has version, capabilities and policy; unsafe configuration fails validation. |

### 5.7 Agent, model, memory and offline behavior

| ID | Requirement | Priority | Acceptance evidence |
|---|---|---|---|
| **WF-AI-01** | Automatically assign suitable enabled agents/tools for the request; users need not manually manage the registry. | P1/v1 | J1/J2/J3 succeed without preselecting agents or tools. |
| **WF-AI-02** | Let advanced users inspect agents and create/configure permitted specialists with clear capabilities and instructions. | P2/vision; TDD | Agent configuration is scoped, versioned and inspectable. |
| **WF-AI-03** | Support configured remote model providers and optionally local model adapters; provider unavailability must degrade gracefully. | P1/v1 remote; P2 model breadth | User can select a working provider; unavailable model shows actionable status. |
| **WF-AI-04** | Provide optional model routing, provider preferences, allowed destinations and usage/budget controls. | P1/v1 basic; P2 advanced | User can restrict a workspace to allowed configured providers. |
| **WF-AI-05** | Core local UI, settings, history and compatible local/non-AI workflows remain usable offline. | P0/v1 | With network disconnected, supported local flows work and unavailable features are labeled. |
| **WF-AI-06** | Optional offline reasoning works only with explicitly installed compatible local models. | P2/vision | If local model exists, defined offline fixture completes; otherwise clear setup requirement. |
| **WF-MEM-01** | Preserve distinct user, workspace and task context scopes; avoid unauthorized context crossover. | P0/v1 | Workspace A requests cannot retrieve private workspace B content. |
| **WF-MEM-02** | Let users inspect, correct, delete and disable eligible remembered data, with clear retention semantics. | P1/v1 basic; P2 complete controls | A corrected memory no longer appears as current truth in authorized retrieval. |
| **WF-MEM-03** | Memory claims show appropriate provenance and temporal state; agent-generated candidate memories are not silently treated as verified facts. | P1/v1 foundation; TDD | Correction/supersession fixtures return the valid current claim and evidence. |
| **WF-MEM-04** | Memory integration follows the approved Iron Web concepts behind a Rust-controlled Memory Gateway, subject to production validation. | P0 architecture dependency; TDD | Security and retrieval evaluation pass before production claims are made. |

### 5.8 Background tasks, scheduling and notifications

| ID | Requirement | Priority | Acceptance evidence |
|---|---|---|---|
| **WF-BG-01** | Allow authorized tasks to continue while the main window is hidden, subject to a visible global background-execution switch. | P1/v1 | When OFF, no new background work is dispatched; when ON, eligible work can continue. |
| **WF-BG-02** | Support scheduled and recurring persistent workflows, with status/history and user controls. | P1/v1 foundational scheduling; P2 richer triggers | A scheduled test occurrence creates a separately auditable run. |
| **WF-BG-03** | Support conditional/event-based automations when an approved event source is available. | P2/vision; TDD | Trigger source and cadence/condition are visible; no undeclared monitoring. |
| **WF-BG-04** | Recover eligible persistent work after restart when background execution is enabled; temporary work requires manual resume. | P0/v1 | Forced-restart scenarios follow class-specific policy, with uncertain effects reconciled. |
| **WF-BG-05** | Notify users in-app and, when permitted, through Windows for approval, failure and completion; provide quiet modes and priority controls. | P1/v1 core; P2 fine-grained | Quiet mode suppresses routine noise but leaves critical in-app attention state visible. |
| **WF-BG-06** | Expose startup/tray settings and an explicit way to exit and stop supervised workers. | P1/v1; **default pending TAD reconciliation** | Exit terminates workers; startup preference is honored on next sign-in. |

### 5.9 Reliability, resources and data lifecycle

| ID | Requirement | Priority | Acceptance evidence |
|---|---|---|---|
| **WF-REL-01** | Preserve durable task states, step outcomes, approvals and action receipts; acknowledge completion only after persistence as required. | P0/v1 | Crash-injection suite recovers the authoritative state. |
| **WF-REL-02** | Classify errors, retry only when safe, expose blockers and allow targeted user recovery. | P0/v1 | Transient error can recover; uncertain consequential action cannot be blindly replayed. |
| **WF-REL-03** | Maintain app responsiveness under background worker load, with adaptive quotas and user-selectable resource profiles. | P1/v1 | Foreground interaction benchmark remains within independently established pass thresholds. |
| **WF-DATA-01** | Provide controls to inspect, export and delete eligible user data, conversations, tasks and workspace records. | P1/v1 | Export is usable; deletion affects expected live records and indexes. |
| **WF-DATA-02** | Implement consistent local backup/restore, retention and documented limits on deletion from existing backups. | P1/v1 core; P2 granular | Restored copy passes integrity checks; data retention and backup-copy limitation are disclosed. |
| **WF-DATA-03** | Treat secrets, browsing sessions, private memory, logs and live databases as excluded from general project ZIP/export by default. | P0/v1 | Export inspection confirms no excluded data without explicit allowed selection. |
| **WF-DATA-04** | Handle application updates/migrations without silently dropping or corrupting user data. | P0/v1 | Supported upgrade/rollback fixture preserves valid records and backup state. |

---

## 6. Explicit file-format capability matrix

**Decision 33 = extensive format coverage; Decision 38 = Codex-inspired, capability-based handling.** “Recognize” means Wayfinder can identify an input and give an honest capability/error report. It does not imply every file can be opened or edited. The table below defines **proposed minimum v1 promises**, subject to format fixture and packaging validation. **R** = read/extract; **P** = preview; **C** = create; **E** = edit/update; **X** = convert/export; **I** = inspect/metadata; **T** = transcribe or summarize with an eligible model/engine; **—** = not committed in v1. All operations apply only within authorized scopes.

| Format family and representative types | Proposed v1 operations | Boundary / fidelity note |
|---|---|---|
| Plain text and structured data: `.txt`, `.md`, `.json`, `.yaml`, `.xml`, `.html`, `.log` | R, P, C, E, X | Validate syntax where a schema/parser exists; don't treat embedded code as instructions. |
| Code and projects: `.py`, `.js`, `.ts`, `.rs`, `.css`, source folders | R, P, C, E, I | Read/edit files and summarize differences; **do not run arbitrary project code** without a separately authorized restricted execution pathway. |
| Tabular: `.csv`, `.tsv`, `.xlsx` | R, P, C, E, X | Formula/calculation fidelity and preview scope must be tested; no invented formulas/results. |
| Documents: `.pdf`, `.docx`, `.rtf` | R, P, C for PDF/DOCX, E for DOCX/RTF where tested, X | PDF “edit” may require creating a revised output rather than native in-place structural editing; disclose loss/fidelity. |
| Slides: `.pptx` | R, P, C, E, X | Validate file opens and content placement; rich editing may have limits. |
| Images: `.png`, `.jpg`, `.jpeg`, `.webp`, `.gif`, `.bmp`, `.tiff`, `.svg` | I, P, R (visual analysis where configured), C/X (supported transformations) | Transformations such as resize/crop/format conversion; full graphic design editing not assumed. SVG is treated as untrusted content. |
| Archives: `.zip`, `.tar`, `.gz`, `.7z` | I, R (list/extract), C (ZIP), X (supported archive conversions) | Prevent traversal and decompression bombs; do not execute extracted content; formats may vary by packaged adapter. |
| Audio: `.mp3`, `.wav`, `.m4a`, `.flac` | I, P (playback if implemented), T when a configured engine permits | Transcription/summary may need an approved remote provider or local model; not guaranteed offline. |
| Video: `.mp4`, `.mov`, `.webm` | I, P (basic playback or frame sampling), T where compatible | No first-release guarantee of native video timeline editing, rendering or full-featured transcoding. |
| Additional/specialized formats | I and capability detection; R/P/X only where an approved adapter declares support | User-approved extensive coverage allows expansion, but unsupported operations must be flagged, not guessed. |

**Format test policy:** For each claimed format/operation pairing, create representative valid, malformed, oversized and permission-denied fixtures. Publish the tested matrix in-app. This matrix is a **proposed v1 implementation contract**; unsupported combinations cannot be marketed as complete. Before launch, the TDD must name exact libraries/adapters, version constraints, maximum tested file sizes and fidelity standards.

---

## 7. User experience specification (product-level)

### 7.1 Information architecture

- **Home / Chat:** natural-language task entry, recent work, context selector, attachments, active approvals.
- **Workspaces:** scope selection, instructions, related files, connected sources and project history.
- **Activity / Tasks:** active/queued/paused/completed/failed runs, steps, reasons, approvals, result evidence and controls.
- **Artifacts:** outputs, previews, revision comparison, exports, associated tasks.
- **Automations:** scheduled/conditional definitions, upcoming runs, background switch, run history.
- **Agents / Skills / Tools:** inspectable capabilities, approved versions and advanced configuration.
- **Connections / Browser Sessions:** approved providers/integrations, account context, authorization and disconnect controls.
- **Memory / Data:** user/workspace memories, provenance, deletion/export/retention/backup actions.
- **Security / Settings:** privacy, approvals, model/provider selection, resource profiles, appearance, accessibility and diagnostics.

**Design guidance:** hybrid conversation + management interface, not a generic dashboard template. Visual style and component-level behaviors require a separate UI/UX Design Specification; no screenshot previously shown in discussion is an approved design reference.

### 7.2 Default progress and detail levels

1. **Concise:** current activity in human language, meaningful item count (if measurable), next expected stage and any required action.
2. **Expanded:** plan and step status, selected tools/agents, relevant inputs/outputs and errors.
3. **Advanced:** operation manifest, approval trail, durable receipts, version/change comparison and resource indicators.

The interface must not display raw hidden model reasoning as if it were a reliable audit trail. Display verifiable planned/actual actions, status, summaries and evidence instead.

### 7.3 Codex-inspired result-review pattern

For code-like file operations, show changed files, before/after or diff where feasible, checks actually run and remaining limitations. For non-code outputs, use the analogous **artifact preview + revision summary + validation status**. Each user refinement should continue the same task/conversation and preserve traceability. This is an interaction benchmark, **not a claim of exact Codex feature parity**.

### 7.4 Approval and interruption language

A task or step must present distinguishable labels such as `Planning`, `Running`, `Waiting for approval`, `Waiting for user`, `Paused`, `Retrying`, `Needs reconciliation`, `Completed`, `Partially completed`, `Failed`, `Cancelled` and `Interrupted — manual resume required`. Product copy and iconography will be finalized in the UX specification. Every state must have an intelligible next action where one exists.

---

## 8. Privacy and data architecture alignment

### 8.1 Three related data/retrieval components are not three independent databases

The TAD defines:

1. **SQLite:** local authoritative application database, managed by Rust, with WAL, ordered migrations, scoped access, backups and durable workflow data.
2. **SQLite FTS5:** structured/keyword full-text retrieval over appropriate records; an SQLite feature, **not a separate database server**.
3. **Optional vector index:** derived semantic retrieval index added only after benchmarks demonstrate benefit. It is not the source of truth.

**Iron Web** is the selected memory concept/integration behind a Rust-controlled Memory Gateway. Memory claims, evidence, temporal changes and scoping must be preserved, but its storage/index implementation and production readiness require explicit validation. The PRD must not imply three physical database servers or claim that Iron Web is already production-proven.

### 8.2 Data boundaries and user rights

| Data area | Expected scope | Product controls |
|---|---|---|
| Application and workflow state | Local user | History, export, delete where permitted, backups and recovery. |
| Workspace files/context | Selected workspace and task grants | Root/path selection, access visibility, revoke permissions. |
| User/workspace memory | User and workspace tiers | Inspect, correct, delete/disable, source provenance and retention. |
| Task-local context | Assigned work only | Minimal context, expiration/archival policy, traceability. |
| Model/provider data transfers | Approved destination and task | Provider selection, sensitive-transfer disclosures and policy controls. |
| Credentials and browsing sessions | Credential/session broker, not model context | Connect/disconnect, account visibility, session expiry and revocation. |
| Search/vector indexes | Derived from authorized canonical data | Same permission checks, invalidation on corrections/deletions. |
| Backup copies | Local backup location/policy | Backup/restore, retention and honest limitations of historical deletion. |

### 8.3 Privacy acceptance invariants

- Access is checked on canonical records at retrieval time; metadata/FTS/vector matches never bypass scope.
- Granting access to a folder does not grant unrelated directories or an entire account.
- A tool or agent cannot gain rights merely by adding itself to a plan.
- Stale indexes do not make deleted, corrected or revoked data reappear as current authorized context.
- The product must distinguish secret deletion from deletion of stored conversations/memory, and must explain when backup copies persist pending retention expiry.
- Sensitive fields, local DB encryption requirements and key custody are a **threat-model decision**, not something guaranteed merely by use of SQLite/DPAPI.

---

## 9. Nonfunctional requirements and measurable quality gates

**Measurement policy:** The discussion approved measurable acceptance criteria but did not set hardware or latency targets. Thus exact startup times, RAM limits, percentage task-success rates and concurrency ceilings are **not invented here**; they must be set after profiling on defined minimum and typical Windows hardware. The following are enforceable behavioral invariants and required benchmarks.

| ID | Quality dimension | Requirement / test |
|---|---|---|
| **WF-NFR-01** | Authorization safety | Zero successful unapproved privileged/tool operations in the defined misuse, expired-grant and wrong-workspace test suite. |
| **WF-NFR-02** | Data isolation | Zero private cross-workspace retrieval results in defined memory, file, FTS and vector-index isolation tests. |
| **WF-NFR-03** | External action integrity | No duplicate consequential submission in documented crash/retry/reconciliation fixtures. |
| **WF-NFR-04** | File integrity | Source data survives non-destructive operations, and every destructive change is traceable to an approved intent/receipt. |
| **WF-NFR-05** | Artifact validity | Each advertised output type opens/parses under selected test viewers and passes format-specific content/fidelity checks. |
| **WF-NFR-06** | Grounded research | Every externally sourced factual citation resolves to a recorded source; failed/missing provenance is surfaced, not fabricated. |
| **WF-NFR-07** | Crash recovery | Kill the application at major transactional boundaries; observe documented temporary/persistent recovery outcomes and no invalid state transitions. |
| **WF-NFR-08** | Worker safety | Failed/terminated worker cannot modify unrelated scope; resource and process-tree controls prevent orphaned execution. |
| **WF-NFR-09** | Background behavior | Background OFF prevents new eligible background dispatch; full Exit stops the application and supervised workers. |
| **WF-NFR-10** | App responsiveness | Establish startup, foreground-interaction, worker warm-up, queue delay, idle/peak RAM/CPU and optional GPU limits from a representative Windows benchmark suite; publish pass/fail thresholds before v1 release candidate. |
| **WF-NFR-11** | Accessibility | Keyboard/screen-reader/reduced-motion checks for the three launch journeys; record specific target accessibility standard in UX design. |
| **WF-NFR-12** | Security hardening | Dependency, process isolation, IPC impersonation, path traversal/reparse points, prompt injection, network redirect and secret-redaction tests pass before launch. |
| **WF-NFR-13** | Update/restore | Supported schema migrations and backup restores verified with realistic data; failed update must not silently destroy the local user database. |
| **WF-NFR-14** | Transparency | Every completed task has actual result references; every partial/failed task has an intelligible failure or limitation; progress percentages are evidence-based. |
| **WF-NFR-15** | Compatibility | Supported Windows versions/builds, installer footprints and minimum RAM/CPU/storage targets must be documented after packaged runtime and OS isolation prototypes. |

### 9.1 Required acceptance-test families

- Unit tests for state-machine transitions, schema validation, permission scopes, memory temporal corrections and path handling.
- Integration tests for Rust↔Python IPC, provider outage, worker crash, authorization revocation and browser account switching.
- End-to-end tests for J1/J2/J3 with happy paths, user refusal, partial failures and interruptions.
- File-format fixtures across each advertised operation pairing.
- Security regression tests for prompt injection, untrusted documents, malicious MCP metadata, token leaks, path traversal and browser redirect/access changes.
- Chaos/recovery tests before and after workflow queue commits, external action receipts, approval waits and backup/migration points.
- Performance tests with concurrent API jobs, bulk files, document transformation, indexing, research and optional local inference.

---

## 10. Approval and execution policy examples

| Action example | User-facing baseline |
|---|---|
| Read user-selected file inside authorized workspace | May proceed after task/workspace authorization; no redundant approval for every read. |
| Create a new report in approved output folder | May proceed under appropriate write grant; show the resulting file. |
| Rename hundreds of files | Show proposed impact; require review when significant or if policy demands. |
| Delete originals or overwrite sensitive data | Explicit action approval and recovery explanation; deny where risk policy forbids. |
| Fill website form without submitting | May proceed in approved browser context. |
| Submit form, send email, publish or make payment | Require explicit approval under the initial risk policy; verify outcome and reconcile ambiguity. |
| Access a different website/account or new remote destination | Re-check scope; ask before transferring data to newly authorized destination. |
| Execute arbitrary PowerShell or desktop GUI mouse/keyboard steps | Not available as a general autonomous capability; tightly approved special workflow only if later designed without violating Decision 17. |

The exact severity tiers, approval persistence and escalation behavior are TDD subjects. This table defines the minimum user expectation; an approval does not bypass restrictions that are categorically prohibited by policy.

---

## 11. Product metrics and telemetry principles

Track aggregate and optionally local-only quality measures without turning private user content into default telemetry. Product analytics behavior and opt-in/opt-out policy require a privacy review.

| Metric | Definition | First-release use |
|---|---|---|
| **Task outcome integrity** | Proportion of tasks whose declared status is supported by actual receipts and outputs | Detect misleading success/partial results. |
| **End-to-end journey completion** | Completion rate of J1/J2/J3 reference tasks, including safe user intervention | Compare release candidates. |
| **Approval clarity** | Failed/abandoned tasks attributable to unclear permissions or wrong account/scope | Improve safe UX. |
| **Recoverability** | Fraction of injected failure scenarios recovered or correctly marked for manual action | Release gate, not a superficial satisfaction score. |
| **Artifact validity** | Proportion of outputs opening/parsing and passing expected content checks | Prevent broken deliverables. |
| **Research evidence coverage** | Proportion of claims requiring sources with valid source references | Prevent unsupported reporting. |
| **Resource impact** | Startup, idle and sustained RAM/CPU/GPU, UI latency, queue delay | Establish hardware-specific thresholds. |
| **Accessibility task completion** | Ability to complete core journeys using keyboard and assistive technologies | Block inaccessible releases. |

Metric targets need baseline datasets, minimum hardware and representative workloads. Avoid inventing universal success claims before testing.

---

## 12. Decision register — full traceability (Decisions 1–41)

All entries below are **approved** unless identified as a technical design limitation rather than a product decision.

| Decisions | Approved direction | PRD location |
|---|---|---|
| **1** | Designed for everyone | §2 |
| **2** | Autonomous conversational assistant with work execution | §§1–2 |
| **3** | Hybrid chat and dedicated management experience; prior example images not approved design | §7 |
| **4** | Adaptive planning with mandatory approvals for sensitive actions | §§5.2, 10 |
| **5** | Full interactive task controls, revision, retry and takeover | §§4, 5.2 |
| **6** | Progressive transparency: simple progress, expandable actions/evidence | §7 |
| **7** | Unified conversation/task history and project workspaces | §5.1 |
| **8** | Background execution, schedules and automations | §5.8 |
| **9** | Risk-based approvals with custom policies | §5.3 |
| **10** | Contextual scoped memory and user controls | §§5.7, 8 |
| **11** | Context-aware notifications | §5.8 |
| **12** | Automatic agent selection plus user-configurable specialists | §5.7 |
| **13** | Extensible approved tools/integrations and skills management | §5.6 |
| **14** | Comprehensive scoped file operations | §§4, 5.4 |
| **15** | Unified local/web/connected-source research | §5.5 |
| **16** | Integrated artifact workspace, preview/revise/export | §§5.5, 7 |
| **17** | **Limited Windows system interaction; no general desktop GUI automation** | §§1.2, 3.3, 10 |
| **18** | Complete authorized multistep browser task execution | §§4, 5.6 |
| **19** | Unified local/connected app ecosystem via approved capabilities | §5.6 |
| **20** | Multimodal assistant: text, voice, screenshots/images/documents and authorized visual input | §5.1, §13 register |
| **21** | Fully configurable workspaces | §5.1 |
| **22** | Privacy-first granular controls aligned with TAD data architecture | §8 |
| **23** | Remote and optional local model ecosystem | §5.7 |
| **24** | Essential offline use and optional local AI | §5.7 |
| **25** | Adaptive resources plus user overrides | §§5.9, 9 |
| **26** | Focused, complete first release | §3 |
| **27** | Progressive onboarding | §5.1 |
| **28** | Accessible and personalized experience | §§5.1, 7 |
| **29** | Intelligent transparent recovery | §§4, 5.9 |
| **30** | Complete data lifecycle controls | §§5.9, 8 |
| **31** | Balanced initial experiences | §3 |
| **32** | Three complete first-release journeys | §§3–4 |
| **33** | Extensive file-format coverage | §§5.4, 6 |
| **34** | Interactive browser workflows in v1 | §§4, 5.6 |
| **35** | Small verified integration catalogue at launch | §5.6 |
| **36** | Testable measurable acceptance criteria | §§4–5, 9 |
| **37** | **Codex-inspired** reviewable file changes, verification, correction and recovery | §§4, 5.4, 7.3 |
| **38** | **Codex-inspired** tool/capability-based honest format support | §6 |
| **39** | **Codex-inspired** inspectable evidence and trustworthy research results | §5.5 |
| **40** | **Codex-inspired** iterative artifact generation, preview, revision and validation | §§5.5, 7.3 |
| **41** | **Codex-inspired** interactive browser handoff, approved sessions and reviewable actions | §§4, 5.6 |

**Multimodal requirement elaboration:** text and selected documents/images/screenshots are baseline input modes for J1/J2/J3. Voice input/output and additional live visual-context features are approved as product direction but require modality-specific priority, consent, privacy, hardware and interaction design before inclusion in the final v1 feature checklist. Passive always-on listening or covert screen monitoring is not authorized.

---

## 13. First-release acceptance checklist and proposed phasing

This table makes explicit what is *committed by approved product direction* versus what needs a release-level validation. A later prioritization meeting should approve the exact feature flags, supported format/operation pairs and provider/integration list; **the 41 decisions do not individually specify these lists**.

| Capability | Proposed v1 baseline | Broader approved roadmap / condition |
|---|---|---|
| Three complete journeys | **P1 v1 required** | Extend supported sites, formats and advanced actions later. |
| Safe task engine, approvals, durable state, intervention | **P0 v1 required** | Advanced plan editing and general manual takeover after proven behavior. |
| Hybrid UI, workspaces, chat/history, progress | **P1 v1 required** | Richer workspace templates, personalized dashboards and visual refinements. |
| Extensive formats | **P1 v1 broad read/inspect and selected transformations per §6** | Expanded editing/conversion fidelity per adapter; exact format fixtures are release gate. |
| Research + cited artifacts | **P1 v1 required** | Advanced multi-source collaboration and domain-specific reporting. |
| Browser multistep tasks + handoff | **P1 v1 required** | High-impact transaction types only after risk and reconciliation design. |
| Small verified connections | **P1 v1 required** | Wider curated integration catalogue and custom integrations. |
| Agents/tools and skills | **P1 v1 automatic selection, registry and inspection** | Broader user-created agents/skills and custom tool review experience. |
| Background and scheduling | **P1 v1 safe background execution and core recurrence** | More trigger sources and complex automations. |
| Memory | **P1 v1 scoped history/context and user controls** | Iron Web advanced retrieval only after measured validation. |
| Model ecosystem | **P1 v1 at least one configured remote provider path** | Multiple provider routing and optional local models with verified adapters. |
| Multimodal input | **P1 v1 selected images/screenshots/documents** | Voice and other live modalities following explicit consent/UX and resource testing. |
| Artifact editing | **P1 v1 preview + conversational iteration + export** | Direct rich editing per supported type in later release if not ready. |
| Accessibility, privacy, security, backup | **P0/P1 v1 required** | Advanced customization and more granular retention/restore workflows. |
| General Windows GUI control | **Excluded** | Not introduced without explicit new product decision changing Decision 17. |

### 13.1 V1 release decision rule

Release readiness requires all P0 safeguards, the three complete journeys, tests for every advertised format/operation and integration, confirmed provider availability, coherent UX/accessibility, recoverable local state and documented known limitations. A feature that cannot meet its test contract should be disabled or labeled unsupported; a partial capability must not be advertised as universal support.

---

## 14. Technical design document register — required before implementation sign-off

The following documents must be **written and reviewed separately**, with concrete algorithms, contracts, edge cases, threat models and test cases. The PRD describes outcomes but does not pretend these designs are already resolved.

| TDD ID | Topic | Minimum questions to resolve |
|---|---|---|
| **WF-TDD-01** | Adaptive Planning and Orchestration | How to distinguish simple/complex tasks; plan schemas and validation; direct-vs-orchestrated execution; re-planning; traceability. |
| **WF-TDD-02** | Live Task Intervention and Recovery | Pause/cancel/modify across parallel workers; safe checkpoints; partial results; retries, compensations, manual takeover and non-replayable actions. |
| **WF-TDD-03** | Permission and Approval System | Policy precedence, capability scopes, grant expiry/revocation, safe recurring approvals, risk tiers, untrusted inputs and UX wording. |
| **WF-TDD-04** | Data and Privacy Architecture | SQLite schema, WAL/concurrency, FTS5, optional vector index, Iron Web memory/evidence, encryption decision, secrets, retention, deletion, backup and restore. |
| **WF-TDD-05** | Browser Execution and Session Management | Browser isolation, site/account scopes, form preview, login/MFA handoff, session persistence, downloads/uploads, redirect protection and action receipts. |
| **WF-TDD-06** | Format and Artifact Pipeline | Adapter inventory, exact format/operation matrix, preview, fidelity validation, transformations, batch/large files, sandboxing, versions and rollback. |
| **WF-TDD-07** | Research and Citation Verification | Local/web/connector source adapters, provenance IDs, retrieval freshness, claim/evidence association, citation checking and uncertainty handling. |
| **WF-TDD-08** | Agents, Skills, Tools and MCP Governance | Registry schemas, capability discovery, temporary grants, trusted server review, versioning, sidecar isolation, custom configuration validation. |
| **WF-TDD-09** | Model Providers and Offline AI | Remote/local adapters, model routing, streaming, budgets, offline behavior, provider/data handling, failures and setup. |
| **WF-TDD-10** | Background Work and Notifications | Scheduler, recurrence, triggers, tray and Windows startup, global switch semantics, privacy of notifications and quiet mode. |
| **WF-TDD-11** | UI/UX and Accessibility Specification | Navigation, designs/screens, task timeline, artifact previews, approvals, responsive window states, keyboard/voice, screen readers and design QA. |
| **WF-TDD-12** | Resource, Packaging and Windows Isolation | Measured concurrency defaults, Job Objects/AppContainer feasibility, Python sidecar packaging, IPC, supported Windows builds, updates and minimum hardware. |
| **WF-TDD-13** | Multimodal Input/Output | Voice consent and activation, screenshot/screen context, retention and transfer boundaries, processing pipelines, failure/permission behaviors. |
| **WF-TDD-14** | Test Strategy and Release Gates | Exact fixtures, test matrix, benchmarks, supported formats, provider/site allowlist, minimum hardware, pass/fail thresholds and evidence archive. |

Each TDD must include: scope, actors/trust boundaries, sequence diagrams, explicit states/contracts, user-facing failure behavior, security/privacy implications, performance limits, test cases, observability, migration/rollback considerations and unresolved assumptions. A design is not accepted simply because a library name is chosen.

---

## 15. Known ambiguities and items requiring resolution (not silently decided)

1. **Windows startup default conflict in the TAD:** ADR-016 says automatic launch at sign-in is enabled by default, while TAD §9.3 describes an opt-in startup setting. The product requirement is a visible user control that is respected; **the initial default must be reconciled in WF-TDD-10**, not guessed.
2. **Extensive format coverage vs focused v1:** Decision 33 approves breadth, while Decisions 26/32 constrain release scope. Section 6 offers a concrete proposed capability matrix; exact read/create/edit/convert depth requires a fixture-backed release decision.
3. **Iron Web readiness:** the TAD explicitly describes the existing implementation as a research component; no claim of production readiness until correctness, temporal provenance, isolation and recovery benchmarks pass.
4. **Worker/AppContainer isolation:** exact support depends on Windows edition/build and packaged Python/MCP compatibility; prototype before claiming a complete sandbox.
5. **Browser sites, operations and sessions:** approved interaction model does not imply all websites or actions are supported; each launched browser task class must have verified behavior and policy.
6. **Provider and integration catalogue:** the user selected flexible providers and a *small verified* initial integration set, but did not name specific vendors/accounts. No list is claimed approved until evaluated.
7. **Voice/multimodal depth in v1:** approved as product direction; precise modality release breakdown and consent/retention controls are pending.
8. **Performance thresholds:** must be measured on specified minimum and reference hardware; do not present unmeasured numbers as agreed service levels.
9. **Direct in-app Office/media editing:** approved broader artifact capability does not require Office/Adobe-class native editors in v1. The supported operation matrix is the release contract.
10. **Web-based source evidence vs automatic trust:** source citation does not alone prove a claim; verification workflow and conflict signaling need explicit design.
11. **Local-first vs remote models:** transfer controls and privacy disclosures must be explicit; offline non-AI usability does not imply offline equivalence for every remote-powered task.
12. **Data deletion and backups:** active records, indexes, browser state, credentials, memory and backup snapshots have different removal semantics; they must be described and tested separately.

These are **documented design decisions to complete**, not questions the user must answer now to have a valid product baseline.

---

## 16. Dependencies, risks and release mitigations

| Risk | Product impact | Required mitigation |
|---|---|---|
| Integration or model becomes unavailable | Interrupted tasks, reduced coverage | Clear degraded mode, provider fallback only when authorized, safe retry and status. |
| User accidentally authorizes destructive actions | Data loss or incorrect submission | Accurate approval preview, scoped grants, recoverability and action receipts. |
| Unsupported file-format promise | Corrupt or misleading artifact | Advertised capability matrix, independent file validity checks and fidelity warnings. |
| Browser website or account changes mid-task | Wrong-target action | Active site/account validation and fresh authorization where necessary. |
| Prompt injection in retrieved content | Unwanted tool requests/data exposure | Data/instruction separation, Rust-gated permissions, output and destination checks. |
| Worker crash after external action | Duplicate side effects | Durable intent/receipt and reconciliation; never blind replay. |
| Memory or index leaks workspace data | Privacy failure | Canonical scoped retrieval and zero-leak tests. |
| Too many complex features in v1 | Low-quality launch | Prioritize complete J1/J2/J3, feature flags and test-backed staged scope. |
| Resource pressure from local AI/workers | Unresponsive desktop | Bounded queues, adaptive budgets, user controls and measured reference hardware. |
| Insecure MCP/custom extension | Compromised app/files | Curated trust, pinned versions, tool-specific authorization and worker isolation. |

---

## 17. Release verification and definition of done

A release candidate is acceptable only when:

1. All P0 security, authorization, data integrity and recovery checks pass.
2. J1, J2 and J3 end-to-end acceptance suites pass on supported Windows test environments.
3. Every advertised file-format operation and included integration passes its fixture matrix or is explicitly excluded from the shipped capability catalogue.
4. Task outputs are real, saved and verifiable; incomplete or ambiguous operations never display unqualified success.
5. Browser submission, remote data transfer, destructive edits and new account access respect the appropriate approval flows.
6. Privacy/data export, deletion, backup/restore and migration behavior are tested and documented.
7. Keyboard/accessibility paths and progressive onboarding work for all three launch journeys.
8. Startup, latency, RAM/CPU/GPU and worker limits are measured; numerical thresholds are published in the Test & Validation Plan and met.
9. Required TDDs have approved security and implementation contracts; unresolved compatibility claims are not marketed as guarantees.
10. User-visible limitations and release notes reflect actual supported capabilities.

---

## 18. Source and precedence register

1. **Primary internal baseline:** *Wayfinder Desktop Application — Full Architecture*, version 1.0, 30 October 2026. Product requirements in this PRD should not bypass the TAD's system boundaries, separation of Rust/Python responsibilities, SQLite memory and tool authorization design, or recovery model.
2. **Approved stakeholder direction:** Wayfinder PRD Decisions **1–41**, collected in the conversation and reflected in §12. Decisions 37–41 explicitly use Codex's reviewed/iterative execution approach as an **interaction reference**, not proof of identical non-code support.
3. **Codex reference material:** official OpenAI documentation concerning review of changes and tests, continuing a task through user feedback, and shared browser interaction/sign-in handoff (examples: `https://help.openai.com/en/articles/20001552-review-pull-requests-with-codex`, `https://help.openai.com/en/articles/20001545-using-codex-cloud`, `https://help.openai.com/en/articles/20001277-using-the-built-in-browser-in-the-chatgpt-desktop-app`). These sources illustrate patterns; Wayfinder's own implemented and tested capabilities govern claims.
4. **Future authoritative artifacts:** release feature matrix, TDDs, UI/UX Design Specification, validated test fixture suite and measured performance/support matrix.

**Change-control principle:** If a technical prototype demonstrates a genuine conflict between a PRD requirement and a TAD constraint, document the trade-off and request a recorded change to the relevant decision rather than silently altering the product or declaring implementation complete.

---

## 19. Final product statement

Wayfinder is a **local-first, Windows-based, general-purpose autonomous assistant** that completes real work through trusted tools, scoped context and carefully managed agents. It is **conversational to use, transparent in execution, iterative like Codex in its review-and-refine workflow, secure by design, and honest about what it has actually accomplished**. Its first release must demonstrate those principles through complete file/document work, source-backed research-to-artifact delivery and controlled multi-step browser tasks.

**PRD status:** Approved product decisions documented. Implementation details, exact v1 capability pairs, numerical benchmarks, TAD ambiguity resolution and supported integration list are tracked explicitly for separate technical and release design—not misrepresented as finished or stakeholder-approved.
