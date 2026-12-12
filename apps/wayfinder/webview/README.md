# Wayfinder Tauri desktop

For the portable Windows GNU toolchain in this checkout, run from the repository root with stable Rust GNU installed and dependencies cached.

```powershell
& ./apps/wayfinder/webview/Build.ps1 -Offline -Verify -ToolchainBin .wayfinder-toolchain/w64devkit/bin -ResourceBin .wayfinder-toolchain/llvm-mingw-20260616-ucrt-x86_64/bin
```

The optional `-Verify` switch checks the UI fingerprint, source processing, provider fixtures, core tests and launcher targets, then prints a SHA-256 digest of the debug executable. It uses no live provider key and does not sign or publish anything. Run the script from the root with Wayfinder closed.

GCC links against the Rust GNU import libraries. LLVM windres handles spaces in the project path. Both directories are local build prerequisites and are excluded from Git. The standard MSVC build remains available below.

The Windows Tauri 2 host builds the React and TypeScript interface in `frontend/`. The layout, CSS tokens, and icons come from the reviewed Wayfinder HTML. Workspace, task, chat, preference, and connection data use Tauri commands backed by the Rust core. The provider adapter uses a bounded private pipe and Windows credential storage.

From the repository root, use PowerShell and a supported [Tauri Windows toolchain](https://v2.tauri.app/start/prerequisites/#windows):

```powershell
& ./apps/wayfinder/webview/Build.ps1
```

The build checks TypeScript, bundles the frontend, and produces `target/debug/wayfinder-webview.exe`. It refreshes the primary `Wayfinder Preview.lnk` and its `Wayfinder.lnk` alias at the repository root. Both use the same executable and default app-data profile. Use `-Offline` when Cargo dependencies are cached. Set `WAYFINDER_PROVIDER_PYTHON` at build time to the installed Python executable for the existing provider worker. The worker scripts are resolved from the checkout used to build the executable.

The live identifier is `local.wayfinder.desktop`. Its SQLite records and Iron Web notes use a fresh app-data directory under the V1 storage decision. An absolute `WAYFINDER_DESKTOP_DATA` value can isolate a test installation. The egui checkpoint and its data are available through the preserved backup. [Architecture](../../../docs/architecture/ARCHITECTURE.md)

## Running a workflow

In **Security**, allow the hosted provider for the current workspace before granting chat or workflow permission. NVIDIA and its Llama route share the NVIDIA setting in Providers. Ollama uses the local adapter. Activity records changes to workspace policy.

**Add to chat → Team review** or `/team` creates a three-call draft, review and final edit using the selected model. Include the needed material directly in the request. This mode excludes unrelated chat history and automatic memory. In **Activity**, choose **Schedule review** for a one-time reminder. At the due time or next launch, the task waits for approval. Closing the application stops the review timer.

Choose a model in Chats. Select **Add to chat → Create workflow** or start the draft with `/steps`. Write one instruction per line. For example, paste this into a chat containing meeting notes.

```text
/steps
List the decisions recorded in these notes.
Group the follow-up actions by owner. Flag any missing deadlines.
Draft a summary using those decisions and actions.
```

Press Ctrl+Enter to inspect the steps in Activity. Each instruction uses the selected model and eligible chat context. The provider may receive prior messages and permitted memory. Plan mode requests proposals. To review individual model requests too, enable **Security → Task approval** in that workspace.

**Pause after step** preserves the current reply and stops before the next request. Edit the remaining steps or append follow-ups before resuming. **Cancel task** stops waiting for a reply and prevents subsequent requests. The provider may already have received the active request. After interruption or failure, review the first unfinished instruction before retrying. Completed messages stay in the linked chat. **Review final reply for Library** opens a separate Markdown copy decision.

Each workflow accepts up to 12 instructions totaling 23,900 UTF-8 bytes. A workspace can have 20 unfinished workflows. The desktop host admits four concurrent background workers by default. Set `WAYFINDER_MAX_WORKERS` to 1–4 before launching to lower that limit. Each chat accepts one active request. The existing provider adapter limits a model call to 65 seconds.

## Local documents

**Add to chat → Review files** accepts up to eight files totaling 1 MB. Use UTF-8 text, Markdown, saved HTML, PDF with a text layer (up to 100 pages), DOCX, PPTX or XLSX. PDF.js 6.5.438 is pinned for local PDF reading. The Python worker reads selected Office bytes in memory. A preview can include hidden content. Worksheet values are raw, formulas are omitted and part numbers can differ from display order. Saved HTML is read offline. The declared canonical address is unverified. Evidence line numbers refer to extracted text.

In **Library**, select documents and choose **Add to collection** to keep existing memberships. **Export Word** writes plain paragraphs with literal Markdown syntax. It accepts up to 90,000 UTF-8 bytes and verifies the text and saved bytes.

**Back up** saves 1–100 selected Library documents totaling up to 4 MiB of saved text. The password cannot be reset. **Restore backup** previews titles before adding copies to the selected workspace. Each archive restores once per workspace. This version includes names, formats and current text. It excludes unsaved drafts, collections, prior versions, chat history, memory, permissions, account credentials and browser profiles. Sensitive material typed into a document is part of its text. Existing backups survive deletion of the originals.

## Local Windows preview package

Use Windows x64 with WebView2, the existing build tools and CPython 3.13.2. From the repository root, run the following in a fresh PowerShell session.

```powershell
npm.cmd --prefix apps/wayfinder/webview run check
npm.cmd --prefix apps/wayfinder/webview run build
$env:WAYFINDER_PORTABLE = '1'
cargo build --release --locked --manifest-path apps/wayfinder/webview/Cargo.toml
python.exe -I -S -B apps/wayfinder/webview/package_preview.py
```

Extract the entire ZIP under `target/preview` before running Wayfinder.exe. The development package includes a private interpreter, worker scripts, license files and SHA-256 manifest. The archive is unsigned. Installer, migration, repair, update and production-signing qualification remain release work.
