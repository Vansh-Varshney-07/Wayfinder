# Wayfinder engineering knowledge

Use this catalogue to identify engineering behavior and evidence for a change. The PRD, architecture and confirmed decisions remain their respective authorities. The [product references](product-references.md) connect the 15 PRD nonfunctional IDs to relevant engineering checks.

| Topic | Open when a change touches | Requirements |
| --- | --- | --- |
| Desktop lifecycle, accessibility and human–AI interaction | window, activation, display, keyboard, UI feedback or cancellation | [WF-22](requirements/desktop-and-interaction.json) |
| Orchestration, upstream runtimes and security | worker, inference, policy, data access, credentials or audit | [WF-23](requirements/runtime-and-security.json) |
| Scoped memory, workflows and data | retrieval, deletion, persistence, scheduling and recovery | [WF-24](requirements/memory-workflows-and-data.json) |
| Connectors, artifacts and product skills | OAuth, MCP, files, renderers, exports and skill packages | [WF-25](requirements/connections-and-artifacts.json) |
| Reliability, performance, releases and verification | resource limits, diagnosis, installation, rollout and evidence | [WF-26](requirements/operations-and-delivery.json) |

## Look up and interpret

1. Select a domain using the [catalogue index](catalogue.json). Search its JSON for stable IDs, factual terms, or the trigger values tied to touched files, surfaces and effects. Start with one or two domains. For example, `rg -n 'memory-deletion|MEM-005' docs/engineering-knowledge/requirements`.
2. Read the matching entry's conditions and exclusions. Follow `depends_on` for hard prerequisites and `related` for conditional adjacent impact. Use an existing ID rather than copying the same requirement to a new file.
3. Read `implementation_status` separately from `approval_status` and evidence. IMPLEMENTED means the inspected scope has code evidence, even if a broader product check is pending. PLANNED is a documented capability awaiting implementation. MISSING identifies a verified implementation gap. PARTIAL, UNKNOWN, NOT_APPLICABLE and CONTRADICTION indicate partial coverage, unresolved evidence, excluded context or a documented conflict. A proposed practice is not product approval.
4. Use `finding_ids` and `source_ids` for provenance. Read the relevant skill ID in the [skill registry](../engineering/SKILL-REGISTRY.md). Test status indicates existing or proposed checks, and the requirement's acceptance text says what to observe. A source path or test path does not claim an observed pass.

## Maintain

Use the [schema](requirements.schema.json) for records and the [decision authority](../engineering/AI-AND-FOUNDER-DECISIONS.md) for approval. Before a new entry, search equivalent requirements, confirm applicability and verify the claim. Preserve original DESK, AI, MEM and cited product IDs. Assign a new domain prefix and unique number for a genuinely distinct obligation. Never recycle an ID. Keep superseded approved evidence and link changed entries. Record pending approvals, deviations and expiry in [exceptions and decisions](exceptions.md).

Add trigger, dependencies, skill and verification references, then refresh the [finding map](../research/synthesis/finding-map.json) and affected source index entries. Append the date, exact IDs, evidence and reason to [knowledge history](knowledge-changelog.md). Use [structural verification](../engineering/verify-governance.py) and follow the relevant permission and safety boundaries for live tests. Engineers and agents maintain the records as work happens.
