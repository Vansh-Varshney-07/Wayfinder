# Wayfinder UI/UX research synthesis

Verified 2026-12-06 against the current Rust desktop checkpoint, the approved V1 Tauri target and primary references. The supplied handbook is preserved with its original citations. Use the crosswalk to trace its 37 entries. The five existing engineering knowledge groups are still the owners for existing requirements. The added UI/UX group supplies retrieval triggers for complementary design review obligations.

[Original](../original/ui-ux-engineering-handbook.md) · [Crosswalk](ui-ux-handbook-crosswalk.md) · [Source index](../sources/index.json) · [Finding map](finding-map.json) · [Knowledge catalogue](../../engineering-knowledge/catalogue.json)

| Decision or inference | Disposition and evidence |
| --- | --- |
| Standards and guidance | WCAG 2.2 criteria govern the relevant declared web scope. Windows UIA and platform guidance inform current native verification. WCAG2ICT is informative and ISO claims are restricted to public abstracts. ETSI contract and legal applicability is open. [Desktop accessibility](../extended/ui-ux-desktop-accessibility.md) |
| Cognitive and perceived usability | Pointing and reaction-time models describe constrained experimental tasks. Choice overload varies by condition, and aesthetic ratings and reaction time cover different outcomes. The Wayfinder inference is to check findability, action effort, choice consequences and successful recovery on real tasks. [Cognition](../extended/ui-ux-cognition.md) |
| Visual conventions and approved taste | Fluent, Spectrum, Apple and Material converge on readable hierarchy and consistent roles but use different scales and controls. Keep the Wayfinder palette, typography and shell decisions as product authority. Preserve brand judgment separately from genuine contrast, focus and readability defects. [Visual craft](../extended/ui-ux-visual-craft.md) · [Product design](../../design/design.md) |
| Error and interaction contracts | Separate focus, keyboard interaction, validation and state restoration. Test one affected path and one nearby failure or boundary. Current source and proposed product behavior have separate evidence. [Interaction patterns](../extended/ui-ux-interactions.md) |
| Appropriate reliance | Some controlled interventions reduce overreliance while increasing effort. Trust surveys, reliance and correctness measure different outcomes. Start with truthful status and the approved control, then verify whether people understood scope and consequences. [Human–AI](../extended/ui-ux-human-ai.md) |
| Repeatable checks | Deterministic, rendered, assistive-technology and human observations answer different questions. Pick cases from actual affected states. Record OS, framework, data, scale and theme where relevant. [Methods](../extended/ui-ux-methods-and-verification.md) |
| Design-agent sources | The useful shared procedure is to load real context, review incumbent evidence, focus the critique, and measure the effect. Treat generated examples, rubrics and visual patterns as suggestions. [Pinned tool audit](../extended/ui-ux-design-agent-tools.md) |

## Conflicts and unresolved evidence

- The approved target uses Tauri 2 and React. The current checkpoint renders egui. Browser-style snapshots, CSS target metrics and DOM tooling have scoped usefulness on the target webview. A stable Rust checkpoint screenshot cannot qualify that target. [Architecture](../../architecture/ARCHITECTURE.md) · [Implementation inventory](../../design/COMPONENT-INVENTORY.md)
- Native assistive-technology output, Windows contrast and multiple-monitor transitions need a real Windows session with a defined support matrix. Test platform integration where the feature is implemented. A styled mock or proposed flow cannot close that evidence gap.
- Current design specifies identity and page behavior with varying page-level status. Exhaustive spacing and type scales, discretionary visual reference boards, new navigation and any broader release or locale claims need approved scope and representative evidence.
- Usability, reliance and neurodiversity outcomes remain hypotheses pending representative task testing. Research supports how to pose the test and what to observe. Review results by task and context.

## Finding routes

- [Cognition, perception and inclusive design](../extended/ui-ux-cognition.md) covers F60-01 through F60-04.
- [Visual craft, theme roles and content](../extended/ui-ux-visual-craft.md) covers F61-01 through F61-04.
- [Interaction contracts, edge states and localization](../extended/ui-ux-interactions.md) covers F62-01 through F62-04.
- [Windows and planned webview accessibility](../extended/ui-ux-desktop-accessibility.md) covers F63-01 through F63-03.
- [Human–AI interaction and supervision](../extended/ui-ux-human-ai.md) covers F64-01 through F64-03.
- [Design methods, thresholds and verification](../extended/ui-ux-methods-and-verification.md) covers F65-01 through F65-02.
- [External design-agent tools and limits](../extended/ui-ux-design-agent-tools.md) covers F66-01 through F66-02.
