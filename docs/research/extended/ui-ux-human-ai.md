# Human–AI interaction and supervision

UIUX-07 · Primary-source review on 2026-12-06. [Source index](../sources/index.json) · [UI/UX synthesis](../synthesis/ui-ux-synthesis.md)

### F64-01

**Distinguish preview, progress and effects.** HAX calls for describing capability, providing feedback and supporting correction. Use measured progress only when the underlying event stream supplies a real denominator. Show planning, waiting for approval, work in progress, partial outcome and completion as distinct states. Streaming should preserve reader control, use intelligible announcements and allow scrolling or an explicit return to latest. Verify duplicate or late events, wrong run IDs and recovery after disconnect against the runtime contract.

[Amershi et al. / HAX guidelines](https://www.microsoft.com/en-us/research/publication/guidelines-for-human-ai-interaction/) · [People + AI Guidebook](https://pair.withgoogle.com/guidebook/) · [WAI-ARIA 1.2](https://www.w3.org/TR/wai-aria-1.2/)

### F64-02

**Tie informed control to the exact consequence.** Buçinca and colleagues observed reduced overreliance with a higher-effort intervention in a controlled decision task, with cost to preferences or effort. A systematic review reports varied effects and distinguishes measured reliance from perceived trust. Design scoped approval copy, clear refusal, correction and review of effects for real risk. Observe whether people accept wrong recommendations and reject correct ones in context before adopting friction or an explanation intervention. Keep privacy and autonomy decisions with founders.

[Amershi et al. / HAX guidelines](https://www.microsoft.com/en-us/research/publication/guidelines-for-human-ai-interaction/) · [People + AI Guidebook](https://pair.withgoogle.com/guidebook/) · [To Trust or to Think](https://kgajos.seas.harvard.edu/papers/bucinca21trust.pdf) · [A Systematic Review on Fostering Appropriate Trust in Human-AI Interaction](https://doi.org/10.1145/3696449) · [Bringing Dark Patterns to Light](https://www.ftc.gov/reports/bringing-dark-patterns-light)

### F64-03

**Make correction and partial outcomes safe.** Show the user enough scope, provenance and consequences to correct a mistaken inference, connection or artifact. A cancellation request is distinct from confirmed stop and from reconciliation of completed effects. Retries can require duplicate-side-effect review. Apply approved Home and Data boundaries for memory. Preserve workflow, skills and agent version/scope on a run. Verify a failed or interrupted export, stale preview, revoked connection and original content versus AI revision, using disposable fixtures and expected user controls.

[Principles of Explanatory Debugging](https://openaccess.city.ac.uk/id/eprint/13819/) · [Amershi et al. / HAX guidelines](https://www.microsoft.com/en-us/research/publication/guidelines-for-human-ai-interaction/) · [People + AI Guidebook](https://pair.withgoogle.com/guidebook/)


## Open evidence

Use synthetic wrong recommendations and partially completed runs to test the planned controls. The present Home composer is a local checkpoint. Production attempts and trust calibration need product-specific evidence.
