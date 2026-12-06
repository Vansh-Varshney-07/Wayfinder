# Human–AI interaction, orchestration and evaluation

WF-07 · Independent research verified 2026-12-06 · Checkout `a8dc6f38f982dc555489c4669b775531525163a3`.

## Wayfinder baseline

Current Home submission appends to local UI state. PRD J1–J3 and architecture B/C introduce consequential tools, consent and verification. The state names below are candidate test vocabulary. No live assistant or provider result was measured.

<a id="f07-01"></a>

## F07-01 · Explain scope and actual state

Evidence class — research finding.

Amershi and colleagues derived and evaluated 18 interaction guidelines across products. For a tool-using assistant, capability expectations, visible proposals, correction and an audit trail answer different user needs. A prose claim that a file was moved carries less evidence than a verified receipt. [SRC-HAI](https://www.microsoft.com/en-us/research/publication/guidelines-for-human-ai-interaction/) [SRC-EVAL](https://www.anthropic.com/engineering/demystifying-evals-for-ai-agents)

**Verification case.** Exercise a suggested file operation, approval, denial, verified completion and unknown outcome. Compare what a user can infer at each point with the durable state. A blank session, partial reply and unavailable provider need distinct presentations.

<a id="f07-02"></a>

## F07-02 · Interrupt streaming and delegated work

Evidence class — recommended practice.

Streaming output, completion of inference and completion of an external operation can occur separately. A host can stop scheduling further work, request cancellation and retain already-observed effects. A bounded agent loop makes the checkpoint meaningful. [SRC-AGENT](https://www.anthropic.com/engineering/building-effective-agents) [SRC-EVAL](https://www.anthropic.com/engineering/demystifying-evals-for-ai-agents) [SRC-HERMES](https://raw.githubusercontent.com/NousResearch/hermes-agent/v0.23.6/website/docs/developer-guide/architecture.md)

**Verification case.** Cancel during generation, at an approval prompt and while a harmless worker holds a pending action. Keep partial text visibly incomplete, suppress further dispatch, record outstanding effects, and verify children stop or surface a named unresolved state.

<a id="f07-03"></a>

## F07-03 · Evaluate state and evidence alongside transcripts

Evidence class — research finding.

A trajectory shows decisions, tool calls and outputs. An environment grader can also check the resulting files or records. Multiple trials expose variation that a single attractive transcript hides. Grade the three approved journeys separately with untouched fixtures. [SRC-EVAL](https://www.anthropic.com/engineering/demystifying-evals-for-ai-agents) [SRC-HAI](https://www.microsoft.com/en-us/research/publication/guidelines-for-human-ai-interaction/)

**Verification case.** Use a disposable folder, a small source set and a fake browser read. Compare final fixture state, citations, authorization, refusal, latency and human correction. Report trial count and denominators, false positives, variability and failures separately from task completion.

<a id="f07-04"></a>

## F07-04 · Capabilities, context and cost have separate limits

Evidence class — recommended practice.

Routing by model name does not establish support for image input, tools, structured output, streaming or a sufficient effective context. Model and tool calls can each consume budget. Upstream cost APIs are provider-specific and may deliver incomplete data until a result arrives. [SRC-AGENT](https://www.anthropic.com/engineering/building-effective-agents) [SRC-COST](https://platform.claude.com/docs/en/agent-sdk/cost-tracking) [SRC-HMAIN](https://raw.githubusercontent.com/NousResearch/hermes-agent/v0.23.6/run_agent.py)

**Verification case.** Supply a model profile without the required capability, a context overflow, malformed tool arguments, slow provider and exhausted quota. Fail clearly before dispatch or re-plan within the authorized scope. Assign wall-time, iteration and paid-cost limits to a run including children. Founders own limits and external providers.

<a id="f07-05"></a>

## F07-05 · User correction before consequential commitment

Evidence class — research finding.

Human–AI guidance supports correction, dismissal and explanation. In Wayfinder changing the destination, account, tool or other approved parameters creates a new proposed effect. Retrieved content can provide evidence but cannot grant access. [SRC-HAI](https://www.microsoft.com/en-us/research/publication/guidelines-for-human-ai-interaction/) [SRC-OWLLM](https://genai.owasp.org/llmrisk/llm062025-excessive-agency/) [SRC-EVAL](https://www.anthropic.com/engineering/demystifying-evals-for-ai-agents)

**Verification case.** Edit a draft research artifact, regenerate text and review its citation history. With a mock connector, modify an approved destination and require a new action review. Capture how the UI distinguishes overwriting a draft from an already accepted external submission.

## Open evidence

Need representative users, provider capability definitions, accessible feedback tests and evidence that a worker can stop descendants. A provider's successful HTTP response cannot establish completion of an external side effect.

These verification cases are designs for later qualification. [Search history](../research-prompts/search-log.md) · [Source metadata](../sources/index.json) · [Research synthesis](../synthesis/research-synthesis.md).
