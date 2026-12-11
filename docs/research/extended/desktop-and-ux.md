# Desktop lifecycle, interaction and accessibility

WF-06 · Independent research verified 2026-12-06 · Checkout `a8dc6f38f982dc555489c4669b775531525163a3`.

## Wayfinder baseline

The shipping-shaped surface in this checkout is the Windows egui prototype. main.rs requests a centered initial size and disables window persistence. home.rs handles the overlay, search, input and picker attachments. docs/architecture/ARCHITECTURE.md A13 assigns one Rust core to each per-user app-data root. A native window restriction, tray, deep-link handler and startup registration were not evidenced.

<a id="f06-01"></a>

## F06-01 · One owner per data root

Evidence class — platform convention.

A13 settles ownership even when the delivery mechanism is open. Windows AppInstance supplies registration and activation redirection for apps that adopt the Windows App SDK. The current Win32/egui build does not use that API. Atomic election, durable request identity and result acknowledgements are separate contracts. [SRC-WIN](https://learn.microsoft.com/en-us/windows/apps/develop/launch/multi-instance-apps)

**Verification case.** With two launches targeting the same test root, observe owner count and record each activation ID when starting, minimized and already running. Also try distinct roots. Pending decisions include supported URI/file types and queuing before the primary is ready.

<a id="f06-02"></a>

## F06-02 · Geometry, scaling and monitor removal

Evidence class — platform convention.

WM_DPICHANGED supplies a suggested window rectangle for DPI-aware Windows apps. The locked eframe API can persist native geometry, but Wayfinder explicitly disables it. OS DPI notification alone does not restore an off-screen window. [SRC-DPI](https://learn.microsoft.com/en-us/windows/win32/hidpi/wm-dpichanged) [SRC-EFRAME](https://docs.rs/eframe/0.33.3/eframe/struct.NativeOptions.html)

**Verification case.** Move a window between 100% and 150% displays, disconnect the second, reopen and find an accessible title bar and controls. Compare first launch and restore only if restore is adopted. Keep coordinates and work area in consistent units.

<a id="f06-03"></a>

## F06-03 · Keyboard, modal focus and accessibility APIs

Evidence class — recommended practice.

The locked eframe manifest puts AccessKit behind a feature and the resolved Windows tree omits it. Keyboard focus, visible indication and assistive-technology semantics need distinct evidence. WCAG2ICT interprets web criteria for non-web software. APG describes a web modal interaction pattern. [SRC-EFEATURE](https://raw.githubusercontent.com/emilk/egui/0.33.3/crates/eframe/Cargo.toml) [SRC-WCAG](https://www.w3.org/TR/WCAG22/) [SRC-ICT](https://www.w3.org/TR/wcag2ict-22/) [SRC-APG](https://www.w3.org/WAI/ARIA/apg/patterns/dialog-modal/) [SRC-A11YAUD](https://accessibilityinsights.io/docs/windows/getstarted/fastpass/) [SRC-ARIA](https://www.w3.org/TR/wai-aria-1.2/) [SRC-ACT](https://www.w3.org/WAI/standards-guidelines/act/)

**Verification case.** Run a keyboard-only Home → search → attachment picker → cancel sequence. Check focus returns to the origin, or a logical successor if removed. Inspect accessible names, roles, values and live states using Windows UI Automation and Narrator. Native pickers and egui controls require their own observations.

<a id="f06-04"></a>

## F06-04 · Fullscreen, composition and editing shortcuts

Evidence class — platform convention.

Keep the action independent of its accelerator. macOS documents Control-Command-F for apps that support fullscreen. winit 0.30.13 distinguishes preedit and committed IME text. Binding Return globally can conflate candidate selection with chat submission. [SRC-EGIME](https://raw.githubusercontent.com/rust-windowing/winit/v0.30.13/src/event.rs) [SRC-APPLE](https://support.apple.com/en-us/102650) [SRC-LINUX](https://specifications.freedesktop.org/desktop-entry/latest/) [SRC-KEYWIN](https://learn.microsoft.com/en-us/windows/apps/design/input/keyboard-interactions)

**Verification case.** Exercise composing, accepting a candidate, multiline editing, selection, cut/copy/paste, Undo and Escape before assigning global shortcuts. Include RTL, long translations, non-Latin input, context menus and OS-reserved keys. Record Windows behavior separately from macOS or Linux packaging.

<a id="f06-05"></a>

## F06-05 · Startup, close and activation targets

Evidence class — recommended practice.

A notification can activate an app from different lifecycle states. Durable target identity and current authorization have to survive the notification. For Wayfinder, persisted work and “Quit” must agree with the core's policy for supervised work and startup settings. [SRC-MICAP](https://learn.microsoft.com/en-us/windows/apps/develop/notifications/app-notifications/) [SRC-WIN](https://learn.microsoft.com/en-us/windows/apps/develop/launch/multi-instance-apps)

**Verification case.** With a harmless target, compare foreground, background, closed, after sleep and after removal of the target. Check that dismissing the popup causes no action, stale targets have a recovery path and a user can reverse any supported login-start setting. Record what continues on close versus explicit Quit.

<a id="f06-06"></a>

## F06-06 · Core interaction without a pointer or drag

Evidence class — recommended practice.

The reference criteria cover visible focus, alternatives to drag, target spacing, redundant input and accessible status. VS Code documents audible, keyboard and screen-reader affordances in a mature desktop tool. Wayfinder already reads a Windows animation preference and persists its selected theme. [SRC-WCAG](https://www.w3.org/TR/WCAG22/) [SRC-ICT](https://www.w3.org/TR/wcag2ict-22/) [SRC-SELF](https://code.visualstudio.com/docs/configure/accessibility/accessibility) [SRC-A11YAUD](https://accessibilityinsights.io/docs/windows/getstarted/fastpass/)

**Verification case.** Try search with zero results, slow local loading, picker cancellation, denial and validation failure. Retain the draft where safe, expose retry and readable status, provide a keyboard alternative to drag, and check selection, critical labels and active focus under zoom, high contrast and reduced motion.

## Open evidence

Physical mixed-DPI displays, Narrator/UI Automation behavior, IMEs, touch targets, dark/high-contrast integration and unattended activation have not been exercised. macOS and Linux packaging/UX are contingent on a future platform decision.

These verification cases are designs for later qualification. [Search history](../research-prompts/search-log.md) · [Source metadata](../sources/index.json) · [Research synthesis](../synthesis/research-synthesis.md).
