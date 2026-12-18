# Wayfinder Tauri desktop

For the portable Windows GNU toolchain in this checkout, run from the repository root with stable Rust GNU installed and dependencies cached.

```powershell
& ./apps/wayfinder/webview/Build.ps1 -Offline -Verify -ToolchainBin .wayfinder-toolchain/w64devkit/bin -ResourceBin .wayfinder-toolchain/llvm-mingw-20260616-ucrt-x86_64/bin
```

The optional `-Verify` switch checks the UI fingerprint, frontend tests (including a headless Edge shell fixture), provider fixtures, core and WebView tests and launcher targets, then prints a SHA-256 digest of the debug executable. It uses no live provider key and does not sign or publish anything. Use Node 24 and installed Microsoft Edge. To avoid replacing a running development executable, pass `-Output test` to use `target/verification/debug` and leave the desktop shortcuts untouched.

GCC links against the Rust GNU import libraries. LLVM windres handles spaces in the project path. Both directories are local build prerequisites and are excluded from Git. The standard MSVC build remains available below.

The Windows Tauri 2 host builds the SolidJS and TypeScript interface in `frontend/`. Babel compiles Solid TSX and esbuild bundles the main and trial windows. The layout, CSS tokens, and icons come from the reviewed Wayfinder HTML. Workspace, task, chat, preference, and connection data use Tauri commands backed by the Rust core. The provider adapter uses a bounded private pipe and Windows credential storage.

From the repository root, use PowerShell and a supported [Tauri Windows toolchain](https://v2.tauri.app/start/prerequisites/#windows):

```powershell
& ./apps/wayfinder/webview/Build.ps1
```

The build checks TypeScript, bundles the frontend, and produces `target/debug/wayfinder-webview.exe`. It refreshes the primary `Wayfinder Preview.lnk` and its `Wayfinder.lnk` alias at the repository root. Both use the same executable and default app-data profile. Use `-Offline` when Cargo dependencies are cached. Set `WAYFINDER_PROVIDER_PYTHON` at build time to the installed Python executable for the existing provider worker. The worker scripts are resolved from the checkout used to build the executable.

The live identifier is `local.wayfinder.desktop`. Its SQLite records and Iron Web notes use a fresh app-data directory under the V1 storage decision. An absolute `WAYFINDER_DESKTOP_DATA` value can isolate a test installation. The egui checkpoint and its data are available through the preserved backup. [Architecture](../../../docs/architecture/ARCHITECTURE.md)

## Development features

The development build uses this checkout and the configured Python runtime. To exercise the executable with disposable data and a local model fixture, run `python -B apps/wayfinder/webview/test_development.py apps/wayfinder/webview/target/debug/wayfinder-webview.exe --fixture` from the repository root with port 11434 free. The scheduled `--check-due` command returns a nonzero exit status on profile, evaluation or dispatch failure.

- **Files** opens a local folder for the session. Use relative paths. List and search names, read UTF-8 text, hash, create folders, write, edit, copy, move, rename, trash and restore. Choose History to see recovery IDs. Edited and trashed originals stay under .wayfinder-history in the selected folder. Restore to an unused name with the original extension. A batch accepts 20 steps and stops at the first error. Earlier successful operations remain. Writing or editing accepts up to 1 MiB of supported text. Reads display up to 32,000 characters. Search stops after 500 results or 10,000 entries. Links and reserved paths are excluded.
- **Files → Local agent** accepts a goal and an installed local Ollama model ID. It can inspect files with up to eight list, search, read or hash operations. The agent uses excerpts, stops repeated calls and presents proposed changes for review. To request a batch from a chat model instead, type /files followed by a task. That route uses normal chat context. Choose Review file actions on a valid response, select a folder and approve changes.
- **Browser Sessions** offers both text extraction and a separate private interactive window. Enable web access in Security, type a public HTTPS address and choose Open. Use Find, Fill and Click with exact visible labels. Browser commands require confirmation. Only the current origin is allowed for top-level navigation. Pop-ups and downloads are blocked. Handle sensitive input manually. Check the page after a command. Cross-origin sign-ins, embedded frames and custom widgets may require manual intervention.
- **Settings → Data** saves local, unencrypted snapshots of all workspace records, including chats, workflows, preferences, Library revisions, meeting artifacts and Iron Web memory. Verify and open copy checks file digests and SQLite integrity. The recovered profile is separate. Reopen it from Data. Restore clears connection records and web, hosted-provider and unattended grants. External working folders, Windows credentials, browser profiles and the Windows task are outside the snapshot. Keep sensitive backups protected. This is local recovery and will not protect against disk loss.
- **Automations** optionally registers a per-user Windows task checking approved local runs every minute while signed in. The primary profile uses the EXE at its current path. Disable the task before moving that folder. When Wayfinder owns the database its in-process scheduler handles dispatch. Missed checks resume at the next launch or timer tick. Use the tray for a running session.

## Development build

Keep Wayfinder.exe beside the runtime folder. To reproduce the local build with CPython 3.13.2, run these commands from apps/wayfinder/webview.

```powershell
npm.cmd run check
npm.cmd run build
$env:WAYFINDER_PORTABLE = '1'
cargo build --locked
python.exe -E -s -S -B development.py
```

Choose Automations → Run in background to hide the window and keep the scheduler active. Use the Windows notification area icon to reopen Wayfinder. Closing the application ends the process.

## Running a workflow

Choose Plan with agent or type /agent followed by a goal. When the selected model returns a valid two-to-eight-step JSON plan, choose Review proposed workflow. Edit or approve the steps in Activity. The model performs text tasks and cannot dispatch tools from generated instructions.


In **Security**, allow the hosted provider for the current workspace before granting chat or workflow permission. NVIDIA and its Llama route share the NVIDIA setting in Providers. Ollama uses the local adapter. Activity records changes to workspace policy.

**Add to chat → Team review** or `/team` creates a three-call draft, review and final edit using the selected model. Include the needed material directly in the request. This mode excludes unrelated chat history and automatic memory. In **Activity**, choose **Schedule review** for a one-time reminder. At the due time or next launch, the task waits for approval. Closing the application stops the review timer. Enable scheduled Ollama runs in **Security** first. For Ollama instructions without slash commands, **Approve scheduled local run** permits one run at the due time or next launch. A stale revision, busy worker pool or inactive workspace leaves the task for manual review.

Enable public page reads in **Security**. **Browser Sessions → Browse public pages** reads an approved public HTTPS page. Select same-site links and confirm the listed addresses together. Export the reviewed report as Markdown or plain text. Collect up to eight sources, filter by phrase and save the result in Library. The worker accepts UTF-8 HTML and text up to 1 MB and 80,000 extracted bytes per page. It rejects redirects, query strings, credentials, custom ports and nonpublic IPv4 destinations. Digests cover the extracted text. The reader does not execute scripts or submit forms.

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

**Back up** saves 1–100 selected Library documents totaling up to 4 MiB of saved text. The password cannot be reset. **Restore backup** previews titles and saved text before adding copies to the selected workspace. Each archive restores once per workspace. Back up library includes every saved, non-trashed document within the same limits. Archives include names, formats, current text, favourites and collection paths. They exclude unsaved drafts, prior versions, chat history, memory, permissions, account credentials and browser profiles. Sensitive material typed into a document is part of its text. Existing backups survive deletion of the originals.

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

Run `./Test-Package.ps1 -Archive <freshly-built-zip>` from the webview directory on a trusted local build. It checks the archive digest and file manifest, launches with isolated data and WebView2 directories, and requests a clean shutdown. Add `-RequireSignature` to reject unsigned executables. The digest and manifest detect accidental damage. They cannot establish publisher identity. Test profiles remain under target for inspection.

### Side-by-side Windows installation

Use `Install-Wayfinder.ps1 -Archive <zip> -ExpectedSHA256 <trusted-release-digest>` only with an independently authenticated digest. Production mode requires a valid Authenticode signature on Wayfinder.exe and creates a launcher under the current user's LocalAppData/Programs/Wayfinder directory. Close Wayfinder before switching versions. The installer verifies staged files before changing the launcher. Run `Install-Wayfinder.ps1 -Rollback` to switch to the previous verified package. This changes only the executable selection. It does not restore a database or prove schema compatibility.

For locally built unsigned test packages only, add `-TestProfile` to install and rollback commands. This selects target/install-test for binaries and shortcuts. Launching a shortcut manually still uses normal app data unless you explicitly set WAYFINDER_DESKTOP_DATA. Use Test-Package.ps1 for an isolated startup check.

## Review and integration features

- Chats → Add to chat → Choose mode from draft selects a built-in path with local keyword rules. File goals, web addresses and review requests route to file planning, Browser Sessions and team review respectively. Other goals use the workflow planner. Review the resulting draft before sending. Discovered packages do not gain execution permission.
- Activity → Schedule offers one reminder or reminders every 24 hours or seven days. Fixed intervals can shift relative to local clock time at daylight saving transitions. A due reminder moves to Needs Attention and keeps its next due time. Missed intervals collapse into one review. Editing the steps, running, cancelling or removing the schedule ends the series. Unattended approvals remain single use.
- Browser Sessions can queue 12 Find, Fill or Click actions for the current address. Review one action at a time and verify its result on the website. Clear the sequence if the page did not respond as expected. The queue lives only in this view.
- Review files accepts UTF-8 CSV and TSV up to the shared 1 MB limit. It shows numbered rows with quoted values and preserves leading zeros. It does not evaluate formulas. Limits are 10,000 rows, 256 fields per row and 300,000 preview characters.
- Connections offers Gmail, Google Docs and Google Calendar. Each needs separate Google consent for the selected account and workspace. Docs checks the Drive file endpoint and Calendar checks the primary calendar endpoint. Checks request only response type metadata. A connection check does not create files, send messages or change events.
- The Windows installer checks package paths and expansion limits before extraction. Production upgrades compare the publisher with the installed executable. Release signing still requires the publisher's signing process.
