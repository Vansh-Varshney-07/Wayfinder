# Wayfinder desktop UI/UX guidelines

Use this guide for the native Windows Wayfinder checkpoint. [Product design](../../design.md#design-context-for-implementation) governs product decisions. The [desktop audit](DESKTOP-UI-AUDIT.md) records observed behavior and screenshots. The [V1 architecture](../../ARCHITECTURE.md) defines the future Tauri and React implementation. Carry these interaction rules forward and verify them in its own runtime.

## Visual and component rules

| Area | Wayfinder guideline |
| --- | --- |
| Color and type | Reuse the Royal Amethyst and Moonlight Silver roles in `theme.rs`, Inter regular and bold, and the existing W artwork. Use the text role for primary content, muted for supporting context, accent for focus, and attention plus readable text for warnings. The selected state needs a visible marker or label besides color. |
| Page hierarchy | Use one page heading. Present workspace or application scope where it changes the user's interpretation. Keep Settings and Profile distinct from workspace data. Group preference controls, status, optional help and actions into sections with clear links where an action exists. |
| Shared parts | Use the shared heading, surface, choice, action and focus treatment across the native pages. Give the primary action a filled control and use readable warning copy at the point of a destructive choice. Mark selection with a visible indicator in addition to its fill. Use the same dialog surface for chat, creation and deletion. Keep Home's dashboard cards, conversation and ambience bound to Home. [Component inventory](COMPONENT-INVENTORY.md) |
| Layout | Space related controls in a row that can wrap or reflow. Use a maximum of 930 logical points for broad desktop pages, 760 for settings and information panels, and 560 for the Profile form. Size each within its actual available space. Use compact search copy where needed at the 700×520 logical minimum. Wrap workspace names and Activity columns, and keep focus and actions reachable when content scrolls. |
| Navigation | Preserve the checkpoint's destination hierarchy, home return and saved sidebar preference. Use a quiet sidebar and a consistent toolbar with Home search, themes, Workspaces and Profile in their defined contexts. The brand leads to Home. Provide a visible sidebar toggle as well as the edge gesture. Use clear accessible names for painted controls and retain Ctrl+K at compact widths. |
| Workspace scope | The toolbar exposes Workspaces and clearly displays the active workspace where it changes data. In peer workspaces, preserve explicit activation and per-workspace drafts. Keep display, validation and destructive targets traceable to one selected record. |
| Forms and focus | Use a real field label when possible and a meaningful programmatic name for a compact input. Place action-specific help beside the applicable field. On dialog entry place focus at the appropriate input or Cancel. Restore focus to the initiating control after the modal layer clears, or to the editor when Send becomes disabled. Keep typed delete confirmation and database protections. |
| States and copy | Name what happened and the next available action. Distinguish loading, usable results, no results, available but empty, and capability unavailable. Home chat, search and attachments describe their local scope. Preserve honest task state, approved action boundaries and recovery. |
| Accessibility and motion | Use explicit focus outlines on custom targets and visible text beside status color. Verify Tab, Shift+Tab, Enter, Space and Escape in the affected path, plus supported shortcuts. Honor Windows motion preference. Test UI Automation, Narrator, Windows contrast themes, and mixed-DPI behavior in the target environment before claiming support. |

## Audit-driven implementation plan

The December 7 native polish covers the existing shell, Home cards and session, Workspace menus and dialogs, Activity, Settings and Profile, and the informational destinations. Keep the approved route order, palettes, product scope and behavior. Use one toolbar baseline, a quiet navigation surface, repeatable section spacing, distinct primary and destructive actions, and a visible selected state on choices. Check compact and default windows, both palettes, long content, unavailable states and keyboard focus in the rendered build.

1. Capture the isolated baseline at default and minimum sizes and compare representative dark and light screens. Trace every current destination and repeated component to code and accepted scope.
2. Establish consistent page, panel, field and focus treatment. Apply it to Settings, Profile and informational pages. Preserve local behavior and make capabilities and next steps explicit.
3. Make the global workspace and sidebar controls discoverable. Follow through the workspace picker, scope labels, creation, validation, pending and confirmed deletion. Verify focus return and preserved context.
4. Improve Activity's empty, scoped, filtered, timeline and compact table states. Fit meaningful columns at minimum width and retain the current underlying event filters and ordering.
5. Improve Home's local search and chat affordances, labels, action visibility and focus. Preserve the approved dashboard, per-session state, attachment behavior and both themes.
6. Rerender the same fixture states, compare screen by screen, run interaction and Rust checks, and record outcomes and gaps in the desktop audit. Run the guideline freshness check after recording the applied decisions.

## Maintaining this guide

Invoke [the guideline maintenance skill](../../.agents/skills/wayfinder-ui-ux-guidelines/SKILL.md) when the user requests a UI/UX change, an agent makes one, or a human change is visible in the checkout. Start by recording the affected rule and expected check. After implementation, update the applicable rule or verification record from actual evidence, preserve existing product decisions, and sync the source snapshot. An earlier manual edit can be handled during the next agent session. The desktop CI check detects stale snapshots in branches and pull requests.

- Check with `python -B testing/verify_desktop_ui.py --check`.
- After reviewing and recording UI/UX changes, sync with `python -B testing/verify_desktop_ui.py --sync`. This replaces only the generated fingerprint.
- For backend changes that alter visible behavior, update the affected guarantee and evidence even when the native source fingerprint is unchanged. Keep representative screenshots with the audit or affected feature.

## Applied decisions and verification

Applied to the native desktop on 2026-12-06.

- Shared layout and focus styles live in [ui_parts.rs](../../apps/wayfinder/desktop/src/ui_parts.rs). Settings, Profile, Activity and information panels use consistent sections, scope and state copy.
- The Workspaces button and sidebar controls have visible affordances. Workspace operations show active scope and pending state. Dismissed dialogs restore keyboard focus after the modal layer clears.
- At the 700×520 minimum, Activity shows all four columns with text wrapping. The shell limits page width to available space and table rows grow with the longest cell. Settings sections fit that same width.
- Home preserves the two palettes and adaptive dashboard. Chat and search explain session scope, keep the current draft, show labeled actions and return focus when the dialog closes.
- The [matched screenshot index](DESKTOP-UI-AUDIT.md#matched-screenshot-index) and [verification](DESKTOP-UI-AUDIT.md#automated-and-launcher-checks) record the first review pass.

### December 7 visual polish

- Royal Amethyst and Moonlight Silver distinguish canvas, toolbar, panel, selection and primary action. Home keeps its eight-card grid and uses the W mark as a quiet backdrop outside the compact layout.
- Home uses a single greeting and scope row. Give the session composer named actions and use a separate transcript and editor in chat. Return focus to the editor after sending from the dialog.
- Keep workspace rows left-aligned and wrap long names at a common text width. Use the visible active-workspace label and a selection indicator in the picker. Keep errors beside the input that resolves them.
- Activity groups search and filtering on one surface. Use one event list with dividers, show a compact summary while the entry is closed and show labeled detail when it opens. Retain all four table columns at the minimum window size.
- The current render comparison, viewport and interaction checks are in the [December 7 audit](DESKTOP-UI-AUDIT.md#december-7-native-interface-polish).

## Windows accessibility qualification

Keep Narrator, Windows contrast themes and monitor DPI as separate verification cases. Use the actual Windows desktop build and a disposable workspace. Record the Windows build, monitor DPI, active contrast scheme, and the controls and actions exercised.

- **Narrator.** Check the accessible name, role, state and focus for Home search, Workspaces, a workspace dialog and Activity. Verify the actual announcement and focus return through keyboard interaction, using Speech Recap for evidence. Record UI Automation tree inspection separately from Narrator speech. [Microsoft Narrator guide](https://support.microsoft.com/en-us/accessibility/windows/narrator/complete-guide-to-narrator)
- **Contrast themes.** For a Windows contrast theme, follow its system foreground, background, selection and focus colors. Check editable fields, disabled actions, validation, selected rows and modal focus in a dark and a light Windows contrast theme. When system contrast is turned off, show the user's saved Wayfinder theme. Capture the setting and app state together. [Microsoft Win32 contrast guidance](https://learn.microsoft.com/en-us/windows/win32/controls/supporting-high-contrast-themes)
- **Mixed DPI.** Move the same window between active monitors with different Windows DPI values, then move it back. Check the real client bounds, text and focus, popup anchoring, and draft or selection continuity. Record DPI per window and distinguish an app zoom fixture or a single-display render from a monitor transition. [Microsoft per-monitor DPI guidance](https://learn.microsoft.com/en-us/windows/desktop/hidpi/high-dpi-desktop-application-development-on-windows)

See the [current qualification status](DESKTOP-UI-AUDIT.md#windows-accessibility-qualification-status) for the baseline findings and evidence still needed.

<!-- wayfinder-desktop-ui-source: 6bf2785afacd59c6185db10901afb5f5eab769c98fbc00d7e550a4cca3321f27 -->
