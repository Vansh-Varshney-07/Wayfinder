# Wayfinder Settings implementation

## Scope and authority

Implement the reviewed Appearance, Layout and Shortcuts flows in the Windows Tauri app. Keep General, model selection, provider setup and archived chats accessible, and let Settings search open the controls already owned by Home, Workspaces, Connections, Browser Sessions, Data and Security. Settings remains app-wide and local. Browse themes keeps the 34-palette catalog. Search pins, Activity views and chat drafts keep their existing workspace or chat scope.

The [PRD](../product/Wayfinder_PRD_v1.0.md#7-user-experience-specification-product-level) governs navigation and accessibility. [Settings Q01–05 and Q17–20](design.md#page-13-settings) govern scope, discovery, Windows appearance, shortcut conflict review and resets. [Architecture A05 and Part 9](../architecture/ARCHITECTURE.md#a05--how-should-the-frontend-communicate-with-the-trusted-core) put durable writes in the Rust core and transient view state in React. [Database](../architecture/database.md) remains the data authority.

## Reference patterns

VS Code separates shortcut capture, resolution and user override storage. Its Settings index points to the real editor control, its workbench layout separates placement from content, and its theme picker can show a candidate before committing. Wayfinder adapts those contracts to its own commands and surfaces. [Keybindings](https://code.visualstudio.com/docs/configure/keybindings) · [Settings](https://code.visualstudio.com/docs/configure/settings) · [Layout](https://code.visualstudio.com/docs/configure/custom-layout) · [Themes](https://code.visualstudio.com/docs/configure/themes)

The local VS Code Stable 1.150.0 install identifies commit `c1c08d4bc39acf595a956a93846b9cd257d466af`. REA inspected the installed theme package and analyzed seven inert ECMAScript sources transpiled from the exact commit’s public TypeScript, with source maps retained beside them. It parsed all seven sources, visited 33,755 syntax nodes, and recorded bounded semantic coverage. The analysis did not execute VS Code or resolve imports outside the selected sources. Its retained application evidence is `ev_d83fc758eff61ae4f724b3aeb5ca7605bc90bb2d794c1a6f474dd4fc0c27602d`.

- The recorder and editor separate defining a candidate from calling the editing service. The resolver processes effective bindings against context. Wayfinder uses that separation for one focused-window context and checks the exact displaced command in Rust. [Recorder](https://github.com/microsoft/vscode/blob/c1c08d4bc39acf595a956a93846b9cd257d466af/src/vs/workbench/contrib/preferences/browser/keybindingWidgets.ts) · [Editor](https://github.com/microsoft/vscode/blob/c1c08d4bc39acf595a956a93846b9cd257d466af/src/vs/workbench/contrib/preferences/browser/keybindingsEditor.ts) · [Resolver](https://github.com/microsoft/vscode/blob/c1c08d4bc39acf595a956a93846b9cd257d466af/src/vs/platform/keybinding/common/keybindingResolver.ts)
- Workbench actions control placement and visibility independently. The Settings editor has its own search state, and the theme service owns color theme application. Wayfinder uses its own Settings index, layout fields and semantic palette tokens. [Layout actions](https://github.com/microsoft/vscode/blob/c1c08d4bc39acf595a956a93846b9cd257d466af/src/vs/workbench/browser/actions/layoutActions.ts) · [Settings editor](https://github.com/microsoft/vscode/blob/c1c08d4bc39acf595a956a93846b9cd257d466af/src/vs/workbench/contrib/preferences/browser/settingsEditor2.ts) · [Theme service](https://github.com/microsoft/vscode/blob/c1c08d4bc39acf595a956a93846b9cd257d466af/src/vs/workbench/services/themes/browser/workbenchThemeService.ts)

## Delivery order

1. Define one command catalog for React and Rust. Preserve the current Search, app destinations and Quick Chat keys and add an Open Settings command. Limit editing to commands that already have equivalent button paths. Keep Escape, text editing, IME composition, AltGr and Windows-reserved keys outside editable bindings. The first implementation records one simultaneous combination in the focused Wayfinder window. Native global registration and multi-step chords are follow-up work.
2. Wire the Tauri command to a revisioned record in the existing SQLite preference table. Rust validates the command, key, revision and exact displaced command. A replacement writes the new binding and removes the displaced binding in one transaction. Reset goes through the same conflict check. A stale revision or invalid write leaves the previous map effective. Use the effective map to drive dispatch, editor rows and toolbar hints.
3. Add the Settings index, category rail and keyboard-operable shortcut editor. Search across names, descriptions and common terms. Existing destination owners retain their own scopes and controls. In the shortcut editor, display the effective keys, scope and source, and support filtering, record-to-find, editing, removing and individual reset. Keep capture in a dialog, show the exact conflict, and return focus after close.
4. Extend Appearance with System, Light and Dark. A palette is previewed in memory and saved only on Apply. Cancel and leaving Settings restore the saved palette. System mode follows browser-reported Windows appearance and uses the saved palette for the active light or dark mode. Retain older preference records and the two toolbar mode buttons.
5. Add Layout using the existing main sidebar, Activity inspector and Quick Chat. Persist sidebar visibility through its existing key and persist inspector placement and widget size as one layout value. Reset these layout preferences together while preserving workspace content. Activity falls back to its stacked arrangement at compact widths. The layout preference changes presentation and leaves chat and task state under their existing owners.
6. Build the offline Windows executable and generate a standalone review file from the actual frontend using synthetic IPC fixtures. Exercise both frontend behavior and the compiled Rust/SQLite write path. Record what the web preview and native smoke checks establish separately.

```mermaid
flowchart TD
    A[Settings search or Shortcuts category] --> B[Find or record a key]
    B --> C[Edit a command or choose Reset]
    C --> D[Capture the candidate]
    D --> E{Valid key and available?}
    E -->|Reserved| D
    E -->|Conflict| F[Show affected command and confirm replacement]
    E -->|Free| G[Review and save]
    F --> G
    G --> H[Tauri validates revision and ownership in SQLite transaction]
    H -->|Committed| I[Update dispatch, key hints, and filter results]
    H -->|Rejected| J[Keep prior bindings and show reason]
    I --> K[Return focus to the command]
```

## Acceptance

| Surface | Checks |
| --- | --- |
| Shortcuts | Find by name or recorded key; Cancel without writes; reject invalid or reserved keys; preview and explicitly replace a conflict; reset with collision review; retain a displaced command’s button; update effective dispatch and hints; survive reload; reject stale writes and invalid replacement IDs. |
| Appearance | Keep 34 options; preview and cancel without persisting; save separate light/dark palettes; use both toolbar actions; switch OS appearance in System; load old preferences unchanged. |
| Layout | Persist inspector placement and widget size; demonstrate actual Activity and Quick Chat; reset to existing defaults; confirm no effect on a staged chat draft; verify the compact stacking behavior. |
| Settings | Reach existing sections and owning pages; test keyboard search, focus return and visible selected state at desktop and compact widths. |
