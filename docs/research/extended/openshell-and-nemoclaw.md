# OpenShell, NemoClaw and the Wayfinder host boundary

WF-09 · Independent research verified 2026-12-06 · Checkout `a8dc6f38f982dc555489c4669b775531525163a3`.

## Wayfinder baseline

Architecture A08 calls for a managed isolation prototype. No local executable, lockfile, deployment or enforcement proof links the Windows app to these upstream products. OpenShell v0.1.11 (2b03ec2d43c574ebe8df85426ddb7ceb98fc50c2) and NemoClaw v0.1.0 (7b93b56dfe019213106c6a9d231055b8dec0a718) are research snapshots.

<a id="f09-01"></a>

## F09-01 · A released CLI is only one member of the stack

Evidence class — platform convention.

NemoClaw v1 advertises a signed native Windows x64 MSI and a separate Windows ARM64/WSL2 route. Its vendored OpenShell SDK notice names revision 152c59d3178039e3fbb4a5595f9fff7216a6be92 refreshed from v0.1.10. The independently observed OpenShell release is v0.1.11. Published versions alone supply no tested Wayfinder pairing. [SRC-NEMO](https://raw.githubusercontent.com/NVIDIA/NemoClaw/v0.1.0/README.md) [SRC-NRLS](https://github.com/NVIDIA/NemoClaw/releases/tag/v0.1.0) [SRC-OSLOCK](https://raw.githubusercontent.com/NVIDIA/NemoClaw/v0.1.0/crates/vendor/openshell-sdk/NOTICE.md) [SRC-OSPIN](https://raw.githubusercontent.com/ai-openshell/openshell/v0.1.11/README.md) [SRC-OSREL](https://github.com/ai-openshell/openshell/releases/tag/v0.1.11)

**Verification case.** Record CLI, service, gateway, SDK, agent harness, image digest and execution host independently for a proposed prototype. Distinguish installing a Windows client from proving local sandbox enforcement, including an offline startup and a missing gateway.

<a id="f09-02"></a>

## F09-02 · Changing policy has lifecycle implications

Evidence class — platform convention.

OpenShell distinguishes dynamically changeable policy from startup-time controls. Network/inference controls and filesystem/process isolation must be qualified using the policy class and runtime in use. NVIDIA's guidance treats a workload's effective permissions and the host broker as separate concerns. [SRC-OSPOL](https://docs.nvidia.com/openshell/security/best-practices) [SRC-OSPIN](https://raw.githubusercontent.com/ai-openshell/openshell/v0.1.11/README.md) [SRC-NBUL](https://nvidia.custhelp.com/app/answers/detail/a_id/5872)

**Verification case.** Use a private disposable directory, harmless allow/deny markers and a test network destination. Observe policy revision, verdict and audit identifier. Restart when the selected policy section requires it and verify reconnect, denial and unavailable enforcement never silently acquire permission.

<a id="f09-03"></a>

## F09-03 · The harness cannot authorize Wayfinder actions

Evidence class — recommended practice.

The v1 agent docs describe native harness entry and the boundaries of managed agent configuration. A child configuration cannot revoke credentials or capabilities held by a separately privileged host process. Rust remains responsible for subject, workspace, action, target, expiry and current approval before any host effect. [SRC-NEMOINF](https://raw.githubusercontent.com/NVIDIA/NemoClaw/v0.1.0/docs/agents-inference/agents.md) [SRC-OSPOL](https://docs.nvidia.com/openshell/security/best-practices) [SRC-OWLLM](https://genai.owasp.org/llmrisk/llm062025-excessive-agency/)

**Verification case.** Record which component owns credentials, inference routing, filesystem, process creation, egress, approval receipts and audit events. Use a fake broker to check denial, expired approval, cancellation, teardown and the loss of a worker. Each decision must be attributable to its owner.

<a id="f09-04"></a>

## F09-04 · Upgrade and recovery depend on the deployed generation

Evidence class — platform convention.

OpenShell v0.1.11 clients verify the sandbox host key and refuse unverifiable connections. Older sandboxes can need a gateway upgrade or restart. NemoClaw's v1 migration guide describes a separate deployment alongside v0 and documents migration boundaries. [SRC-OSREL](https://github.com/ai-openshell/openshell/releases/tag/v0.1.11) [SRC-NEMOMIG](https://raw.githubusercontent.com/NVIDIA/NemoClaw/v0.1.0/docs/get-started/migration.md) [SRC-NEMOV0](https://raw.githubusercontent.com/NVIDIA/NemoClaw/v0.0.142/README.md)

**Verification case.** For an upgrade proposal inventory existing profiles, identities, policy and data. Use isolated test deployments and confirm that unverifiable identities stop safely, a refused session is visible, and the old deployment and data remain recoverable. Formal adoption and fallback policy belong to the founders.

## Open evidence

No host configuration or production admission exists. Runtime/service availability, Windows x64/ARM64 prerequisites, latency, network policy scope, per-job isolation, license terms and recovery must be qualified on intended machines. Agent Configs in v0.x and Agent Toolkit in v1 use different deployment models.

These verification cases are designs for later qualification. [Search history](../research-prompts/search-log.md) · [Source metadata](../sources/index.json) · [Research synthesis](../synthesis/research-synthesis.md).
