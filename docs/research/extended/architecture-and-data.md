# Architecture, SQLite and recovery

WF-14 · Independent research verified 2026-12-06 · Checkout `a8dc6f38f982dc555489c4669b775531525163a3`.

## Wayfinder baseline

docs/architecture/ARCHITECTURE.md assigns authority to the Rust core and a separate Memory Gateway. Iron Web's storage.rs enables foreign keys, sets a five-second busy timeout and migrates in an immediate transaction up to user_version 3. It rejects a database with a later schema. The application database is still a design. SQLCipher is a candidate.

<a id="f14-01"></a>

## F14-01 · Assess the bundled SQLite version and actual journal mode together

Evidence class — platform convention.

Iron Web locks rusqlite 0.32.1 with bundled libsqlite3-sys 0.30.1. That tag's bundled header is SQLite 3.46.0. SQLite documents a WAL-reset bug in releases through 3.51.2, fixed in 3.51.3 and backported to 3.44.6 and 3.50.7. No journal_mode setting was found in tracked Iron Web code. Existing database journal mode can persist. docs/architecture/database.md proposes WAL for the separate app database. [SRC-SQLHDR](https://raw.githubusercontent.com/rusqlite/rusqlite/v0.32.1/libsqlite3-sys/sqlite3/sqlite3.h) [SRC-WAL](https://sqlite.org/wal.html) [SRC-RSQL](https://raw.githubusercontent.com/rusqlite/rusqlite/v0.32.1/README.md)

**Verification case.** At qualification record sqlite_version(), journal_mode, connection topology and applicable vendor fixes from a disposable copy. Review the upstream advisory before approving a dependency change. Source inspection identifies a conditional exposure, not an observed corrupt database.

<a id="f14-02"></a>

## F14-02 · A consistent backup needs a tested restore

Evidence class — recommended practice.

SQLite's online backup interface produces a consistent database snapshot. Copying a live main file alone can miss WAL or service state. The GitLab incident illustrates the difference between expecting backups and demonstrating restoration. Wayfinder additionally spans artifact files, model metadata and, eventually, secrets. [SRC-BACKUP](https://sqlite.org/backup.html) [SRC-WAL](https://sqlite.org/wal.html) [SRC-POST](https://about.gitlab.com/blog/postmortem-of-database-outage-of-january-31/)

**Verification case.** On isolated data, record a backup manifest for a coherent revision. Restore a paired executable and data snapshot and compare counts, content hashes, asset links, schema, readable memory and access rules. Record which objects and credentials must be reconnected rather than copied.

<a id="f14-03"></a>

## F14-03 · Test migrations from old, future and interrupted states

Evidence class — recommended practice.

Iron Web already has a legacy migration/re-index test plus rollback and concurrent correction cases. SQLite's own testing includes simulated I/O, interruption and resource failure. An upstream testing regime does not cover application migration semantics. [SRC-SQLTEST](https://sqlite.org/testing.html) [SRC-BACKUP](https://sqlite.org/backup.html) [SRC-BAAI](https://huggingface.co/BAAI/bge-small-en-v1.5/blob/5c38ec7c405ec4b44b94cc5a9bb96e735b38267a/README.md)

**Verification case.** Build fixtures for an old database, current data, a future version and an interrupted migration with constrained storage. Check rollback/reopening, idempotent retry, preserved user data and a useful future-version refusal. Treat caches and embedding indexes as derivable with a recorded profile/version.

<a id="f14-04"></a>

## F14-04 · Keep state ownership and contracts explicit

Evidence class — recommended practice.

The per-root core, Memory Gateway, worker, UI and runtime each own different facts. For example a worker can emit a result, while Rust owns approval/dispatch, and a provider owns an external receipt. Constraint checks and revisions protect races more reliably than an inferred UI state. [SRC-ADR](https://cognitect.com/blog/2011/11/15/documenting-architecture-decisions) [SRC-AWSID](https://aws.amazon.com/builders-library/making-retries-safe-with-idempotent-APIs/) [SRC-APPSEC](https://v2.tauri.app/security/capabilities/)

**Verification case.** Trace a proposed action from UI to Rust grant to worker result to durable receipt. Simulate a stale reader, second writer and worker reconnect without granting a second owner. An ADR should name the owner, input version, fail-closed behavior and migration plan for each proposed cross-boundary contract.

## Open evidence

Active journal mode of any installed data, live SQLite version, exact app database schema, key recovery, cross-store snapshot consistency and compatibility with future UI/worker versions remain unmeasured.

These verification cases are designs for later qualification. [Search history](../research-prompts/search-log.md) · [Source metadata](../sources/index.json) · [Research synthesis](../synthesis/research-synthesis.md).
