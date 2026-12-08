# Design methods, thresholds and verification

UIUX-08 · Primary-source review on 2026-12-06. [Source index](../sources/index.json) · [UI/UX synthesis](../synthesis/ui-ux-synthesis.md)

### F65-01

**Use small user-centred design loops.** The ISO public abstracts give the scope of human-centred activities and interaction principles. Run a short walkthrough with a representative scenario, expected first action and feedback. For a consequential or ambiguous change, compare a prototype and incumbent path with people using neutral tasks, consent and anonymized notes. Heuristic evaluation and a cognitive walkthrough can reveal likely issues; representative observation is required for a claim about task success. Establish review thresholds from the product and measured effects.

[Human-centred design for interactive systems](https://www.iso.org/standard/77520.html) · [Interaction principles](https://www.iso.org/standard/75258.html) · [Cognitive Walkthroughs](https://www.colorado.edu/ics/sites/default/files/attached-files/91-01.pdf) · [Using moderated usability testing](https://www.gov.uk/service-manual/user-research/using-moderated-usability-testing)

### F65-02

**Keep three evidence classes separate.** Automated checks cover named rules and reproducible fixtures. Rendered inspection checks clipping, states, visual hierarchy, contrast, focus and layout with exact dimensions, scaling, theme, version and data. A screenshot fixes one frame. A manual assistive-technology run adds interaction evidence and a representative usability session adds behavior evidence. Use pinned visual baselines and document meaningful tolerances if automation is introduced. Compare sample coverage and platform scope before asserting conformance.

[WCAG Evaluation Methodology](https://www.w3.org/WAI/test-evaluate/conformance/wcag-em/) · [Visual comparisons](https://playwright.dev/docs/test-snapshots) · [Tauri WebDriver](https://tauri.app/develop/tests/webdriver/) · [Accessibility Insights FastPass](https://accessibilityinsights.io/docs/windows/getstarted/fastpass/)


**Wayfinder application.** Review the affected guideline in every UI or preview iteration. Put preview evidence in the proposal record and cite the target runtime when documenting applied behavior. [Guideline maintenance](../../design/UI-UX-GUIDELINES.md#maintaining-this-guide)

## Open evidence

Nielsen and Molich's published heuristic evaluation method and Nielsen's later checklist explain how reviewers surface likely usability issues. The findings must be checked against the product's intended user tasks and followed by representative observation when the claim concerns actual use. [Original method](https://doi.org/10.1145/97243.97281) · [NN/G checklist](https://www.nngroup.com/articles/ten-usability-heuristics/)

Pin build, environment and fixture before capturing. Revisit the affected scope after fixes and distinguish user observations from the reviewer’s inference. Evaluate acceptance with the documented product journeys.
