# Wayfinder agent instructions

**MANDATORY: Before performing any task, planning, research, implementation, debugging, refactoring, file modification or other action related to Wayfinder, read and follow the current root AGENTS.md and any applicable scoped agent instructions. Do not proceed with repository modifications until the relevant instructions and mandatory supporting documents have been loaded.**

This applies to coding agents, delegated agents and new sessions. Work from the Wayfinder Git root. Deliver scoped, usable, tested software that preserves user data, workspace authority, approvals and recovery.

## Start here

- Check the Git root, status and commit. Inspect applicable root/scoped instructions, affected code, dependencies, tests and current behavior. Preserve existing changes.
- Read the methodology and decision authority before building, modifying, debugging, refactoring or implementing. Load the product and technical sections governing the change. Use the task ledger for an active governance checkpoint.
- For each distinct development change or coherent implementation task, ask once before implementation:

  > Do you want me to run Automatic Change-Impact Analysis for this change to identify additional requirements, edge cases, dependencies, risks and testing obligations?

- Run it on acceptance or explicit request. Reoffer on a material scope expansion. On decline apply normal methodology and required security, correctness and verification checks. When asked to permanently remember a requirement, invoke the knowledge-maintenance procedure and register a future trigger. Apply existing approvals within their documented scope.

## Routes

| Exact path | Use when | Action or boundary |
| --- | --- | --- |
| [docs/engineering/DEVELOPMENT-METHODOLOGY.md](docs/engineering/DEVELOPMENT-METHODOLOGY.md) | Before development, debugging and code changes | Establish readiness, tier, scope, plan, checks and review. |
| [docs/engineering/AI-AND-FOUNDER-DECISIONS.md](docs/engineering/AI-AND-FOUNDER-DECISIONS.md) | At development intake and for new consequential choices | Decide routine work, recommend alternatives or hold affected work for approval. |
| [Wayfinder_PRD_v1.0.md](Wayfinder_PRD_v1.0.md) and [design.md](design.md) | Affects product acceptance, behavior or interaction | Read relevant approved decisions and journeys. |
| [ARCHITECTURE.md](ARCHITECTURE.md) and [database.md](database.md) | Touches modules, ownership, data, IPC, security, runtime or persistence | Check technical invariants, applicability, decision status and recoverability. |
| [documentation-roadmap.md](documentation-roadmap.md) and [docs/engineering/DOCUMENTATION-AUDIT.md](docs/engineering/DOCUMENTATION-AUDIT.md) | Locating existing or planned docs and owners | Use the existing owner and spec flow. Check stale or conflicting claims before edits. |
| [README.md](README.md) and [Iron Web 1.0/README.md](Iron%20Web%201.0/README.md) | Running/qualifying the desktop or standalone memory crate | Use the applicable command and isolate memory state. |
| [docs/engineering-knowledge/README.md](docs/engineering-knowledge/README.md) and [docs/engineering-knowledge/catalogue.json](docs/engineering-knowledge/catalogue.json) | A subsystem, dependency or requirement is affected | Retrieve relevant IDs, applicability, tests, authority and related paths. |
| [.agents/skills/automatic-change-impact-analysis/SKILL.md](.agents/skills/automatic-change-impact-analysis/SKILL.md) | Analysis is accepted or explicitly invoked | Report affected obligations, risks, tests and authority before carrying them into work. |
| [docs/engineering/SKILL-REGISTRY.md](docs/engineering/SKILL-REGISTRY.md) | Domain-specific review or permanent knowledge maintenance | Load matched procedures only. Use [knowledge maintenance](.agents/skills/wayfinder-knowledge-maintenance/SKILL.md) to deduplicate, verify and record durable findings. |
| [docs/research/README.md](docs/research/README.md) | Evidence is missing, stale or uncertain | Follow precise primary/versioned sources or research the gap. Update knowledge provenance and joins. |
| [TASKS.md](TASKS.md) and [TASKS-UIUX.md](TASKS-UIUX.md) | Continuing engineering or UI/UX governance | Select authorized tasks, read prior evidence and record observed checks before marking completion. |

## UI/UX changes

For controls, copy, layout, navigation, windows, tokens, accessibility, AI/approval flows or backend changes affecting users, read the [UI/UX methodology](docs/engineering/DEVELOPMENT-METHODOLOGY.md#uiux-development-and-verification), [design context](design.md#design-context-for-implementation), [component inventory](docs/design/COMPONENT-INVENTORY.md) and [UI/UX knowledge](docs/engineering-knowledge/requirements/ui-ux.json). Apply relevant keyboard, focus, state, safety and accessibility baseline checks. Use the [skill routes](docs/engineering/SKILL-REGISTRY.md#uiux-capability-owners) for design/copy, desktop accessibility, AI controls and verification. Inspect the actual rendered and interactive interface when available and record the observed environment and gaps.

Read the [Wayfinder desktop UI/UX guidelines](docs/design/UI-UX-GUIDELINES.md) for a UI/UX request, an agent edit or a discovered manual change. Invoke [guideline maintenance](.agents/skills/wayfinder-ui-ux-guidelines/SKILL.md) at intake and verification. In every turn that changes the Wayfinder interface or its review preview, update the affected guideline and record verification before closing the turn. Record proposals in the review section. Record current behavior after approval and verification in the target runtime. Keep matched evidence where practical and check the guide against current desktop source.

Include UI/UX impact in the existing once-per-change offer. On decline, continue baseline checks. Follow [UI/UX authority](docs/engineering/AI-AND-FOUNDER-DECISIONS.md#uiux-decision-authority) for consequential decisions and approval. Verify uncertain sources through [UI/UX research](docs/research/README.md#uiux-extension). Permanently retain a requested design principle through the existing knowledge-maintenance procedure and connect its future trigger.

For a routine change load only related domain sources and skill procedures in addition to mandatory intake. Use the governance methodology for verification commands and recording results. Update changed requirements, checked evidence and authoritative docs through the appropriate owner.

## Precedence and checks

- Follow current authorized founder instructions and recorded decisions. PRD/design govern agreed product behavior and approved architecture/ADRs govern implementation constraints. Read technical design's status and supersession before relying on a draft. Escalate material contradictions with precise sources and preserve both decisions until resolved.
- At a path use the applicable root and scoped instructions, resolving narrower scope through the coding client's documented order. A scoped instruction may refine local procedure. Changes to an approved product, architecture, security, privacy or authority boundary require the relevant founder. Engineering knowledge points to that authority and research supports proposals.
- Verify through normal entry points with applicable deterministic tests, static checks, manual/AI evaluations and runtime enforcement. Record actual results, uncertainty and unexecuted checks. Avoid external effects, destructive actions or release unless the relevant authority has granted them.
