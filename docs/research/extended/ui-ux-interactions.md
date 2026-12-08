# Interaction contracts, edge states and localization

UIUX-05 · Primary-source review on 2026-12-06. [Source index](../sources/index.json) · [UI/UX synthesis](../synthesis/ui-ux-synthesis.md)

### F62-01

**Specify an input and focus contract.** For modals, name the opener, initial focus, inside navigation, permitted close paths and valid focus restoration after the opener disappears. For menus, list or combobox, specify appropriate arrows and selection alongside Tab transitions. Native widgets use the platform semantics. Web controls use native HTML when appropriate and pattern semantics for composite controls. Verify keyboard-only access and an actionable error summary after submission. A nonmodal popover or tooltip has its own dismissal and action contract.

[APG modal dialog](https://www.w3.org/WAI/ARIA/apg/patterns/dialog-modal/) · [Combobox pattern](https://www.w3.org/WAI/ARIA/apg/patterns/combobox/) · [Windows keyboard guidance](https://learn.microsoft.com/en-us/windows/apps/design/input/keyboard-interactions) · [Error summary](https://design-system.service.gov.uk/components/error-summary/)

### F62-02

**Make selection and recovery predictable.** State who owns selection when sort, filters, scope or page changes. Keep batch counts and scope visible, and provide a keyboard and single-pointer alternative where the applicable drag rule calls for one. Test duplicate submit, collision, disappearing selection and destructive cancel/confirm. Specify undo only when supported by the effect and data contract. Use retry or recovery with the current scope and preserve valid input when allowed.

[Data table usage](https://carbondesignsystem.com/components/data-table/usage/) · [Error summary](https://design-system.service.gov.uk/components/error-summary/) · [WCAG 2.2](https://www.w3.org/TR/WCAG22/) · [Making Content Usable for People with Cognitive and Learning Disabilities](https://www.w3.org/TR/coga-usable/)

### F62-03

**Distinguish material states and continuity.** For search and work surfaces, cover first run, filtered no-results, waiting, partial, stale/offline, failure, completion and resumed work as applicable. Setup, usage and an error should each have the next permitted action. Explain background state without shifting focus. If one card or preview fails, exercise the adjacent usable surface as an independent scenario. Test detail-to-list navigation with search, scroll, selection or draft retained where the design calls for it.

[Preparing to resume an interrupted task](https://gregtrafton.com/papers/preparing.to.resume.pdf) · [Making Content Usable for People with Cognitive and Learning Disabilities](https://www.w3.org/TR/coga-usable/) · [Amershi et al. / HAX guidelines](https://www.microsoft.com/en-us/research/publication/guidelines-for-human-ai-interaction/)

### F62-04

**Exercise realistic text and input.** Test long paths, translated labels, direction changes inside file names and user content, and composition by IME. For web, use appropriate direction and isolation and check a logical CSS layout. For egui, verify actual shaping, caret behavior, active composition and shortcut suppression. RTL, locale release scope, and IME interoperability still require target-environment evidence. Check the window minimum and constrained layout together.

[Structural markup and right-to-left text in HTML](https://www.w3.org/International/questions/qa-html-dir) · [Typography in Windows](https://learn.microsoft.com/en-us/windows/apps/design/signature-experiences/typography) · [winit 0.30.13 events](https://raw.githubusercontent.com/rust-windowing/winit/v0.30.13/src/event.rs) · [Responsive design for Windows apps](https://learn.microsoft.com/en-us/windows/apps/design/layout/)


## Open evidence

Friedman's pattern collection offers concrete prompts for filtering, forms and dense controls. Use its examples to create test cases of the approved component, then inspect native behavior or web semantics directly. [Smart Interface Design Patterns](https://smart-interface-design-patterns.com/)

Behavior in the current Rust placeholders remains unverified until a real component or service exists. For flow changes, record expected keyboard handling, side effects and recoverability before implementation. Confirm international release scope separately.
