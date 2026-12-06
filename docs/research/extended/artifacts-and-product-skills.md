# Artifact safety, history and product skills

WF-13 · Independent research verified 2026-12-06 · Checkout `a8dc6f38f982dc555489c4669b775531525163a3`.

## Wayfinder baseline

Home attaches selected paths to an in-memory draft. Product architecture assigns the Artifact Manager immutable versions and distinguishes working copies, previews and external exports. There is no implemented format registry, renderer, exporter or user skill package manager in the clone.

<a id="f13-01"></a>

## F13-01 · Intake validates the actual file

Evidence class — recommended practice.

OWASP's file-handling guidance combines type allowlists, independent content checks and resource limits. User filenames, declared MIME types and extension alone are weak evidence. The picker returns a path that can change between selection and use. [SRC-UPLOAD](https://cheatsheetseries.owasp.org/cheatsheets/File_Upload_Cheat_Sheet.html)

**Verification case.** Test empty, truncated, mislabeled and over-limit benign fixtures plus a renamed or locked file. Bound expanded bytes, nesting, CPU and memory, resolve scope at use time and produce a readable error without degrading the original. Keep a source hash and parser version for reproducibility.

<a id="f13-02"></a>

## F13-02 · Render untrusted previews within their own boundary

Evidence class — recommended practice.

WebView2 guidance emphasizes validating origin/navigation and limiting native host objects and message bridges. Future Tauri capabilities are controls for specified windows/webviews and commands. Current egui rendering has no such bridge. [SRC-WEBVIEW](https://learn.microsoft.com/en-us/microsoft-edge/webview2/concepts/security) [SRC-APPSEC](https://v2.tauri.app/security/capabilities/) [SRC-UPLOAD](https://cheatsheetseries.owasp.org/cheatsheets/File_Upload_Cheat_Sheet.html)

**Verification case.** Compare a plain local preview with a document containing a harmless external reference and an unknown renderer type. Observe that preview does not contact a remote origin, expose host commands or inherit edit/export rights without policy. Exercise close, failure and recovery with the source still readable.

<a id="f13-03"></a>

## F13-03 · Safe export and conflict-aware saves

Evidence class — platform convention.

ReplaceFileW offers a Windows replacement operation with optional backup under platform constraints including same-volume placement. An app-level save still needs explicit destination authorization, observing errors and recovery. External edits can race the proposed write. [SRC-REPLACE](https://learn.microsoft.com/en-us/windows/win32/api/winbase/nf-winbase-replacefilew) [SRC-BACKUP](https://sqlite.org/backup.html)

**Verification case.** On a disposable same-volume destination and a separately qualified cross-volume export, test sharing violation, permissions, disk-full simulation, user cancellation and an externally modified version. Compare the pre-save hash before replacement, preserve source/version identity and never report success until verified.

<a id="f13-04"></a>

## F13-04 · Treat a product skill as code or instructions with provenance

Evidence class — recommended practice.

The Agent Skills format specifies name and description, supports optional scripts, and labels allowed-tools experimental. Discovery metadata cannot grant runtime capabilities. Engineering skills configure a coding client, while Wayfinder product skills run under a different authority and lifecycle. [SRC-SKILLS](https://agentskills.io/specification) [SRC-OWAG](https://genai.owasp.org/resource/owasp-top-10-for-agentic-applications-for-2026/) [SRC-SLSA](https://slsa.dev/spec/v1.2/build-provenance)

**Verification case.** Inventory package publisher, digest, version, allowed trigger and requested resource scopes. In an isolated fixture install a metadata-only skill, preview an ordinary update that requests more access and verify prior grants do not expand. Check conflicts, disablement and rollback of a version.

<a id="f13-05"></a>

## F13-05 · Separate artifact revisions, working copies and exports

Evidence class — recommended practice.

A confirmed export writes outside the internal artifact version history. Reverting an internal revision cannot recall a sent file. Durable version identity, linked source citations and a visible conflict state preserve what a user reviewed. [SRC-REPLACE](https://learn.microsoft.com/en-us/windows/win32/api/winbase/nf-winbase-replacefilew) [SRC-HAI](https://www.microsoft.com/en-us/research/publication/guidelines-for-human-ai-interaction/) [SRC-BACKUP](https://sqlite.org/backup.html)

**Verification case.** Exercise two edits from one base revision, interrupted autosave, reopen and an export after the external file changes. Recover the last validated revision, present both edits when necessary and preserve lineage from approved revision to exported bytes. Founders decide autosave frequency and retention.

## Open evidence

Supported file types, parser/sandbox choice, autosave window, retention, conflict UI, trust/signing roots and third-party product skill policy await design decisions. A safe treatment for one format cannot establish safety for all.

These verification cases are designs for later qualification. [Search history](../research-prompts/search-log.md) · [Source metadata](../sources/index.json) · [Research synthesis](../synthesis/research-synthesis.md).
