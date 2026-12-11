---
description: Build AI agents and agentic systems by starting with the
  smallest demonstrable core, separating deep modules behind thin
  interfaces, designing functionality as independent vertical data
  flows, and using AI for research and review rather than blind code
  generation. Use when planning, architecting, implementing, or
  extending an AI agent, agent harness, tool-using workflow, or
  multi-agent application.
name: lean-agent-system-builder
---

# Lean Agent System Builder

## Purpose

Use this skill to build substantial AI-agent projects without creating
unnecessary infrastructure, tangled code, or premature features. The
goal is to get the core agent workflow working first, keep the
architecture easy to change, and add capabilities only when they create
real value.

This skill is based on the principles in the supplied video transcript.
The transcript demonstrates them with a cloud coding harness that runs
an LLM loop inside an isolated Docker sandbox. Apply the principles to
other agent systems where appropriate; do not assume every project needs
Docker, Neon, a chat UI, or the same folder structure.

## When to use

Apply this skill when: - Starting a new AI agent, agent harness,
tool-using assistant, or multi-agent application. - Refactoring an agent
codebase that has become difficult to navigate. - Deciding what belongs
in the MVP versus a later expansion. - Adding tools, memory,
integrations, sandboxes, persistence, or additional agents. - Reviewing
an implementation for unnecessary complexity or tight coupling.

## Core principles

### 1. Build the smallest complete core

Identify the one outcome the project must demonstrate. Implement only
the components required to produce that outcome end to end.

For a basic tool-using agent, the core may be: 1. Accept a task. 2. Send
the task and conversation/tool context to an LLM. 3. Inspect the model
response. 4. Execute requested tool calls through a controlled tool
interface. 5. Return tool results to the model. 6. Repeat until the
model finishes, fails, or reaches a defined limit. 7. Return the final
result.

Do not add login, chat history, elaborate dashboards, analytics,
billing, or settings merely because production applications often have
them. Add them when the use case, evaluation, or deployment actually
requires them.

**MVP test:** Can a user demonstrate the project's central promise from
input to useful output? If not, prioritize that path before secondary
features.

### 2. Divide the system into deep modules

Organize code around a small number of meaningful responsibilities. Each
module should hide substantial implementation behind a small, stable
interface.

Possible modules for an agent system:

  -------------------------------------------------------------------------------
  Module                  Responsibility          Example interface
  ----------------------- ----------------------- -------------------------------
  API / Controller        Accept requests and     `run_task(request)`
                          return responses        

  Orchestrator / Brain    Coordinate the task     `execute_task(task)`
                          lifecycle               

  Agent Runtime / Harness Run the model-tool loop `run_agent(context)`

  Model Client            Communicate with model  `generate(messages, tools)`
                          providers               

  Tool Layer              Define and validate     `get_tool_schemas()`
                          available tools         

  Tool Executor           Dispatch approved tool  `execute_tool(call, context)`
                          calls                   

  Environment / Sandbox   Perform isolated        `run_command(...)`,
                          operations              `read_file(...)`

  Memory                  Retrieve and persist    `retrieve(query)`,
                          relevant context        `store(item)`

  Persistence             Store application state `save_run(...)`,
                          and artifacts           `load_run(...)`
  -------------------------------------------------------------------------------

This is a menu, not a mandatory directory tree. Combine small
responsibilities when that keeps the project simpler. Split a module
when it has a distinct reason to change or is becoming difficult to
understand.

**Interface rule:** Other modules should depend on the public interface,
not reach into another module's private implementation. Keep internal
helpers private (for example, prefix them with `_` in Python).

**Changeability test:** Could the model provider, sandbox
implementation, database, or memory backend be replaced without
rewriting unrelated modules? If not, inspect the module boundaries.

### 3. Design functionality as independent vertical data flows

Think of each user-visible capability as a path through the layers,
rather than scattering its logic across the application.

Example: **Run an agent task** 1. Controller validates the request. 2.
Orchestrator creates the run context. 3. Runtime executes the model/tool
loop. 4. Tool executor dispatches tool calls to permitted tools or the
sandbox. 5. Runtime collects results and produces a final response. 6.
Persistence stores the run and any required artifacts. 7. Controller
returns the result.

Example: **Download generated project files** 1. Controller receives the
download request. 2. Business logic checks ownership and run state. 3.
Persistence/artifact storage resolves the files. 4. Controller returns a
download response.

These are separate flows that may reuse module interfaces. Avoid making
one giant function handle task execution, history, file downloads, user
settings, and integrations.

For the central promise of a project, aim to make the main outcome
understandable as one to three core flows. This is a design target, not
a hard limit.

### 4. Use managed services when they remove non-core work

Outsource commodity infrastructure when it saves meaningful time and
does not undermine the project's requirements.

Possible examples: - Managed database instead of self-hosting and
maintaining a database. - Object storage for generated files and
artifacts. - Managed authentication instead of implementing token
refresh and identity flows. - UI component libraries instead of building
every common component from scratch. - Hosted model APIs when local
inference is not a project requirement.

The transcript uses Neon as an example for managed Postgres,
authentication, and object storage. Treat it as an example, not a
required dependency or endorsement.

Before choosing a vendor, check: - Free-tier and usage limits. - Pricing
after the free tier. - Data ownership, export, and deletion. - Security,
access controls, and secret handling. - Region, latency, and
availability requirements. - Lock-in and how difficult it is to
replace. - Whether the service is permitted by the project's privacy or
deployment constraints.

Do not build infrastructure just to prove that you can, unless
infrastructure itself is the project.

### 5. Keep modules deep and interfaces thin

A good module may contain complex internal logic, but the rest of the
application should need to understand only a few operations.

For example, the runtime should not know the details of how a Docker
container is created. It should call a sandbox interface. The sandbox
module owns container setup, command execution, cleanup, and related
errors.

Likewise, the orchestrator should not need to know the database schema.
It should call persistence operations.

Avoid: - Importing private implementation details across module
boundaries. - Duplicating the same business rules in multiple layers. -
Passing large collections of unrelated internal state everywhere. -
Creating one generic abstraction for every tiny function. - Splitting
code into many files that do not represent meaningful boundaries.

Prefer a small number of cohesive modules with clear contracts.

### 6. Use AI as a research partner and reviewer

Do not use an AI coding assistant as a substitute for understanding the
system.

When stuck: 1. State the exact problem and the expected behavior. 2.
Share the smallest relevant code, interface, error, and constraints. 3.
Ask for possible causes or approaches before asking for a complete
implementation. 4. Compare suggestions against the actual architecture
and dependencies. 5. Implement a focused change. 6. Run tests and
inspect the diff. 7. Ask for a review of correctness, edge cases,
coupling, security, and unnecessary complexity.

Use AI to: - Research unfamiliar APIs and concepts. - Explain trade-offs
between implementation options. - Review module boundaries and data
flows. - Identify edge cases and failure paths. - Generate targeted
tests. - Critique code after it works.

Do not blindly accept generated code, add dependencies without checking
them, or allow an assistant to rewrite unrelated parts of the codebase.

### 7. Expand only after the core works

Once the main flow is reliable, add features as separate extensions that
reuse the existing boundaries.

Possible agent-system expansions: - Conversation history. - Long-term
memory and retrieval. - Context engineering and summarization. - GitHub
or other external integrations. - Additional tools. - Multiple
specialized agents. - Approval gates and permissions. - Observability,
tracing, and evaluation. - User accounts and team support.

For each proposed addition, ask: - What concrete user problem does it
solve? - Is it needed for the core demonstration or evaluation? - Which
module owns it? - What existing interface can it reuse? - Can it be
added as a separate vertical flow? - What tests prove it works? - What
new operational or security risks does it introduce?

Do not add features just to make the architecture look sophisticated.

## Recommended build workflow

### Phase 1 --- Define the outcome

-   Write the project's central promise in one sentence.
-   Identify the primary user input and expected output.
-   Define one successful end-to-end demonstration.
-   List explicit non-goals for the first version.

### Phase 2 --- Map the core flow

-   Draw the sequence from request to result.
-   Mark where the model is called.
-   Mark where tools execute and what permissions they need.
-   Identify any required state, memory, or artifacts.
-   Add limits for iterations, time, tokens, and tool execution.

### Phase 3 --- Choose module boundaries

-   Create a small set of cohesive modules.
-   Define each module's responsibility and public interface.
-   Decide which implementation details must remain private.
-   Avoid designing extension points for hypothetical future
    requirements.

### Phase 4 --- Implement one vertical slice

-   Build the smallest complete path through the system.
-   Use stubs or simple local implementations where they help validate
    the flow.
-   Test the happy path and the most important failure paths.
-   Keep the UI and infrastructure minimal.

### Phase 5 --- Harden the core

For agent systems, explicitly test: - Model timeout, provider error, and
malformed response. - Unknown or invalid tool calls. - Tool argument
validation. - Permission denial and approval requirements. - Tool
execution timeout and failure. - Maximum agent-loop iterations. -
Cancellation and cleanup. - Sandbox isolation, if a sandbox is used. -
Persistence failure and partial completion. - Secret exposure and
untrusted input handling.

The original transcript emphasizes a minimal harness and modular design;
these reliability and security checks are practical additions for real
agent systems, not claims made by the video.

### Phase 6 --- Add the next valuable flow

-   Choose one feature with a clear user benefit.
-   Keep its logic in the appropriate module.
-   Reuse existing interfaces.
-   Add tests for the new flow and regression tests for the core.
-   Reassess whether the architecture is still simple.

## Agent-specific design cautions

-   **A loop is not automatically an agent architecture.** Define stop
    conditions, iteration limits, tool permissions, and failure
    behavior.
-   **Tools are capabilities, not unrestricted access.** Validate
    arguments and authorize each operation.
-   **A sandbox is a boundary, not a guarantee.** Configure filesystem,
    network, process, resource, and credential restrictions
    deliberately.
-   **Memory is not automatically useful.** Add it when tasks need
    information across turns or sessions; define what is stored,
    retrieved, corrected, and deleted.
-   **Multi-agent does not mean better by default.** Start with one
    agent. Add specialist agents only when there is a clear separation
    of responsibility, measurable benefit, and a coordination strategy.
-   **External services are replaceable dependencies.** Hide them behind
    interfaces when provider switching or testing matters.
-   **Keep evidence of behavior.** Use tests, traces, evaluation cases,
    and reproducible demos rather than relying on a successful one-off
    run.

## Definition of done for the first version

-   [ ] The central use case works end to end.
-   [ ] The main flow is documented and easy to trace.
-   [ ] Modules have clear responsibilities and small public interfaces.
-   [ ] Tool calls are validated and permission-checked.
-   [ ] Execution has bounded loops and time/resource limits.
-   [ ] Important failures are handled and surfaced clearly.
-   [ ] Secrets are not committed or exposed to agents unnecessarily.
-   [ ] Tests cover the core path and key failure cases.
-   [ ] Non-core features have not delayed the central demonstration.

## Quick review prompt

Use this prompt when reviewing an agent project:

> Review this AI-agent project using the Lean Agent System Builder
> principles. First identify the project's central promise and its
> smallest complete end-to-end flow. Then inspect whether the code is
> divided into cohesive deep modules with thin public interfaces, and
> whether each feature is implemented as a distinct vertical data flow.
> Identify unnecessary MVP scope, tight coupling, duplicated logic,
> unsafe tool execution, unbounded agent loops, and premature
> multi-agent complexity. Give specific findings with file paths and
> evidence, ranked by impact. Do not rewrite the project or propose a
> large refactor by default. Recommend the smallest next change that
> improves correctness, maintainability, or the core demonstration.
> Distinguish verified issues from hypotheses, and suggest tests for
> each important change.

## Source-to-practice note

The source video presents seven ideas: 1. Build the bare minimum. 2.
Build black-box modules. 3. Use external vendors for commodity backend
work. 4. Build parallel data flows (described as vertical slices). 5.
Build deep modules with thin interfaces. 6. Use AI for research and
feedback, not blind "vibe coding". 7. Expand the project after the base
app works.

Its worked example is a cloud-native coding harness using an LLM loop,
tools, Docker, and managed storage/database services. This skill
generalizes those design principles to AI-agent projects while keeping
the example's technology choices optional.
