# Supplied UI/UX handbook crosswalk

The [byte-preserved handbook](../original/ui-ux-engineering-handbook.md) was received with citation tokens that do not resolve in the repository. Dispositions below use independent checks and the [existing catalogue](../../engineering-knowledge/catalogue.json). IDs in the left column are original identifiers. Product authority still comes from the PRD and approved design or architecture.

| Original ID | Applicable Wayfinder references | Disposition |
| --- | --- | --- |
| UX-CORE-001 | UIUX-001 | Apply task and scope hierarchy where the approved flow depends on them. |
| UX-CORE-002 | DESK-009, DESK-010 | Keep familiar keyboard and shortcut conventions. Read the platform and product scope. |
| UX-CORE-003 | UIUX-001, UIUX-002 | Use visible task cues. Test a realistic resume path. |
| UX-CORE-004 | AI-001, UIUX-008 | Record acknowledgement and state boundaries with the relevant owner. |
| UX-CORE-005 | UX-001, UIUX-007, AI-003 | Recover within the defined data and effect boundary. |
| UX-CORE-006 | DESK-005, UIUX-002 | Preserve only the state the flow permits. |
| UX-VIS-001 | UIUX-001, UIUX-006 | Grouping is an evidence-informed principle. Inspect the actual surface. |
| UX-VIS-002 | UIUX-004 | Retain incumbent roles. Treat alternate token formats as proposals. |
| UX-VIS-003 | UIUX-006 | Use craft critique as an optional review and keep approved identity. |
| UX-VIS-004 | UIUX-001, UIUX-006 | Compare task salience with the approved surface. |
| UX-VIS-005 | UIUX-014 | Chart encoding remains feature-dependent. |
| UX-A11Y-001 | DESK-009 | Reuse the existing keyboard obligation. |
| UX-A11Y-002 | DESK-019, UIUX-009 | Check names, state and actions on the actual platform. |
| UX-A11Y-003 | DESK-008, UIUX-007 | Reuse focus requirements. Specify component-specific restoration. |
| UX-A11Y-004 | DESK-019, UIUX-004 | Check textual and noncolor cues in context. |
| UX-A11Y-005 | DESK-019, UIUX-004, UIUX-009 | Separate sampled pairs and full toolkit or platform behavior. |
| UX-A11Y-006 | DESK-006, UIUX-013 | Verify window dimensions and text and display scaling separately. |
| UX-A11Y-007 | DESK-019, UIUX-004 | Use product and OS motion settings. |
| UX-A11Y-008 | UX-002 | Reuse alternative-to-drag contract and apply web exceptions. |
| UX-INT-001 | DESK-008, UIUX-007 | APG applies to a web modal. Exercise platform behavior as rendered. |
| UX-INT-002 | DESK-009, UIUX-007 | Check a component’s inner navigation alongside normal tabbing. |
| UX-INT-003 | DESK-008, UIUX-010 | Background updates preserve focus unless the approved action warrants movement. |
| UX-INT-004 | UIUX-003 | Verify target behavior and applicable minimum-size exceptions. |
| UX-INT-005 | DESK-006, UIUX-013 | Verify adaptive behavior at real runtime dimensions. |
| UX-COPY-001 | UIUX-005 | Review verbs, scope and recovery copy. |
| UX-COPY-002 | DESK-020, UIUX-013 | Review text expansion, RTL and IME within scope. |
| UX-ETH-001 | SEC-001, UIUX-015 | Keep approval and withdrawal transparent and genuinely actionable. |
| UX-AI-001 | AI-005, UIUX-010 | Represent capabilities and runtime status accurately. |
| UX-AI-002 | AI-002, AI-010 | Reuse cancellation, correction and reversibility constraints. |
| UX-AI-003 | MEM-010, UIUX-011 | Omit unsupported confidence claims. Check task-specific reliance. |
| UX-AI-004 | SEC-001, AI-009, UIUX-015 | Keep exact approved effects and pending/executed status clear. |
| UX-AI-005 | AI-004, UIUX-010 | Check non-disruptive interaction and useful status announcements. |
| UX-AI-006 | AI-001, UIUX-010 | Use backed state and measured progress where available. |
| UX-AI-007 | UIUX-011 | Evaluate reliance with people before adopting a trust intervention. |
| UX-AI-008 | MEM-006 | Reuse approved inspection/correction scope. A normal Memory page remains outside the recorded design. |
| UX-AI-009 | AI-009, UIUX-010 | Keep summary and evidence appropriate to authority and task. |
| UX-AI-010 | UIUX-011 | Treat anthropomorphism as a context-dependent proposal. |

## Other handbook material

| Material | Disposition |
| --- | --- |
| Research synthesis, psychology and evidence base | Qualified against the cognition, visual, interaction and AI reports. Fixed time bands, option counts and style prohibitions remain hypotheses or heuristics. |
| Severity model | Record severity separately from priority, decision authority, approval and implementation status. Keep scope and exceptions explicit. |
| Component, state and AI scenario matrices | Use the live component inventory, approved page decisions and governance scenarios. A described scenario does not establish runtime support. |
| Operational methodology, readiness, Done and screenshot workflow | Integrated in the existing methodology. Compare rendered, deterministic and human checks as separate evidence. |
| Design context, skill tree and AGENTS drafts | Integrate into existing owners. Use the approved design and registry with exact repository paths. |
| Integrated impact and master setup prompt | Record scope, existing invocation rules and actual delivery in the task ledger. An embedded example does not grant permissions. |
| Narrow research prompts | The six supplied exercises map to the repository routes below. Seven reusable domain prompts preserve source verification and fixture boundaries. |
| Source library and gaps | Source status, applicability, conflicts, coverage and remaining questions are in the synthesis, coverage matrix and index. |

## Supplied narrow prompts

| Original prompt | Repository outcome |
| --- | --- |
| Desktop Interaction Research | [Current and target desktop path](../extended/ui-ux-desktop-accessibility.md), [interaction patterns](../extended/ui-ux-interactions.md) and [implemented component inventory](../../design/COMPONENT-INVENTORY.md). |
| Human–AI UX Research | [Controls and reliance research](../extended/ui-ux-human-ai.md) with initial, proposed, approved, partial and recovery states. |
| Visual Craft Research | [Craft comparison](../extended/ui-ux-visual-craft.md), [pinned tool audit](../extended/ui-ux-design-agent-tools.md) and [actual frame evidence](../../engineering/evidence/UIUX-14.md). |
| Accessibility Research | [Native and webview guidance](../extended/ui-ux-desktop-accessibility.md) and [open runtime checks](../../engineering/evidence/UIUX-14.md). |
| Design Knowledge Transformation | [UI/UX records](../../engineering-knowledge/requirements/ui-ux.json), [method and schema ownership](../../engineering-knowledge/README.md#uiux-lookup). |
| UI/UX Dry-Run Verification | [Fourteen simulations and client results](../../engineering/evidence/UIUX-21.md). |

[Research prompts](../research-prompts/ui-ux-prompts.md) · [Synthesis](ui-ux-synthesis.md) · [Coverage matrix](../coverage-matrix.md) · [Component inventory](../../design/COMPONENT-INVENTORY.md) · [Methodology](../../engineering/DEVELOPMENT-METHODOLOGY.md) · [Skill registry](../../engineering/SKILL-REGISTRY.md)
