# Wayfinder UI/UX Engineering Handbook and Codex Integration Research

## Research synthesis

The central conclusion is that Wayfinder should not treat UI/UX as a final “polish pass”. The most useful system for a two-founder AI-assisted team is a **persistent design-knowledge layer that sits beside the engineering-knowledge system** and is invoked whenever a change affects what a user sees, understands, controls or experiences. Human-centred design standards explicitly treat usability as a lifecycle activity rather than a late visual step, while ISO 9241-110 frames good interaction in terms such as suitability for tasks, self-descriptiveness, conformity with expectations, learnability, controllability and robust recovery from use errors. citeturn255658search0turn255658search1turn255658search2

For Wayfinder, the practical chain should become:

**research evidence → design knowledge requirement → UI-impact trigger → applicable design skill → component/state specification → implementation → automated checks → rendered-screen review → human usability validation → retained evidence.**

That chain deliberately separates four things AI coding systems often blur together: **requirements**, **heuristics**, **aesthetic preferences**, and **product decisions**. WCAG keyboard operation or focus accessibility is a requirement where applicable; “use fewer nested cards” is a craftsmanship heuristic; a warm-grey palette is an aesthetic direction; whether Wayfinder exposes raw agent traces by default is a product decision. Mixing these categories would make the resulting system rigid and cause an AI agent to treat somebody’s visual taste as if it were an accessibility standard. citeturn564964search7turn255658search2turn449779search2

The research also strongly supports your original instinct about “obvious work”. A large proportion of perceived quality comes from behaviour that founders rarely mention in a feature request: keyboard routes, focus return after a dialog, empty/error/loading/offline states, long labels, resizing, copy/paste, accessible names, high contrast, state persistence, cancellation, precise feedback, destructive-action safeguards and understandable recovery. Microsoft’s current Windows guidance explicitly asks applications to make interactions keyboard-operable, expose accurate roles/names/states through UI Automation, test contrast themes and scaling, while WAI-ARIA’s dialog pattern specifies focus containment, `Escape` dismissal in ordinary modal dialogs and sensible focus restoration after closing. citeturn564964search9turn564964search12turn741571search5

For AI interfaces, conventional UI rules are necessary but insufficient. The 2019 Microsoft human-AI guidelines were derived from prior literature and validated through several evaluation rounds, including 49 practitioners evaluating 20 AI products. They add obligations such as clearly communicating what an AI can and cannot do, making invocation/dismissal/correction efficient, scoping uncertain actions, explaining consequential behaviour, conveying action consequences, providing global controls and communicating changes over time. citeturn564964search13turn564964search2 Google’s PAIR material similarly organises human-centred AI design around user needs, mental models, explainability/trust, feedback/control and graceful failure. citeturn564964search5turn564964search6

The design target should therefore be **appropriate reliance**, not simply “make users trust Wayfinder”. Contemporary reviews find that explanations do not automatically produce appropriate reliance and that trust, reliance, capability expectations, task context and consequences need to be evaluated separately. A November 2026 state-of-science review specifically recommends matching expectations to actual system capabilities and measuring appropriate action rather than trying to maximise trust. citeturn735457search2turn735457search4

### What becomes automatic

A UI-affecting change should automatically trigger a lightweight baseline check for accessibility, interaction correctness, component states and consistency. The existing optional Automatic Change-Impact Analysis should remain optional exactly as you requested, but declining it must not disable baseline requirements such as keyboard accessibility, correct focus behaviour, truthful feedback or destructive-action safety. This mirrors the useful distinction between standards/conformance and broader human-centred design evaluation: automated checks can detect specific failures, but they do not establish that a workflow is understandable or usable. citeturn762224search8turn762224search10

A request as simple as **“add a connector settings panel”** should therefore cause the agent to retrieve relevant design knowledge for navigation, hierarchy, form states, OAuth progression, loading, cancellation, keyboard traversal, focus, token consistency, error/retry, long provider names, permissions, privacy explanations and smaller window sizes. It should *not* automatically redesign the navigation architecture or choose a new visual identity unless you approve that scope.

This is the core design principle for the system: **the AI should discover obligations automatically, not make consequential design choices automatically.**

## Evidence base, Unslop and design-agent tooling

### Unslop is useful, but it is a craftsmanship layer

The current `heydamir/unslop` repository describes itself as a skill for Claude Code, Codex and Google Antigravity. Its workflow audits rendered UI, establishes a product-specific direction before editing, then works through spacing, colour, icons, copy, typography, layout, details, visuals and motion. It explicitly says that an already-good interface should receive only small refinements rather than be redesigned. citeturn576282view0

Its direction-setting procedure is especially valuable for AI-assisted development because it derives character from the product rather than fashion: it asks for product, character, world, moments and a signature detail, and tells the agent to preserve a genuine existing brand. citeturn449779search1 The repository also provides explicit “slop” detection guidance covering arbitrary spacing, gratuitous badges, nested/pill-heavy UI, vague marketing language, ornamental AI imagery, unnecessary motion and template-like layouts. citeturn449779search2

Its token document is intentionally presented as a set of starting values rather than a universal house style; it says existing good systems should be retained and provides a spacing scale, density suggestions, neutral ramps and semantic colour examples. citeturn449779search3 This distinction is important. A 4-pixel spacing rhythm can be reasonable on Wayfinder and has additional support in Microsoft’s XAML/effective-pixel guidance, but values such as a particular sidebar width or exact card padding are **not universal psychological truths**. citeturn741571search7turn449779search3

The current repository is active: the indexed GitHub repository showed 59 commits and more than 26,000 stars at the time of this research, with open pull requests dated December 2026. Popularity is evidence of adoption, not evidence that a design rule is correct. citeturn194295search1turn194295search0

Unslop uses **CC BY 4.0**, meaning adaptation is permitted but attribution must be preserved. citeturn576282view0 If you copy or adapt its rules into Wayfinder’s internal skill, keep the required attribution rather than silently absorbing the content.

Its limitation is conceptual rather than a defect: Unslop is predominantly a visual-craft/anti-template system. It cannot substitute for Windows accessibility, assistive-technology semantics, usability testing, AI reliance design, privacy choices, workflow recovery or an empirical design methodology. That conclusion follows from comparing its declared scope with WCAG, Windows accessibility guidance, ISO interaction principles and the HAX guidelines. citeturn449779search1turn564964search12turn255658search2turn564964search0

### Comparable agent skills

**Anthropic `frontend-design`** is a compact permissively licensed design skill whose stated purpose is distinctive, intentional visual design and avoidance of templated defaults. Its licence is Apache 2.0. It is useful as an aesthetic-direction reference, but its narrow declared scope means it should not become Wayfinder’s complete UX authority. citeturn888174search4turn888174search5

**Impeccable** is substantially broader. The current upstream `pbakaus/impeccable` skill identifies itself as version 4.11.1 in the indexed skill file and is Apache 2.0 licensed. It exposes workflows for shaping, auditing, critique, hardening, onboarding, accessibility/performance review, layout, typography, overlay behaviour, responsive adaptation and design-system extraction. citeturn888174search0turn888174search3 It also has a `DESIGN.md` concept and Codex integration work, with an optional local post-edit detector that checks changed UI files and does not require a hosted Impeccable service; its OpenAI submission notes that Codex asks the user to review the hook before it runs. citeturn888174search2

The important idea to borrow from Impeccable is **persistent design context**, not necessarily its exact design preferences. It uses product/design documents so later agent runs know product lane, audience, voice, type, colours, components and anti-references rather than rediscovering the design identity on every task. citeturn576282view1 That pattern maps very well to Wayfinder.

**UI/UX Pro Max** currently advertises a local design database across many stacks, including WPF, WinUI, Avalonia and Uno, and declares MIT licensing; its metadata identifies version 2.15.0. citeturn888174search6turn888174search7turn888174search10 Its database can be useful as a discovery aid, but numbers of palettes, styles or guidelines should not be treated as evidence quality. It should be considered a reference dataset, not an authoritative requirements source.

The recommended strategy is therefore **do not install several overlapping “make UI better” skills and allow all of them to fire indiscriminately**. Build one Wayfinder design-routing layer, reuse selected procedures or rules with correct licence attribution, and route to narrower capabilities. This avoids competing instructions such as one skill saying “never use system fonts” while Windows accessibility guidance recommends respecting system font behaviour and user settings. citeturn576282view1turn564964search10

### Psychology should inform decisions, not generate magic numbers

Several widely repeated “UX laws” are real empirical phenomena but are frequently overgeneralised.

Fitts’s original 1954 experiments modelled rapid aimed movement as a function of movement amplitude and target tolerance; the practical implication is that target acquisition becomes harder as targets get smaller or effectively farther away, not that every button needs one universal size. citeturn665969search0turn665969search8

Hick’s 1952 work related choice reaction time to information/uncertainty across choice alternatives. It does **not** imply “never show more than N items”; familiarity, probability, categorisation, search and expertise change the task. citeturn665969search2

Miller’s famous “seven plus or minus two” paper is particularly abused in interface advice. Later work by Cowan explicitly notes that Miller’s number was a rough/rhetorical estimate and distinguishes a more limited focus-of-attention capacity under particular experimental conditions. Neither provides a defensible rule like “menus may contain only seven items”. citeturn989417search2turn989417search3turn989417search4

Sweller’s cognitive-load work demonstrates that processing demands can consume cognitive capacity during problem solving, but it originates in learning/problem-solving research rather than being a direct formula for UI density. Wayfinder should apply the broader lesson—remove unnecessary cognitive work and externalise relevant state—without manufacturing a “maximum cognitive load” number. citeturn989417search0

Gestalt grouping has stronger direct relevance to layout. Palmer’s experiments found common-region grouping strong enough under tested conditions to overcome proximity and similarity effects, supporting the use of boundaries where meaningful grouping requires more than spacing. citeturn805645search5 That does **not** mean every conceptual group requires a card; excessive containers can itself destroy hierarchy, which is why Unslop’s anti-card heuristic is useful as a counterbalance. citeturn449779search2

Visual attention research also explains why hierarchy must be used deliberately. Treisman and Gelade’s feature-integration work showed differences between detecting simple visual features and conjunctions requiring focused attention, while change-blindness experiments found that large repeated scene changes can go unnoticed when transient cues are disrupted. citeturn805645search3turn805645search7 The practical Wayfinder rule is not “use brighter colours”; it is to ensure consequential state changes receive a clear, local and semantically meaningful cue.

Interruption research is highly relevant to an agent application. Trafton and colleagues found that preparation before interruption aided later task resumption in their experimental tasks, and later process-model work describes the role of preserving the current problem state. citeturn665969search6turn665969search7 This supports Wayfinder preserving drafts, execution state, selected items, relevant scroll position and “where I was” context around approvals and background tasks rather than returning users to an unexplained fresh screen.

## Structured UI/UX requirement catalogue

The following is the **core catalogue I would seed into Wayfinder’s design knowledge**, with permanent IDs. “Baseline” means it normally applies whenever the corresponding UI exists; “conditional” means it is triggered by a specific interaction; “founder decision” means the agent must not choose the product direction itself.

| ID | Requirement and applicability | Acceptance evidence | Authority |
|---|---|---|---|
| UX-CORE-001 | **Task-first hierarchy.** Primary information/actions must reflect the current user task rather than implementation architecture. Baseline. ISO 9241-110 centres suitability for task and self-descriptiveness. citeturn255658search2 | A reviewer can identify the primary task/action without reading technical implementation details; secondary controls do not visually compete with it. | Baseline |
| UX-CORE-002 | **Conform to familiar conventions unless deviation has a reason.** Windows-first interactions should behave predictably for Windows users. citeturn255658search2turn741571search0 | Keyboard, selection, menus, overlays, window controls and common commands behave consistently with relevant platform patterns. | Baseline |
| UX-CORE-003 | **Recognition over unnecessary recall.** Keep required context, options and recent state visible/retrievable rather than forcing users to remember it across screens. citeturn989417search10turn989417search3 | Critical information needed for the current step is either visible or retrievable in context. | Baseline |
| UX-CORE-004 | **Clear action→feedback mapping.** User actions must produce timely and understandable acknowledgement; delayed operations must expose meaningful state rather than appearing broken. This follows ISO controllability/self-descriptiveness and classic feedback principles. citeturn255658search2 | Every asynchronous operation has acknowledgement and eventual success/failure/partial state; no fake progress. | Baseline |
| UX-CORE-005 | **Error prevention plus recovery.** Prefer preventing foreseeable mistakes; otherwise provide actionable recovery. ISO 9241-110 explicitly includes use-error robustness. citeturn255658search2 | Errors explain what happened, consequence, recoverable action and retained user input where safe. | Baseline |
| UX-CORE-006 | **Preserve task continuity.** Drafts, meaningful selection/context and relevant work state should survive interruptions or transient navigation where technically appropriate. Interruption research supports preserving problem state for resumption. citeturn665969search6turn665969search7 | Interruption/reopen/resume scenarios have explicit state-restoration tests. | Conditional |
| UX-VIS-001 | **Visual grouping must express relationships.** Use proximity, alignment and common region deliberately; containers are not a default. Palmer provides empirical support for common region as a grouping cue. citeturn805645search5 | Related elements group perceptually; removing decorative containers does not destroy comprehension. | Baseline |
| UX-VIS-002 | **Semantic tokens over arbitrary style values.** Tokens should represent roles such as surface, text, accent, danger and focus rather than scattered hex/pixel literals. Fluent uses global and semantic alias token layers for consistency/theming. citeturn762224search0 | New UI uses existing semantic tokens; exceptions are documented. | Baseline |
| UX-VIS-003 | **Do not force an anti-slop aesthetic as the brand.** Unslop’s gradients/cards/badges warnings are review heuristics, not mandatory bans; retain approved brand direction. citeturn449779search1turn449779search2 | Visual audit distinguishes real inconsistency from deliberate approved identity. | Founder/aesthetic |
| UX-VIS-004 | **Hierarchy before decoration.** Salience should correspond to task importance. Preattentive features attract attention; they therefore should not be sprayed across low-priority controls. citeturn805645search3 | One clear primary emphasis per local task region unless the workflow genuinely has co-equal actions. | Baseline heuristic |
| UX-VIS-005 | **Chart encodings favour perceptual accuracy.** For quantitative comparison, position/length are generally safer encodings than area or colour intensity, consistent with Cleveland and McGill’s experimental work. citeturn805645search1 | Charts justify less accurate encodings when exact comparison matters. | Conditional |
| UX-A11Y-001 | **All functionality keyboard-operable.** Windows guidance calls for keyboard access and visible focus; WCAG also requires keyboard accessibility for web-rendered surfaces. citeturn564964search9turn741571search4turn564964search7 | Critical workflows pass keyboard-only testing without mouse/touch. | Mandatory baseline |
| UX-A11Y-002 | **Programmatic names, roles, states and values.** Windows apps should expose them through UI Automation; web surfaces should use appropriate semantics. citeturn564964search12 | Screen-reader inspection confirms meaningful announcements. | Mandatory baseline |
| UX-A11Y-003 | **Visible focus and logical focus movement.** Temporary UI must not lose focus; Fluent guidance explicitly calls this out. citeturn762224search1turn741571search1 | Focus is always discoverable; tab/arrow order follows logical interaction. | Mandatory baseline |
| UX-A11Y-004 | **Never rely on colour alone.** Windows and Fluent guidance both require additional cues. citeturn564964search10turn762224search3 | Every semantic colour state has text/icon/shape or other perceivable differentiation. | Mandatory baseline |
| UX-A11Y-005 | **Contrast follows applicable standard.** WCAG 2.2 AA specifies 4.5:1 normal text, 3:1 large text and non-text requirements; desktop implementation should additionally be validated under Windows contrast themes. citeturn564964search7turn564964search12 | Automated contrast scan plus visual high-contrast/forced-colour inspection. | Mandatory where applicable |
| UX-A11Y-006 | **Scaling and resizing must not destroy workflows.** Windows guidance asks for high-DPI/scaling support and Microsoft recommends testing 200% text scaling. citeturn564964search9turn741571search7 | No clipped critical labels/actions at tested DPI/text scale/window widths. | Mandatory baseline |
| UX-A11Y-007 | **Respect reduced-motion needs.** Fluent recommends a no-motion path and avoiding distracting/jarring motion. citeturn762224search2 | Reduced-motion preference eliminates nonessential animation without hiding status. | Mandatory when motion exists |
| UX-A11Y-008 | **Dragging needs an accessible alternative when nonessential.** WCAG 2.2 added an AA dragging criterion for web content; use the same principle for custom desktop interactions when practical. citeturn564964search7 | Reordering/resizing/action can be performed without precision drag when technically appropriate. | Conditional |
| UX-INT-001 | **Modal dialogs have explicit focus lifecycle.** WAI-ARIA APG specifies focus moves into a modal, stays within it, `Escape` normally closes it, and focus returns logically afterwards. Treat as a strong cross-platform interaction reference rather than blindly applying web ARIA to native controls. citeturn741571search5 | Automated/manual focus-open/Tab/Shift-Tab/Escape/close/return test. | Baseline for modal overlays |
| UX-INT-002 | **Menus and composite widgets use appropriate inner navigation.** Windows recommends Tab between controls and arrow navigation inside controls such as lists/menus. citeturn741571search0turn741571search2 | Keyboard behaviour matches component contract. | Conditional |
| UX-INT-003 | **Do not steal focus.** Automatic background updates should not unexpectedly move keyboard/screen-reader focus. Windows focus guidance makes control of focus fundamental to non-pointer operation. citeturn741571search1 | Background completion cannot hijack current editing/navigation. | Baseline |
| UX-INT-004 | **Pointer targets must be usable, but do not invent one desktop magic number.** Fitts supports larger/easier targets; WCAG 2.2 provides a 24×24 CSS-pixel web minimum with exceptions. Native Wayfinder controls should follow its actual framework/platform metrics. citeturn665969search0turn564964search7 | Framework/platform target guidance documented and tested. | Baseline |
| UX-INT-005 | **Responsive behaviour is based on window space, not monitor assumptions.** Microsoft explicitly recommends designing to app-window space and supports resize/reflow/adaptive patterns. citeturn741571search7turn741571search8 | Representative minimum/normal/wide window scenarios tested. | Baseline desktop |
| UX-COPY-001 | **Action labels describe action/consequence.** Avoid vague “magic”, “do it” or implementation language when a concrete verb exists. Fluent advocates concise, descriptive meaningful text. citeturn762224search1turn449779search2 | Buttons and errors make sense without nearby developer context. | Baseline |
| UX-COPY-002 | **Long/localised content is a first-class state.** Do not infer English-length UI. Accessibility and responsive guidance require layouts that reflow rather than hiding needed information. citeturn762224search1turn741571search8 | Long strings, RTL/CJK where supported, 200% text, dates/numbers and missing translations tested. | Conditional to locale support |
| UX-ETH-001 | **No deceptive choice architecture.** The FTC identifies hidden terms, difficult cancellation and privacy steering as dark-pattern categories. citeturn735457search8turn735457search9 | Accept/decline, connect/disconnect, permissions and deletion are comprehensible and not asymmetrically obstructed. | Mandatory ethical baseline |
| UX-AI-001 | **State capabilities and limitations accurately.** HAX guideline 1 and 2 require making clear what an AI can do and how well it can do it. citeturn564964search2 | Onboarding and contextual UI do not imply unsupported autonomy/certainty. | AI baseline |
| UX-AI-002 | **Invocation, dismissal and correction must be efficient.** HAX guidelines 7–9 explicitly address these. citeturn564964search2 | User can invoke, stop/dismiss and correct without restarting the whole workflow where supported. | AI baseline |
| UX-AI-003 | **Uncertainty narrows scope instead of fabricating confidence.** HAX recommends scoping services when in doubt; PAIR treats explainability/trust and graceful failure as distinct design concerns. citeturn564964search2turn564964search5 | Uncertainty produces clarification, bounded action or explicit uncertainty—not fake certainty. | AI baseline |
| UX-AI-004 | **Consequential external actions expose consequence before approval.** HAX asks systems to convey consequences and provide controls. citeturn564964search2 | Approval view names action, target, scope and material effect. | Mandatory for consequential tools |
| UX-AI-005 | **Streaming is accessible and non-disruptive.** WAI-ARIA identifies chat logs as live-region use cases and provides mechanisms for dynamic announcements; implementations must avoid announcing every token if that produces unusable verbosity. citeturn735457search7 | Screen-reader test confirms useful chunked announcements without focus theft or token-by-token noise. | Conditional to renderer |
| UX-AI-006 | **Progress must be truthful.** A determinate indicator is only used when completion is genuinely measurable; otherwise show activity/state rather than invented percentages. This follows the HAX emphasis on accurate capability/behaviour communication. citeturn564964search2 | No fabricated percent, stage or ETA. | AI baseline |
| UX-AI-007 | **Design for appropriate reliance, not maximum trust.** Recent reviews distinguish perceived trust from reliance and find context-sensitive effects of explanations and trust interventions. citeturn735457search2turn735457search4 | Evaluation measures whether users know when to verify/override AI, not “trust score” alone. | AI baseline |
| UX-AI-008 | **Memory is inspectable and correctable when product policy permits.** This follows HAX correction/global-control principles and PAIR feedback/control guidance. citeturn564964search2turn564964search5 | User can understand relevant remembered context and apply approved correction/deletion controls. | Product-policy dependent |
| UX-AI-009 | **Tool execution detail is progressively disclosed.** Users need consequence/status while low-level logs are usually secondary; HAX supports context, explanation and user control rather than permanent technical overload. citeturn564964search0turn564964search2 | Essential state visible; technical trace accessible without dominating main workflow. | Baseline heuristic |
| UX-AI-010 | **Do not anthropomorphise beyond evidence or product intent.** Research on appropriate trust finds anthropomorphism effects context-dependent, not a universal way to improve appropriate reliance. citeturn735457search2 | Copy does not imply sentience, certainty or responsibility the system does not possess. | Founder/ethical |

### Severity model

Use four severity classes rather than one generic “design issue” bucket:

| Severity | Meaning |
|---|---|
| **Blocking** | Prevents task completion, accessibility, informed consent, safe external action or causes material data/action risk. |
| **Major** | Produces substantial confusion, broken keyboard/focus behaviour, lost work, unrecoverable state or severe inconsistency. |
| **Moderate** | Causes measurable friction, poor hierarchy, unnecessary cognitive load or avoidable visual inconsistency. |
| **Craft** | Visual refinement or aesthetic-quality issue that does not materially impair task completion. |

This prevents an agent from equating “purple gradient detected” with “keyboard user cannot reach the Approve button”. That distinction is essential because WCAG/Windows accessibility requirements have a very different authority from Unslop’s style heuristics. citeturn564964search7turn564964search12turn449779search2

## Component, state and AI interaction matrix

A coding agent should never design a component by considering only its “default screenshot”. Mature design systems explicitly specify hover, focus, selected, disabled, read-only, error, warning and other states; Carbon’s component contribution checklist also asks designers to document overflow, responsiveness, focus flow and all configurations. citeturn762224search8

Use the following matrix as the minimum state-discovery mechanism:

| Component/surface | States that should be considered | Commonly forgotten behaviours |
|---|---|---|
| Button | default, hover, focus, pressed, disabled, loading | repeated activation, keyboard Enter/Space, disabled reason, destructive styling |
| Text/composer | empty, focus, typing, validation, attachment, sending, offline, restored draft | multiline growth, paste, IME, undo/redo, keyboard shortcut conflicts, long input |
| Chat message | streaming, complete, error, partial, cancelled, edited, cited | selection/copy, code blocks, long URLs, citations, focus during stream, retry |
| Sidebar/navigation | normal, selected, hover, focus, collapsed, overflow | keyboard order, resizing, narrow window, long names, tooltip/accessibility label |
| Dialog | opening, focused, validation, processing, closing | initial focus, focus trap, Escape semantics, focus restoration, long content |
| Popover/menu | opening, no selection, selected, nested, overflow | arrow navigation, light dismiss, screen edge placement, Escape, focus return |
| Toast/notification | informative, success, warning, error, actionable | duration, screen-reader announcement, duplicate stacking, important message persistence |
| List/table | loading, populated, empty, error, filtered-empty, partial | keyboard selection, sorting, truncation, horizontal overflow, virtualisation, context menu |
| Split pane | default, resizing, min/max, collapsed | keyboard alternative, restored sizes, DPI/window resize |
| File/artifact preview | loading, supported, unsupported, large, corrupted, unsafe | zoom, selection/copy, open externally, download/export, permission/error state |
| Connector | disconnected, authorising, connected, expired, permission-changed, error | OAuth return, account identity, disconnect, re-auth, scope explanation |
| Workflow | draft, scheduled, running, paused, failed, retrying, cancelled, completed | timezone, next run, duplicate state, history, recovery |
| Memory item | inferred, explicit, conflicted, stale, corrected, deleted | provenance, scope, effect of correction/deletion, privacy |
| Tool execution | queued, running, waiting approval, paused, failed, partial, succeeded | exact action/target, cancellation semantics, retry consequences |
| Permission/approval | ordinary, dangerous, denied, expired | scope, consequences, alternatives, persistence of choice |
| Settings | default, changed, invalid, saved, unsaved, reset | searchable labels, keyboard operation, persistence, restart-required indication |

For ordinary overlays, a strong cross-platform interaction contract is: move focus inside on open, keep focus within true modal UI, allow appropriate `Escape` dismissal, and return focus to the invoker or a logical successor. WAI-ARIA describes this explicitly, while Fluent says focus should not be “lost” when temporary UI closes. citeturn741571search5turn762224search1 Native framework conventions take precedence where they intentionally differ.

For keyboard navigation, Windows guidance differentiates traversal between controls with Tab/Shift+Tab from “inner navigation” with arrow keys inside structures such as lists and menus. It also notes that menu popups may open in different physical directions, so keyboard semantics should not be tied naïvely to whether the popup visually opens above or below. citeturn741571search0turn741571search2 This is exactly the sort of small requirement a persistent design knowledge catalogue should catch.

For resizing, do not test only at a screenshot’s development resolution. Windows guidance says responsive decisions should be made from **available app-window size**, not physical monitor size, and explains effective-pixel scaling across DPI plateaus. citeturn741571search7 A Wayfinder UI audit should therefore include minimum supported window size, typical laptop size, wide desktop, 125/150/200% scaling, theme changes and multi-monitor movement if the actual framework/application supports those conditions.

### AI-specific scenarios

**Streaming response.** The message should expose a stable identity while content grows, avoid shifting focus, support copying completed text, surface cancellation only if cancellation actually exists, distinguish cancellation from failure, and avoid overwhelming assistive technology with announcements. WAI-ARIA live-region semantics explicitly include chat logs, but implementation should be tested with actual screen readers rather than assuming `aria-live` alone solves the experience. citeturn735457search7turn564964search12

**Tool approval.** The critical UX is consequence comprehension, not a pretty modal. The UI should say what action will occur, which resource/account/file is affected, whether the action is external or destructive, the scope of permission and what denying it means. HAX specifically recommends conveying consequences and global controls; FTC dark-pattern guidance argues against making refusal, cancellation or privacy-protective choices artificially difficult. citeturn564964search2turn735457search9

**Long-running task.** Separate current activity, measurable progress, next required user action and execution history. Never map token streaming to a fake “73% complete” indicator. Pause, resume, cancel and retry must match real execution semantics, because inaccurate controls damage user mental models and create false expectations. HAX emphasises clear capability boundaries and efficient correction/dismissal, and PAIR devotes a complete chapter area to errors and graceful failure. citeturn564964search2turn564964search5

**Memory.** “Wayfinder remembers this” should expose enough provenance/scope to allow informed correction. Do not turn memory into invisible personalisation that silently changes behaviour. HAX recommends remembering recent interactions, adapting cautiously, enabling granular feedback, providing controls and notifying users about meaningful changes. citeturn564964search2

**Background workflow.** When a workflow executes while the user is elsewhere, completion should not steal focus. Notification priority should correspond to whether the user needs to intervene. Interruption research shows that interruptions impose task-resumption costs, supporting restraint around nonessential foreground interruptions. citeturn665969search6turn665969search7

**Uncertain AI answer.** Showing a confidence percentage is not automatically helpful; reviews of appropriate trust find explanation/confidence interventions context-sensitive, and the correct target is appropriate reliance rather than simply greater trust. citeturn735457search2turn735457search4 Prefer uncertainty that informs action: what is uncertain, why it matters, what can be verified and whether the user should approve a consequential step.

## Operational methodology for two founders and coding agents

The methodology should be deliberately lighter than a design organisation’s process while still forcing the AI to inspect the real interface rather than hallucinate quality from source code.

### Design work classes

| Change class | Required process |
|---|---|
| **Micro-fix** | Inspect existing component/design rule → implement → keyboard/state check → rendered before/after inspection → targeted test. |
| **Ordinary UI feature** | User job/flow → component reuse → interaction/state matrix → baseline requirements → implementation → rendered review → accessibility/functional tests → update design knowledge if needed. |
| **Consequential UX change** | User/problem definition → alternatives → flow/IA → founder approval → interaction states → prototype/implementation → usability/accessibility validation → design decision record. |
| **Visual redesign/brand change** | Current-state audit → product/brand direction → references/anti-references → founder approval → token/component change plan → incremental implementation → visual regression/usability review. |

This proportionality follows the lifecycle spirit of ISO 9241-210 without imposing a heavyweight formal process on every small change. The standard covers human-centred design throughout a system lifecycle but explicitly does not prescribe every method. citeturn255658search0

### Design Definition of Ready

Before an ordinary UI feature is implemented, the agent should know the user job, affected surface, existing component/tokens to reuse, normal and failure states, applicable interaction/accessibility requirements, acceptance criteria and any founder-level decisions. A feature should not require pixel-perfect mockups to be “ready”; it requires enough state/behaviour clarity to avoid inventing consequential interaction decisions during coding.

For consequential changes, additionally establish information architecture, external-action consequences, permission/privacy implications, expected task flow and what success will be measured by. HAX and PAIR both advocate planning AI behaviour and failure before implementation rather than retrofitting it afterwards. citeturn564964search1turn564964search5

### Design Definition of Done

“Looks fine in a screenshot” is never enough. Done should mean the relevant normal/empty/loading/error/partial states exist; keyboard/focus behaviour was exercised; accessibility semantics were inspected; approved tokens/components are used; representative resizing/theme/scaling was checked; realistic content and long content were tried; rendered before/after screens were reviewed; functional tests passed; no unsupported claim of usability was made; and substantive new knowledge/design decisions were recorded.

The distinction between automated and manual evidence matters. Carbon explicitly combines token/state specifications with accessibility checks, while GOV.UK’s accessibility strategy performs manual testing and stresses user research with disabled users. citeturn762224search8turn762224search10 Automated tooling can catch contrast, accessible-name and structural failures; a screenshot can expose spacing and hierarchy regressions; neither proves that someone understands an approval flow.

### Three kinds of verification

**Deterministic verification** should include compiler/type checks, tests, token/lint rules, accessible-name checks where tooling supports them, contrast tests, keyboard automation where reliable, visual-regression snapshots and state/component tests.

**Heuristic review** should inspect hierarchy, grouping, density, copy, unnecessary decoration, consistency, affordance clarity, state legibility and anti-slop indicators. This is where selected Unslop/Impeccable rules belong. citeturn449779search2turn888174search1

**Human validation** should cover ambiguous information architecture, important flows, brand quality, consequential approvals and actual usability. Human-centred ISO guidance and GOV.UK’s testing strategy both treat human evaluation as something more than automated conformance. citeturn255658search0turn762224search10

### Screenshot-driven agent workflow

A strong coding-agent workflow for UI should be:

**inspect existing UI → capture reference → read design context → identify affected states → implement smallest coherent change → render real UI → compare visually → exercise interaction → run deterministic checks → capture evidence → update knowledge.**

Unslop already embodies two particularly good habits: audit the rendered screen before editing and establish direction before changing style. citeturn576282view0 Impeccable likewise formalises shaping, critique, audit and polish as separate modes rather than treating them as one vague “make it better” command. citeturn576282view1

The agent should not make visual edits only by reading CSS/XAML/React code. Runtime rendering can reveal wrapping, DPI, clipped labels, incorrect control states and spacing relationships that source inspection cannot reliably establish.

### Design decision authority

The AI should independently handle existing token/component reuse, routine platform conventions, standard component states, accessible labels, safe error handling, keyboard/focus correctness, obvious layout defects, regression tests and obvious copy clarification inside approved intent.

Founder approval should be required for brand direction, design-system replacement, major information architecture, new global navigation, major workflow changes, new permission philosophy, changed privacy disclosure, changed approval semantics, material automation/autonomy changes, new behaviour that expands feature scope and any aesthetic direction that intentionally departs from established Wayfinder identity.

This boundary is particularly important in AI interfaces because HAX and appropriate-reliance research make clear that interaction design affects expectations of capability and control, not just presentation. citeturn564964search2turn735457search2

## Codex integration architecture

Do **not** create a second isolated engineering system. Add a UI/UX branch underneath the system you already established.

A sensible adaptable structure is:

```text
AGENTS.md

docs/
  engineering/
    DEVELOPMENT-METHODOLOGY.md
    AI-AND-FOUNDER-DECISIONS.md
    UI-UX-METHODOLOGY.md

  design/
    DESIGN.md
    DESIGN-SYSTEM.md
    COMPONENT-INVENTORY.md
    DESIGN-DECISIONS/
    AUDITS/
    evidence/

  engineering-knowledge/
    ...
    ui-ux/
      catalogue.yaml
      psychology.yaml
      interaction.yaml
      accessibility.yaml
      desktop.yaml
      ai-interaction.yaml
      visual-quality.yaml
      copy.yaml

  research/
    ...
    ui-ux/
      handbook.md
      evidence-matrix.md
      source-index.yaml
      external-skills.md
      research-prompts/

skills/
  ...
  ui-ux-requirements-discovery/
  ui-visual-quality/
  interaction-audit/
  accessibility-audit/
  desktop-ui-conventions/
  human-ai-interaction/
  design-system-consistency/
  ui-copy-review/
  visual-verification/
  ux-evaluation/
  design-knowledge-maintenance/
```

The actual coding agent should first inspect your repository and adapt these paths rather than blindly creating them.

### `DESIGN.md`

A root or well-known `DESIGN.md` is worth considering because it gives agents a compact persistent design context analogous to the role `AGENTS.md` plays for engineering routing. Impeccable is a current example of this pattern, using persistent product/design context so later operations do not have to reconstruct design direction every time. citeturn576282view1turn888174search3

`DESIGN.md` should contain only durable high-level context: Wayfinder’s visual character, approved design principles, platform orientation, typography choices, semantic colour roles, density philosophy, motion philosophy, major layout patterns, component source of truth, references/anti-references and exact paths to detailed design knowledge. It should **not** become a thousand-line requirements catalogue.

### Design-system data

Maintain semantic tokens rather than dozens of arbitrary styling values. Fluent’s token model is a useful reference: context-agnostic global tokens feed semantic/alias tokens, supporting theme changes and accessibility while preserving shared language across design and code. citeturn762224search0 Whether Wayfinder actually uses Fluent tokens should depend on its stack and existing design decisions.

Maintain a **component inventory** containing each reusable component, implementation path, states, keyboard contract, accessibility contract, variants, token dependencies, common usages and screenshot/test references. Carbon’s component checklist is a strong model for why states, behaviour, measurements and focus flow should be specified explicitly. citeturn762224search8

### UI/UX skills

The capability architecture should be:

| Capability | Trigger | Primary responsibility |
|---|---|---|
| UI/UX requirements discovery | Any new UI-affecting feature | Retrieve applicable design obligations before implementation |
| Visual-quality / anti-slop | New/redesigned rendered UI | Detect generic/incoherent visual decisions; preserve approved identity |
| UX psychology | Flow/hierarchy/choice complexity issue | Apply evidence cautiously; flag hypotheses rather than “laws” |
| Interaction audit | New/changed interactive controls | States, keyboard, focus, dismissal, feedback, undo/recovery |
| Accessibility audit | Every UI change baseline; deeper on consequential UI | Keyboard, semantics, contrast, scaling, motion, assistive technology |
| Windows desktop conventions | Windows window/chrome/input behaviour | Native expectations, resizing, DPI, keyboard, system themes |
| Human-AI interaction | Any AI output/tool/memory/approval/workflow UI | Capability expectations, uncertainty, correction, control, reliance |
| Design-system consistency | New component/style | Tokens, variants, component reuse and design debt |
| UI copy | Labels, errors, onboarding, approval text | Concrete language, consequences, clarity, localisation resilience |
| Visual verification | After UI implementation | Render/screenshot, compare, inspect states/theme/window sizes |
| UX evaluation | Significant flow | Heuristic evaluation, cognitive walkthrough, usability protocol |
| Design-knowledge maintenance | New verified insight/exception | Deduplicate, source and retain reusable knowledge |

Do not necessarily make these twelve folders. If an existing Wayfinder skill already covers accessibility or screenshot inspection, extend or reference it rather than introducing a second authority.

### Integrating with Automatic Change-Impact Analysis

The existing change-impact skill should receive new trigger mappings such as:

```yaml
ui_change_triggers:
  new_interactive_control:
    consult:
      - interaction
      - accessibility
      - design-system
      - visual-verification

  new_window_or_panel:
    consult:
      - desktop
      - interaction
      - accessibility
      - layout
      - task-continuity

  ai_tool_execution_ui:
    consult:
      - human-ai-interaction
      - permissions
      - interaction
      - accessibility

  memory_ui:
    consult:
      - human-ai-interaction
      - privacy
      - correction-control
      - accessibility

  workflow_scheduler:
    consult:
      - interaction
      - error-recovery
      - timezone
      - notifications
      - accessibility
```

The optional workflow remains: for a meaningful UI change, Codex asks once whether you want the **extended UI/UX impact analysis**. Whether you say yes or no, the baseline mandatory checks still apply.

### AGENTS.md routing rule

Add something conceptually like this once real paths are known:

> For every change that affects visible UI, interaction, user-facing copy, navigation, AI feedback, approvals, permissions, accessibility, window behaviour or design-system components, load the UI/UX methodology and applicable design knowledge before implementation. Apply baseline accessibility and interaction-correctness requirements automatically. Offer extended UI/UX change-impact analysis once for each distinct UI-affecting task. Use the design source of truth and existing components before introducing new visual patterns. After implementation, inspect the actual rendered interface and relevant states; source-code inspection alone is insufficient evidence of UI quality. Record newly verified reusable design knowledge through the design-knowledge-maintenance procedure. Do not alter brand direction, information architecture, consequential interaction semantics or design-system foundations without founder approval.

### Codex master setup prompt

```text
You are extending Wayfinder’s existing engineering knowledge and agent-governance system with a UI/UX design intelligence layer.

Do not replace or duplicate the existing AGENTS.md, engineering knowledge catalogue, research library, development methodology, decision-authority framework, skills or Automatic Change-Impact Analysis. Inspect them first and integrate with their existing conventions.

This phase has six objectives:

1. Read the supplied Wayfinder UI/UX Research Handbook completely, then independently extend and verify it using primary standards, HCI research, Windows guidance, mature design systems and relevant open-source design-agent skills.

2. Audit the current repository’s UI architecture, design documents, design system, tokens, reusable components, styles, accessibility infrastructure, screenshot/testing infrastructure and existing engineering skills. Distinguish implemented, planned, unknown and proposed design behaviour.

3. Create a persistent UI/UX knowledge layer inside the existing engineering-knowledge structure. Store requirements with stable IDs, applicability triggers, evidence, exceptions, severity, acceptance criteria, test methods, implementation status and decision authority. Separate mandatory accessibility/interaction requirements from heuristics, aesthetic preferences, research hypotheses and founder decisions.

4. Establish an operational UI/UX methodology covering user jobs and flows, interaction-state specification, component reuse, token consistency, implementation, screenshot-driven visual verification, keyboard and assistive-technology testing, accessibility, AI-interaction evaluation, usability validation and design-knowledge maintenance. Define proportional workflows for micro-fixes, ordinary features, consequential UX changes and redesigns.

5. Create or integrate the engineering skill capabilities required for UI/UX requirements discovery, visual-quality/anti-slop review, UX psychology, interaction audit, accessibility, Windows conventions, human-AI interaction, design-system consistency, UI copy, visual verification, UX evaluation and design-knowledge maintenance. Audit and reuse existing skills before creating new ones. External skills such as Unslop, Impeccable, Anthropic frontend-design and UI/UX Pro Max are references, not automatic dependencies; verify licences and preserve attribution where copied.

6. Connect UI/UX knowledge to the existing Automatic Change-Impact Analysis and AGENTS.md. For meaningful UI-affecting changes, preserve the existing once-per-change opt-in offer for extended impact analysis. Mandatory accessibility, correctness, truthful status and safe interaction requirements remain baseline even if extended analysis is declined.

Create a dependency-aware persistent TASKS.md before performing implementation work.

TASKS.md must divide this setup into resumable phases including:
- repository/design-system audit
- supplied research analysis
- independent research extension
- external skill audit
- design knowledge catalogue
- component/state inventory
- UI/UX methodology
- decision-authority integration
- skill integration
- change-impact integration
- AGENTS.md routing
- deterministic validation
- dry-run scenario verification

For every task include:
ID, objective, dependencies, required inputs, exact expected outputs, acceptance criteria, verification, status, founder decisions, and recommended model/reasoning effort as optional guidance.

Do not implement unrelated Wayfinder features during this setup.
Do not silently redesign the product.
Do not assume the repository uses any particular UI framework.
Do not claim automated checks or screenshots prove usability.
Do not convert aesthetic heuristics into mandatory standards.
Do not invent research sources or successful test results.

For now, inspect the repository and supplied material and create/validate TASKS.md only. Stop after reporting the recommended model/effort for the next task.
```

### Narrow repo-aware research prompts

These should be saved in the research system so Codex can extend knowledge without repeating the entire master research project.

```text
DESKTOP INTERACTION RESEARCH

Inspect Wayfinder’s actual desktop UI framework and supported Windows versions first. Research the framework’s current authoritative guidance for windowing, title bars, focus, keyboard input, shortcuts, menus, context menus, dialogs, drag/drop, clipboard, DPI, text scaling, themes, high contrast, multiple monitors, multiple windows, resize/minimum size and accessibility APIs.

Compare findings with existing code and design documentation.

Output only:
- newly applicable requirements
- current implementation evidence
- gaps
- acceptance tests
- sources/version/date
- requirements requiring founder decisions

Do not import web-only patterns as native desktop requirements without justification.
```

```text
HUMAN-AI UX RESEARCH

Audit Wayfinder surfaces involving chat, tool calls, approvals, memory, workflows, connectors, artifacts, background tasks and permissions.

Research primary HCI/Human-AI literature and official guidance on capability communication, mental models, uncertainty, explanations, appropriate reliance, automation bias, invocation, dismissal, correction, interruption, consequence communication, progressive disclosure, user control and failure recovery.

For each finding:
- distinguish replicated/evidence-backed finding, guideline, hypothesis and product choice
- map it to a concrete Wayfinder trigger
- define measurable acceptance criteria
- identify founder decisions
- identify whether the requirement already exists
- provide DOI/source and limitations
```

```text
VISUAL CRAFT RESEARCH

Audit the actual rendered Wayfinder UI and current design system before recommending changes.

Evaluate Unslop, Impeccable, Anthropic frontend-design and other relevant design-agent systems against Wayfinder’s existing identity.

Identify useful reusable heuristics for:
spacing, alignment, hierarchy, typography, colour, iconography, density, surfaces, radius, elevation, motion, visual states, microcopy, generic AI visual patterns and arbitrary styling.

Do not treat aesthetic preferences as accessibility or usability standards.
Do not redesign approved brand decisions.
Record source licence and attribution obligations for anything adapted.
```

```text
ACCESSIBILITY RESEARCH

Using Wayfinder’s actual framework and supported platforms, map WCAG 2.2, current Windows accessibility guidance, UI Automation requirements and relevant EN 301 549 provisions to concrete application requirements.

Pay particular attention to:
keyboard-only operation
focus lifecycle
accessible names/roles/states
screen-reader announcements
streaming content
contrast/high contrast
text/DPI scaling
motion
drag alternatives
time limits
authentication
errors
custom controls
notifications

Separate web-specific criteria from native-desktop equivalents.
Produce executable/manual test procedures and identify which checks cannot be automated.
```

```text
DESIGN KNOWLEDGE TRANSFORMATION

Read all UI/UX research outputs and the existing engineering knowledge schema.

Deduplicate findings and convert only verified reusable findings into structured design requirements.

Every requirement must contain:
stable ID
title
category
applicability
trigger
rationale
authority level
evidence/source IDs
exceptions
anti-pattern examples
acceptance criteria
test method
severity
decision authority
related engineering requirements
related skills
implementation status
last verification date

Keep aesthetic preferences and research hypotheses in separate fields/categories rather than marking them mandatory.
```

```text
UI/UX DRY-RUN VERIFICATION

Without implementing product functionality, simulate the repository’s agent workflow for:
- add a settings toggle
- add a dialog
- add a separate app window
- add a connector
- change chat streaming
- add a tool approval
- alter memory controls
- add scheduled workflow UI
- fix one spacing bug
- request a visual redesign
- explicitly decline extended UI/UX impact analysis

For each scenario verify:
AGENTS.md routing
baseline requirements
whether extended analysis is offered correctly
design knowledge retrieval
skill selection
founder approval boundaries
test selection
visual verification
knowledge-maintenance path

Report missing links and conflicting instructions.
```

## Source library, evidence coverage and research gaps

The source library should use an evidence hierarchy rather than treating every link equally.

| Domain | Primary references | Evidence status and use |
|---|---|---|
| Human-centred process | ISO 9241-210:2019, confirmed current by ISO in 2025. citeturn255658search0 | High-authority process standard; useful for lifecycle/process, not detailed component design. |
| Interaction principles | ISO 9241-110:2020, confirmed current by ISO in 2025. citeturn255658search1turn255658search2 | High-authority general interaction framework; intentionally technology-independent. |
| Accessibility | WCAG 2.2. citeturn564964search7turn564964search8 | Normative for web content; many principles useful elsewhere, but native desktop applicability must be mapped rather than assumed. |
| European ICT accessibility | EN 301 549 V4.1.1 was published September 2026; the EU page notes harmonisation status is version-specific, so legal applicability must be checked separately. citeturn255658search8turn255658search4 | Strong desktop-software accessibility reference; do not assume the newest edition is automatically the harmonised legal edition. |
| Windows UI | Microsoft Windows app best practices, keyboard/focus/titlebar/responsive guidance. citeturn564964search9turn741571search0turn741571search7turn564964search11 | Primary platform guidance; exact relevance depends on Wayfinder’s framework. |
| Windows accessibility | Microsoft Windows accessibility and inclusive-software guidance. citeturn564964search10turn564964search12 | Primary Windows accessibility reference. |
| Component accessibility | WAI-ARIA APG. citeturn741571search5turn741571search6 | Strong behavioural reference for web-rendered components; native controls should use platform semantics. |
| Human-AI guidelines | Amershi et al., CHI 2019, DOI `10.1145/3290605.3300233`. citeturn564964search13 | Peer-reviewed, empirically validated guideline synthesis; highly applicable to Wayfinder. |
| AI design practice | Microsoft HAX and Google PAIR. citeturn564964search0turn564964search5 | Strong practitioner frameworks grounded in research; still require product-specific evaluation. |
| Appropriate reliance | Mehrotra et al. 2024, DOI `10.1145/3696449`; Qu et al. 2026, DOI `10.1080/00140139.2026.2767601`. citeturn735457search4turn735457search2 | Current synthesis; warns against equating trust with good reliance. |
| Motor interaction | Fitts 1954, DOI `10.1037/h0055392`. citeturn665969search0 | Foundational empirical model; use qualitatively/quantitatively where task matches assumptions. |
| Choice reaction | Hick 1952, DOI `10.1080/17470215208416600`. citeturn665969search2 | Foundational; not a justification for arbitrary limits on menu item counts. |
| Working memory | Miller 1956, DOI `10.1037/h0043158`; Cowan 2001, DOI `10.1017/S0140525X01003922`. citeturn989417search2turn989417search4 | Useful evidence against simplistic “7 items” design folklore. |
| Cognitive load | Sweller 1988, DOI `10.1207/s15516709cog1202_4`. citeturn989417search0 | Strong learning/problem-solving evidence; interface applications require interpretation. |
| Perceptual grouping | Palmer 1992, DOI `10.1016/0010-0285(92)90014-S`. citeturn805645search5 | Direct evidence for common-region grouping. |
| Attention | Treisman & Gelade 1980, DOI `10.1016/0010-0285(80)90005-5`. citeturn805645search3 | Foundational attention research; apply cautiously to visual hierarchy. |
| Change blindness | Rensink, O’Regan & Clark 1997, DOI `10.1111/j.1467-9280.1997.tb00427.x`. citeturn805645search7 | Supports explicit cues for meaningful state changes. |
| Interruption | Trafton et al. 2003, DOI `10.1016/S1071-5819(03)00023-5`. citeturn665969search6 | Relevant to background agent work and preserving task context. |
| Information scent | Pirolli & Card 1999, DOI `10.1037/0033-295X.106.4.643`. citeturn805645search8 | Useful for navigation/search labels and discoverability. |
| Data graphics | Cleveland & McGill 1984, DOI `10.1080/01621459.1984.10478080`. citeturn805645search1 | Empirical basis for choosing visual encodings. |
| Dark patterns | US FTC 2022 *Bringing Dark Patterns to Light*. citeturn735457search8turn735457search10 | Authoritative consumer-protection perspective; useful for permissions, privacy and cancellation UX. |
| Design tokens | Fluent 2 tokens. citeturn762224search0 | Strong Microsoft design-system example; not a requirement to adopt Fluent. |
| Component specification | Carbon component checklist. citeturn762224search8 | High-quality operational example for states/behaviour/accessibility. |
| Visual-agent craft | Unslop, CC BY 4.0. citeturn576282view0turn449779search2 | Useful craftsmanship heuristic set; attribution required, not empirical standard. |
| Design-agent methodology | Impeccable, Apache 2.0. citeturn888174search0turn888174search3 | Useful agent workflow, persistent design context and anti-pattern tooling. |
| Aesthetic agent skill | Anthropic frontend-design, Apache 2.0. citeturn888174search4turn888174search5 | Good concise aesthetic-direction reference. |
| Broad agent dataset | UI/UX Pro Max 2.15.0, MIT. citeturn888174search6turn888174search7 | Discovery resource; database breadth is not evidence authority. |

The main unresolved research gap is **repository-specific applicability**. We have not inspected Wayfinder’s real UI framework, current token system, reusable components, accessibility tree, screenshot tooling or actual interaction implementation, so any framework-specific requirement is presently `UNKNOWN`, not `MISSING`. The correct next research step inside Codex is therefore a repository audit, not immediate installation of Unslop/Impeccable or wholesale adoption of Fluent.

A second gap is empirical validation with Wayfinder’s eventual users. Standards and HCI studies can tell the coding agent what to consider, but they cannot determine whether your particular conversation navigation, approval model or memory UI is actually comprehensible. ISO human-centred design explicitly frames human evaluation as part of the lifecycle, and GOV.UK’s mature accessibility practice still combines standards with manual testing and research involving disabled users. citeturn255658search0turn762224search10

A third gap concerns **AI interaction research moving faster than traditional UI guidance**. Current 2024–2026 reviews show continuing disagreement over definitions and interventions for appropriate trust/reliance, and explanation or confidence cues can behave differently by task. citeturn735457search4turn735457search2 Wayfinder’s catalogue should therefore store source dates and mark uncertain findings as research hypotheses rather than freezing them as permanent laws.

The resulting UI/UX system should ultimately make a coding agent reason in this order:

**What is the user trying to accomplish? → What established Wayfinder design decisions already exist? → What interaction/accessibility obligations automatically apply? → What component states and failure states exist? → What psychology/evidence is genuinely relevant? → What visual-craft heuristics improve the result without erasing identity? → What decisions require the founders? → What can be tested deterministically? → What must be inspected rendered? → What still needs human validation?**

That is the UI/UX equivalent of the engineering system you already established: not an enormous checklist the founders must remember, but a **retrievable, evidence-ranked design intelligence system that makes the routine details automatic while preserving human authority over the things that define the product**.