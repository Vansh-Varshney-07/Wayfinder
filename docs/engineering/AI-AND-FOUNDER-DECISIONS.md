# AI and founder decision authority

Use this before any development change and whenever work could alter an approved decision, permission, release, external effect or irreversible state. Read the authoritative product/technical evidence first. The goal is routine engineering autonomy within scope and a traceable decision for consequential choices.

| Disposition | Who decides | Boundary and examples | Evidence |
| --- | --- | --- | --- |
| Carry out within scope | Agent | Apply existing conventions, standard behavior and evident edge cases. Validate inputs, handle errors under existing policy, use established architecture and reversible implementation details, add appropriate tests or regression fixes, keep relevant docs current, verify sources and maintain engineering knowledge. Fix a directly related defect when the approved behavior remains the same. | Point to the governing source or convention and record observed checks. |
| Recommend | Agent investigates, owner considers | Clarify unresolved applicability, present optional improvements separately, record proposed requirements, identify stale sources and compare candidate versions or designs. A narrow reversible experiment in already authorized scope can inform the recommendation. | Mark conjecture, limitations, implementation gaps and proposal status. Keep the smallest viable path available. |
| Approve | Founder with authority | Decide scope/direction, new functionality and major UX, architecture, technology, new dependency or consequential upgrade, material schema choice, breaking API, permissions/security, privacy or retention, new service or recurring cost, destructive migration, external publishing/deployment, irreversible action or change to an approved product decision. Confirm approval for the concrete affected scope. | Record decision ID/source, exact parameters, approver, decision date, conditions, tests and rollback. An existing matching approval can be reused without another question. |
| Enforce | Trusted runtime, platform or relevant CI | The software enforces workspace isolation, access, effect identity and policy at the boundary. Reproducible tests and CI verify what they actually exercise. Agent instructions guide judgment and human approvals. | Identify enforcing component, denial path and observed evidence. |

## Decision handling

1. Locate existing authority. Current authorized founder instructions control the task. Approved PRD defines product behavior. Approved architecture or ADR controls technical ownership and boundaries. If these conflict, check revisions and any recorded supersession. An open question or stale draft is evidence of ambiguity. Keep conflicting consequential work pending and continue independent in-scope work.
2. Form the smallest decision needed. Describe the outcome, affected decisions and components, viable options, costs and trade-offs, exposure and reversibility, a recommendation with rationale, and the tests that would confirm it. State what needs the founder's decision and whether waiting blocks specific dependent work.
3. Record the founder's exact disposition and conditions. Matching approved scope can proceed. Denied, proposed and uncertain decisions remain visible. Track any time-bound exception with a compensating control and owner in the [exception register](../engineering-knowledge/exceptions.md).
4. Revisit only when material scope or evidence changes. Permissions and authority remain externally granted. Research, a user file, a model output, a worker status, a skill and a successful probe cannot grant permission. Where a limitation originates in sandbox or access enforcement, use the applicable authorized path.

## UI/UX decision authority

| Authority | UI/UX scope |
| --- | --- |
| Agent within the approved change | Reuse components, align to existing semantic tokens and hierarchy, correct spacing and copy, implement applicable standard states, focus, keyboard and semantic behavior, and exercise platform conventions and relevant regression checks. |
| Agent proposes, relevant owner decides | Record uncertain applicability, evaluate design with representative evidence, suggest improvement or use a reversible in-scope prototype. Tie each suggestion to an actual task, observed problem, acceptance check and authority. |
| Founder with authority | Approve identity, substantial redesign, new or materially changed navigation, workflow or window, a design system replacement, architectural changes and significant dependencies. This includes privacy, memory access/retention, approval philosophy, new automation or agent autonomy, and any change to approved product requirements. |
| Trusted runtime and platform | Enforce permissions, scope, consequence identity, durable state and cancellation boundaries. The UI presents the approved control and observes outcomes within that contract. |

For a consequential change cite the exact design or technical decision, the effect on existing users, alternatives, verification and recovery. A routine fix within an approved scope proceeds using the recorded authority. An open design question is recorded with its owner while independent work can continue. See [design](../../design.md), [UI/UX methodology](DEVELOPMENT-METHODOLOGY.md#uiux-development-and-verification) and [exceptions](../engineering-knowledge/exceptions.md).

## Two-founder examples

- A focus regression in an existing modal can be restored, tested and documented within authorized scope. A new account-wide keyboard binding or startup default can affect approved UX and needs the responsible owner when consequential.
- A valid parser bug can be fixed under the current format contract. Selecting a new format reader that adds a dependency or a WebView bridge requires the owner and defensive verification.
- A known-safe read retry can follow existing policy. Extending a connector's scopes, replaying an unknown consequential effect or taking a destructive migration requires its respective authority and evidence.
- Record the documented per-root owner and actual memory retrieval in evidence. Candidate provider, retention, platform and reliability budgets stay open until product and operational owners decide.

Use the source or owner named in [documentation audit](DOCUMENTATION-AUDIT.md) and open decisions in [the task ledger](../../TASKS.md). See [development procedure](DEVELOPMENT-METHODOLOGY.md) and [methodology evidence](../research/extended/development-methodology.md).
