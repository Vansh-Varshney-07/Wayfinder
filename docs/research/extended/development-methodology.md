# Two-founder AI-assisted engineering methodology

WF-18 · Independent research verified 2026-12-06 · Checkout `a8dc6f38f982dc555489c4669b775531525163a3`.

## Wayfinder baseline

The repo supplies a PRD decision register, architecture, a documentation roadmap, a draft skill, two independent Rust crates and a path-filtered desktop CI job. These offer a starting point for a two-founder workflow. This research supplies alternatives and evidence for WF-27–30, without adopting new governance.

<a id="f18-01"></a>

## F18-01 · AI productivity evidence depends on population and task

Evidence class — research finding.

METR's early-2025 randomized study covered 16 experienced open-source developers and 246 tasks on familiar projects. They took about 19% longer with the tools in that study. Cui et al. pooled three field experiments with 4,867 developers and estimated 26.08% more completed tasks (SE 10.3%). METR's later update documents selection effects. These measure different people, tools and outcomes. [SRC-METR](https://arxiv.org/abs/2507.09089) [SRC-CUI](https://pubsonline.informs.org/doi/10.1287/mnsc.2025.00535) [SRC-METH2](https://metr.org/blog/2026-02-24-uplift-update/)

**Verification case.** For this team record accepted change lead time, review/rework time, escaped defects and AI cost by task class. Break out unfamiliar versus familiar code, preserve sample sizes and observe reviewer time. Avoid imposing either published effect size as a target.

<a id="f18-02"></a>

## F18-02 · Use short verifiable slices and proportionate tests

Evidence class — recommended practice.

DORA describes small batches and early feedback. GitHub Spec Kit separates specification, plan and tasks. The project roadmap defers feature kits until foundational documents have been reviewed and a feature is requested. A feature with multiple moving parts can still be exercised through one observable vertical outcome. [SRC-DORA](https://dora.dev/capabilities/working-in-small-batches/) [SRC-SPEC](https://github.com/github/spec-kit) [SRC-EVAL](https://www.anthropic.com/engineering/demystifying-evals-for-ai-agents)

**Verification case.** For a later trial compare a tiny copy change, a scoped persistence fix and a new connector. Define observable behavior and non-goals for each. For regression-prone state use a failing behavioral test, implement the minimum, rerun and review. Reserve wider design review for irreversible/cross-boundary decisions.

<a id="f18-03"></a>

## F18-03 · Write consequential decisions where they can be found

Evidence class — recommended practice.

Nygard's ADR format captures context, decision, status and consequences. Existing PRD D1–D41 and architecture decisions are the first lookup. Two founders need clear ownership when changes affect product intent, cost, security, external commitments, data or recovery. [SRC-ADR](https://cognitect.com/blog/2011/11/15/documenting-architecture-decisions) [SRC-SSDF](https://csrc.nist.gov/projects/ssdf/publications) [SRC-DORA](https://dora.dev/capabilities/working-in-small-batches/)

**Verification case.** For a proposed provider or schema change identify existing decision, options, cost/risk, deciding founder, date, evidence and superseded records. For a routine change within approved scope record its rationale and tests in the work item. Use an explicit follow-up for technical debt with owner and trigger.

<a id="f18-04"></a>

## F18-04 · Instruction discovery is client-specific

Evidence class — platform convention.

Codex officially resolves instructions from project root toward the working directory, prefers AGENTS.override.md at the same level and defaults to a 32 KiB project instruction budget. GitHub Copilot supports different instruction surfaces depending on client and feature. A discoverable skill has its own format and trigger metadata. [SRC-CODEX](https://developers.openai.com/codex/guides/agents-md/) [SRC-COPILOT](https://docs.github.com/en/copilot/customizing-copilot/adding-repository-custom-instructions-for-github-copilot) [SRC-SKILLS](https://agentskills.io/specification) [SRC-CSKILL](https://developers.openai.com/codex/skills/)

**Verification case.** Record client build, root, working directory and active scope. Later dry-run one unrelated task plus one high-impact change and capture which instructions and skills loaded, activation/exclusion and user opt-out. Keep root instructions concise and test nested behavior on each selected client.

<a id="f18-05"></a>

## F18-05 · Distinguish a proposed gate from an enforced gate

Evidence class — recommended practice.

Existing desktop CI is path-filtered and runs fmt, clippy, tests and build. A prompt can ask for a review, yet a human decision, a CI assertion and a runtime authorization check have distinct enforcement. An agent eval can assess end state independently of narrative compliance. [SRC-SSDF](https://csrc.nist.gov/projects/ssdf/publications) [SRC-EVAL](https://www.anthropic.com/engineering/demystifying-evals-for-ai-agents) [SRC-GITPIN](https://docs.github.com/en/actions/reference/security/secure-use)

**Verification case.** For a sample change map action → authority → evidence → verifier. Separate human signoff, deterministic CI check and agent-guided review. Track documentation updates, dated exceptions and release/incident follow-up. Label a skipped/manual check truthfully and avoid claiming a gate is enforced until observed.

## Open evidence

The founders have not selected ownership rotation, approval turnaround, effort tiers, CI changes or tools/clients for skill activation. The sample workflow requires local validation. Measure total accepted outcomes and review burden before declaring an AI speedup.

These verification cases are designs for later qualification. [Search history](../research-prompts/search-log.md) · [Source metadata](../sources/index.json) · [Research synthesis](../synthesis/research-synthesis.md).
