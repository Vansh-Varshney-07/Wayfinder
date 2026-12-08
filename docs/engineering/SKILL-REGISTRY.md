# Wayfinder engineering skills

Repository root `.agents/skills/` is the Codex discovery surface. Each capability has one primary route. Use the trigger evidence and the work’s actual boundary to select the smallest set. Skills improve engineering review within authorized scope. Product skill execution is a different security boundary.

## Capability owners

| Master capability | Procedure | Exact path |
| --- | --- | --- |
| 1 | Requirements discovery | [wayfinder-knowledge-maintenance](../../.agents/skills/wayfinder-knowledge-maintenance/SKILL.md) |
| 2 | Automatic change-impact analysis | [automatic-change-impact-analysis](../../.agents/skills/automatic-change-impact-analysis/SKILL.md) |
| 3 | Desktop lifecycle audit | [wayfinder-desktop-and-accessibility](../../.agents/skills/wayfinder-desktop-and-accessibility/SKILL.md) |
| 4 | UX and accessibility audit | [wayfinder-desktop-and-accessibility](../../.agents/skills/wayfinder-desktop-and-accessibility/SKILL.md) |
| 5 | Human–AI interaction audit | [wayfinder-human-ai-interaction](../../.agents/skills/wayfinder-human-ai-interaction/SKILL.md) |
| 6 | Architecture review | [wayfinder-architecture-and-data](../../.agents/skills/wayfinder-architecture-and-data/SKILL.md) |
| 7 | Security and privacy audit | [wayfinder-security-and-privacy](../../.agents/skills/wayfinder-security-and-privacy/SKILL.md) |
| 8 | Hermes Agent integration audit | [wayfinder-runtime-integration](../../.agents/skills/wayfinder-runtime-integration/SKILL.md) |
| 9 | OpenShell and NemoClaw sandbox policy audit | [wayfinder-runtime-integration](../../.agents/skills/wayfinder-runtime-integration/SKILL.md) |
| 10 | Memory integrity and evaluation | [wayfinder-memory-integrity](../../.agents/skills/wayfinder-memory-integrity/SKILL.md) |
| 11 | Workflow reliability | [wayfinder-workflow-reliability](../../.agents/skills/wayfinder-workflow-reliability/SKILL.md) |
| 12 | Connector authentication and security | [wayfinder-connector-security](../../.agents/skills/wayfinder-connector-security/SKILL.md) |
| 13 | Artifact and file security | [wayfinder-artifact-and-skill-security](../../.agents/skills/wayfinder-artifact-and-skill-security/SKILL.md) |
| 14 | Product skill-system security and compatibility | [wayfinder-artifact-and-skill-security](../../.agents/skills/wayfinder-artifact-and-skill-security/SKILL.md) |
| 15 | Reliability and concurrency analysis | [wayfinder-workflow-reliability](../../.agents/skills/wayfinder-workflow-reliability/SKILL.md) |
| 16 | Performance and resource analysis | [wayfinder-workflow-reliability](../../.agents/skills/wayfinder-workflow-reliability/SKILL.md) |
| 17 | Test generation and verification | [wayfinder-quality-and-release](../../.agents/skills/wayfinder-quality-and-release/SKILL.md) |
| 18 | AI-agent evaluation | [wayfinder-quality-and-release](../../.agents/skills/wayfinder-quality-and-release/SKILL.md) |
| 19 | Regression review | [wayfinder-quality-and-release](../../.agents/skills/wayfinder-quality-and-release/SKILL.md) |
| 20 | Release readiness | [wayfinder-quality-and-release](../../.agents/skills/wayfinder-quality-and-release/SKILL.md) |
| 21 | Documentation synchronization | [wayfinder-knowledge-maintenance](../../.agents/skills/wayfinder-knowledge-maintenance/SKILL.md) |
| 22 | Engineering knowledge maintenance | [wayfinder-knowledge-maintenance](../../.agents/skills/wayfinder-knowledge-maintenance/SKILL.md) |
| 23 | Research discovery and source verification | [wayfinder-knowledge-maintenance](../../.agents/skills/wayfinder-knowledge-maintenance/SKILL.md) |

## UI/UX capability owners

| UI/UX capability | Primary owner |
| --- | --- |
| 1. Requirements discovery | [Knowledge maintenance](../../.agents/skills/wayfinder-knowledge-maintenance/SKILL.md) |
| 2. UX psychology and cognitive principles | [UI/UX](../../.agents/skills/wayfinder-ui-ux/SKILL.md) |
| 3. Visual craft and generic-pattern critique | [UI/UX](../../.agents/skills/wayfinder-ui-ux/SKILL.md) |
| 4. Interaction and component-state analysis | [UI/UX](../../.agents/skills/wayfinder-ui-ux/SKILL.md) |
| 5. Accessibility and inclusive design | [Desktop and accessibility](../../.agents/skills/wayfinder-desktop-and-accessibility/SKILL.md) |
| 6. Desktop UI conventions | [Desktop and accessibility](../../.agents/skills/wayfinder-desktop-and-accessibility/SKILL.md) |
| 7. Human–AI interaction | [Human–AI](../../.agents/skills/wayfinder-human-ai-interaction/SKILL.md) |
| 8. Token and component consistency | [UI/UX](../../.agents/skills/wayfinder-ui-ux/SKILL.md) |
| 9. UI copywriting and content | [UI/UX](../../.agents/skills/wayfinder-ui-ux/SKILL.md) |
| 10. Rendered visual verification | [Quality and release](../../.agents/skills/wayfinder-quality-and-release/SKILL.md) |
| 11. UX evaluation and usability analysis | [Quality and release](../../.agents/skills/wayfinder-quality-and-release/SKILL.md) |
| 12. Design-knowledge maintenance | [Knowledge maintenance](../../.agents/skills/wayfinder-knowledge-maintenance/SKILL.md) |
| 13. Research discovery and source verification | [Knowledge maintenance](../../.agents/skills/wayfinder-knowledge-maintenance/SKILL.md) |

The UI/UX procedure supplies a missing visual, cognitive, content and state-review route. Activate the other owners when their responsibilities are affected. Use the existing optional impact-analysis offer once for the complete change. See [client evidence](evidence/UIUX-21.md).

Use [Wayfinder UI/UX guideline maintenance](../../.agents/skills/wayfinder-ui-ux-guidelines/SKILL.md) for each UI/UX request, applied change or discovered manual edit. It owns keeping the app-specific [guidelines](../design/UI-UX-GUIDELINES.md) synchronized with the observed implementation.

## Activation and collaboration

| Skilled procedure | Activate for | Exclude or hand off |
| --- | --- | --- |
| wayfinder-knowledge-maintenance | Use for a newly discovered or explicitly remembered Wayfinder requirement, stale technical evidence, or a decision-driven documentation update. | Unrelated feature proposals or changing a product decision without approval. |
| wayfinder-desktop-and-accessibility | Use for Wayfinder window and activation lifecycle, focus, shortcuts, system settings, keyboard navigation, assistive technology or locale changes. | Headless-only changes with no UI effect. If relevant, hand off to wayfinder-quality-and-release. |
| wayfinder-human-ai-interaction | Use for Wayfinder assistant streaming, progress, review, correction, cancellation, partial outcomes or human supervision. | Purely decorative changes without assistant behavior. If relevant, hand off to wayfinder-quality-and-release. |
| wayfinder-architecture-and-data | Use for Wayfinder changes to process ownership, IPC, persistent schemas, migrations, shared stores, backup or restore. | Local changes within a documented module boundary. If relevant, hand off to wayfinder-security-and-privacy. |
| wayfinder-security-and-privacy | Use for Wayfinder changes to trust boundaries, access, private data, retention, credentials, telemetry or software supply chain. | Unrelated UI copy; defensive controls and harmless fixtures only. |
| wayfinder-runtime-integration | Use for Wayfinder Hermes workers, provider routing, model and tool limits, OpenShell policy or NemoClaw deployment, cancellation and upgrade. | A local chat overlay without a worker or policy change. If relevant, hand off to wayfinder-security-and-privacy. |
| wayfinder-memory-integrity | Use for Wayfinder or Iron Web memory, retrieval, workspace scope, provenance, corrections, deletion, embeddings or evidence quality. | Ordinary session labels with no memory write, read or search change. If relevant, hand off to wayfinder-architecture-and-data, wayfinder-security-and-privacy, wayfinder-quality-and-release. |
| wayfinder-workflow-reliability | Use for Wayfinder schedules, durable jobs, retry and concurrency, I/O failure, resource regressions or performance measurements. | Small static edits without scheduling, state or resource effects. If relevant, hand off to wayfinder-architecture-and-data, wayfinder-quality-and-release. |
| wayfinder-connector-security | Use for Wayfinder connector authentication, OAuth, MCP, credentials, account binding, external side effects or provider API failures. | Offline UI changes that never alter connector behavior. If relevant, hand off to wayfinder-security-and-privacy, wayfinder-workflow-reliability. |
| wayfinder-artifact-and-skill-security | Use for Wayfinder parsing, previews, saves, artifact export or product skill packaging, permissions and update safety. | Codex engineering skill authoring unless it changes product capability. If relevant, hand off to wayfinder-security-and-privacy, wayfinder-architecture-and-data. |
| wayfinder-quality-and-release | Use for Wayfinder test design or execution, agent evaluation, regression scope or release, packaging and rollback evidence. | Publishing, live account effects and configuring new CI unless separately authorized. |
| automatic-change-impact-analysis | Inspect a Wayfinder development change and find requirements, dependencies, risks, skills and tests. Use only after the founder accepts the standard offer or explicitly requests this analysis. | Operations after the offer was declined, and scope expansion without authorization. |

The automatic analysis procedure selects any relevant domain route, reports exclusions and records newly verified knowledge through knowledge maintenance. Optional handoffs above are one-way. Invoke a linked procedure only when it resolves a new, affected responsibility. Preserve a single summary and avoid repeating the same check. The decision document governs all skill outputs, and the implementation and verification records remain in the task or feature.

## Existing material and client support

- `lean-agent-system-builder.md` is a checked-in skill-shaped draft. It emphasizes one thin vertical slice, explicit tool discipline, thin module interfaces and measured expansion. These ideas are reflected in the methodology and the architecture/runtime procedures. The example's cloud procurement and architecture choices remain optional. Keep the original file, and use the specific project procedures when an approved change needs them.
- The local Codex client supports repository SKILL discovery through `.agents/skills`, based on platform documentation. From the nested repository or an in-repo subfolder, load the root and the matched skill. From the parent workspace explicitly enter or open the Wayfinder clone. Global skills can supplement a useful capability after checking scope. Leave personal configuration and duplicate write paths alone.
- The change-impact skill is listed and can be explicitly requested, with implicit invocation disabled to support the user’s once-per-change offer. An offer is not authorization for mutation. The other skills use normal discovery and are scoped by their descriptions.
- Other coding surfaces require their own verification. Repository routing stays centered on AGENTS.md and supported skill files. The [machine-readable registry](skills.json) captures exact paths and call edges, and [WF-43](evidence/WF-43.md) captures what the installed client actually loaded.

Use [engineering knowledge](../engineering-knowledge/README.md) for stable IDs and [authority](AI-AND-FOUNDER-DECISIONS.md) before expanding scope. Change paths, trigger metadata, source/requirement joins and tests together when the capability changes.
