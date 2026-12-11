# Workspaces and Library implementation

## Authority and outcome

The founder requested this change on 11 December 2026 and accepted Automatic Change-Impact Analysis. Implement workspace organisation, navigation and document management using the preceding Notion investigation. Rename the Artifacts destination to Library in the Rust and Tauri applications. Keep Wayfinder's identity and the approved single-user, local-first model.

The governing sources are docs/design/design.md Page 2 and Page 4, PRD WF-UX-02–05 and the file/document and research journeys, architecture A05, A10, A13, B01–07, and Part 6, and docs/architecture/database.md's separate managed-file storage decision. The existing app-data owner and SQLite connection remain authoritative.

## Automatic Change-Impact Analysis

Baseline is merge commit `223ed59`. The user has an existing `.gitignore` edit and an untracked preview shortcut. The current native and Tauri interfaces support workspace creation/activation and imported meeting-text preview. The shared core consumes the native workspace store. Library collections, editing, versions and recovery are incomplete.

| Effect | Components and required checks |
| --- | --- |
| Workspace browsing and organisation | Persist pins, description, icon, recent visits and last section. A detail view can browse a peer workspace without activating it. Creation opens Overview. Activation remains explicit and returns Home. Archive rejects active work and requires a replacement for the active workspace. |
| Library discovery | Keep the approved thumbnail grid. Add workspace scope, content/name search, favourites, recents, sorting, format filters, nested virtual collections and distinct empty states. Collections reference documents without moving Windows files. |
| Document lifecycle | Plain UTF-8 text and Markdown are the first qualified adapters. Support create/import, preview, explicit edit, autosave, rename, collection membership, version restore, Trash/restore and native export. Show real saving and error states. |
| Persistence and compatibility | Add a transactional schema migration from version 2. Import existing meeting records as Library documents while retaining their IDs and original managed paths. Reject future schemas. Store immutable version bytes in managed files and metadata in SQLite. Checkpoint identity and revision checks prevent stale writes. |
| Scope and filesystem boundary | Rust validates workspace and document identity for every operation. Mutation requires the expected active workspace. Explicit read-only browsing can select another known workspace. Renderer commands accept IDs and bounded content. Native pickers own external paths. Imported text remains inert. |
| Recovery and concurrency | A successful save means verified bytes and a committed pointer. A failed or conflicting save keeps the editor draft available. Version restore creates a new current revision. Trash is recoverable and retains collection membership. Active task references prevent unsafe document removal or transfer. |
| Integration | Shared domain code serves core/Tauri and the native store worker. Update Library route labels, contextual search and shortcut destinations. Retain compatibility for historical records and route references. |

Applicable requirements are DESK-005, DESK-017, DATA-001, DATA-003, DATA-004, SEC-001, ART-001–004, UIUX-001–002, UIUX-005, UIUX-007–009, UIUX-012–013, UX-001–002 and their applicable dependencies. The architecture/data, artifact safety, security, desktop accessibility, UI/UX, guideline maintenance and quality procedures apply. Provider, runtime deployment, connector authentication, memory ingestion and product-skill packaging procedures are outside this local document change.

The Notion investigation supplies evidence for hierarchical navigation, explicit scope, local storage ownership and recoverable document lifecycle. Its Windows artifact was Notion 7.40.1, SHA-256 `7e508b1eca04c517c635cafcdbc3bd5f6d3d2d2752a99f9edb7ad3d9c201a483`. REA extraction and source inspection established native tab persistence and SQLite transactions. Cloud permissions, team collaboration and Notion's CRDT deployment were not locally verified. Wayfinder's existing approved scope governs those differences.

## Technical plan

1. Add a shared Rust Library domain and additive schema migration. Keep the existing database owner, native request worker and typed Tauri commands.
2. Implement workspace metadata/detail queries and guarded lifecycle actions. Use scoped IDs and explicit activation.
3. Implement managed immutable document revisions, content search, nested virtual collections, history, optimistic concurrency, recoverable Trash and picker-bound import/export.
4. Build the React Workspaces and Library components around those contracts, retaining search/filter/scroll/editor state and theme tokens.
5. Expose equivalent organisation and document actions through the native Rust interface and store worker. Rename visible routes and search destinations to Library.
6. Verify against disposable data, update governing labels and current guidelines, and record observed checks below.

## Verification plan

- Migrate a version-2 fixture and reopen its imported document with unchanged ID and bytes. Verify rollback on invalid/future schemas and exclusive ownership.
- Browse another workspace without changing selection. Deny stale-workspace mutations and cross-workspace ID substitution.
- Exercise nested collections, cycle/duplicate-name rejection and reference-only membership changes.
- Save and reopen documents, reject stale revisions and externally changed bytes, preserve drafts after failure, and restore a historical version as a new revision.
- Exercise search scope, favourites, recents, Trash/restore, task-dependent deletion blocking and explicit transfer destinations.
- Validate UTF-8, file extensions, size bounds, traversal/reparse guards and exact exported bytes using harmless fixtures.
- Run affected Rust tests, formatting, Clippy, locked builds, TypeScript and frontend build, governance verification and UI guideline checks.
- Inspect both desktop interfaces with isolated app-data roots. Check keyboard/focus, dark/light themes, compact widths, empty/error and populated states. Record native assistive-technology limits explicitly.

## Checkpoint

Analysis completed before feature changes. Implementation is in progress. Baseline guideline freshness check passed for 25 monitored source and asset files. Runtime verification and implementation evidence will be recorded here before completion.

The [build and test logs](../engineering/evidence/workspaces-library/logs/) contain the original verification output for this work.
