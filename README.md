# Wayfinder

Wayfinder is a local-first Windows desktop assistant. The current Rust desktop uses eframe/egui and opens in Royal Amethyst on first launch. The planned V1 Tauri host is described in the architecture. Choose from 32 palettes in Settings → General → Appearance. The sun and moon controls recall the last choice for each mode. The typography uses [Inter](https://github.com/rsms/inter) under the included [font license](apps/wayfinder/desktop/assets/Inter-OFL.txt).

Home has eight fixed-size, scrollable cards and a workspace composer. The rail has Home, Activity, Library, Automations and Manage. Open the current workspace conversation from the toolbar Assistant or the Robot card. The Widget opens five editable links for the current session. Library filters saved files, and Ctrl+Shift+K opens the Manage feature finder. Choose a provider in the composer, set the model under **Model settings**, and send a message to see the reply on Home. Drafts and staged files stay with their workspace during the app session. Use `Ctrl+K` to search the current conversation and local file names. The toolbar toggles the sidebar, and its divider resizes it. SQLite saves workspaces, the active selection, and workspace Activity. [Model setup and chat tests](apps/wayfinder/Googleagent/README.md#try-model-chat-in-the-desktop)

## Exact design preview

The [Tauri WebView preview](apps/wayfinder/webview/README.md) loads the approved HTML directly. Its launcher is **Wayfinder Preview.lnk**. The native **Wayfinder.lnk** opens the live workspace app.

## Run the desktop app

On Windows, use stable Rust and the Microsoft C++ build tools with the Windows SDK. From the project root in PowerShell, run:

```powershell
& './apps/wayfinder/desktop/Build.ps1'
```

Double-click `Wayfinder.lnk` in the project root. The build script recreates this local shortcut and points it at the executable, including its embedded icon.

### Iron Web in Home chat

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
