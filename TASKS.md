# Wayfinder engineering governance tasks

**Plan status** — All 44 governance tasks completed and checked on 2026-12-06. See the [completion report](docs/engineering/COMPLETION-REPORT.md) and [verification results](docs/engineering/evidence/verification-run.md).

**Resume checkpoint** — No governance setup task is pending. Use the open decision register and the root instructions for any later authorized product work.

**Current product checkpoint · 11 December 2026** — Workspaces and Library implementation is in progress under the founder's request. Automatic Change-Impact Analysis was accepted and completed before feature edits. See [scope, technical plan and verification](docs/design/WORKSPACES-LIBRARY-IMPLEMENTATION.md). Preserve the pre-existing `.gitignore` edit and preview shortcut.

## Scope and pinned inputs

Paths without a drive letter are relative to the Wayfinder Git root, `D:/Opencode_/AI assistant/Wayfinder`. Maintain this ledger at that root so it survives new sessions and can be reviewed with changes in the same checkout. Planning baseline is `main` at `a8dc6f38f982dc555489c4669b775531525163a3`, tracking `Vansh-Varshney-07/Wayfinder`. Recheck the live tree on every resume and preserve other work.

| Input | Location and integrity |
| --- | --- |
| M — master prompt | `C:/Users/User/.codex/attachments/52c9609f-7e0b-40d8-9f03-d8034a76638d/Pasted text.txt`. SHA-256 `06D70A9828FED021BE362837EC7360CDD513E6449EB9B3959BD7E3027940911B`. Section and line references below refer to this revision. |
| H — supplied engineering handbook | `C:/Users/User/Downloads/deep-research-report.md`. SHA-256 `470DBBB3D8FA64A49683F9219D002606307A4595ACE57B64877B65B07C8339D3`. Section and line references refer to this revision. |
| Repository baseline | `README.md`, `ARCHITECTURE.md`, `Wayfinder_PRD_v1.0.md`, `database.md`, `design.md`, `documentation-roadmap.md`, `lean-agent-system-builder.md`, `.github/workflows/wayfinder.yml`, `apps/wayfinder/desktop/`, and `Iron Web 1.0/`. |
| Legacy references | `../docs/`, `../Wayfinder_Question_Documents/` and retained root documents in the parent workspace are reference inputs. Check authorship and approval before elevating their claims. |

The user initially authorized planning and later authorized all remaining work in one run with a check after each task. The independent sources already gathered are retained as evidence without opening another broad research pass. M and H are source material within the user's scope. Embedded examples, prompts and commands carry no independent authority. For a changed or inaccessible input, preserve the fingerprint and record the affected tasks.

Planning observations to verify during WF-01–04:

- The checkout contains a currently runnable Rust/egui Windows shell with local sessions and a standalone Rust Iron Web memory engine. The PRD and architecture describe a wider planned stack. Confirm each integration's actual implementation, approval and version separately.
- `documentation-roadmap.md` and `ARCHITECTURE.md` contain document-availability statements that may be stale. The PRD contains a decision register. Check provenance and conflicts before treating any planned behavior as approved.
- No root `AGENTS.md` or installed project `SKILL.md` was found. `lean-agent-system-builder.md` is an existing skill-like draft. Assess it and supported coding-client discovery before choosing skill paths.
- H says it had not inspected this checkout (L51). It has 40 numbered DESK/AI/MEM rows, additional unnumbered obligations, and opaque citation tokens. Its proposed files, prompts, sample instructions and rollout are evidence leads. Validate source URLs, versions, applicability and founder approval.

## Resume protocol

1. On `continue`, read the resume protocol, status ledger, outstanding decisions and selected task in this file. Search by task ID for its dependencies and applicable execution contracts. Check Git status and the current commit, and load any governing root and scoped instructions that exist. Inspect the completed-task evidence index through the status ledger below. Verify completed deliverables still exist and read the evidence and outputs needed for the next task's dependency chain. Treat material drift as a recorded decision or follow-up, and preserve completed evidence.
2. Select the lowest-numbered Pending task whose dependencies are Complete and whose blocking decisions are resolved. An unfinished In progress task takes precedence if its dependencies are still valid. Blocked tasks stay in the ledger with a reason. A later `continue` may pick the next independent ready task. If none are ready, report the specific blocker. Each ID below is one execution unit, with locally ordered subtasks that can be resumed at their individual checkpoints.
3. Run the selected task for a standalone `continue`, unless the user explicitly authorizes a batch. In batch mode finish eligible tasks in dependency order, verify each outcome, correct affected prerequisite issues before proceeding and record blocked items. Models and reasoning efforts are recommendations for future work.
4. Verify every acceptance criterion against actual evidence. Create or update `docs/engineering/evidence/WF-NN.md` for the selected task with baseline commit, source versions, exact deliverable paths, findings, decisions, subtask progress, commands and observed results, unexecuted checks with reasons, and handoff notes. Use a provisional evidence location until WF-04 selects paths, then record the resolved location in this ledger. Save full findings in the task's domain artifacts and link them from the evidence note.
5. Update the status row with evidence and remaining decisions. Mark Complete after checking its applicable acceptance criteria. At the end of the authorized task or batch, report deliverables, observed checks, open issues and the recommended model and effort for any remaining task.

### Status ledger

| Task | Work item | Status | Evidence / handoff |
| --- | --- | --- | --- |
| WF-01 | Repository baseline | Complete | [Evidence](docs/engineering/evidence/WF-01.md) |
| WF-02 | Product and instruction baseline | Complete | [Evidence](docs/engineering/evidence/WF-02.md) |
| WF-03 | Full source intake | Complete | [Evidence](docs/engineering/evidence/WF-03.md) |
| WF-04 | Documentation audit and placement | Complete | [Evidence](docs/engineering/evidence/WF-04.md) |
| WF-05 | Research coverage and evidence protocol | Complete | [Evidence](docs/engineering/evidence/WF-05.md) |
| WF-06 | Desktop and UX research | Complete | [Evidence](docs/engineering/evidence/WF-06.md) |
| WF-07 | Human-AI and agent research | Complete | [Evidence](docs/engineering/evidence/WF-07.md) |
| WF-08 | Hermes and major framework contracts | Complete | [Evidence](docs/engineering/evidence/WF-08.md) |
| WF-09 | OpenShell and NemoClaw | Complete | [Evidence](docs/engineering/evidence/WF-09.md) |
| WF-10 | Memory research | Complete | [Evidence](docs/engineering/evidence/WF-10.md) |
| WF-11 | Workflow research | Complete | [Evidence](docs/engineering/evidence/WF-11.md) |
| WF-12 | Connector research | Complete | [Evidence](docs/engineering/evidence/WF-12.md) |
| WF-13 | Artifact and skill-system research | Complete | [Evidence](docs/engineering/evidence/WF-13.md) |
| WF-14 | Architecture and data research | Complete | [Evidence](docs/engineering/evidence/WF-14.md) |
| WF-15 | Security and privacy research | Complete | [Evidence](docs/engineering/evidence/WF-15.md) |
| WF-16 | Reliability, performance and operations research | Complete | [Evidence](docs/engineering/evidence/WF-16.md) |
| WF-17 | Distribution and maintenance research | Complete | [Evidence](docs/engineering/evidence/WF-17.md) |
| WF-18 | Development methodology research | Complete | [Evidence](docs/engineering/evidence/WF-18.md) |
| WF-19 | Reference library | Complete | [Evidence](docs/engineering/evidence/WF-19.md) |
| WF-20 | Research synthesis | Complete | [Evidence](docs/engineering/evidence/WF-20.md) |
| WF-21 | Knowledge schema and index | Complete | [Evidence](docs/engineering/evidence/WF-21.md) |
| WF-22 | Desktop and interaction requirements | Complete | [Evidence](docs/engineering/evidence/WF-22.md) |
| WF-23 | Agent, runtime and security requirements | Complete | [Evidence](docs/engineering/evidence/WF-23.md) |
| WF-24 | Memory, workflows and data requirements | Complete | [Evidence](docs/engineering/evidence/WF-24.md) |
| WF-25 | Connectors, artifacts and skills requirements | Complete | [Evidence](docs/engineering/evidence/WF-25.md) |
| WF-26 | Performance, delivery and verification requirements | Complete | [Evidence](docs/engineering/evidence/WF-26.md) |
| WF-27 | Decision-authority framework | Complete | [Evidence](docs/engineering/evidence/WF-27.md) |
| WF-28 | Development procedure and process tiers | Complete | [Evidence](docs/engineering/evidence/WF-28.md) |
| WF-29 | Methodology gates and operational procedures | Complete | [Evidence](docs/engineering/evidence/WF-29.md) |
| WF-30 | Existing skills and client discovery | Complete | [Evidence](docs/engineering/evidence/WF-30.md) |
| WF-31 | Discovery, research, knowledge and documentation skills | Complete | [Evidence](docs/engineering/evidence/WF-31.md) |
| WF-32 | Desktop, accessibility and Human-AI skills | Complete | [Evidence](docs/engineering/evidence/WF-32.md) |
| WF-33 | Architecture, runtime and security skills | Complete | [Evidence](docs/engineering/evidence/WF-33.md) |
| WF-34 | Memory, workflows, reliability and performance skills | Complete | [Evidence](docs/engineering/evidence/WF-34.md) |
| WF-35 | Connector, artifact and skill security skills | Complete | [Evidence](docs/engineering/evidence/WF-35.md) |
| WF-36 | Test, evaluation, regression and release skills | Complete | [Evidence](docs/engineering/evidence/WF-36.md) |
| WF-37 | Automatic Change-Impact Analysis | Complete | [Evidence](docs/engineering/evidence/WF-37.md) |
| WF-38 | Skill registry and end-to-end traceability | Complete | [Evidence](docs/engineering/evidence/WF-38.md) |
| WF-39 | Root AGENTS.md | Complete | [Evidence](docs/engineering/evidence/WF-39.md) |
| WF-40 | Deterministic structural verification | Complete | [Evidence](docs/engineering/evidence/WF-40.md) |
| WF-41 | Desktop and routine-change dry runs | Complete | [Evidence](docs/engineering/evidence/WF-41.md) |
| WF-42 | Subsystem dry runs | Complete | [Evidence](docs/engineering/evidence/WF-42.md) |
| WF-43 | Invocation and client-discovery verification | Complete | [Evidence](docs/engineering/evidence/WF-43.md) |
| WF-44 | Comprehensive verification and completion report | Complete | [Evidence](docs/engineering/evidence/WF-44.md) |

### Outstanding decisions

| ID | Question and evidence needed | Resolve or surface in | State |
| --- | --- | --- | --- |
| DEC-01 | Confirm the historical dated TAD and the Windows startup default where PRD §15 flags a conflict. Use clone PRD and architecture unless a recorded decision supersedes them. | WF-02, WF-04, WF-27 | Open · founder resolution |
| DEC-02 | Choose supporting document and research paths and preserve authoritative product/technical files. | WF-04 | Resolved · [audit](docs/engineering/DOCUMENTATION-AUDIT.md) |
| DEC-03 | Qualify Codex repo discovery. Adoption and distribution on other coding clients need a separate compatibility decision. | WF-30, WF-39, WF-43 | Open beyond Codex |
| DEC-04 | Qualify runtime, provider, sandbox and connector pins for adoption. Research tags and compiled dependency pins are recorded separately. | WF-01, WF-08–09, WF-12, WF-27 | Open · adoption |
| DEC-05 | Decide scope, UX, architecture, dependency, permissions, retention, costs and consequential verification changes. Candidate requirements retain pending approval and evidence. | WF-21–27, WF-37–38 | Open · individual policy choices |
| DEC-06 | Qualify actual product integration, desktop accessibility/performance and release recovery on selected hardware and clients. Local governance checks are separate. | WF-29, WF-40–44 | Open · product verification |
| DEC-07 | Preserve H unchanged. Retain M fingerprint, attachment pointer and section trace. | WF-03–05 | Resolved · [intake](docs/engineering/evidence/WF-03.md) |

## Shared execution contracts

**Documentation and paths.** WF-04 established owners for `docs/research/{original,extended,synthesis,sources,research-prompts}/`, `docs/engineering/`, `docs/engineering-knowledge/`, repository skills under `.agents/skills/`, and root `AGENTS.md`. See the [documentation audit](docs/engineering/DOCUMENTATION-AUDIT.md). Research and evidence paths were first used provisionally on collision-free paths and subsequently confirmed by the audit.

**Research contract (WF-05–20).** Each independent pass records searches, source choices, separate lines of inquiry, negative findings, and remaining gaps. For each important finding, record a stable finding/source ID, title and publisher, primary URL/DOI/spec ID, publication date and relevant version, date verified, precise section or code location, evidence summary, project applicability and limits, and class (mandatory standard, platform convention, research finding, recommended practice or optional improvement). Use repo-pinned versions and explicitly label hypotheses, stale or contradicted claims, and unknowns. Use issues, discussions, advisories, vulnerability databases, postmortems, failures, upstream tests, mature desktop/AI projects, books and handbooks, OS guides, papers, benchmark datasets, standards, conference material, maintainer designs and accessibility audits for discovery. Corroborate material conclusions with authoritative primary evidence. Track small baseline behaviors and edge cases. Preserve reuse/search prompts, queries, criteria and coverage. H's citations, proposed requirements and code-agent output are leads. Document limits on coverage, applicability and evidence.

**Knowledge contract (WF-21–26, WF-38).** Store applicable behavior, reason, scope/exclusions, domain/subsystem, stable ID and title, affected platform/version, triggers and dependencies, failures/edge cases, expected outcomes, acceptance and verification, priority/risk, source/finding IDs, implementation status, code and existing/proposed test paths, authority, approval, and last review. Cover invariants, behaviors, feature/platform conditions, architecture, security/privacy, reliability/performance, tests, known gaps and authoritative exceptions. Use `IMPLEMENTED`, `PARTIAL`, `MISSING`, `PLANNED`, `UNKNOWN`, `NOT_APPLICABLE` and `CONTRADICTION` for implementation only. Separate approval and mandatory status from implementation. Preserve existing IDs and classify authority as mandatory baseline, platform-conditional, feature-dependent, agentic-system, optional improvement, or founder decision required. Maintain discoverability by domain/subsystem/applicability. For permanent updates, deduplicate, verify, connect triggers and skills/tests, keep provenance and approval separate, preserve history and decisions, and keep approval-dependent additions proposed. Agents maintain the corpus as part of work.

**Skill contract (WF-30–38).** Use the supported coding-client format. For every reused, extended or new skill map name/purpose, activation and exclusion triggers, required inputs, precise doc/knowledge/source paths, procedure, related skills, output, verification, safe autonomy, approval and failure/uncertainty handling. Preserve useful behaviors and record conflicts. Keep engineering skills separate from product-facing skills. Each capability must have an operational procedure and a route from change-impact analysis where applicable. Use an acyclic dispatch graph and validate real discovery instead of assuming a directory convention is sufficient.

**Verification contract (WF-40–44).** Exercise realistic dry runs with no application changes. For each scenario log initial conditions, expected and observed root/scoped instructions and methodology, offer/invocation behavior, retrieved requirements, relevant skill choices and excluded skills, safeguards, approvals and non-goals, research triggers, knowledge write/read when applicable, and absence of unauthorized implementation. Record what is deterministic, cooperative agent behavior, or human review. Pass results require an observed check. Log skipped checks and reasons. Use existing lightweight tools where practical. Current Windows CI invokes `cargo fmt --all -- --check`, `cargo clippy --locked --all-targets -- -D warnings`, `cargo test --locked` and `cargo build --locked` from `apps/wayfinder/desktop`. Verify current commands during WF-01. Iron Web uses a separate runbook and isolated test state. Neither build is assumed necessary for every documentation task.

**Execution boundaries.** Limit work to the requested governance system. Preserve existing working-tree changes, approved PRD/TAD decisions and authoritative docs. No unrelated app features, app rewrites, architecture redesign, destructive operations, unnecessary installs, invented results, unauthorized approval or automatic adoption, external deployment or publication. Escalate consequential decisions with independent work left available on a later `continue`. When higher-priority or current instructions constrain a future step, document the deviation and its impact.

## Phase 1 — Repository and research intake

### WF-01 — Establish the implementation baseline

- **Objective** — Establish what the checkout runs, which versions it pins, and how contributors verify it.
- **Dependencies** — None.
- **Model** — GPT-6.2 Astra · Max.
- **Inputs** — Live checkout, Git metadata, tracked layout, manifests, locks, entry points, tests, build scripts and CI configs.
- **Subtasks** — (a) Record baseline commit, worktree, tracked paths and meaningful generated exclusions. (b) Map desktop, Iron Web, memory, workflows, connections, artifacts, agents, skills and runtime integrations to actual paths and entry points. (c) Inventory dependencies and versions, test tools, development commands, CI/CD and release procedures. Identify absent, unpinned or separately runnable components with evidence.
- **Deliverables** — Repository/component/stack inventory and command matrix in the WF-01 evidence note.
- **Accept and verify** — Every M §2 technical area has an evidence pointer or an explicit absence/unknown. Cross-check claimed implementations against source and claims about CI against workflow jobs, without running unrelated builds.

### WF-02 — Inventory documentation, decisions and agent instructions

- **Objective** — Identify which sources govern the product, implementation and coding-agent workflow.
- **Dependencies** — WF-01.
- **Model** — GPT-6.2 Astra · Max.
- **Inputs** — WF-01, PRD, architecture/TAD material, ADR or decision register, design/database/roadmap docs, in-scope legacy docs and agent configs.
- **Subtasks** — (a) Map present and planned specs, research, development conventions and release documentation. (b) Identify instructions, skill drafts/triggers, configuration and Spec Kit or analogous tools. (c) Classify facts as implemented, officially planned, discussed/unapproved, research-recommended or unknown, with evidence and inconsistencies.
- **Deliverables** — Document and decision provenance table plus agent/tool inventory in the WF-02 evidence note.
- **Accept and verify** — Compare decision evidence with live source. Record material contradictions and founder-owned issues. Distinguish parent-workspace materials from files governing the actual clone.

### WF-03 — Read and reconcile the full supplied inputs

- **Objective** — Create a traceable baseline for every supplied evidence claim and requested outcome.
- **Dependencies** — WF-01, WF-02.
- **Model** — GPT-6.2 Astra · Max.
- **Inputs** — M §§1–15, H L1–1799, both fingerprints, WF-01–02.
- **Subtasks** — (a) Read H end to end, including tables, examples, structure, requirements, methodology, skill proposals, embedded prompts and citation library. (b) Extract original IDs, unnumbered obligations, rollout assumptions, material claims and source leads with line references. (c) Compare both inputs with the repository baselines and separate proposals from decisions. Record missing or inaccessible input explicitly.
- **Deliverables** — H claim and ID inventory, M obligations trace, contradiction and evidence queues in the WF-03 evidence note or linked intake files.
- **Accept and verify** — Account for all H sections and the 40 numbered rows, reconcile the M section inventory with this ledger, and log missing originals or mismatched fingerprints before claiming coverage.

### WF-04 — Audit documentation and settle supporting paths

- **Objective** — Decide where supporting material belongs and surface duplication and conflicts.
- **Dependencies** — WF-02, WF-03.
- **Model** — GPT-6.2 Astra · Ultra.
- **Inputs** — H proposed layout, M §6 and §11, WF-02–03, roadmap and confirmed specification tooling.
- **Subtasks** — (a) Audit all existing and planned docs across product, TAD/ADRs, requirements, tests, security, research, agent instructions, workflows and releases. (b) Classify proposed artifacts as sufficient, incomplete, planned, distributed, duplicated, necessary-and-missing, unnecessary or conflicting. (c) Map exact paths, owner, coverage, overlap/conflicts, gaps, recommendation/rationale and approvals. Select locations for new support docs and report findings before proposing authoritative restructuring.
- **Deliverables** — `docs/engineering/DOCUMENTATION-AUDIT.md` and a resolved path/ownership map in this ledger.
- **Accept and verify** — Spot-check classifications against originals, keep product and technical authority distinct, and avoid duplicate PRD/TAD files. Record unresolved founder decisions and leave authoritative moves/replacements gated.

## Phase 2 — Independent research and reference library

### WF-05 — Freeze the original and establish coverage and methods

- **Objective** — Preserve the source and define how independent research will improve its coverage.
- **Dependencies** — WF-03, WF-04.
- **Model** — GPT-6.2 Astra · Max.
- **Inputs** — H and M §3 and §9, intake and audit, actual version map.
- **Subtasks** — (a) Preserve H unchanged and record source path, SHA-256 and reading boundaries. (b) Grade each H topic sufficient, shallow or missing, with independent checks, architecture-dependent claims and adjacent domains. (c) Queue all WF-06–18 domains, separate product engineering from methodology, and save version-aware prompts, source selection, source IDs and independent search strategies.
- **Deliverables** — `docs/research/original/deep-research-report.md`, `docs/research/coverage-matrix.md`, reusable prompts and strategies in `docs/research/research-prompts/`.
- **Accept and verify** — Original SHA-256 matches H. Every H section and M research direction maps to a research pass or an explained limitation. Identify unresolved citation tokens and downstream verification requirements.

### WF-06 — Desktop platform, human-computer interaction and accessibility

- **Objective** — Discover reliable desktop and interaction obligations conditional on the actual platform.
- **Dependencies** — WF-05.
- **Model** — GPT-6.2 Astra · Max.
- **Inputs** — WF-01 platform/framework pins, H desktop/assistant sections, OS and accessibility leads in WF-05.
- **Subtasks** — (a) Investigate lifecycle, activation/instances/windows, focus, fullscreen, monitors/scaling, shortcuts/menus, system settings, notifications, startup/quit/sleep/resume and installation conventions. (b) Research keyboard accessibility, navigation, clipboard, selection, contextual actions, undo, drag-and-drop, localization, layouts, personalization and loading/empty/error states. (c) Separate Win32/egui behavior from conditional macOS/Linux, Tauri/Electron and web ARIA concerns.
- **Deliverables** — `docs/research/extended/desktop-and-ux.md` and its coverage/source entries.
- **Accept and verify** — Trace each claimed convention to the applicable platform/toolkit and give concrete lifecycle, input and accessibility test scenarios, including conditional applicability.

### WF-07 — Human-AI interaction, orchestration and evaluation

- **Objective** — Identify user-control, agent behavior and evaluation requirements from independent evidence.
- **Dependencies** — WF-05.
- **Model** — GPT-6.2 Astra · Max.
- **Inputs** — H assistant/tool sections, WF-01 integration map, human-AI research and agent evaluation leads.
- **Subtasks** — (a) Study expectation setting, feedback, uncertainty, transparency, supervision, approvals, interruption, cancel, correction/regeneration, partial results, recovery and trust. (b) Compare agent lifecycle, context, streaming, tools/structured outputs, delegation, concurrency, provider failure, limits and permission/injection handling. (c) Identify measurable AI/agent evaluation cases and mature application design examples.
- **Deliverables** — `docs/research/extended/human-ai-and-orchestration.md` and evidence entries.
- **Accept and verify** — Ground behavior in research and observed product boundaries, with explicit failure/evaluation cases and uncertainty per capability.

### WF-08 — Hermes Agent and major framework integration contracts

- **Objective** — Identify the contracts, limitations and ownership boundaries of Hermes and the actual framework stack.
- **Dependencies** — WF-05.
- **Model** — GPT-6.2 Astra · Max.
- **Inputs** — WF-01 pins and integration evidence, WF-05 version questions, H L21–51 and Hermes research leads.
- **Subtasks** — (a) Verify Hermes identity, actual pins/adoption status and relevant other major stack contracts. (b) Inspect upstream source, releases, issues, tests, advisories and integration failures for lifecycle, tools, model routing, sessions, callbacks/events and persistence. (c) Record responsibilities, compatibility limits and Wayfinder obligations.
- **Deliverables** — `docs/research/extended/hermes-and-framework-contracts.md` and version/responsibility matrix.
- **Accept and verify** — Every material upstream assertion has a pinned source or an uncertainty label. Distinguish integration plans from working code. Flag incompatible versions and duplicate responsibility.

### WF-09 — OpenShell and NemoClaw runtime boundaries

- **Objective** — Determine which sandbox and lifecycle obligations upstream can fulfill and which Wayfinder retains.
- **Dependencies** — WF-05.
- **Model** — GPT-6.2 Astra · Max.
- **Inputs** — WF-01 runtime evidence, H L21–51 and sandbox research, WF-05 disputed upstream claims.
- **Subtasks** — (a) Verify OpenShell/NemoClaw identities, versions, Agent Configs and Hermes support. Inspect current and relevant pinned documentation, repos and issues. (b) Map lifecycle, Windows/WSL/hosted assumptions, network/filesystem/process policy, isolation, credentials, audit and inference routing. (c) Document responsibilities and failure modes, including policy enforcement, outage and recovery, and identify founder-owned adoption questions.
- **Deliverables** — `docs/research/extended/openshell-and-nemoclaw.md`, upstream-versus-Wayfinder boundary matrix.
- **Accept and verify** — Cite exact boundary guarantees and limitations by version. Identify what is observed in Wayfinder and what needs runtime evidence. Research policy defensively without creating exploit or sandbox-escape workflows.

### WF-10 — Memory integrity and evaluation

- **Objective** — Identify memory obligations and measure how failures could affect users and agents.
- **Dependencies** — WF-05.
- **Model** — GPT-6.2 Astra · Max.
- **Inputs** — Iron Web source/runbook/benchmarks, H memory table, LongMemEval, MemGPT, Generative Agents and poisoning benchmark leads.
- **Subtasks** — (a) Map storage/retrieval/persistence, provenance, scope, time, contradictions, retention/deletion/privacy, indexing and context selection. (b) Check evaluation datasets, abstention, poisoning defenses and claim validity, including H's MemoryDojo identifier. (c) Distinguish standalone memory-engine behavior from assistant integration and propose verifiable cases.
- **Deliverables** — `docs/research/extended/memory.md` and evaluation/evidence map.
- **Accept and verify** — Trace original MEM IDs and independently found gaps to versioned sources and scoped benchmarks. Distinguish proposals from results and cite any unverified benchmark leads.

### WF-11 — Durable workflows and background execution

- **Objective** — Derive background-execution obligations from scheduling, retry and recovery semantics.
- **Dependencies** — WF-05.
- **Model** — GPT-6.2 Astra · Max.
- **Inputs** — H workflow section, automation/data specs, actual integration map, durable execution literature and production failures.
- **Subtasks** — (a) Probe scheduling, queues, state transitions, limits/timeouts, cancellation, concurrency and time zones. (b) Compare retries/idempotency, duplicate or ambiguous execution, versioning, crash recovery and compensation. (c) Design reasoning examples for resource limits and external effects.
- **Deliverables** — `docs/research/extended/workflows.md` and a failure/state example matrix.
- **Accept and verify** — Each go/no-go invariant has a primary source and a reproducible verification concept, including retry after lost acknowledgment and DST behavior where applicable.

### WF-12 — Connectors, OAuth and MCP

- **Objective** — Establish applicable identity, credential, permission and external-action requirements.
- **Dependencies** — WF-05.
- **Model** — GPT-6.2 Astra · Max.
- **Inputs** — H connectors section, repo connection plans, relevant IETF RFCs and actual/current MCP contract sources.
- **Subtasks** — (a) Verify native OAuth and current versus pinned MCP versions, draft status and applicability. (b) Research credentials, token lifecycle, consent/scopes, account isolation, revocation, API failures/rate limits, compatibility and external side effects. (c) Record provider boundaries and security/negative test cases without live account changes.
- **Deliverables** — `docs/research/extended/connections.md` and compatibility matrix.
- **Accept and verify** — Cite applicable normative clauses, distinguish approved connector design from proposals and log contradictions about draft or protocol status.

### WF-13 — Artifact and product skill systems

- **Objective** — Identify file and skill-system safety requirements and their boundaries.
- **Dependencies** — WF-05.
- **Model** — GPT-6.2 Astra · Max.
- **Inputs** — H skills/artifacts, product specs, relevant formats and platform/APIs, package and permission references.
- **Subtasks** — (a) Investigate formats, parser safety, invalid/large files, previews/render/edit, autosave, history/export, locking/temp files, external modifications and interrupted writes. (b) Research product skill provenance, instruction isolation, permissions, compatibility, supply-chain risk and update lifecycle. (c) Identify boundaries between application artifacts, external artifacts and internal developer skills.
- **Deliverables** — `docs/research/extended/artifacts-and-product-skills.md` and defensive test scenarios.
- **Accept and verify** — Proposed file-safety and skill controls cite primary evidence, cover failure paths, and carry an explicit applicability or deferred decision.

### WF-14 — Architecture and data engineering

- **Objective** — Identify architecture, consistency and data integrity requirements by boundary.
- **Dependencies** — WF-05.
- **Model** — GPT-6.2 Astra · Max.
- **Inputs** — Repo architecture/data/design evidence, H requirements and architecture rules, standards and patterns.
- **Subtasks** — (a) Research modularity, contracts, architectural boundaries and state/data ownership. (b) Cover transactions/consistency, schema evolution/migrations, caching/indexing, integrity, backup/restore and backward compatibility. (c) Evaluate risks against implemented and planned architecture and identify upstream/Wayfinder obligations.
- **Deliverables** — `docs/research/extended/architecture-and-data.md` with architecture-dependent findings and migration/recovery verification ideas.
- **Accept and verify** — Map assertions to actual or proposed boundaries with sources, version constraints and explicit pending decisions.

### WF-15 — Defensive security, privacy and supply chain

- **Objective** — Identify defensive controls, privacy obligations and supply-chain requirements.
- **Dependencies** — WF-05.
- **Model** — GPT-6.2 Astra · Max.
- **Inputs** — H security/architecture and logging sections, repo boundaries, NIST SSDF/AI RMF, OWASP ASVS and LLM/agentic guidance, advisories and SLSA.
- **Subtasks** — (a) Research threat models, safe defaults, identities/authorization, least privilege, secrets, sandbox/host boundaries, hostile content and exfiltration defenses. (b) Study dependency supply chain, provenance, privacy/retention, redacted audit/telemetry and mitigation requirements. (c) Record standard versus voluntary guidance and defensive verification for failure, abuse and uncertainty.
- **Deliverables** — `docs/research/extended/security-and-privacy.md` and control/evidence mapping.
- **Accept and verify** — Cross-check normative status, versions and applicability. Record ownership and approval needs for policy changes. Use defensive analysis and tests without exploit development or offensive automation.

### WF-16 — Reliability, performance and operations

- **Objective** — Turn failure and resource risks into observable reliability and performance criteria.
- **Dependencies** — WF-05.
- **Model** — GPT-6.2 Astra · Max.
- **Inputs** — H reliability/logging sections and prompts, current stack/test infrastructure, postmortems, OpenTelemetry and profiling sources.
- **Subtasks** — (a) Discover resource exhaustion, race/deadlock/leak, network/disk failure, degradation, containment, crash and incident scenarios. (b) Research observability, redaction, profiling, startup, event responsiveness, rendering, CPU/GPU/memory and background workload budgets. (c) Include large conversations/datasets and propose measurable thresholds with authority status.
- **Deliverables** — `docs/research/extended/reliability-and-performance.md` and measurement/failure matrix.
- **Accept and verify** — Distinguish measured from proposed budgets. Record platform constraints and verifiable regression metrics or explicit gaps.

### WF-17 — Distribution and maintenance

- **Objective** — Establish installation, update, signing, rollback and maintenance obligations by platform.
- **Dependencies** — WF-05.
- **Model** — GPT-6.2 Astra · Max.
- **Inputs** — Desktop build/release baseline, H release/design prompts, official OS signing/distribution and supply-chain sources.
- **Subtasks** — (a) Research install/uninstall, package compatibility, upgrades/downgrades and data across versions. (b) Cover signing, update verification, release channels, rollback, dependency maintenance, licensing and provenance. (c) Separate current shortcut/local build from future distribution and other platforms.
- **Deliverables** — `docs/research/extended/distribution-and-maintenance.md` and release test cases.
- **Accept and verify** — Cite platform-specific obligations and identify prerequisites for each distribution path. Keep deployment/release as proposals pending authorization.

### WF-18 — Two-founder AI-assisted engineering methodology

- **Objective** — Find proportionate, evidence-backed practices for a two-founder AI-assisted team.
- **Dependencies** — WF-05.
- **Model** — GPT-6.2 Astra · Max.
- **Inputs** — H L450–923 and methodology prompts, local lifecycle/CI/docs, AI-assisted engineering research and official client sources.
- **Subtasks** — (a) Compare spec-driven development, ADRs, vertical slices, TDD, code review, CI/CD, regression and technical debt. (b) Study small-team decision ownership, AI collaboration and evaluation, documentation upkeep, safeguards and verifiable gates. (c) Verify candidate client instruction and skill contracts so later tooling choices are grounded.
- **Deliverables** — `docs/research/extended/development-methodology.md` and workflow/authority trade-off matrix.
- **Accept and verify** — Compare multiple independent primary lines of evidence. Identify actual project fit, proportionate process tiers, enforcement limits and unsolved questions.


### WF-19 — Curate the research reference library

- **Objective** — Build a source index agents can use without loading the entire research corpus.
- **Dependencies** — WF-06, WF-07, WF-08, WF-09, WF-10, WF-11, WF-12, WF-13, WF-14, WF-15, WF-16, WF-17, WF-18.
- **Model** — GPT-6.2 Astra · Max.
- **Inputs** — H L1747–1799, M §9, coverage and source records from the independent passes.
- **Subtasks** — (a) Seed and verify references for Hermes, OpenShell/NemoClaw, OS/frameworks, NIST SSDF and AI RMF, OWASP ASVS and LLM/agentic guidance, WCAG/WAI-ARIA, human-AI research, LongMemEval/MemGPT/Generative Agents and memory security, IETF/MCP, distributed/durable execution, SLSA, OpenTelemetry, ADRs and AI engineering. (b) Add newly discovered references with stable IDs, title/author, link/DOI, version/publication/verification dates, relevant sections, authority/quality, summary, domains and when to consult. (c) Add short actionable notes, reserve fields for requirement/skill joins and preserve full sources locally only when legally permitted and useful.
- **Deliverables** — `docs/research/README.md`, categorized `docs/research/sources/` index and targeted notes.
- **Accept and verify** — Every source family is represented by verified primary evidence or a recorded and justified gap. Check stable unique IDs, link precision, duplicates, evidence quality, recency and ability to load only relevant entries. WF-38 fills the reverse joins.

### WF-20 — Synthesize findings, corrections and coverage

- **Objective** — Reconcile supplied and independent findings and prepare their translation into requirements.
- **Dependencies** — WF-19.
- **Model** — GPT-6.2 Astra · Max.
- **Inputs** — Original H, coverage matrix, extended reports and verified reference index.
- **Subtasks** — (a) Reconcile original, independently verified, new, corrected, contradictory, repo-specific and unresolved findings. (b) Grade final domain and source coverage, trace all original IDs and significant unnumbered groups, and record uncovered areas. (c) Propose machine-readable requirement mappings and applicability for knowledge tasks, with pending authority and unresolved questions.
- **Deliverables** — `docs/research/synthesis/research-synthesis.md`, completed coverage/gap matrix and finding-to-candidate map.
- **Accept and verify** — All domain evidence is indexed, dispositions have exact references, and unsupported claims stay visibly uncertain. WF-38 closes the mapping to actual produced requirements and verification.

## Phase 3 — Engineering knowledge

### WF-21 — Design the canonical catalogue and verification schema

- **Objective** — Give each requirement a canonical machine-readable home, stable identity and verification path.
- **Dependencies** — WF-04, WF-20.
- **Model** — GPT-6.2 Astra · Ultra.
- **Inputs** — M §4 and §11, H DESK/AI/MEM IDs and examples, audit and synthesis, repository tooling.
- **Subtasks** — (a) Define schema and ownership, index by domain/subsystem/applicability, and conventions for permanent IDs, references and deduplication. (b) Encode the shared knowledge contract, status/authority/approval separation, and testable triggers, verification and exceptions. (c) Define deterministic schema and link checks and incremental knowledge change history.
- **Deliverables** — `docs/engineering-knowledge/README.md`, catalogue and schema, domain conventions, trigger/edge-case/verification/exception structure and `knowledge-changelog.md`.
- **Accept and verify** — A minimal valid entry and invalid examples exercise required fields, enums, unique IDs, referential integrity and approval-status separation with existing tools. Preserve prior IDs and use single-source references.

### WF-22 — Catalogue desktop, UI and Human-AI requirements

- **Objective** — Translate applicable desktop, accessibility and interaction findings into verifiable requirements.
- **Dependencies** — WF-21, WF-06, WF-07.
- **Model** — GPT-6.2 Astra · Ultra.
- **Inputs** — Desktop/UI and Human-AI findings, existing desktop source/tests, H DESK and relevant AI rows.
- **Subtasks** — (a) Convert baseline, feature and platform-conditional desktop/UX/Human-AI obligations and edge cases into canonical entries. (b) Link window/shortcut/theme/focus/accessibility and assistant interaction triggers, code/tests, approval and evidence. (c) Record incomplete or inapplicable behavior and the evidence needed to classify unknowns.
- **Deliverables** — Desktop, accessibility and interaction requirement entries, trigger and verification references.
- **Accept and verify** — Schema-check entries, reconcile all applicable original IDs, and sample requirement retrieval for new windows, keyboard input and assistant interruption. No proposed behavior becomes approved by discovery.

### WF-23 — Catalogue orchestration, upstream runtime and security requirements

- **Objective** — Translate agent and upstream constraints into scoped runtime and defensive security requirements.
- **Dependencies** — WF-21, WF-07, WF-08, WF-09, WF-15.
- **Model** — GPT-6.2 Astra · Ultra.
- **Inputs** — Agent/runtime/security findings, applicable AI IDs, repo and upstream authority evidence.
- **Subtasks** — (a) Convert orchestration and integration boundaries into requirements for tools, streaming, context, providers, limits, delegation and runtime policy. (b) Encode scoped permissions, secrets, isolation, injection defenses, human oversight, privacy/logging and supply-chain controls. (c) Link version gates, trigger relationships, failure tests and authorized exceptions.
- **Deliverables** — Agent, Hermes, OpenShell/NemoClaw, security and privacy entries with provenance, applicability and verification hooks.
- **Accept and verify** — Validate schema and statuses against source. Trace upstream-versus-product obligations and check approval-dependent policy changes remain proposed.

### WF-24 — Catalogue memory, workflow and data architecture requirements

- **Objective** — Capture memory, durable execution and data integrity obligations with concrete checks.
- **Dependencies** — WF-21, WF-10, WF-11, WF-14.
- **Model** — GPT-6.2 Astra · Ultra.
- **Inputs** — WF-10/11/14 evidence, H MEM rows, Iron Web and approved/conditional data plans.
- **Subtasks** — (a) Encode storage/retrieval/retention/provenance/evaluation and integrity obligations. (b) Map workflow timing, retries, concurrency, idempotency, transitions and crash cases to tests. (c) Add architectural boundaries, consistency, schema/migration, backup/restore and compatibility triggers.
- **Deliverables** — Memory, workflows and data/architecture entries, trigger and verification references.
- **Accept and verify** — Account for all original MEM IDs, verify schema and show how a memory change or scheduled operation resolves cross-cutting dependencies.

### WF-25 — Catalogue connectors, artifacts and skill-system requirements

- **Objective** — Capture safe connector, artifact and product-skill behavior with applicable checks.
- **Dependencies** — WF-21, WF-12, WF-13, WF-15.
- **Model** — GPT-6.2 Astra · Ultra.
- **Inputs** — Connector, artifact/skill and security findings, actual integration status and product plans.
- **Subtasks** — (a) Convert OAuth/credential/account/permission, MCP and external-effect contracts into entries with conditioned tests. (b) Cover parsing, persistence, export, history, interrupt and unsafe file cases. (c) Record product skill security, compatibility and supply chain, using shared controls by reference.
- **Deliverables** — Connector, artifact and product-skill entries, trigger and verification references.
- **Accept and verify** — Schema-check entries, trace connector and export changes across reusable controls, and distinguish downstream app skills from engineering automation.

### WF-26 — Catalogue performance, reliability, delivery and quality requirements

- **Objective** — Capture measurable reliability, performance and delivery obligations and their verification routes.
- **Dependencies** — WF-21, WF-16, WF-17, WF-18.
- **Model** — GPT-6.2 Astra · Ultra.
- **Inputs** — Operations/performance, distribution and methodology findings, CI and testing evidence.
- **Subtasks** — (a) Capture performance budgets with authority and measurement, resource and failure constraints, observability, degradation and incident obligations. (b) Add release/install/update/rollback/signing/maintenance and dependency obligations. (c) Link deterministic tests, agent evaluations, static/CI and manual gates with established paths or proposed verification and deduplicate shared controls.
- **Deliverables** — Reliability, performance, operational, delivery and verification entries and associated links.
- **Accept and verify** — Validate the catalogue segment and sample installation/update, perf regressions and release evidence. Separate existing measurements and tests from proposals.

## Phase 4 — Decision authority and development methodology

### WF-27 — Define AI versus founder decision authority

- **Objective** — Give agents routine autonomy while keeping consequential decisions under founder control.
- **Dependencies** — WF-04, WF-18, WF-20, WF-22, WF-23, WF-24, WF-25, WF-26.
- **Model** — GPT-6.2 Astra · Max.
- **Inputs** — M §8, H autonomy rules, independent methodology and risk research, current decision authorities and catalogue classifications.
- **Subtasks** — (a) Define decide/recommend/approve categories, boundaries and exceptions. Cover routine conventions, standard behaviors, edge cases, validation, reversible details, established patterns, error handling, tests/regression, docs, discovery/research/maintenance and directly related fixes. (b) Cover founder approval for scope/direction, UX/architecture/stack, material schema, new dependencies/upgrades, security/permissions/privacy/retention, destructive migrations, breaking APIs, services/costs, irreversible and external actions, and changes to approved product decisions. (c) Specify escalation with options, trade-offs, risk, recommendation and reason, and preserve evidence of decisions and authorized exceptions.
- **Deliverables** — `docs/engineering/AI-AND-FOUNDER-DECISIONS.md` and approval/disposition links for open items.
- **Accept and verify** — Tabletop-check routine, ambiguous, denied and escalation cases. No self-authorization or unnecessary founder decisions. Confirm the authority model preserves existing approval decisions and identifies conflicts transparently.

### WF-28 — Author the development procedure and tiers

- **Objective** — Create the authoritative development workflow and its proportional process tiers.
- **Dependencies** — WF-04, WF-18, WF-21, WF-27.
- **Model** — GPT-6.2 Astra · Max.
- **Inputs** — M §7, H development operating system, independent methodology, audit and authority framework.
- **Subtasks** — (a) Define intake, repo inspection, authoritative doc selection, acceptance and readiness, ambiguity/approval and accepted impact analysis or domain skill selection. (b) Describe specs, technical plans, ADRs and existing Spec Kit use where applicable, small vertical slices, TDD where practical, scope/architecture boundaries, dependencies and debt. (c) Define proportionate small-fix, ordinary-feature and consequential-change tiers for two founders.
- **Deliverables** — Lifecycle, readiness and scope sections of `docs/engineering/DEVELOPMENT-METHODOLOGY.md`.
- **Accept and verify** — Walk one representative request through each tier. Confirm clear starting conditions, source-ordering, deliverables, authorities and suitability for a two-founder team. Require every coding agent to read the authoritative methodology before building, modifying, debugging, refactoring or implementing.

### WF-29 — Complete methodology with review, verification and release gates

- **Objective** — Turn the workflow into review, verification, release, rollback and completion gates.
- **Dependencies** — WF-26, WF-27, WF-28.
- **Model** — GPT-6.2 Astra · Max.
- **Inputs** — WF-28 procedure, current CI and tests, quality/evaluation/release research, M §7 obligations.
- **Subtasks** — (a) Define implementation review, deterministic tests/static/CI/runtime enforcement, debugging, AI evaluations, security and accessibility checks. (b) Define documentation sync, review/integration/release prep, failure response, rollback and Definition of Done by tier. (c) Describe how to record commands, results, risks, skipped checks and approval-held work.
- **Deliverables** — Completed `docs/engineering/DEVELOPMENT-METHODOLOGY.md` and evidence/gate matrix.
- **Accept and verify** — Every M §7 topic has an actionable route and evidence requirement. Validate commands against repo conventions and include the rule against claiming unobserved passes. Keep optional gate additions approval-dependent where applicable.

## Phase 5 — Engineering skills and integration

### WF-30 — Audit existing skills and select supported client paths

- **Objective** — Identify reusable skills, supported loading mechanisms and ownership of each capability.
- **Dependencies** — WF-02, WF-04, WF-18, WF-20, WF-29.
- **Model** — GPT-6.2 Sol · Ultra.
- **Inputs** — M §10, H sample skill and recommended capabilities, `lean-agent-system-builder.md`, existing engineering instructions/scoped formats and current official clients.
- **Subtasks** — (a) Read complete existing skill instructions and classify product-facing versus developer skills. (b) Map strengths, limitations, triggers, conflicts and relationships to the 23 minimum capabilities, H proposals and new evidenced needs. (c) Select reuse/extension/consolidation per capability and identify supported roots, exact paths, discovery mechanisms and planned dependency edges.
- **Deliverables** — Initial `docs/engineering/SKILL-REGISTRY.md` with capability/path decisions and known conflicts, plus resolved skill root in this ledger.
- **Accept and verify** — Account for each required capability with a single primary route, validate client support, preserve useful prior behavior, and prevent competing/incompatible skill claims.

### WF-31 — Discovery, research, knowledge and documentation skills

- **Objective** — Make requirements discovery, source checking, knowledge maintenance and doc sync operational.
- **Dependencies** — WF-19, WF-21, WF-27, WF-30.
- **Model** — GPT-6.2 Sol · Ultra.
- **Inputs** — Skill registry draft, evidence/knowledge contracts, documentation audit and approval framework.
- **Subtasks** — (a) Provide operational requirements discovery and source verification procedures. (b) Provide knowledge-maintenance intake, deduplication, provenance, approval, changelog and trigger registration. (c) Provide documentation synchronization and authority conflict routing, reusing existing supported skills if sufficient.
- **Deliverables** — Supported skill artifacts for capabilities 1, 21, 22 and 23 in M §10 plus registry entries.
- **Accept and verify** — Validate format and required fields, and tabletop-test discovering, verifying and recording a permanent requirement with approval handling and docs linkage.

### WF-32 — Desktop, UX/accessibility and Human-AI skills

- **Objective** — Turn desktop and human-interaction findings into focused developer audits.
- **Dependencies** — WF-22, WF-29, WF-30.
- **Model** — GPT-6.2 Sol · Ultra.
- **Inputs** — Desktop/HCI and Human-AI evidence, knowledge triggers and workflow.
- **Subtasks** — (a) Write or extend desktop lifecycle, UX/accessibility and Human-AI interaction audits. (b) Link actionable platform/interaction triggers, code boundaries, tests, unclear applicability and escalation. (c) Mark exclusions for unrelated changes.
- **Deliverables** — Supported skill artifacts for capabilities 3–5 in M §10 plus registry entries.
- **Accept and verify** — Template and path checks plus tabletop execution for second launch, shortcut focus and cancellation/checkpoint behavior.

### WF-33 — Architecture, security, Hermes and sandbox audit skills

- **Objective** — Make architecture, defensive security and upstream runtime audits operational.
- **Dependencies** — WF-23, WF-24, WF-27, WF-30.
- **Model** — GPT-6.2 Sol · Ultra.
- **Inputs** — Approved design references, runtime and defensive security requirements, authority framework.
- **Subtasks** — (a) Provide architecture-review and security/privacy procedures with boundary and decision steps. (b) Provide Hermes integration and OpenShell/NemoClaw policy audits keyed by verified versions and upstream responsibilities. (c) Include limitations, redaction, safe validation and policy escalation rules.
- **Deliverables** — Supported skill artifacts for capabilities 6–9 in M §10 plus registry entries.
- **Accept and verify** — Validate paths and procedures against versioned evidence and a boundary-change tabletop. Preserve safe tooling and isolate defensive verification.

### WF-34 — Memory, workflow, reliability and performance skills

- **Objective** — Give developers procedures for memory integrity, durable workflows and resource risks.
- **Dependencies** — WF-24, WF-26, WF-29, WF-30.
- **Model** — GPT-6.2 Sol · Ultra.
- **Inputs** — Domain catalogue, memory/workflow research and evaluation, reliability/performance verification.
- **Subtasks** — (a) Provide memory integrity/evaluation and durable workflow reliability audits. (b) Provide concurrency/reliability and resource/performance analysis. (c) Connect failure cases, bench/eval evidence and rollback/escalation paths.
- **Deliverables** — Supported skill artifacts for capabilities 10, 11, 15 and 16 in M §10 plus registry entries.
- **Accept and verify** — Verify trigger coverage with memory scope/deletion, retried effects/concurrency and resource regressions. Distinguish observed measurements and test prerequisites.

### WF-35 — Connector, artifact and skill-system security skills

- **Objective** — Provide operational security checks for connectors, files and product skill systems.
- **Dependencies** — WF-23, WF-25, WF-27, WF-30.
- **Model** — GPT-6.2 Sol · Ultra.
- **Inputs** — Connector, artifact and skill-system catalogue and relevant security sources.
- **Subtasks** — (a) Provide connector authentication, permissions and external-side-effect audit. (b) Provide artifact and file security procedures for import/export, parsing and recovery. (c) Provide product skill security/compatibility audit with trust boundaries and provenance.
- **Deliverables** — Supported skill artifacts for capabilities 12–14 in M §10 plus registry entries.
- **Accept and verify** — Check scope and references, then tabletop-test a connector, export change and unverified product skill. Preserve defensive boundaries and correct approval routing.

### WF-36 — Testing, agent evaluation, regression and release skills

- **Objective** — Make tests, agent evaluation, regression checks and release readiness reproducible.
- **Dependencies** — WF-26, WF-29, WF-30.
- **Model** — GPT-6.2 Sol · Ultra.
- **Inputs** — Local test and CI inventory, evaluation/quality evidence, release methodology and decision authority.
- **Subtasks** — (a) Provide test generation/verification, agent evaluation and regression selection procedures. (b) Provide release readiness evidence and sign-off checks. (c) Link exact available commands with criteria, result capture, gaps and approval boundaries.
- **Deliverables** — Supported skill artifacts for capabilities 17–20 in M §10 plus registry entries.
- **Accept and verify** — Confirm deterministic and AI evaluation routes, observable pass criteria and no implied authorization to release or deploy. Dry-run test selection for one unrelated fix and one dependency change.

### WF-37 — Implement Automatic Change-Impact Analysis

- **Objective** — Route a requested change to relevant requirements, skills, tests and approval decisions.
- **Dependencies** — WF-22, WF-23, WF-24, WF-25, WF-26, WF-27, WF-29, WF-31, WF-32, WF-33, WF-34, WF-35, WF-36.
- **Model** — GPT-6.2 Sol · Ultra.
- **Inputs** — M §5 (L339–431), completed knowledge and skills, authoritative methodology and decisions.
- **Subtasks** — (a) Encode the exact future offer “Do you want me to run Automatic Change-Impact Analysis for this change to identify additional requirements, edge cases, dependencies, risks and testing obligations?” once per distinct/coherent change before implementation, with material-scope reoffer, direct invocation on explicit request, knowledge-maintenance routing for permanent additions, and mandatory safeguards retained upon decline. (b) Implement all 16 M steps from requested outcome, repo/spec/code inspection, direct/indirect dependencies and new data/permissions/state/effects/concurrency through requirement graph, source/test/gap checks, specialized dispatch, targeted research, verified knowledge update and authority triage. (c) Return the requested change, affected components, IDs, direct/indirect impacts, existing/missing/partial behaviors, work, skills, tests, optional improvements, decisions, new knowledge and risks. Carry authorized obligations into the plan and recheck against the actual diff afterward.
- **Deliverables** — Supported `automatic-change-impact-analysis` skill and trigger/dispatch/report contract, satisfying capability 2.
- **Accept and verify** — Trace every M §5 step and report field. Sample window, connector and memory routing, including exclusions and approvals. Confirm authorized work stays in scope and opt-out preserves normal verification.

### WF-38 — Integrate registry and end-to-end traceability

- **Objective** — Close the evidence chain and make skill dispatch and ownership discoverable.
- **Dependencies** — WF-19, WF-20, WF-22, WF-23, WF-24, WF-25, WF-26, WF-30, WF-31, WF-32, WF-33, WF-34, WF-35, WF-36, WF-37.
- **Model** — GPT-6.2 Sol · Ultra.
- **Inputs** — Final skill and catalogue paths, source/finding IDs, repo implementation/test evidence, synthesis, ownership map.
- **Subtasks** — (a) Finish the exact-path skill registry, activation/relationship/responsibility matrix and no-cycle dispatch map, including reused and extended skills. (b) Close the source → verified finding → requirement → trigger → skill → implementation → verification evidence chain. Backlink source IDs to requirements/skills and synthesis to actual requirement IDs. (c) Document maintenance, exception and history paths and evidence-needed placeholders for unimplemented cases. Confirm justified expansion beyond the minimum where new research warrants it.
- **Deliverables** — Final skill registry, linked synthesis/library/catalogue and synchronization procedures.
- **Accept and verify** — All 23 capabilities have an owner and discoverable path, and all applicable source/finding/requirement/skill links resolve. Sample full chains across desktop, agent runtime and a planned subsystem. No cycles, unstated conflicts or duplicate authority.

## Phase 6 — Agent instruction entry point

### WF-39 — Create and integrate root AGENTS.md

- **Objective** — Give new and delegated agents one mandatory entry point with exact authoritative routes.
- **Dependencies** — WF-04, WF-27, WF-29, WF-30, WF-38.
- **Model** — GPT-6.2 Astra · Max.
- **Inputs** — M §12, actual coder discovery conventions, scope and all resolved governance/knowledge/research paths.
- **Subtasks** — (a) Place M L778 verbatim near the beginning. “MANDATORY: Before performing any task, planning, research, implementation, debugging, refactoring, file modification or other action related to Wayfinder, read and follow the current root AGENTS.md and any applicable scoped agent instructions. Do not proceed with repository modifications until the relevant instructions and mandatory supporting documents have been loaded.” Include delegates and new sessions. (b) Document engineering objectives and initial inspection, path/contents/purpose/mandatory-use/exclusions/subsequent action for every route, including product/tech indexes, methodology, decisions, catalogue/knowledge, ACIA, registry and research. Route research, newly discovered knowledge, offers/explicit skill invocation, verification, approvals and document maintenance. (c) Define conflict handling among founder instructions, approved specs/ADRs, TAD, root/scoped instructions, knowledge and research. Validate client precedence/discovery and establish any supported entry-point integration without conflicting duplicates.
- **Deliverables** — Root `AGENTS.md` and any justified supported client routing changes, with exact path index.
- **Accept and verify** — Walk instructions from a clean session and scoped path. Check all routes exist and state when to load and act. Keep progressive disclosure and surface material conflicts for resolution. Research recommendations cannot silently override decisions.

## Phase 7 — Comprehensive verification

### WF-40 — Validate the structure and references deterministically

- **Objective** — Check that all machine-verifiable parts of the system are valid and interconnected.
- **Dependencies** — WF-38, WF-39.
- **Model** — GPT-6.2 Astra · Max.
- **Inputs** — All governance docs, source index, research, catalogue and skill registry, supported local tooling and pinned baseline.
- **Subtasks** — (a) Check paths, doc links/anchors, structured schemas, IDs and enums, code/test reference dispositions, triggers, exact skill routes, source joins and acyclic graphs. (b) Verify original document integrity, authority map, master coverage, repository cleanliness and absence of application changes. (c) Capture reproducible commands, diagnostics and limits, adding lightweight existing-tool validation only where practical and in scope.
- **Deliverables** — Structural verification evidence in `docs/engineering/evidence/WF-40.md` and any explicitly justified validation artifact.
- **Accept and verify** — Every local reference and schema class has a reproducible check or specific documented gap. Findings distinguish mechanically enforced rules, agent cooperation and human review.

### WF-41 — Dry-run desktop and routine changes

- **Objective** — Test instruction routing and decision boundaries on desktop and routine changes.
- **Dependencies** — WF-40.
- **Model** — GPT-6.2 Astra · Max.
- **Inputs** — Verification contract, root/scoped routes, applicable catalogue, skills and approval guidance.
- **Subtasks** — (a) Simulate a new window and a new keyboard shortcut. (b) Simulate a small unrelated bug and a new dependency. (c) Save per-scenario routing, applicability/decisions and expected versus observed results.
- **Deliverables** — Four reproducible dry-run traces and issue list in WF-41 evidence.
- **Accept and verify** — Apply every shared behavioral assertion. Demonstrate normal safeguards and appropriately narrow skill loading for the routine bug, and founder review for the consequential dependency.

### WF-42 — Dry-run subsystem changes

- **Objective** — Test the system on changes that affect high-risk product subsystems.
- **Dependencies** — WF-40.
- **Model** — GPT-6.2 Astra · Max.
- **Inputs** — Connector, memory, workflow, and artifact knowledge and skills, instruction and approval procedures.
- **Subtasks** — (a) Simulate adding a connector and changing memory. (b) Simulate adding a scheduled workflow and changing artifact export. (c) Record triggers, referenced evidence, guards, owner decisions and per-scenario results.
- **Deliverables** — Four reproducible dry-run traces and issue list in WF-42 evidence.
- **Accept and verify** — Apply every shared behavioral assertion, including upstream limits, data/permission/external-effect concerns, relevance and no unauthorized changes.

### WF-43 — Verify invocation paths and actual client discovery

- **Objective** — Verify consent, knowledge persistence, instruction precedence and actual client loading.
- **Dependencies** — WF-30, WF-37, WF-39, WF-40.
- **Model** — GPT-6.2 Astra · Max.
- **Inputs** — Verified client mechanisms, instruction/skill paths, M §5 and §13, isolated scenario inputs.
- **Subtasks** — (a) Test an explicit analysis request, declining an offer, and asking to permanently add a requirement. Include normal opt-in and a material change that triggers a new offer. (b) Check client loading from a fresh session and scoped locations, delegation coverage and conflict precedence. (c) Verify persistent requirement retrieval and approval visibility using disposable or clearly test-only evidence, with no test pollution.
- **Deliverables** — Invocation and client discovery traces, test context, and unverified client/format limitations in WF-43 evidence.
- **Accept and verify** — Cover all offer modes and all shared behavioral assertions. Demonstrate no redundant permission for explicit invocation, safeguards after decline, and future trigger retrieval after knowledge maintenance. Record which actual clients were exercised, what was only inferred, and why.

### WF-44 — Close verification and report delivery

- **Objective** — Verify every requested outcome and save a durable account of results, limitations and maintenance.
- **Dependencies** — WF-40, WF-41, WF-42, WF-43.
- **Model** — GPT-6.2 Astra · Max.
- **Inputs** — All outputs/evidence, M §§1–15, status and decision records, repo change list.
- **Subtasks** — (a) Compare the delivered system to M, reconcile issues and coverage, rerun affected checks after in-scope repairs or record independent follow-up tasks and pending approvals. (b) Report original research analysis, independent research/new domains, corrections/additions, coverage limits, catalogue structure/counts by classification, docs audit, methodology, decision authority and library. (c) Report created/reused/extended skills and their relationships, ACIA behavior, AGENTS routing, exact changed paths, observed and unexecuted checks, contradictions/decisions/risks and maintenance. Include final repository structure and justified deviations.
- **Deliverables** — `docs/engineering/COMPLETION-REPORT.md`, final verification evidence and updated task/decision status.
- **Accept and verify** — Account for every M §15 report item and §13 scenario, link observed evidence and enumerate skipped/unavailable checks. Confirm no application or approved product changes, unresolved approvals are visible, and the end-to-end system can resume from the repository.

## Master prompt coverage index

| Master section and line anchor | Task coverage |
| --- | --- |
| §1 L3–21, interconnected system and founder control | WF-01–44, especially WF-27, WF-38–39, WF-44 |
| §2 L25–58, repository and complete handbook inspection | WF-01–04 |
| §3 L62–232, independent research, evidence and synthesis | WF-05–20, WF-38 |
| §4 L236–335, knowledge repository, fields, classifications and maintenance | WF-21–26, WF-27, WF-31, WF-38 |
| §5 L339–431, exact offer, analysis process and outputs | WF-37, WF-39, WF-41–43 |
| §6 L435–471, documentation and planned structure audit | WF-02, WF-04 |
| §7 L475–518, authoritative methodology | WF-18, WF-28–29 |
| §8 L522–571, decision authority | WF-18, WF-27, WF-38–39 |
| §9 L575–626, research reference library | WF-05–19, WF-38 |
| §10 L630–708, operational skill system and 23 capabilities | WF-30–38, WF-43 |
| §11 L712–762, authoritative ownership and traceability | WF-04, WF-21, WF-38–40 |
| §12 L766–851, root instruction entry point and routing | WF-39–40, WF-43 |
| §13 L855–895, behavioral and deterministic verification | WF-40–44 |
| §14 L899–920, authorization and execution limits | All tasks via shared boundaries, checked in WF-40 and WF-44 |
| §15 L924–966, deliverables and final report | WF-44 |

## Planning validation record

The planning pass used the local checkout and both pinned attachments. The plan check found 44 unique task IDs and Pending status rows, 143 dependency links directed to earlier tasks, and all required task fields and model assignments. The coverage index maps all 15 master-prompt sections. The skill and verification tasks cover all 23 minimum capabilities and 11 required dry-run scenarios. The attached inputs were fingerprinted for the one-task resume procedure. Execution results will be recorded under individual tasks after authorization.
