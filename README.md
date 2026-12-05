# Wayfinder

Wayfinder is a local-first Windows desktop assistant. The Rust desktop shell uses the Midnight Lavender theme, a gradient W mark, and [Inter](https://github.com/rsms/inter) under the included [font license](apps/wayfinder/desktop/assets/Inter-OFL.txt). Destination pages are placeholders for later features.

## Run the desktop app

On Windows, use stable Rust and the Microsoft C++ build tools with the Windows SDK. From the project root in PowerShell, run:

```powershell
& './apps/wayfinder/desktop/Build.ps1'
```

Double-click `Wayfinder.lnk` in the project root. The build script recreates this local shortcut and points it at the executable, including its embedded icon.

The build also supports a portable MinGW GCC bin directory via `-ToolchainBin` with the `stable-x86_64-pc-windows-gnu` Rust toolchain installed.

Iron Web's standalone memory engine and benchmarks have their own [runbook](Iron%20Web%201.0/README.md). The [architecture](ARCHITECTURE.md) and [product requirements](Wayfinder_PRD_v1.0.md) describe the broader application.
