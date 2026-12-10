# Wayfinder

Wayfinder is a local-first Windows desktop assistant. **Wayfinder.lnk** opens the Tauri desktop with the reviewed Wayfinder HTML layout and a real Rust workspace store. Settings and the toolbar control its light and dark palettes. The previous egui checkpoint is available as a backup with its existing local data.

Home shows workspace task cards, Workspace Overview and Connections. Task cards open their matching Activity tabs. Use **New workspace** in the toolbar or on the Workspaces page. **Chats** contains project folders and conversations in the active workspace. Choose a model in Chats or set the default in **Settings → Models**. Use **Provider setup** to configure credentials and remote access. Drafts and staged files stay in their chat during the app session. `Ctrl+K` searches pages and workspace records, and `Ctrl+Shift+K` opens the Manage feature finder. The toolbar toggles the sidebar, and its divider resizes it. SQLite saves workspaces, the active selection, and workspace Activity. [Model setup and chat tests](apps/wayfinder/Googleagent/README.md#try-model-chat-in-the-desktop)

## Build the Tauri desktop

See the [Tauri build and local data instructions](apps/wayfinder/webview/README.md). The architecture assigns the live build its own app data. Existing egui workspaces and notes stay in their previous directory.

## Run the legacy desktop build

On Windows, use stable Rust and the Microsoft C++ build tools with the Windows SDK. From the project root in PowerShell, run:

```powershell
& './apps/wayfinder/desktop/Build.ps1'
```

The legacy build script points `Wayfinder.lnk` at the legacy executable when run. Use the Tauri build instructions for the current interface.

### Iron Web in Chats

In an active workspace, use `/remember <note>` to save a note, `/recall <keywords>`
to find saved notes and their IDs, or `/forget <id>` to remove one. These commands
work without a model. Select a local Ollama model and use `/ask-memory <question>`
to ask it a question with up to five relevant Iron Web notes.

Notes start empty and use a separate SQLite file per workspace under
`%LOCALAPPDATA%\Wayfinder\memory`. Recall uses keyword search. Ordinary chat does
not add notes or send them to remote providers. Existing standalone Iron Web data
stays where it is.

Press `F11` while the Wayfinder window is active to enter or leave fullscreen on Windows.

The build also supports a portable MinGW GCC bin directory via `-ToolchainBin` with the `stable-x86_64-pc-windows-gnu` Rust toolchain installed.

### Local resource folders

Open Tools, Skills, Agents, or Automations to create its folder under `%LOCALAPPDATA%\Wayfinder\library`. Add one `*.json` file or a package folder containing `resource.json`. Leave the page and reopen it to see changes. In Tools, entries from this folder appear under **Discovered tools**.

```json
{"version":1,"kind":"tools","name":"Report lookup","description":"Find a saved report by title."}
```

Use `tools`, `skills`, `agents`, or `automations` as the `kind`, matching the folder. Skills also recognizes folders with a `SKILL.md` file and displays the folder name. Discovered entries await registration and review. Automations discovered this way appear as drafts. The built-in Wayfinder assistant is under **Settings → App assistant**. Import meeting text into **Artifacts** from any folder via the file picker. Imported text is saved in the selected workspace.

Iron Web's standalone memory engine and benchmarks have their own [runbook](Iron%20Web%201.0/README.md). The [architecture](ARCHITECTURE.md) and [product requirements](Wayfinder_PRD_v1.0.md) describe the broader application.

The [backend integration audit](docs/design/WAYFINDER-BACKEND-INTEGRATION-AUDIT.md) records existing desktop connections, missing services and unfinished adapter logic.

The [desktop UI/UX guidelines](docs/design/UI-UX-GUIDELINES.md) describe current interface patterns and how to maintain them. The [native desktop audit](docs/design/DESKTOP-UI-AUDIT.md) contains the before-and-after screenshots and verification results.
