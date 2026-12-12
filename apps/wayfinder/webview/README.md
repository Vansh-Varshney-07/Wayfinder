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
