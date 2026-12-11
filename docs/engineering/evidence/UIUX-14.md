# UIUX-14 · Inventory and inspect the implemented UI

Recorded 2026-12-06. Checkout baseline `f42effe2951f73415ff58b597390bed295f02e69`.

Mapped current shell, palettes, Home, workspace controls, Activity, Settings and nine planned/partial areas in the [component inventory](../../design/COMPONENT-INVENTORY.md). Reviewed checked-in native modules and matched their states with the approved design. Confirmed source-backed current Windows behavior separately from the V1 target.

- `cargo build --manifest-path apps/wayfinder/desktop/Cargo.toml --locked --offline` succeeded with Cargo 1.100.1. `cargo test --manifest-path apps/wayfinder/desktop/Cargo.toml --locked --offline` passed all 10 tests.
- Confirmed Windows build 10.0.26300.0. A disposable copy of the crate used a distinct name, local SQLite and eframe state, and a narrow capture hook after the normal Home render. Win32 window capture produced unusable blank samples, so the fixture requested egui framebuffer screenshots and received them from the Glow renderer. Product source was unchanged.
- Visually inspected a synthetic first-run Royal Amethyst Home at 1200×800 and 700×520 logical units, rendered as 1500×1000 and 875×650 at 125% scale. Header, sidebar, all eight cards and composer were visible. The grid reflowed from four to two columns. The large Home welcome treatment was less prominent in the minimum view. [Default capture](uiux/home-amethyst-default.png) · [Minimum capture](uiux/home-amethyst-minimum.png)

The captures show a workspace picker in the shell header and a cyan active indicator. The working global sidebar rules in the design record include a Workspace group and a restrained acid-green active indicator. The inventory describes the observed checkpoint, and the design section gives the target behavior and precedence. [Global shell decisions](../../design/design.md#global-shell-and-sidebar)

Gaps are native frame/chrome pixels, real keyboard/assistive interaction, Moonlight Silver visual sampling, other workflow states, different scaling/monitors and the planned frontend. The two captured states do not establish conformance, performance or human task success.
