# Wayfinder research synthesis

Verified on 2026-12-06 at `a8dc6f38f982dc555489c4669b775531525163a3`. Repository findings describe this checkout. Implementation and approval claims use dedicated evidence. Verification ideas in the domain reports are prospective unless the evidence explicitly identifies an executed check.

## Confirmed and corrected findings

| Question from the handbook or project | Disposition | Evidence |
| --- | --- | --- |
| Who owns an instance? | Architecture A13 already assigns a single Rust core per per-user app-data root. Focus existing instance or exit is a decided behavior. Payload delivery, queueing and exactly-once receipt need their own contract. | [WF-02](../../engineering/evidence/WF-02.md), [F06-01](../extended/desktop-and-ux.md#f06-01) |
| Is the planned stack running? | The Windows UI is egui 0.33.3 with local interaction. Iron Web runs separately. Architecture describes Tauri 2/React, Hermes and managed sandbox, as distinct planned boundaries. | [WF-01](../../engineering/evidence/WF-01.md), [F08-01](../extended/hermes-and-framework-contracts.md#f08-01), [F09-01](../extended/openshell-and-nemoclaw.md#f09-01) |
| Are latest runtime releases a supported combination? | The v1 NemoClaw release includes platform-specific installers and a vendored SDK from OpenShell v0.1.10. Independently released OpenShell v0.1.11 changes host identity verification. Wayfinder has no pinned runtime pair, and adoption requires compatibility and policy evidence. | [F09-01](../extended/openshell-and-nemoclaw.md#f09-01), [F09-04](../extended/openshell-and-nemoclaw.md#f09-04) |
| What does memory quality evidence establish? | The reported LoCoMo slice measured evidence recall for 307 questions. Track answer accuracy, temporal questions, appropriate abstention, scoping and deletion independently. MemoryDojo is a November 2026 primary preprint on other systems. | [F10-01](../extended/memory.md#f10-01), [F10-05](../extended/memory.md#f10-05) |
| What is current OAuth/MCP status? | OAuth 2.1 is draft-17. Native public clients derive contracts from applicable RFCs. The inspected published MCP revision is 2026-07-28, with updated transport and request lifecycle. No provider or MCP version is pinned in the app. | [F12-01](../extended/connections.md#f12-01), [F12-02](../extended/connections.md#f12-02), [F12-04](../extended/connections.md#f12-04) |
| What does the document inventory establish? | The roadmap's PRD-absent and README-planned claims are stale. PRD §18 cites a separate dated TAD whose exact standalone file is absent. PRD §15 records a startup-default conflict. | [WF-02](../../engineering/evidence/WF-02.md), [Documentation audit](../../engineering/DOCUMENTATION-AUDIT.md) |

## New and repository-specific obligations to consider

- The Windows target feature tree omits eframe AccessKit. Native UIA/Narrator evidence and keyboard reachability have distinct acceptance cases. Check monitor changes, IME commit versus preedit and recovery after lifecycle transitions. [F06-02](../extended/desktop-and-ux.md#f06-02) [F06-03](../extended/desktop-and-ux.md#f06-03) [F06-04](../extended/desktop-and-ux.md#f06-04)
- Host budgets must cap Hermes iterations, elapsed time and delegated work. Upstream constructor defaults and callback tests do not establish the host's cancellation or approval contract. [F08-02](../extended/hermes-and-framework-contracts.md#f08-02) [F08-03](../extended/hermes-and-framework-contracts.md#f08-03)
- Iron Web's locked bundled SQLite header identifies 3.46.0. The SQLite WAL advisory is conditional on how the app actually uses WAL and concurrent connections. The separate app database design proposes WAL. Confirm journal/runtime evidence and determine any change through normal decision authority. [F14-01](../extended/architecture-and-data.md#f14-01)
- Persist an intent identity for consequential operations. Reconciliation after a lost acknowledgment, calendar DST rules and cross-store recovery each have their own contract. [F11-01](../extended/workflows.md#f11-01) [F11-02](../extended/workflows.md#f11-02) [F14-02](../extended/architecture-and-data.md#f14-02)
- Renderer origin, parser budgets, interrupted replacement and product skill provenance matter at different boundaries. The Agent Skills package format grants no product permissions. [F13-01](../extended/artifacts-and-product-skills.md#f13-01) [F13-02](../extended/artifacts-and-product-skills.md#f13-02) [F13-03](../extended/artifacts-and-product-skills.md#f13-03) [F13-04](../extended/artifacts-and-product-skills.md#f13-04)
- Update signatures, trusted metadata freshness, compatible application/data rollback and dependency provenance require release-specific evidence. AI coding productivity studies indicate different effects across different populations. [F17-01](../extended/distribution-and-maintenance.md#f17-01) [F17-02](../extended/distribution-and-maintenance.md#f17-02) [F18-01](../extended/development-methodology.md#f18-01)

## Open questions with owners

| Decision / evidence gap | Resolution |
| --- | --- |
| Startup default and separate historical TAD | Founders confirm authoritative source and default during the Windows lifecycle spec. |
| Supported runtime, provider, installer and platforms | Owners compare pinned compatibility, enforceable grants, teardown, costs and recovery before adoption. |
| Workspace/private memory, retention and backup erase scope | Owners choose the privacy contract. Verify end-to-end data mapping and restore. |
| Scheduler overflow, DST, sleep and replay | Owners confirm user-visible policy in job contracts and fixtures. |
| Accessibility, resource ceilings and release reliability | Take local runtime/Narrator traces and representative benchmarks. Choose thresholds from evidence. |
| Agent-instruction and skill enforcement | Validate discovery by installed client. Use tests/CI and runtime controls for deterministic gates, with agent instructions and explicit human decisions where appropriate. |

## Knowledge route

The [coverage matrix](../coverage-matrix.md) and [handbook crosswalk](handbook-crosswalk.md) preserve H topics and original IDs. Each independent finding is linked to a proposed or confirmed canonical entry through a [machine-readable finding map](finding-map.json). Follow the requirement's applicability, implementation pointers, review trigger, skills and tests in the [catalogue](../../engineering-knowledge/README.md). Archive future evidence with the relevant decisions rather than promoting a recommendation by discovery.
