---
name: wayfinder-architecture-and-data
description: >-
  Use for Wayfinder changes to process ownership, IPC, persistent schemas, migrations, shared stores, backup or restore.
---

# Architecture and data review

## Scope the decision

Read [docs/architecture/ARCHITECTURE.md](../../../docs/architecture/ARCHITECTURE.md), [database design](../../../docs/architecture/database.md), [data findings](../../../docs/research/extended/architecture-and-data.md), model/readiness references and approval authority. Inspect entry points and actual lockfiles. Keep existing owner boundaries and thin module contracts. Start with one observable slice.

1. Identify each mutable fact and its owner. Trace UI, Rust, worker, memory and service events, actor/workspace, version and error path. Check authorization, idempotency, expected races, revisions, and compatibility with existing callers and stored data.
2. For schema and migration, state current and target versions, transaction/rollback and lock strategy, rebuildable indexes, preserved fields, sample legacy data and failure recovery. Do not infer journal mode or security from a package name. Identify explicit version/release evidence.
3. For backup or restore, define coherent app/data pair, supported reader, result manifest, secret/reconnect policy, and supported recovery order. Use disposable data for old/new, partial migration, disk failure and concurrent write cases.
4. Record needs for ADR, founder scope or permission change. Present traceable options and verify minimal boundary changes. Return affected DATA, DESK, memory and workflow links, tests, evidence and residual risks. Refer a changed trust boundary to the defensive security audit.
