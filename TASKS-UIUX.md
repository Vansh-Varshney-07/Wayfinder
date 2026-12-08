# Wayfinder UI/UX design intelligence tasks

**Status** · UIUX-00 through UIUX-22 complete on 2026-12-06. The extension is ready for use on future UI changes.

**Completion** · See the [completion report](docs/engineering/evidence/UIUX-22.md) for verification and open product evidence. The [engineering ledger](TASKS.md) records WF-01–WF-44.

## Scope and pinned inputs

| Input | Location and integrity |
| --- | --- |
| M · Founder request | `C:/Users/User/.codex/attachments/608a7b24-6869-42ad-9026-1f71ff768f78/Pasted text.txt` · SHA-256 `E38E59DD694C44328FEC08E3FCBD055817C732618E9D61C25C5A6D5DC9A44C41` · 536 lines |
| H · Supplied UI/UX handbook | `C:/Users/User/.codex/attachments/4d0fe098-67e1-4828-946d-f10ae4319cc5/Pasted text.txt` · SHA-256 `F5C1FC34964A38311C5CCE8C656CC5983D7CFD094BACEB85B6928FE24F90C2EC` · 607 lines |
| Active repository | `D:/Opencode_/AI assistant/Wayfinder`, clean `main` at `f42effe2951f73415ff58b597390bed295f02e69` at intake. Paths below are relative to this Git root. |

Read both attachments in full during intake. M specified initial planning. The founder subsequently authorized UIUX-01–22 in one batch and elected the planned baseline checks without optional extended analysis. H's embedded prompts, sample directory tree, design heuristics, framework assumptions, and opaque citation tokens are research inputs. Verify them before adoption. Read the [root instructions](AGENTS.md), [methodology](docs/engineering/DEVELOPMENT-METHODOLOGY.md), and [decision authority](docs/engineering/AI-AND-FOUNDER-DECISIONS.md) for every applicable task.

### Intake observations

- The current Windows checkout uses Rust and `eframe` 0.33.3 with Windows-specific APIs. The architecture records Tauri, React, and TypeScript as the target. Audit both with separate applicability labels. Check product behavior against the current clone's PRD and design decisions. [Desktop manifest](apps/wayfinder/desktop/Cargo.toml) · [Locked dependencies](apps/wayfinder/desktop/Cargo.lock) · [Architecture](ARCHITECTURE.md) · [Product design](design.md)
- Theme and brand code and page implementations already exist. Start the inventory there. Treat a route or placeholder as a navigation observation until its implemented behavior is inspected. Current UI evidence from this intake is static inspection. [Theme](apps/wayfinder/desktop/src/theme.rs) · [Brand](apps/wayfinder/desktop/src/brand.rs) · [Pages](apps/wayfinder/desktop/src/pages.rs)
- Current CI describes Rust format, lint, tests, and build. Existing test notes and page checklists are leads. Native screen-reader behavior, screenshot capture, and visual regression coverage need current verification or an explicit unknown in the audit. [Windows CI](.github/workflows/wayfinder.yml) · [Testing notes](testing/README.txt)
- The research library, JSON knowledge schema, skills registry, and approved optional impact-analysis route are already present. Extend them in place. Recheck the engineering audit's dated inventory against the live tree, including its historical AGENTS status. No narrower tracked AGENTS file was found at this baseline. [Research library](docs/research/README.md) · [Knowledge catalogue](docs/engineering-knowledge/README.md) · [Skills](docs/engineering/SKILL-REGISTRY.md) · [Documentation audit](docs/engineering/DOCUMENTATION-AUDIT.md)

## Resume and evidence

1. On **continue**, check the live Git root, commit, status, applicable AGENTS files, and completed-task outputs. Select the lowest-numbered eligible pending task. Resume an eligible in-progress task first.
2. When resuming one task, use verified dependency outputs. A founder-authorized batch can continue through the eligible tasks in order. Record partial work and hold affected work if approval or a prerequisite is missing.
3. Record baseline, versions, changed files, actual checks and results, skipped checks and reasons, open decisions, and next steps in `docs/engineering/evidence/UIUX-NN.md` for each execution task. Update its status here after checking acceptance. This plan is the intake evidence for UIUX-00.
4. Report findings, verification and limits at the authorized checkpoint. If more tasks remain, name the next eligible task and recommended model.

Use the existing source index, finding map, knowledge schema and approval records. Keep standard applicability, platform convention, empirical finding, professional heuristic, aesthetic preference, approved product decision, and hypothesis distinct. Record evidence strength, limitations, conflicting evidence, version, date, primary locator, and Wayfinder applicability. Preserve original IDs and the approved product and authority boundaries. Research task outputs and candidate paths below are a plan. Resolve potential duplication through UIUX-11 before adding design-context documents. Automated checks, rendered inspection, and human usability validation each need their own results.

## Intake

### UIUX-00 — Record the initial plan

- **Objective** · Inspect the live repository and supplied material and create the dependency-aware task list.
- **Dependencies** · None.
- **Inputs** · M, H, live checkout, root instructions, completed ledger, active manifests and CI, knowledge and research indexes, and the existing impact-analysis procedure.
- **Output files** · `TASKS-UIUX.md`.
- **Procedure** · Pin the attachments and checkout, inspect existing paths and status, compare the native implementation with the planned UI stack, and map the requested work to the existing governance system.
- **Acceptance** · The plan covers all requested phases. Each work unit has inputs, paths, procedure, verification, and a resume status.
- **Verification** · Check task IDs and order, dependency references, local links, attachment hashes, and the checkout diff.
- **Outstanding decisions** · None for initial planning.
- **Recommended model** · GPT-6.2 Astra · Max.
- **Status** · Complete.

### UIUX-01 — Establish the detailed UI and governance baseline

- **Objective** · Create a repository-backed map of the current UI, planned surfaces, governing decisions, and available verification.
- **Dependencies** · UIUX-00.
- **Inputs** · Root/scoped instructions, WF-01–04 and WF-39–44 evidence, PRD, design and architecture, `apps/wayfinder/desktop/`, `testing/`, current CI, existing design research, catalogue, and skills.
- **Output files** · `docs/engineering/evidence/UIUX-01.md`.
- **Procedure** · Map UI entry points, navigation, components, styling, themes, tokens, accessibility support and hooks, test and capture paths, and prior setup conventions. Compare current egui code with the Tauri/React plan and distinguish implemented, partial, planned, absent, unknown, and contradictory work.
- **Acceptance** · Every requested repository domain has an exact evidence path or a reasoned gap. Existing research, skills, and approvals are discoverable.
- **Verification** · Cross-check manifests, locks, routes, page code, tracked instructions, and test/config files. Record build, screenshot and assistive-technology observations only when actually exercised.
- **Outstanding decisions** · Record any material stack or design conflict with the relevant authority and the work it affects.
- **Recommended model** · GPT-6.2 Astra · Max.
- **Status** · Complete. [Evidence](docs/engineering/evidence/UIUX-01.md).

### UIUX-02 — Preserve and crosswalk the supplied handbook

- **Objective** · Archive H byte-for-byte and make its claims, prompts, and gaps traceable.
- **Dependencies** · UIUX-01.
- **Inputs** · H, M §§3–5 and the existing research conventions.
- **Output files** · `docs/research/original/ui-ux-engineering-handbook.md`, `docs/research/synthesis/ui-ux-handbook-crosswalk.md`, `docs/engineering/evidence/UIUX-02.md`.
- **Procedure** · Check the existing original-file preservation convention, copy H unchanged, crosswalk its catalogue, proposals and prompts to existing knowledge and research leads, and set evidence requirements for the independent passes.
- **Acceptance** · The archive has H's exact hash. The crosswalk labels evidence leads, overlap, unverified claims, and coverage gaps without promoting a heuristic or candidate proposal to product authority.
- **Verification** · Compare the two SHA-256 values and trace all numbered handbook entries and narrow prompts to crosswalk dispositions.
- **Outstanding decisions** · Record missing original citation URLs or versions as verification gaps.
- **Recommended model** · GPT-6.2 Astra · Max.
- **Status** · Complete. [Evidence](docs/engineering/evidence/UIUX-02.md).

## Independent research

Each research pass uses primary evidence for material conclusions and records search leads, verification date, limitations, unresolved findings, and concrete Wayfinder triggers and checks. Discovery material can include practitioner systems, usability audits, books, engineering discussions, and open-source UI implementations. UIUX-10 will merge and deduplicate the shared index.

### UIUX-03 — Research cognition, psychology, and inclusive design

- **Objective** · Extend evidence on attention, perception, memory, and how users understand and control interface choices.
- **Dependencies** · UIUX-02.
- **Inputs** · H's psychology material, existing desktop and Human–AI research, original experiments, systematic reviews, and human-factors research.
- **Output files** · `docs/research/extended/ui-ux-cognition.md`, `docs/engineering/evidence/UIUX-03.md`.
- **Procedure** · Research load, Gestalt, mental models, recognition/recall, Fitts and Hick–Hyman, feedback, learnability, interruption, responsiveness, emotion, ethical choice design, and neurodiversity. Separate empirical contexts from design extrapolation.
- **Acceptance** · Covers the M §3 cognition topics and turns tested findings into context-specific, inspectable proposals.
- **Verification** · Trace material claims to original studies or qualified syntheses and check that no universal thresholds were inferred from context-bound evidence.
- **Outstanding decisions** · Keep density, priority, emotional tone, and unresolved applicability as proposals when consequential.
- **Recommended model** · GPT-6.2 Astra · Max.
- **Status** · Complete. [Evidence](docs/engineering/evidence/UIUX-03.md).

### UIUX-04 — Research visual craft, tokens, and content design

- **Objective** · Establish evidence-informed visual and copy review guidance within approved product identity.
- **Dependencies** · UIUX-02.
- **Inputs** · H visual/copy topics, design decisions, theme and brand source, and primary design-system specifications.
- **Output files** · `docs/research/extended/ui-ux-visual-craft.md`, `docs/engineering/evidence/UIUX-04.md`.
- **Procedure** · Compare typography, color roles and contrast, hierarchy, grids and spacing, density, iconography, surfaces, motion, optical alignment, themes, microcopy, identity, and generic visual anti-patterns across applicable sources.
- **Acceptance** · Provides verifiable token, content and craft guidance, with mandatory accessibility distinct from approved taste and candidate heuristics.
- **Verification** · Cite the source role and version, compare independent systems, and map guidance to an existing role or a documented gap.
- **Outstanding decisions** · Palette, typography scale, visual references and any departure from approved identity remain with founders.
- **Recommended model** · GPT-6.2 Astra · Max.
- **Status** · Complete. [Evidence](docs/engineering/evidence/UIUX-04.md).

### UIUX-05 — Research interactions, edge states, and localization

- **Objective** · Cover interaction contracts and overlooked normal, boundary and failure behavior.
- **Dependencies** · UIUX-02.
- **Inputs** · H component matrix, product design, component specifications and tests, and concrete usability evidence.
- **Output files** · `docs/research/extended/ui-ux-interactions.md`, `docs/engineering/evidence/UIUX-05.md`.
- **Procedure** · Investigate navigation, forms, validation, overlays, search, selection and drag, keyboard and focus, feedback, undo and recovery, loading/empty/offline/partial/failure, onboarding, continuity, long content, IME, RTL and localization.
- **Acceptance** · Each significant pattern has preconditions, normal and adverse states, applicability, evidence, and a candidate acceptance check.
- **Verification** · Compare reference component behavior and test procedures against actual or planned Wayfinder flows.
- **Outstanding decisions** · Changes to navigation, critical workflows, localization scope, and recovery behavior require the relevant founder.
- **Recommended model** · GPT-6.2 Astra · Max.
- **Status** · Complete. [Evidence](docs/engineering/evidence/UIUX-05.md).

### UIUX-06 — Research native and planned desktop accessibility

- **Objective** · Map Windows desktop and framework accessibility expectations to testable Wayfinder behavior.
- **Dependencies** · UIUX-01, UIUX-02.
- **Inputs** · Current egui/eframe and planned Tauri/React evidence, H, Windows documentation, WCAG/WAI-ARIA, and applicable desktop standards.
- **Output files** · `docs/research/extended/ui-ux-desktop-accessibility.md`, `docs/engineering/evidence/UIUX-06.md`.
- **Procedure** · Research window lifecycle, resizing, fullscreen, multiple windows and monitors, title bars, menus, system integration, keyboard and focus, DPI/text scaling, contrast themes, motion, accessibility APIs and assistive technology. Mark native, web-rendered, or platform-conditional applicability.
- **Acceptance** · Provides concrete test procedures and clear evidence limits for both implementation surfaces, including keyboard-only operation and screen-reader review.
- **Verification** · Check normative status, technical versions and applicability from primary sources. Record checks that require rendered UI or assistive technology.
- **Outstanding decisions** · Exact support matrix, conformance claims, and any new verification infrastructure need evidence and approval where applicable.
- **Recommended model** · GPT-6.2 Astra · Max.
- **Status** · Complete. [Evidence](docs/engineering/evidence/UIUX-06.md).

### UIUX-07 — Research Human–AI interaction and user control

- **Objective** · Build a research base for understandable and correctable agent behavior.
- **Dependencies** · UIUX-02.
- **Inputs** · H, existing Human–AI research, PRD/design, primary HCI research, HAX and PAIR.
- **Output files** · `docs/research/extended/ui-ux-human-ai.md`, `docs/engineering/evidence/UIUX-07.md`.
- **Procedure** · Cover chat, streaming, tool effects, status and planning, approvals, cancellation and retry, supervision, workflow continuity, memory control, integrations, artifacts, skills and agent configuration, uncertainty, reliance, automation bias, privacy and informed consent.
- **Acceptance** · Findings map to actual or planned surfaces and separate truthful capabilities, research hypotheses and consequential product decisions.
- **Verification** · Trace evidence and applicability, then check status/recovery examples against the approved permission, memory, and reconciliation rules.
- **Outstanding decisions** · New disclosure, memory surfaces, automation, privacy or approval behavior requires founder approval.
- **Recommended model** · GPT-6.2 Astra · Max.
- **Status** · Complete. [Evidence](docs/engineering/evidence/UIUX-07.md).

### UIUX-08 — Research design methodology and evidence

- **Objective** · Compare proportionate design and verification methods suitable for a two-founder project.
- **Dependencies** · UIUX-02.
- **Inputs** · H methodology, existing development methodology, primary human-centred standards, usability evaluation and accessibility methods, and suitable engineering references.
- **Output files** · `docs/research/extended/ui-ux-methods-and-verification.md`, `docs/engineering/evidence/UIUX-08.md`.
- **Procedure** · Research interaction specifications, prototyping, critique, heuristic evaluation, walkthroughs, usability and accessibility testing, visual regression, screenshot workflow and AI-assisted design.
- **Acceptance** · Records methods, effort by change class, limits and when each type of evidence applies.
- **Verification** · Confirm the sources support each method and illustrate how a visual check, a deterministic check, and a human evaluation answer different questions.
- **Outstanding decisions** · Propose any new tool, CI gate, or human evaluation protocol requiring approval.
- **Recommended model** · GPT-6.2 Astra · Max.
- **Status** · Complete. [Evidence](docs/engineering/evidence/UIUX-08.md).

### UIUX-09 — Audit external design-agent projects

- **Objective** · Identify reusable procedures, limitations, licensing and compatibility evidence.
- **Dependencies** · UIUX-01, UIUX-02.
- **Inputs** · M §4, H, checked-in skills, Unslop, Impeccable, Anthropic skills, UI/UX Pro Max, and a search for other credible alternatives.
- **Output files** · `docs/research/extended/ui-ux-design-agent-tools.md`, `docs/engineering/evidence/UIUX-09.md`.
- **Procedure** · Inspect versioned source files, procedures, prompts, references, scripts, triggers, licensing and compatibility. Compare evidence quality and usefulness against existing Wayfinder skills and identity.
- **Acceptance** · Every named project has exact source paths, pinned version or commit, license, limitations, adoption disposition, and attribution obligations. Additional alternatives have a justified disposition.
- **Verification** · Check actual code and license files beyond READMEs. Keep inspection read-only and any potential installation or script execution separately authorized.
- **Outstanding decisions** · Any adopted dependency, hook, new tooling or external material that requires a founder decision remains proposed.
- **Recommended model** · GPT-6.2 Astra · Ultra.
- **Status** · Complete. [Evidence](docs/engineering/evidence/UIUX-09.md).

### UIUX-10 — Synthesize, index, and verify the evidence

- **Objective** · Produce a discoverable UI/UX evidence base inside the existing research library.
- **Dependencies** · UIUX-02–UIUX-09.
- **Inputs** · Source crosswalk, all extended research passes, existing source index, finding map, coverage and search records.
- **Output files** · `docs/research/synthesis/ui-ux-synthesis.md`, `docs/research/sources/index.json`, `docs/research/synthesis/finding-map.json`, `docs/research/coverage-matrix.md`, `docs/research/research-prompts/ui-ux-prompts.md`, `docs/research/research-prompts/search-log.md`, `docs/research/README.md`, `docs/engineering/evidence/UIUX-10.md`.
- **Procedure** · Merge and deduplicate proof, classify evidence, log contradictory findings and negative searches, and preserve reusable narrow prompts, applicability limits, gaps, dates, and versions.
- **Acceptance** · All M §§3–5 domains have a source-backed disposition or an explicit gap. Findings resolve to meaningful primary locators and recorded exceptions or limitations.
- **Verification** · Validate source and finding joins, spot-check consequential claims and licenses, and check that disagreements remain visible.
- **Outstanding decisions** · Keep serious evidence or applicability conflicts open for the relevant owner.
- **Recommended model** · GPT-6.2 Astra · Max.
- **Status** · Complete. [Evidence](docs/engineering/evidence/UIUX-10.md).

## Integration planning and governance

### UIUX-11 — Audit design documentation and choose ownership

- **Objective** · Assign a single authoritative home for each design concern.
- **Dependencies** · UIUX-01, UIUX-10.
- **Inputs** · Active docs and code, H's proposed structure, research synthesis, documentation audit, and roadmap.
- **Output files** · UI/UX audit section in `docs/engineering/DOCUMENTATION-AUDIT.md`, `docs/engineering/evidence/UIUX-11.md`.
- **Procedure** · Classify design context, system and tokens, components and states, methodology, decisions, accessibility, audits, reference images, and indexes as sufficient, incomplete, planned, duplicated, missing, unnecessary, or conflicting with exact paths.
- **Acceptance** · Each concern has a recommended owner, evidence, and one reuse or creation decision. Product, architecture, research and acceptance authorities stay traceable.
- **Verification** · Check proposed paths and compare coverage with overlapping documents and Windows casing. Review any proposed restructure with the owner first.
- **Outstanding decisions** · Founder approval for moving or changing approved source documents or material design direction.
- **Recommended model** · GPT-6.2 Astra · Ultra.
- **Status** · Complete. [Evidence](docs/engineering/evidence/UIUX-11.md).

### UIUX-12 — Extend the engineering knowledge catalogue

- **Objective** · Make UI/UX obligations discoverable and verifiable through the existing catalogue.
- **Dependencies** · UIUX-10, UIUX-11.
- **Inputs** · Research findings, existing catalogue/schema, UX-related entries, exception register, decision authority and traceability rules.
- **Output files** · Existing `docs/engineering-knowledge/catalogue.json`, `docs/engineering-knowledge/README.md`, `docs/engineering-knowledge/knowledge-changelog.md`, `docs/research/synthesis/finding-map.json`, scoped `docs/engineering-knowledge/requirements/ui-ux.json` if needed, `docs/engineering/evidence/UIUX-12.md`.
- **Procedure** · Deduplicate against existing IDs and add only distinct reusable entries. Record description and rationale, applicability, trigger, source/finding IDs, authority, exceptions, priority, severity, status, acceptance, verification, skills, related requirements, decision authority and last review. Reuse the schema and propose changes only for a verified gap.
- **Acceptance** · Covers interaction, platform, visual, accessibility, psychology, Human–AI, states, edge cases and anti-patterns. Entries separate approval, implementation, test evidence, and heuristic or hypothesis status.
- **Verification** · Check schema and uniqueness, trace new entries back to sources, and run sample retrievals with both matching and excluded cases.
- **Outstanding decisions** · Required approval stays pending until recorded. Use the existing exception owner and compensating-control procedure.
- **Recommended model** · GPT-6.2 Astra · Ultra.
- **Status** · Complete. [Evidence](docs/engineering/evidence/UIUX-12.md).

### UIUX-13 — Establish concise persistent design context

- **Objective** · Give future agents quick access to Wayfinder's approved visual and interaction context.
- **Dependencies** · UIUX-11, UIUX-12.
- **Inputs** · Approved `design.md` decisions, actual brand/theme source, audit dispositions, catalogue and evidence.
- **Output files** · Concise context section in `design.md` using the owner confirmed by UIUX-11, `docs/engineering/evidence/UIUX-13.md`.
- **Procedure** · Distill identity, typography and semantic color roles, density/layout, motion and interaction, accessibility, token/component authority, approved references and anti-references. Mark gaps and proposals with decision owners.
- **Acceptance** · The context is concise, source-linked, applicable to the actual surface, and preserves approved decisions. Numeric values receive only the authority their sources support.
- **Verification** · Cross-check each claim against product approval or actual source, and check the design history and file references.
- **Outstanding decisions** · Unapproved palette, typography, density, layout, or identity remain open.
- **Recommended model** · GPT-6.2 Astra · Ultra.
- **Status** · Complete. [Evidence](docs/engineering/evidence/UIUX-13.md).

### UIUX-14 — Build the component and state inventory

- **Objective** · Document reusable component behavior and its implementation and verification evidence.
- **Dependencies** · UIUX-01, UIUX-11, UIUX-12, UIUX-13.
- **Inputs** · Active component/theme code, H state matrix, design flows, test/checklist paths, and authoritative token roles.
- **Output files** · `docs/design/COMPONENT-INVENTORY.md` or existing owner path confirmed by UIUX-11, `docs/engineering/evidence/UIUX-14.md`.
- **Procedure** · Inventory paths, variants, normal and adverse states, keyboard/focus and assistive contracts, token dependencies, responsive behavior, and observed evidence or test gaps. Include chat, approvals, settings, connector and artifact surfaces as applicable.
- **Acceptance** · Implemented and planned surfaces are distinct. Each reusable component has an owner, contract, and evidence status.
- **Verification** · Compare examples with code and approved design. Inspect rendered views where available in authorized disposable state, and record any unobserved states.
- **Outstanding decisions** · Component replacements, design-system changes, and missing approved variants stay proposed.
- **Recommended model** · GPT-6.2 Astra · Ultra.
- **Status** · Complete. [Evidence](docs/engineering/evidence/UIUX-14.md).

### UIUX-15 — Integrate the UI/UX development methodology

- **Objective** · Make proportional UI verification part of Wayfinder's current development procedure.
- **Dependencies** · UIUX-08, UIUX-12, UIUX-13, UIUX-14.
- **Inputs** · Existing method and quality skill, research, approval framework, state inventory and applicable product gates.
- **Output files** · UI/UX section in `docs/engineering/DEVELOPMENT-METHODOLOGY.md`, `docs/engineering/evidence/UIUX-15.md`.
- **Procedure** · Define proportionate steps for visual fixes, features, components, workflows, major interaction changes, accessibility changes, system changes and redesigns. Define readiness, done, rendered before/after evidence, keyboard and accessibility tests, regression and knowledge maintenance.
- **Acceptance** · Method routes work from user task and approved design through actual rendered review, checks, and evidence. Deterministic tests, heuristic review, and human validation have distinct roles.
- **Verification** · Walk through a micro-fix, standard feature and consequential workflow change. Check each for applicable state, approval and evidence steps.
- **Outstanding decisions** · New project-wide quality gates, tools and significant workflows follow existing decision authority.
- **Recommended model** · GPT-6.2 Astra · Max.
- **Status** · Complete. [Evidence](docs/engineering/evidence/UIUX-15.md).

### UIUX-16 — Extend agent and founder decision authority

- **Objective** · Make routine UI work autonomous within existing approved intent and keep consequential UX choices with founders.
- **Dependencies** · UIUX-10, UIUX-11, UIUX-15.
- **Inputs** · Existing decision authority and exception register, H's routine/consequential cases, current approvals and research limits.
- **Output files** · `docs/engineering/AI-AND-FOUNDER-DECISIONS.md`, `docs/engineering/evidence/UIUX-16.md`.
- **Procedure** · Add UI examples for routine reuse, behavior, accessibility, copy, and verification versus brand, navigation, major workflows, design-system replacement, privacy, permissions, autonomy, dependencies and architecture. Route exceptions through the existing framework.
- **Acceptance** · One authority document governs both engineering and design and gives clear boundaries and owner choices.
- **Verification** · Classify cases for a spacing fix, navigation change, data disclosure change, and meaningful approval behavior change.
- **Outstanding decisions** · Material change to the existing authority boundary requires founder approval.
- **Recommended model** · GPT-6.2 Astra · Max.
- **Status** · Complete. [Evidence](docs/engineering/evidence/UIUX-16.md).

### UIUX-17 — Extend and register UI/UX skill capabilities

- **Objective** · Cover all 13 requested capabilities through the smallest applicable set of existing or new procedures.
- **Dependencies** · UIUX-09, UIUX-12, UIUX-14, UIUX-15, UIUX-16.
- **Inputs** · M §11, existing repository skills and registry, evaluated external procedures, knowledge index, methodology and approved boundaries.
- **Output files** · `docs/engineering/SKILL-REGISTRY.md`, `docs/engineering/skills.json`, and `docs/engineering/evidence/UIUX-17.md`. Review `.agents/skills/wayfinder-desktop-and-accessibility/SKILL.md`, `.agents/skills/wayfinder-human-ai-interaction/SKILL.md`, `.agents/skills/wayfinder-quality-and-release/SKILL.md`, and `.agents/skills/wayfinder-knowledge-maintenance/SKILL.md` for the smallest necessary updates. A candidate `.agents/skills/wayfinder-ui-ux/SKILL.md` is conditional on a verified capability gap.
- **Procedure** · Map requirements discovery, psychology, craft, interaction, accessibility, desktop, Human–AI, tokens, copy, screenshot verification, UX evaluation, maintenance and research to primary owners. Document activation, exclusions, inputs, procedures, outputs, failure handling, verification, related skills, authority and maintenance. Preserve attribution for adapted material.
- **Acceptance** · All 13 capabilities have a route, with no duplicate primary authority or unreviewed third-party installations. Core skills have exact source and knowledge references.
- **Verification** · Validate registry, references, policies, and actual Codex discovery where available. Keep static discoverability distinct from observed invocation.
- **Outstanding decisions** · Any proposed dependency, hook, significant new tooling, or authority change goes to its owner.
- **Recommended model** · GPT-6.2 Sol · Ultra.
- **Status** · Complete. [Evidence](docs/engineering/evidence/UIUX-17.md).

### UIUX-18 — Integrate UI/UX into Automatic Change-Impact Analysis

- **Objective** · Make the current optional analysis cover relevant UI/UX impacts while everyday baseline requirements stay active.
- **Dependencies** · UIUX-12, UIUX-15, UIUX-16, UIUX-17.
- **Inputs** · Current impact skill and registry, knowledge and source triggers, UX methodology, authority framework, and M §12.
- **Output files** · `.agents/skills/automatic-change-impact-analysis/SKILL.md`, `docs/engineering/skills.json`, `docs/engineering-knowledge/catalogue.json` where trigger references change, and `docs/engineering/evidence/UIUX-18.md`. Change `.agents/skills/automatic-change-impact-analysis/agents/openai.yaml` only if validation shows a client metadata update is necessary.
- **Procedure** · Add routing for UI, copy, navigation, native window behavior, accessibility, tokens, Human–AI feedback, approvals, memory, workflows, connectors, artifacts and backend changes affecting UX. Keep the existing single combined offer. Connect explicit remembered requirements to permanent knowledge and future triggers.
- **Acceptance** · An accepted analysis covers engineering and relevant UI together. Decline preserves mandatory interaction, accessibility, safety, and correctness.
- **Verification** · Simulate offer, accept, decline, and remember flows. Check that they neither duplicate offers nor bypass routine checks or approval boundaries.
- **Outstanding decisions** · Any change to the opt-in rule or approval policy remains with the founder.
- **Recommended model** · GPT-6.2 Astra · Max.
- **Status** · Complete. [Evidence](docs/engineering/evidence/UIUX-18.md).

### UIUX-19 — Update AGENTS routing

- **Objective** · Give each UI-affecting task a clear entry point from repository instructions.
- **Dependencies** · UIUX-13, UIUX-15, UIUX-16, UIUX-17, UIUX-18.
- **Inputs** · Existing AGENTS instructions, live scoped instruction inventory, actual approved output paths and all routing artifacts.
- **Output files** · `AGENTS.md`, existing applicable scoped AGENTS files if needed, `docs/engineering/evidence/UIUX-19.md`.
- **Procedure** · Link exact resources and describe when to load methodology, design context, relevant knowledge and skills. Preserve instructions-first intake, prior governance, mandatory baseline, optional extended analysis, research and founder triggers, rendered verification and retention.
- **Acceptance** · Instructions are concise and route automatically by affected surface with no competing decision authority or broken paths.
- **Verification** · Validate links and simulate routing from the repository root and a relevant descendant path.
- **Outstanding decisions** · Escalate any unavoidable change to previously approved engineering or authorization policy.
- **Recommended model** · GPT-6.2 Astra · Max.
- **Status** · Complete. [Evidence](docs/engineering/evidence/UIUX-19.md).

## Verification and closeout

### UIUX-20 — Extend deterministic governance validation

- **Objective** · Verify data and routing integrity using existing lightweight tooling.
- **Dependencies** · UIUX-12, UIUX-17, UIUX-18, UIUX-19.
- **Inputs** · Existing `verify-governance.py`, schemas, registries, knowledge, research and routing.
- **Output files** · `docs/engineering/verify-governance.py` only where coverage needs extension, associated test fixtures if needed, `docs/engineering/evidence/UIUX-20.md`.
- **Procedure** · Check required fields, duplicate IDs, references and paths, dependency and skill routing, trigger coverage, and separation of evidence and approval. Use negative fixtures in a disposable scope where practical.
- **Acceptance** · Existing engineering checks still apply. Added validations catch demonstrated malformed examples and report precise issues.
- **Verification** · Run existing and applicable new structural checks. Capture exact commands, results, and skipped checks.
- **Outstanding decisions** · New dependencies or permanent CI enforcement need separate approval if required.
- **Recommended model** · GPT-6.2 Sol · Ultra.
- **Status** · Complete. [Evidence](docs/engineering/evidence/UIUX-20.md).

### UIUX-21 — Exercise end-to-end dry runs

- **Objective** · Verify that representative requests follow the integrated procedure without changing product features.
- **Dependencies** · UIUX-14–UIUX-20.
- **Inputs** · M §14, H dry-run prompts, existing governance scenario fixtures, routed docs, skills, and real Codex client context where available.
- **Output files** · Existing `docs/engineering/evidence/governance-scenarios.json` and related runner only as needed, plus `docs/engineering/evidence/UIUX-21.md`.
- **Procedure** · Simulate a button/settings toggle, dialog, conversation window, chat composer, connector, approval, memory control, scheduler, streaming change, artifact preview, spacing fix, redesign request, declined analysis and permanent design-principle retention.
- **Acceptance** · Every scenario records applicable baseline obligations, selected and excluded skills, retrieval, authority, additional research, verification and maintenance. The decline case preserves mandatory checks and the redesign case surfaces founder authority.
- **Verification** · Capture expected and observed routing, fixtures, actual client invocation where practical, and unresolved human or runtime checks separately. Record verified retrieval of a retained principle in a disposable or appropriately scoped context.
- **Outstanding decisions** · Report any scenario that requires a product decision or real-user study and keep it open.
- **Recommended model** · GPT-6.2 Astra · Max.
- **Status** · Complete. [Evidence](docs/engineering/evidence/UIUX-21.md).

### UIUX-22 — Audit the finished extension and hand off

- **Objective** · Confirm all requested capabilities, verify boundaries, and leave a resumable maintenance baseline.
- **Dependencies** · UIUX-10–UIUX-21.
- **Inputs** · M, H, catalogue, design and research outputs, agent and skill routing, deterministic results, and dry-run evidence.
- **Output files** · `docs/engineering/evidence/UIUX-22.md` as the UI/UX completion report, and the task statuses in `TASKS-UIUX.md`.
- **Procedure** · Cross-check deliverables against M, reconcile unresolved applicability and conflicts, verify no duplicate authority or unrelated product changes, and list remaining human and platform evidence with owners.
- **Acceptance** · Reports implementation of governance separately from product behavior, source verification separately from evidence gaps, and observed checks separately from proposed verification.
- **Verification** · Review the final diff and governance results, trace representative scenarios across research, knowledge, AGENTS, skills, checks and maintenance, and confirm the WF-01–WF-44 history was preserved.
- **Outstanding decisions** · Record unresolved founder choices, implementation and release qualifications, and human usability validation still due.
- **Recommended model** · GPT-6.2 Astra · Max.
- **Status** · Complete. [Evidence](docs/engineering/evidence/UIUX-22.md).
