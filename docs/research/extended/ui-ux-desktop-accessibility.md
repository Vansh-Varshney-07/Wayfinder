# Windows and planned webview accessibility

UIUX-06 · Primary-source review on 2026-12-06. [Source index](../sources/index.json) · [UI/UX synthesis](../synthesis/ui-ux-synthesis.md)

### F63-01

**Separate platform evidence from web criteria.** WCAG 2.2 is normative for its claimed web scope. WCAG2ICT is informative guidance for applying it to software. Windows UI Automation providers expose names, controls, values and actions. Current eframe 0.33.3 declares a separate AccessKit feature and the local manifest leaves it disabled. Inspect actual named controls, patterns and announcements through UIA and Narrator before concluding what works. ETSI software requirements are a separate applicability question for a release or contract. FastPass manual Tab stops and automated findings are distinct.

[WCAG 2.2](https://www.w3.org/TR/WCAG22/) · [WCAG2ICT](https://www.w3.org/TR/wcag2ict-22/) · [UI Automation Providers Overview](https://learn.microsoft.com/en-us/windows/win32/winauto/uiauto-providersoverview) · [eframe 0.33.3 Cargo features](https://raw.githubusercontent.com/emilk/egui/0.33.3/crates/eframe/Cargo.toml) · [Accessibility Insights FastPass](https://accessibilityinsights.io/docs/windows/getstarted/fastpass/) · [Accessibility requirements for ICT products and services](https://www.etsi.org/deliver/etsi_en/301500_301599/301549/04.01.01_60/en_301549v040101p.pdf)

### F63-02

**Exercise the desktop lifecycle and user settings.** Test app-window dimensions rather than physical screen assumptions. Exercise minimize/maximize, approved fullscreen, title bar keyboard access, task switching, multiple monitors with different DPI, disconnect and safe restoration. Include text scaling, contrast themes and animation settings. Check activation, menus, notifications, close/quit and additional windows only when supported. A F11 unit test confirms code handling on the test path. System decisions require an observed mounted Windows session.

[WM_DPICHANGED](https://learn.microsoft.com/en-us/windows/win32/hidpi/wm-dpichanged) · [eframe 0.33.3 NativeOptions](https://docs.rs/eframe/0.33.3/eframe/struct.NativeOptions.html) · [Windows keyboard guidance](https://learn.microsoft.com/en-us/windows/apps/design/input/keyboard-interactions) · [Contrast themes](https://learn.microsoft.com/en-us/windows/apps/design/accessibility/high-contrast-themes) · [Responsive design for Windows apps](https://learn.microsoft.com/en-us/windows/apps/design/layout/) · [Typography in Windows](https://learn.microsoft.com/en-us/windows/apps/design/signature-experiences/typography)

### F63-03

**Test the target WebView as a separate surface.** Use the actual packaged WebView2 and driver versions for applicable Tauri 2 tests. Verify native window boundaries and keyboard paths across webview and native dialogs. On web content, assess applicable 2.2 items for keyboard operation, focus visibility, target size, drag alternatives and status messages, including their scope and exceptions. Separately verify UI Automation mapping and Narrator in the packaged app. Tests in a browser harness describe those web surfaces only.

[Tauri WebDriver](https://tauri.app/develop/tests/webdriver/) · [WCAG 2.2](https://www.w3.org/TR/WCAG22/) · [WAI-ARIA 1.2](https://www.w3.org/TR/wai-aria-1.2/) · [APG modal dialog](https://www.w3.org/WAI/ARIA/apg/patterns/dialog-modal/) · [UI Automation Providers Overview](https://learn.microsoft.com/en-us/windows/win32/winauto/uiauto-providersoverview)


## Open evidence

For a declared WCAG 2.2 AA web scope, test text contrast at 4.5:1, or 3:1 for text that qualifies as large, subject to criterion 1.4.3. Check applicable component and graphical contrast at 3:1 under 1.4.11. Evaluate 2.5.8's 24-by-24 CSS-pixel target or applicable exceptions, 2.5.7's single-pointer alternative to dragging, and 2.4.11's focus-obscuration requirement. For a sign-in or timed flow, also review applicable accessible authentication, timing and status criteria. Use Windows metrics and observe native controls under Windows settings for the current egui surface. [WCAG 2.2 criteria](https://www.w3.org/TR/WCAG22/)

Window relocation across displays, keyboard-only journeys, UIA, Narrator, IME and actual system contrast require an observed target session. Tauri checks are conditional on the planned package. Make any compliance claim against a declared scope and version.
