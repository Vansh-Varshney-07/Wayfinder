# Wayfinder

Wayfinder is a local-first Windows desktop assistant. **Wayfinder Preview.lnk** is the primary launcher. It opens the Tauri desktop with the reviewed Wayfinder layout, Settings, Workspaces, and Library on the same Rust workspace store. **Wayfinder.lnk** opens the same app. Settings and the toolbar control its light and dark palettes. The previous egui checkpoint is available as a backup with its existing local data.

Home shows workspace task cards, Workspace Overview and Connections. Task cards open their matching Activity tabs. Use **New workspace** in the toolbar or on the Workspaces page. **Chats** contains project folders and conversations in the active workspace. Choose a model in Chats or set the default in **Settings → Models**. Use **Provider setup** to configure credentials and remote access. Chat drafts stay in their chat during the session. Use **Chats → + → Review text files** to preview up to eight UTF-8 text or Markdown files totaling 1 MB. Search for a phrase to extract numbered lines, then save a Markdown copy to Library or add the text to the draft. Sending a draft shares its contents with the selected model. Review model replies before using **Save to Library**. Library supports editing, version history and verified export to an unused filename. `Ctrl+K` searches pages and workspace records, and `Ctrl+Shift+K` opens the Manage feature finder. The toolbar toggles the sidebar, and its divider resizes it. SQLite saves workspaces, the active selection, and workspace Activity. [Model setup and chat tests](apps/wayfinder/Googleagent/README.md#try-model-chat-in-the-desktop)

## Build the Tauri desktop

Try the local workflows in a test workspace.

1. In Chats, select **+ → Review text files**. Choose two text files, then use **Find duplicates** or extract lines containing a phrase. Reports include source names, timestamps and SHA-256 fingerprints. No file is moved or deleted.
2. **Review later** keeps the proposed copy locally under **Activity → Needs Attention**. Select **Review copy** to save or decline it. Saved copies can be edited, versioned and exported from Library. Plan mode records the proposed response as a task and never executes the steps automatically.
3. Press Ctrl+K, search for **Browser Sessions**, and open the local reading room test. Choose the demo account and approve or decline the practice request. After approval, close and reopen the test window and check the receipt. This is a local fixture. No real sign-in, third-party navigation or booking is performed.

The Windows development build uses the checkout's provider scripts and local Python installation. A signed installer, unrestricted autonomous execution, real-site workflows and complete release qualification are outstanding.

See the [Tauri build and local data instructions](apps/wayfinder/webview/README.md). The architecture assigns the live build its own app data. Existing egui workspaces and notes stay in their previous directory.

## Repository layout

| Location | Contents |
| --- | --- |
| [apps/wayfinder](apps/wayfinder/) | Tauri desktop, shared Rust core, legacy desktop, and provider adapters |
| [Iron Web 1.0](Iron%20Web%201.0/) | Standalone memory engine and benchmarks |
| [docs/product](docs/product/) | Product requirements |
| [docs/design](docs/design/) | Design decisions, feature plans, and [screenshots](docs/design/screenshots/interaction-review/README.md) |
| [docs/architecture](docs/architecture/) | System architecture and database design |
| [docs/engineering](docs/engineering/) | [Task ledger](docs/engineering/TASKS.md), development workflow, and [build evidence](docs/engineering/evidence/workspaces-library/logs/) |
| [docs/engineering-knowledge](docs/engineering-knowledge/) and [docs/research](docs/research/) | Requirement catalogue and research references |
| [testing](testing/) | Verification scripts and fixtures |

## Run the legacy desktop build

On Windows, use stable Rust and the Microsoft C++ build tools with the Windows SDK. From the project root in PowerShell, run:

```powershell
& './apps/wayfinder/desktop/Build.ps1'
```

The legacy build script creates `Wayfinder Legacy.lnk`. Use the Tauri build instructions for the primary launcher.

### Iron Web in Chats

In the main Windows desktop, chat normally to use Iron Web. Wayfinder saves eligible
statements from the user and retrieves matching workspace notes for approved NVIDIA
and local Ollama chats. Approve NVIDIA once for the workspace in **Settings → Providers**.
Use **Data** to turn workspace memory off. The explicit `/remember`, `/recall`, and
`/forget` commands remain available. [Iron Web context](docs/design/IRON-WEB-MODEL-CONTEXT.md)

Notes use a separate SQLite file per workspace under the respective desktop app-data
directory. Recall uses keyword search. The legacy desktop uses explicit commands
and local Ollama for model-assisted recall. Existing standalone Iron Web data stays
where it is.

Press `F11` while the Wayfinder window is active to enter or leave fullscreen on Windows.

The build also supports a portable MinGW GCC bin directory via `-ToolchainBin` with the `stable-x86_64-pc-windows-gnu` Rust toolchain installed.

### Local resource folders

Open Tools, Skills, Agents, or Automations to create its folder under `%LOCALAPPDATA%\Wayfinder\library`. Add one `*.json` file or a package folder containing `resource.json`. Leave the page and reopen it to see changes. In Tools, entries from this folder appear under **Discovered tools**.

```json
{"version":1,"kind":"tools","name":"Report lookup","description":"Find a saved report by title."}
```

Use `tools`, `skills`, `agents`, or `automations` as the `kind`, matching the folder. Skills also recognizes folders with a `SKILL.md` file and displays the folder name. Discovered entries await registration and review. Automations discovered this way appear as drafts. The built-in Wayfinder assistant is under **Settings → App assistant**. Import text and Markdown into **Library** through the file picker. Imported documents are saved in the selected workspace.

Iron Web's standalone memory engine and benchmarks have their own [runbook](Iron%20Web%201.0/README.md). The [architecture](docs/architecture/ARCHITECTURE.md) and [product requirements](docs/product/Wayfinder_PRD_v1.0.md) describe the broader application.

The [backend integration audit](docs/design/WAYFINDER-BACKEND-INTEGRATION-AUDIT.md) records existing desktop connections, missing services and unfinished adapter logic.

The [desktop UI/UX guidelines](docs/design/UI-UX-GUIDELINES.md) describe current interface patterns and how to maintain them. The [native desktop audit](docs/design/DESKTOP-UI-AUDIT.md) contains the before-and-after screenshots and verification results.
