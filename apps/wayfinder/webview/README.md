# Wayfinder WebView preview

The Windows Tauri host renders the [approved prototype](../../../docs/design/wayfinder-work-preview.html) directly. Its build stages the original HTML, companion art and bundled Inter fonts byte for byte and preserves their relative paths. The five areas, light and dark appearances, and sample interactions come from that source.

From the repository root, use PowerShell and a supported [Tauri Windows toolchain](https://v2.tauri.app/start/prerequisites/#windows):

```powershell
& ./apps/wayfinder/webview/Build.ps1
```

The build creates **Wayfinder Preview.lnk**. **Wayfinder.lnk** continues to start the Rust desktop that owns the current workspace store and provider connections. Where the repository's portable MinGW toolchain is present, pass its bin directory as **-ToolchainBin**. Use **-StageOnly** to verify asset hashes without building Rust.

The preview runs on bundled assets and sample state. No app commands or plugins are exposed to the page. This keeps preview actions distinct from real file changes, provider calls and approval receipts. A production replacement needs the typed Rust core contracts in [architecture A05](../../../ARCHITECTURE.md#a05--how-should-the-frontend-communicate-with-the-trusted-core) and the gaps recorded in the [integration audit](../../../docs/design/WAYFINDER-BACKEND-INTEGRATION-AUDIT.md).
