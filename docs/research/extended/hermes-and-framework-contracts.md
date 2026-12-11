# Hermes Agent and versioned framework contracts

WF-08 · Independent research verified 2026-12-06 · Checkout `a8dc6f38f982dc555489c4669b775531525163a3`.

## Wayfinder baseline

docs/architecture/ARCHITECTURE.md describes a bounded Python/Hermes worker under Rust ownership. Neither crate declares Hermes, a Python environment, an adapter or a provider. The independently inspected NousResearch/hermes-agent release was v0.23.6 at a6d60eda2aa6d0bf59189a79647ca8e35600a141, published 2026-12-02 UTC. The release note's heading uses December 1.

<a id="f08-01"></a>

## F08-01 · Separate the integration facade from core ownership

Evidence class — recommended practice.

At the inspected tag the AIAgent facade delegates conversation-loop work and connects session persistence, routing and tool registries. Embedding the full CLI would also import user-profile conventions. Wayfinder's Rust core owns authorization and canonical grants, tasks and workspace identity. [SRC-HERMES](https://raw.githubusercontent.com/NousResearch/hermes-agent/v0.23.6/website/docs/developer-guide/architecture.md) [SRC-HMAIN](https://raw.githubusercontent.com/NousResearch/hermes-agent/v0.23.6/run_agent.py)

**Verification case.** For a prospective adapter pin Python/package/model dependencies, specify run, parent and workspace IDs, enumerate permitted tool schemas and specify which side persists each record. Reconcile the worker's terminal event against Rust's state before reporting completion.

<a id="f08-02"></a>

## F08-02 · Bound runs explicitly

Evidence class — recommended practice.

The inspected constructor defaults max_iterations to sys.maxsize and exposes toolset and callback controls. A configured iteration cap is useful alongside deadline, token, process and cost budgets inherited by children. A worker's tool list is only one layer of authorization. [SRC-HMAIN](https://raw.githubusercontent.com/NousResearch/hermes-agent/v0.23.6/run_agent.py) [SRC-AGENT](https://www.anthropic.com/engineering/building-effective-agents)

**Verification case.** With a no-effect fake tool, validate an exact iteration limit, a short deadline and a budget exhausted by a delegated child. The core must distinguish incomplete from failed, retain evidence and avoid authorizing new effects after termination.

<a id="f08-03"></a>

## F08-03 · Treat cancellation callbacks as versioned interfaces

Evidence class — recommended practice.

The upstream tree contains dedicated tests for interrupted parallel delegation and approval isolation. Issue 11811 is a maintainer-repo integration lead about callbacks, not a released API guarantee. A final callback and a durable application acknowledgment are separate observations. [SRC-HERMES](https://raw.githubusercontent.com/NousResearch/hermes-agent/v0.23.6/website/docs/developer-guide/architecture.md) [SRC-HISS](https://github.com/NousResearch/hermes-agent/issues/11811) [SRC-HTEST](https://raw.githubusercontent.com/NousResearch/hermes-agent/v0.23.6/tests/agent/subagents/test_delegate_parallel_interrupt_join.py)

**Verification case.** Exercise a benign child that streams a partial answer and stops. Interleave two runs and verify event ownership, late callback handling, cancellation/join, completion deduplication and isolation of approvals. Use the tag's tests as examples and qualify the exact adapter separately.

<a id="f08-04"></a>

## F08-04 · Recheck plugin and persistence behavior on upgrade

Evidence class — platform convention.

The v0.23.6 release removed ByteRover/RetainDB and shifted several integrations into plugins. Assuming uniform built-ins across versions can change memory or remote access. Pinned egui features and ORT/CUDA dependencies have similar version-dependent capability surfaces. [SRC-HRLS](https://github.com/NousResearch/hermes-agent/releases/tag/v0.23.6) [SRC-HERMES](https://raw.githubusercontent.com/NousResearch/hermes-agent/v0.23.6/website/docs/developer-guide/architecture.md) [SRC-ORT](https://onnxruntime.ai/docs/execution-providers/CUDA-ExecutionProvider.html) [SRC-EFEATURE](https://raw.githubusercontent.com/emilk/egui/0.33.3/crates/eframe/Cargo.toml)

**Verification case.** Keep an inventory of enabled providers, plugins, external writes, session paths and transforms for every candidate worker. Compare it on upgrade and verify clean migration/disablement on disposable data. For Iron Web record actual CUDA execution provider and CPU diagnostic result separately.

## Open evidence

The intended worker interface, restricted tool inventory, resource cleanup on Windows, provider choice and session-storage ownership need a proposed adapter and measured compatibility. No Hermes release was installed into Wayfinder.

These verification cases are designs for later qualification. [Search history](../research-prompts/search-log.md) · [Source metadata](../sources/index.json) · [Research synthesis](../synthesis/research-synthesis.md).
