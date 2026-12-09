# Wayfinder

Wayfinder is a local-first Windows desktop assistant. The Rust desktop shell opens in Royal Amethyst on first launch. Choose from 32 palettes in Settings → General → Appearance. The sun and moon controls recall the last choice for each mode. The typography uses [Inter](https://github.com/rsms/inter) under the included [font license](apps/wayfinder/desktop/assets/Inter-OFL.txt).

Home has eight fixed-size, scrollable cards that expand in place, local session search with `Ctrl+K`, and a chat overlay that retains drafts and attachments while the app is open. Open **Chat → Model chat** inside a workspace to test a selected model provider or run a meeting-transcript review. The toolbar toggles the sidebar, and its divider resizes it. SQLite saves workspaces, the active selection, and workspace Activity. [Model setup and chat tests](apps/wayfinder/Googleagent/README.md#try-model-chat-in-the-desktop)

## Run the desktop app

On Windows, use stable Rust and the Microsoft C++ build tools with the Windows SDK. From the project root in PowerShell, run:

```powershell
& './apps/wayfinder/desktop/Build.ps1'
```

Double-click `Wayfinder.lnk` in the project root. The build script recreates this local shortcut and points it at the executable, including its embedded icon.

Press `F11` while the Wayfinder window is active to enter or leave fullscreen on Windows.

The build also supports a portable MinGW GCC bin directory via `-ToolchainBin` with the `stable-x86_64-pc-windows-gnu` Rust toolchain installed.

Iron Web's standalone memory engine and benchmarks have their own [runbook](Iron%20Web%201.0/README.md). The [architecture](ARCHITECTURE.md) and [product requirements](Wayfinder_PRD_v1.0.md) describe the broader application.

The [desktop UI/UX guidelines](docs/design/UI-UX-GUIDELINES.md) describe current interface patterns and how to maintain them. The [native desktop audit](docs/design/DESKTOP-UI-AUDIT.md) contains the before-and-after screenshots and verification results.
