# Wayfinder development methodology

Every coding agent reads this procedure before building, modifying, debugging, refactoring or implementing. Start from the [root instructions](../../AGENTS.md) and the [decision authority](AI-AND-FOUNDER-DECISIONS.md). Keep code, governance and product decisions traceable through review. Verify observed outcomes at a depth proportional to scope and consequences.

## Intake and readiness

1. Describe what the user wants to observe, affected journeys or code, exclusions and acceptance. Separate the current problem from a proposed implementation detail. Check the current Git root, status, commit, applicable scoped instructions, touched execution paths, manifests/versions, and existing tests. Preserve unrelated changes.
2. Load authoritative sources only as needed. Use the PRD and design for behavior, architecture and database for boundaries, project runbooks and CI for current commands, the catalogue for engineering requirements and the registry for specialist procedures. Use the audit for document ownership. Resolve stale evidence through actual source and recorded authority.
3. For a distinct development change offer Automatic Change-Impact Analysis with the wording in AGENTS.md. If accepted or explicitly requested, run the skill before implementation. If declined, do routine impact, security and regression checks. Reoffer only if scope materially expands. A request to remember a requirement uses knowledge maintenance with its own approval rules.
4. A ready change has a verifiable outcome, known scope/dependencies, relevant sources, representative success and failure cases, and named approval/verification needs. Continue safe within-scope work around a held decision. Ask only when the choice has material consequences or blocks progress.

## Choose a proportionate tier

| Tier | Typical change | Minimum readiness and record | Decision boundary |
| --- | --- | --- | --- |
| Small fix | Restore behavior of one local control, clarify existing docs | Locate entry point and prior behavior. Record observable reproduction and targeted verification. Keep the diff small. | Agent handles reversible changes within scope and established constraints. |
| Ordinary feature | A scoped approved UI subtree or workflow step | Create or refine a short feature spec and technical plan with success, failure, contracts, non-goals and dependencies. Split into observable slices. | Confirm approved behavior and escalate material UX, data or external effects. |
| Consequential change | Storage/IPC, new runtime/provider, permission or release model | Define affected authority, alternatives, migration/compatibility, threat/risk, evidence and rollback. Use an ADR for consequential architectural decisions and obtain the relevant approval. | Founder approves the change and conditions. Investigation and reversible mock checks may precede the decision. |

Feature specs describe behavior and acceptance. Technical plans name ownership, contracts, versioned data changes, verification and recovery. Adopt the existing numbered feature Spec Kit layout only where the roadmap and the requested feature call for it. Confirm whether tooling is installed before invoking it. Keep an accepted ADR concise with context, options, decision, status, consequence and supersession. PRD decisions stay in the PRD register. See the [roadmap](../../documentation-roadmap.md) and [research on process choices](../research/extended/development-methodology.md).

## Implement in observable slices

- Choose a small vertical outcome with a stable entry point, behavior, failure case and demonstrable result. Keep ownership with the existing module and prefer existing helpers and APIs.
- For stateful or regression-prone behavior, use TDD where practical. Reproduce the old failure with a targeted test, implement the smallest change, rerun and add meaningful adjacent coverage. Document any fixture limits or reason a manual or conceptual check was proportionate.
- Protect interfaces, scope, existing supported inputs, recovery, concurrent state and permission checks. Pass untrusted content as data through the trusted boundary. Treat external effects and retries as explicit intents with observed receipts.
- Inspect dependency and format compatibility before proposing a change. Record why an existing facility is insufficient, relevant licenses/advisories, operational effects and rollback. Keep debt with a named owner, impact and revisit trigger in existing task or spec records.

## Review, verification and debugging

| Change surface | Required evidence when applicable | Current route |
| --- | --- | --- |
| Rust desktop | Targeted regression/manual behavior, fmt, lint, test and locked build according to impact. Actual UI and accessibility checks for affected controls. | From `apps/wayfinder/desktop`, current CI uses `cargo fmt --all -- --check`, `cargo clippy --locked --all-targets -- -D warnings`, `cargo test --locked`, `cargo build --locked`. [Workflow](../../.github/workflows/wayfinder.yml). |
| Iron Web | Isolated DB/fixtures for migrations, concurrency, workspace, provenance and cancellation. Keep benchmark metrics and hardware separate from assistant claims. | [Runbook](../../Iron%20Web%201.0/README.md), [tests](../../Iron%20Web%201.0/src/tests.rs), [benchmark record](../../Iron%20Web%201.0/BENCHMARKS.md). |
| Assistant, tools or connectors | Realistic benign mocks with trajectory and final state. Check approval, denial, cancellation, partial results, receipts, scope, retries and source fidelity. Grade repeated trials and record provider and fixture versions. | [Human-AI research](../research/extended/human-ai-and-orchestration.md) and [test/agent evaluation skill](../../.agents/skills/wayfinder-quality-and-release/SKILL.md). |
| Security, privacy and accessibility | Deterministic defensive deny scenarios, scoped data/redaction checks and independent native keyboard/assistive UI tests, where applicable. Describe expected and observed enforcement. | [Decision authority](AI-AND-FOUNDER-DECISIONS.md), [catalogue](../engineering-knowledge/README.md) and [skill registry](SKILL-REGISTRY.md). |
| Governance | Schema, references, policy/approval separation, actual client discovery and dry-run scope. | `python docs/engineering/verify-governance.py` from the clone, using Python and the installed jsonschema and PyYAML validators. |

Review the actual diff against approved scope, types/invariants, backward compatibility, unforeseen callers, resources, secret/authorization paths, tests, recovery and docs. Compare post-change impacts to the initial plan and reoffer expanded analysis if a material change warrants it. For debugging, isolate reproduction, state and time, collect sanitized diagnostics, test one theory at a time, record cause/effect and add a regression when warranted. A build, test, evaluation, accessibility or security check can be reported as passed only when executed and observed. Record skipped checks with specific reasons and next evidence.

## UI/UX development and verification

Apply this section when controls, copy, navigation, tokens, windows, permissions, AI output or backend behavior can change the user experience. Start with the affected user task and surface. Load the approved [design context](../../design.md#design-context-for-implementation), the [component inventory](../design/COMPONENT-INVENTORY.md), effective requirements in the [catalogue](../engineering-knowledge/README.md) and matching [skills](SKILL-REGISTRY.md#uiux-capability-owners). Identify the approved scope, running stack, closest existing component, current states and any unresolved authority before editing.

| Work | Proportionate flow |
| --- | --- |
| Minor visual or copy fix | Capture the reported state, use its existing token or term, then compare the affected and adjacent state at the relevant size or theme. Preserve the documented behavior. |
| Ordinary feature or new component | Use an established pattern and specify the relevant state, input, keyboard and recovery contract. Start with a small representative path and test neighboring uses when changing shared code. |
| New screen, workflow or major interaction | Map the task, entry/return points, scope, effects and state boundaries. Resolve consequential decisions first. Use a prototype or walkthrough, a representative designed failure and a usable vertical slice. |
| Accessibility improvement | Reproduce the affected input or assistive-technology path using supported fixtures. Verify platform semantics, visible focus, system settings and manual operation relevant to the defect. Retest the nearest interaction. |
| Design system change or redesign | Identify approved identity, token owners, affected variants and migration risks. Hold replacement and consequential changes for founder approval. Compare representative surfaces before staging an authorized migration. |

**Definition of Ready.** Identify the user outcome, source decision, realistic fixture, affected runtime and role, applicable states and input paths, open authority and concrete acceptance observations. Include narrow windows, long labels, focus, interruption and error where relevant. Mark impossible states with the applicable contract. Keep code impact and design impact connected.

**Implementation and review.** Reuse the existing role and component where it supports the flow. Record expected focus entry, traversal and return, key actions, effect boundary, acknowledgement, recovery and state continuity as applicable. Take or inspect an incumbent render when technically possible, then exercise the changed surface via its normal entry point. Capture the named state, build, fixture, window dimensions, theme and scale. Compare with matched input and inspect adjacent states where the change shares a role. Exclude private data from visual evidence. When rendering is unavailable, record the reason, substitute evidence, and exact check still pending.

**Evidence.** Deterministic tests verify explicit state/input/contract assertions. Rendered review and heuristic walkthroughs verify observed states and surface likely design issues. Actual keyboard and assistive-technology observations qualify supported interactions, and representative user sessions assess comprehension and success for the tested tasks. Record results and limits for each evidence type used. Automated rule checks and screenshots cover their own sample only.

**Definition of Done for UI/UX.** The approved outcome, affected normal and adverse states and baseline accessibility checks have evidence; focus and user control behave within the approved contract. Review rendered evidence and actual interactions wherever technically possible. Record skipped checks, outcomes, acceptance risks, relevant product or catalogue references, and newly observed gaps. Add a regression check for the specific failure when existing checks would miss it. Keep new durable findings and future triggers in the [knowledge system](../engineering-knowledge/README.md).

## Integration, release and failure response

- Sync changed contracts, runbooks, validated catalogue entries, decisions and source links together. Mark outdated documents with a recorded issue if authority prevents edits. Avoid repeating specs in agent instructions.
- For integration, compare the branch/diff against its base, record targeted results and outstanding decisions, and verify no unintended files were included. A founder can review outcomes asynchronously with exact acceptance evidence. Follow authorized commit, PR and publishing boundaries.
- Prepare a release only in authorized scope. Check the defined product acceptance suite, supported versions, recovery with data, signing/freshness, provenance, notices and approvals. Do not confuse a development EXE with an installed release. Use disposable fixtures for upgrade/rollback rehearsal.
- In failure or uncertain external state, stop new consequential dispatch, preserve reproducible evidence and verify which effects happened. Keep last known-good app/data and independent support paths. Escalate material recovery or irreversible actions. Record incident, owner and corrective check when relevant.

## Definition of Done

A small fix has a scoped diff, evidence tied to the reported defect, and relevant docs synchronized. An ordinary feature adds verified acceptance and failure paths, relevant integration/regression checks and readable user outcomes. A consequential change adds recorded approvals, boundary proof, compatibility and measurable recovery evidence. For each tier report commands and actual outcomes, unverified or skipped items, outstanding decisions and residual risk. Claim readiness only for the scope verified by its evidence.
