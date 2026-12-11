# Wayfinder interaction screenshots

These 247 PNGs show the Windows desktop interface from Wayfinder revision `489ffd5` under disposable profiles. Pointer and keyboard events drove the native Wayfinder widgets, and the app captured its rendered client area. The normal reference is 1200 × 800 logical points. The smaller 875 × 650 images show the 700 × 520 logical minimum at 125% scaling. Fullscreen uses the available display resolution.

Names, tasks, resource files, email addresses, and meeting text are synthetic. The review supplies a test file at the file-picker boundary, simulates provider replies for filenames containing `fixture`, and stops the workspace deletion flow at confirmation. Hover captures show the interface's visual response at the target. The labeled keyboard and navigation outcomes show the result of the indicated input.

Use the [frontend design prompt](../FRONTEND-DESIGN-PROMPT.md) alongside this index. Its original screenshot guide covers the 16 JPGs in the parent folder.

## Startup and first run

| Screenshot | Theme and image size | What happened and what to design |
| --- | --- | --- |
| [00-first-run-activity-choose-scope.png](00-first-run-activity-choose-scope.png) | Moonlight Silver, 1500 × 1000 | The Current workspace view needs a selected workspace. Keep the choose action inside the empty panel. |
| [00-first-run-activity-opens-workspace-picker.png](00-first-run-activity-opens-workspace-picker.png) | Moonlight Silver, 1500 × 1000 | Activity's choose action opens the workspace picker. Keep creation available here and keep the Activity context legible behind it. |
| [00-first-run-agent-library-empty.png](00-first-run-agent-library-empty.png) | Moonlight Silver, 1500 × 1000 | The device has no discovered agents. Show a stable empty library with the device scope visible. |
| [00-first-run-artifacts-choose-workspace.png](00-first-run-artifacts-choose-workspace.png) | Moonlight Silver, 1500 × 1000 | Artifacts with no active workspace explains why import and records require scope. |
| [00-first-run-automation-library-empty.png](00-first-run-automation-library-empty.png) | Moonlight Silver, 1500 × 1000 | The automation folder contains no discovered drafts. Keep this distinct from the pending Runs capability. |
| [00-first-run-connections-choose-workspace.png](00-first-run-connections-choose-workspace.png) | Moonlight Silver, 1500 × 1000 | The Accounts view needs a workspace. Explain why this happens at the panel that owns the setup. |
| [00-first-run-first-workspace-created.png](00-first-run-first-workspace-created.png) | Moonlight Silver, 1500 × 1000 | Creation returns to Home with the new workspace active. The active scope and empty cards should make the outcome understandable. |
| [00-first-run-first-workspace-flow.png](00-first-run-first-workspace-flow.png) | Moonlight Silver, 1500 × 1000 | The first workspace opens the creation dialog. Explain the effect of creation and keep the editor and Cancel easy to reach. |
| [00-first-run-first-workspace-name-entered.png](00-first-run-first-workspace-name-entered.png) | Moonlight Silver, 1500 × 1000 | Typing gives the first workspace a valid name and enables creation. Show input focus and the next action distinctly. |
| [00-first-run-global-activity-empty.png](00-first-run-global-activity-empty.png) | Moonlight Silver, 1500 × 1000 | Global Activity has zero saved events. Explain where real events will appear. |
| [00-first-run-home-no-workspaces.png](00-first-run-home-no-workspaces.png) | Moonlight Silver, 1500 × 1000 | The welcome panel has no active workspace and offers Choose workspace. Give the first meaningful action priority in the empty dashboard. |
| [00-first-run-home-opens-workspace-picker.png](00-first-run-home-opens-workspace-picker.png) | Moonlight Silver, 1500 × 1000 | Choose workspace opens an anchored empty picker from the Home panel. Keep Create workspace available at that entry point. |
| [00-first-run-skill-library-empty.png](00-first-run-skill-library-empty.png) | Moonlight Silver, 1500 × 1000 | The device has no discovered skills. Reuse the empty resource layout and tell the user what type of item belongs here. |
| [00-first-run-workspace-first-run-action-hover.png](00-first-run-workspace-first-run-action-hover.png) | Moonlight Silver, 1500 × 1000 | Pointer over the welcome panel's Choose workspace action. It should feel available before the workspace picker opens. |
| [00-first-run-workspaces-picker-empty.png](00-first-run-workspaces-picker-empty.png) | Moonlight Silver, 1500 × 1000 | The toolbar opens the same empty-workspace journey. Pair the empty message with a direct create action. |
| [00-launch-splash.png](00-launch-splash.png) | Royal Amethyst, 1500 × 1000 | The first-launch screen shows the product mark, startup status, and Continue to Home. Keep the path into the app visible. |

## Home, navigation, search and local chat

| Screenshot | Theme and image size | What happened and what to design |
| --- | --- | --- |
| [01-home-active-workspace-draft-restored.png](01-home-active-workspace-draft-restored.png) | Moonlight Silver, 1500 × 1000 | Returning to Design studio restores its previous draft. Keep the toolbar and composer scope in agreement. |
| [01-home-attach-tooltip.png](01-home-attach-tooltip.png) | Moonlight Silver, 1500 × 1000 | Hover over Attach explains that it adds a file to the local draft. |
| [01-home-chat-attachment-chip.png](01-home-chat-attachment-chip.png) | Moonlight Silver, 1500 × 1000 | The test file appears as an attachment chip. Show the filename and a discoverable remove action. |
| [01-home-chat-attachment-remove-tooltip.png](01-home-chat-attachment-remove-tooltip.png) | Moonlight Silver, 1500 × 1000 | Hover on the attachment chip describes removal and names the affected file. |
| [01-home-chat-attachment-removed.png](01-home-chat-attachment-removed.png) | Moonlight Silver, 1500 × 1000 | Removing the attachment leaves the typed message in the draft. Keep the remaining content and available Send action clear. |
| [01-home-chat-empty.png](01-home-chat-empty.png) | Moonlight Silver, 1500 × 1000 | Local chat opens with an empty transcript, focused editor, close control, and workspace label. |
| [01-home-chat-empty-dark.png](01-home-chat-empty-dark.png) | Royal Amethyst, 1500 × 1000 | The empty chat dialog in dark mode shows a legible focus ring, clear surface boundary, and a readable scrim. |
| [01-home-chat-local-message-sent.png](01-home-chat-local-message-sent.png) | Moonlight Silver, 1500 × 1000 | The typed message and filename appear in the local transcript. Distinguish the message from an AI or task result. |
| [01-home-chat-tooltip.png](01-home-chat-tooltip.png) | Moonlight Silver, 1500 × 1000 | Hover over Chat explains that it opens the local conversation. Keep it distinguishable from Send. |
| [01-home-chat-typed-draft.png](01-home-chat-typed-draft.png) | Moonlight Silver, 1500 × 1000 | Typed content is visible before Send. Give the editor, caret and primary action enough contrast. |
| [01-home-companion-reserved-hover.png](01-home-companion-reserved-hover.png) | Moonlight Silver, 1500 × 1000 | The Robot card explains its reserved companion status in the compact right column. |
| [01-home-completed-expanded.png](01-home-completed-expanded.png) | Moonlight Silver, 1500 × 1000 | Completed opens the finished-work list. Make completed outcome and optional detail scannable. |
| [01-home-composer-draft-retained.png](01-home-composer-draft-retained.png) | Moonlight Silver, 1500 × 1000 | Closing the dialog leaves the unsent message in the inline composer. |
| [01-home-current-activity-link.png](01-home-current-activity-link.png) | Moonlight Silver, 1500 × 1000 | Workspace activity opens Activity scoped to the active workspace. Make the selected filter and named workspace obvious. |
| [01-home-dashboard-dark.png](01-home-dashboard-dark.png) | Royal Amethyst, 1500 × 1000 | Default dark dashboard with all eight cards, the workspace welcome panel, visible nav and persistent composer. Use it to inspect contrast and emphasis. |
| [01-home-dashboard-light.png](01-home-dashboard-light.png) | Moonlight Silver, 1500 × 1000 | Same dashboard in light mode. Compare hierarchy, active navigation, and quiet borders across the modes. |
| [01-home-fullscreen-dashboard-dark.png](01-home-fullscreen-dashboard-dark.png) | Royal Amethyst, 1920 × 1080 | F11 opens the dark dashboard at fullscreen size. Check how the card grid, hero and composer use the newly available room. |
| [01-home-history-activity-link.png](01-home-history-activity-link.png) | Moonlight Silver, 1500 × 1000 | Open Activity leads from Home history to the global Activity stream. |
| [01-home-history-expanded.png](01-home-history-expanded.png) | Moonlight Silver, 1500 × 1000 | View history opens inside the dashboard and keeps the composer. Provide Dashboard and Open Activity as clearly scoped actions. |
| [01-home-history-tooltip.png](01-home-history-tooltip.png) | Moonlight Silver, 1500 × 1000 | The Recent Activity header exposes View history. Use a legible affordance at rest and reinforce it on hover. |
| [01-home-minimum-window-compact-rail.png](01-home-minimum-window-compact-rail.png) | Moonlight Silver, 875 × 650 | The same minimum window with the icon rail gives the two-column dashboard more room. Keep toolbar scope and all footer controls usable. |
| [01-home-minimum-window-expanded-rail.png](01-home-minimum-window-expanded-rail.png) | Moonlight Silver, 875 × 650 | The 700 × 520 logical window with the labeled rail uses a two-column Home layout. Check rail width, truncated labels and composer fit. |
| [01-home-needs-attention-expanded.png](01-home-needs-attention-expanded.png) | Moonlight Silver, 1500 × 1000 | The attention section shows a review item and its context. Let the reason carry more weight than a generic warning icon. |
| [01-home-other-workspace-isolated-draft.png](01-home-other-workspace-isolated-draft.png) | Moonlight Silver, 1500 × 1000 | Switching to Research notes shows that workspace's own empty composer. |
| [01-home-profile-tooltip.png](01-home-profile-tooltip.png) | Moonlight Silver, 1500 × 1000 | The icon-only Profile control identifies its local preference destination on hover. |
| [01-home-resources-flyout.png](01-home-resources-flyout.png) | Royal Amethyst, 1500 × 1000 | Resources opens a labeled flyout containing Agents, Skills, and Tools. The first focus target and placement show how the group works without extra rail width. |
| [01-home-resources-inline-open.png](01-home-resources-inline-open.png) | Royal Amethyst, 1500 × 1000 | The same three resource destinations sit inline below Resources when the rail is wide. Nest the links with a clear alignment and disclosure marker. |
| [01-home-resources-tooltip.png](01-home-resources-tooltip.png) | Royal Amethyst, 1500 × 1000 | Resources is discoverable from the compact icon. Describe a group using its shared name. |
| [01-home-running-expanded.png](01-home-running-expanded.png) | Moonlight Silver, 1500 × 1000 | The Running Tasks heading opens an expanded scrollable section. Give stage and status text room to read. |
| [01-home-running-heading-hover.png](01-home-running-heading-hover.png) | Moonlight Silver, 1500 × 1000 | Hover on Running Tasks identifies the expansion affordance. Make it visually distinct from opening one record. |
| [01-home-running-preview-scrolled.png](01-home-running-preview-scrolled.png) | Moonlight Silver, 1500 × 1000 | Scrolling the running feed reveals later records while the card remains the same height. Keep the surrounding dashboard and composer steady. |
| [01-home-running-record-hover.png](01-home-running-record-hover.png) | Moonlight Silver, 1500 × 1000 | Hover on a visible task row identifies an inspectable record inside the card. |
| [01-home-running-record-open.png](01-home-running-record-open.png) | Moonlight Silver, 1500 × 1000 | Selecting a running record opens the large section at a task's stage details. Show the task title, actual state, and a clear Dashboard return. |
| [01-home-scheduled-empty-expanded.png](01-home-scheduled-empty-expanded.png) | Moonlight Silver, 1500 × 1000 | Scheduled opens to an explicit empty section. Show a clean route back to the dashboard. |
| [01-home-search-activity-category.png](01-home-search-activity-category.png) | Moonlight Silver, 1500 × 1000 | Activity selected within Home search shows zero matches for the sample query. Keep the category label in this session-search context. |
| [01-home-search-artifacts-unavailable.png](01-home-search-artifacts-unavailable.png) | Moonlight Silver, 1500 × 1000 | Choosing Artifacts within session search yields a specific unavailable-state explanation. |
| [01-home-search-attachment-result.png](01-home-search-attachment-result.png) | Moonlight Silver, 1500 × 1000 | The Files category matches a file attached to a local message. Give attachment matches a credible file identity. |
| [01-home-search-category-menu.png](01-home-search-category-menu.png) | Moonlight Silver, 1500 × 1000 | The category picker opens a readable list in the Home search panel. Keep the current choice and menu position clear. |
| [01-home-search-clear-return.png](01-home-search-clear-return.png) | Moonlight Silver, 1500 × 1000 | Clear search restores the original dashboard surface. Keep the user oriented and the composer available. |
| [01-home-search-keyboard-focus.png](01-home-search-keyboard-focus.png) | Moonlight Silver, 1500 × 1000 | Ctrl+K focuses Home search. The focus cue should be visible at default and compact widths. |
| [01-home-search-message-result.png](01-home-search-message-result.png) | Moonlight Silver, 1500 × 1000 | Typing a matching query reveals local messages and the category, sort and clear controls. |
| [01-home-search-no-matches.png](01-home-search-no-matches.png) | Moonlight Silver, 1500 × 1000 | A search with zero results shows recovery guidance while the query and filters remain visible. |
| [01-home-search-sort-toggle.png](01-home-search-sort-toggle.png) | Moonlight Silver, 1500 × 1000 | Newest first changes the result ordering preference with an explicit checkmark. |
| [01-home-search-unavailable-category.png](01-home-search-unavailable-category.png) | Moonlight Silver, 1500 × 1000 | The Tasks category explains its current lack of session-search support and points to supported choices. |
| [01-home-search-workspaces-unavailable.png](01-home-search-workspaces-unavailable.png) | Moonlight Silver, 1500 × 1000 | Choosing Workspaces within session search preserves the query and explains the category limit. |
| [01-home-session-search-tooltip.png](01-home-session-search-tooltip.png) | Moonlight Silver, 1500 × 1000 | The search tooltip describes session scope and Ctrl+K. Keep the field itself useful before the tooltip appears. |
| [01-home-sidebar-activity-tooltip.png](01-home-sidebar-activity-tooltip.png) | Moonlight Silver, 1500 × 1000 | The compact Activity glyph shows its label near the target. |
| [01-home-sidebar-automations-tooltip.png](01-home-sidebar-automations-tooltip.png) | Moonlight Silver, 1500 × 1000 | The compact Automations icon reveals the destination label. Use the same delay and placement as its peers. |
| [01-home-sidebar-compact-dismissed.png](01-home-sidebar-compact-dismissed.png) | Royal Amethyst, 1500 × 1000 | Escape dismisses the Resources flyout and returns to the icon rail. Preserve the active Home route. |
| [01-home-sidebar-compact-tooltip.png](01-home-sidebar-compact-tooltip.png) | Royal Amethyst, 1500 × 1000 | Hovering the compact Artifacts icon reveals the destination name without changing the current route. |
| [01-home-sidebar-divider-hover.png](01-home-sidebar-divider-hover.png) | Royal Amethyst, 1500 × 1000 | The pointer is over the resize boundary. Provide enough visual feedback to discover direct manipulation without adding permanent visual weight. |
| [01-home-sidebar-home-tooltip.png](01-home-sidebar-home-tooltip.png) | Moonlight Silver, 1500 × 1000 | The compact Home icon shows its text on hover. Keep Home identifiable when rail labels are hidden. |
| [01-home-sidebar-resized.png](01-home-sidebar-resized.png) | Royal Amethyst, 1500 × 1000 | Dragging makes the sidebar wider and the Home surface reflows. Keep the toolbar anchors and card order stable. |
| [01-home-sidebar-security-tooltip.png](01-home-sidebar-security-tooltip.png) | Moonlight Silver, 1500 × 1000 | The bottom Security icon reveals a readable label independently of theme and color. |
| [01-home-sidebar-settings-tooltip.png](01-home-sidebar-settings-tooltip.png) | Moonlight Silver, 1500 × 1000 | The bottom Settings icon shows its label in the compact rail. Keep the popup clear of the window edge. |
| [01-home-sidebar-toggle-hover-compact.png](01-home-sidebar-toggle-hover-compact.png) | Moonlight Silver, 1500 × 1000 | The compact toolbar shows the expand control and its hover treatment. |
| [01-home-sidebar-toggle-hover-expanded.png](01-home-sidebar-toggle-hover-expanded.png) | Moonlight Silver, 1500 × 1000 | The top toolbar control shows Collapse sidebar. Tie the label and icon direction to the next action. |
| [01-home-theme-light-tooltip.png](01-home-theme-light-tooltip.png) | Royal Amethyst, 1500 × 1000 | Hover over the light-mode shortcut shows the saved theme name. Make theme selection state understandable from the control. |
| [01-home-widget-reserved-hover.png](01-home-widget-reserved-hover.png) | Moonlight Silver, 1500 × 1000 | The reserved Widget surface identifies its shortcut purpose. Keep it visually quieter than cards with working controls. |
| [01-home-workspace-overview-action.png](01-home-workspace-overview-action.png) | Moonlight Silver, 1500 × 1000 | The welcome panel's Workspace overview action leads to the same focused section. |
| [01-home-workspace-overview-expanded.png](01-home-workspace-overview-expanded.png) | Moonlight Silver, 1500 × 1000 | The Workspace Overview card expands within Home. Make the active workspace and follow-on workspace activity link readable. |
| [01-home-workspace-trigger-tooltip.png](01-home-workspace-trigger-tooltip.png) | Moonlight Silver, 1500 × 1000 | Hover over the workspace trigger reveals the full current scope. This matters when the name truncates. |

## Workspace picker, creation and deletion

| Screenshot | Theme and image size | What happened and what to design |
| --- | --- | --- |
| [02-workspaces-active-delete-blocked.png](02-workspaces-active-delete-blocked.png) | Moonlight Silver, 1500 × 1000 | Attempting to open the active workspace's deletion flow shows the switch-first requirement. |
| [02-workspaces-cancelled-delete-focus-return.png](02-workspaces-cancelled-delete-focus-return.png) | Moonlight Silver, 1500 × 1000 | Escape leaves the confirmation and returns to the Home context without applying the action. |
| [02-workspaces-delete-active-tooltip.png](02-workspaces-delete-active-tooltip.png) | Moonlight Silver, 1500 × 1000 | Hover on the delete icon reveals exactly which workspace it targets. Separate the action hit area from row selection. |
| [02-workspaces-delete-confirmation-empty.png](02-workspaces-delete-confirmation-empty.png) | Moonlight Silver, 1500 × 1000 | The confirmation names the target and affected history. Delete permanently is disabled with the field empty. |
| [02-workspaces-delete-confirmation-matched.png](02-workspaces-delete-confirmation-matched.png) | Moonlight Silver, 1500 × 1000 | The exact workspace name enables the destructive control. The review stops before dispatch. |
| [02-workspaces-delete-confirmation-mismatch.png](02-workspaces-delete-confirmation-mismatch.png) | Moonlight Silver, 1500 × 1000 | An incorrect typed name keeps the destructive action disabled. Keep Cancel reachable. |
| [02-workspaces-new-workspace-dark.png](02-workspaces-new-workspace-dark.png) | Royal Amethyst, 1500 × 1000 | The new-workspace form and disabled submit rendered in dark mode. Compare label, hint, and focus contrast. |
| [02-workspaces-new-workspace-duplicate.png](02-workspaces-new-workspace-duplicate.png) | Moonlight Silver, 1500 × 1000 | A duplicate workspace name produces inline validation next to the name field. |
| [02-workspaces-new-workspace-empty.png](02-workspaces-new-workspace-empty.png) | Moonlight Silver, 1500 × 1000 | The new-workspace dialog explains that creation activates the workspace and starts at a focused name field. |
| [02-workspaces-new-workspace-ready.png](02-workspaces-new-workspace-ready.png) | Moonlight Silver, 1500 × 1000 | A valid unique name activates Create workspace. Distinguish enabled submit from Cancel. |
| [02-workspaces-picker-open.png](02-workspaces-picker-open.png) | Moonlight Silver, 1500 × 1000 | The toolbar opens a populated workspace list with the selected check, separate delete icons and Create workspace. |
| [02-workspaces-picker-open-dark.png](02-workspaces-picker-open-dark.png) | Royal Amethyst, 1500 × 1000 | The populated picker in dark mode distinguishes the selected row, focused row, and action boundaries. |
| [02-workspaces-workspace-created-and-active.png](02-workspaces-workspace-created-and-active.png) | Moonlight Silver, 1500 × 1000 | Completion returns to Home and shows Capture lab as active. The empty board reflects that new scope. |

## Activity

| Screenshot | Theme and image size | What happened and what to design |
| --- | --- | --- |
| [03-activity-event-search-no-results.png](03-activity-event-search-no-results.png) | Moonlight Silver, 1500 × 1000 | An unmatched Activity query keeps the filters present and gives a concrete recovery path. |
| [03-activity-event-search-result.png](03-activity-event-search-result.png) | Moonlight Silver, 1500 × 1000 | Typing a matching query narrows the stream to the handoff event. Keep the query, count and reset action close. |
| [03-activity-event-type-menu.png](03-activity-event-type-menu.png) | Moonlight Silver, 1500 × 1000 | The event-type dropdown exposes the currently available types. Preserve the active scope in the backdrop. |
| [03-activity-event-type-selected.png](03-activity-event-type-selected.png) | Moonlight Silver, 1500 × 1000 | Picking Workspace created limits the results and exposes Clear filters. |
| [03-activity-global-table.png](03-activity-global-table.png) | Moonlight Silver, 1500 × 1000 | Table view displays Time, Workspace, Activity, and Event type for all visible workspaces. |
| [03-activity-global-timeline.png](03-activity-global-timeline.png) | Moonlight Silver, 1500 × 1000 | Global timeline shows events from two workspaces, with location and time under each event. |
| [03-activity-minimum-window-table.png](03-activity-minimum-window-table.png) | Moonlight Silver, 875 × 650 | All four table columns remain available at minimum width. Check wrapping, reading order and scrolling. |
| [03-activity-search-tooltip.png](03-activity-search-tooltip.png) | Moonlight Silver, 1500 × 1000 | The activity search hint explains that the filter searches events or workspace names. |
| [03-activity-table-dark.png](03-activity-table-dark.png) | Royal Amethyst, 1500 × 1000 | The four-column table in dark mode. Check the contrast of headings, dividers and row detail. |
| [03-activity-timeline-dark.png](03-activity-timeline-dark.png) | Royal Amethyst, 1500 × 1000 | Timeline in dark mode. Keep dividers, event titles and secondary data readable in a dense stream. |
| [03-activity-timeline-event-detail.png](03-activity-timeline-event-detail.png) | Moonlight Silver, 1500 × 1000 | Opening a timeline event exposes its workspace, timestamp and event type. Preserve the rest of the stream's scanability. |
| [03-activity-timeline-row-hover.png](03-activity-timeline-row-hover.png) | Moonlight Silver, 1500 × 1000 | Pointer over a timeline summary. Make an interactive event discoverable with a consistent row and disclosure treatment. |
| [03-activity-workspace-table.png](03-activity-workspace-table.png) | Moonlight Silver, 1500 × 1000 | The same table scoped to Design studio. The workspace name and selected scope explain why other events are absent. |
| [03-activity-workspace-timeline.png](03-activity-workspace-timeline.png) | Moonlight Silver, 1500 × 1000 | Timeline scoped to Design studio. Changing presentation keeps the active scope. |

## Artifacts

| Screenshot | Theme and image size | What happened and what to design |
| --- | --- | --- |
| [04-artifacts-artifact-tile-hover.png](04-artifacts-artifact-tile-hover.png) | Moonlight Silver, 1500 × 1000 | Pointer over the artifact filename shows a reachable preview action in its tile. |
| [04-artifacts-collections-tab-hover.png](04-artifacts-collections-tab-hover.png) | Moonlight Silver, 1500 × 1000 | Pointer over Collections while another view is visible. Hover and selection need separate cues. |
| [04-artifacts-collections-unavailable.png](04-artifacts-collections-unavailable.png) | Moonlight Silver, 1500 × 1000 | Collections explains that browsing and creating collections are pending in this build. |
| [04-artifacts-focus-return-to-tile.png](04-artifacts-focus-return-to-tile.png) | Moonlight Silver, 1500 × 1000 | Escape closes the preview and returns to the populated Library, where selection and focus recovery matter. |
| [04-artifacts-import-control-hover.png](04-artifacts-import-control-hover.png) | Moonlight Silver, 1500 × 1000 | Pointer over Import meeting text. The supported operation should be recognizable near the library collection. |
| [04-artifacts-import-synthetic-text-complete.png](04-artifacts-import-synthetic-text-complete.png) | Moonlight Silver, 1500 × 1000 | The fixture file appears in the active workspace after import. Make the imported item easy to find without obscuring existing records. |
| [04-artifacts-imported-text-preview.png](04-artifacts-imported-text-preview.png) | Moonlight Silver, 1500 × 1000 | The imported text opens in the same preview structure as an existing artifact. |
| [04-artifacts-library-dark.png](04-artifacts-library-dark.png) | Royal Amethyst, 1500 × 1000 | A populated artifact library in dark mode. Keep the active tab, primary import button and tile hierarchy distinctive. |
| [04-artifacts-library-empty-for-other-workspace.png](04-artifacts-library-empty-for-other-workspace.png) | Moonlight Silver, 1500 × 1000 | Switching workspaces and reopening Artifacts shows Research notes has no meeting files. Keep the empty state tied to scope. |
| [04-artifacts-library-populated.png](04-artifacts-library-populated.png) | Moonlight Silver, 1500 × 1000 | The Library shows the active workspace, import action, and a selectable meeting transcript tile. |
| [04-artifacts-plain-text-preview.png](04-artifacts-plain-text-preview.png) | Moonlight Silver, 1500 × 1000 | Returning to Artifacts reveals a dialog with the file title, readable timestamped lines and focused Close preview. |
| [04-artifacts-preview-redirect-observed.png](04-artifacts-preview-redirect-observed.png) | Moonlight Silver, 1500 × 1000 | Observed redirect to Home after selecting the artifact. The desired preview flow stays in Artifacts. |
| [04-artifacts-trash-tab-hover.png](04-artifacts-trash-tab-hover.png) | Moonlight Silver, 1500 × 1000 | Pointer over Trash before selecting it. Label the destination gently and reserve destructive treatment for an actual destructive action. |
| [04-artifacts-trash-unavailable.png](04-artifacts-trash-unavailable.png) | Moonlight Silver, 1500 × 1000 | The Trash section describes artifact recovery availability. Keep this distinguishable from an empty trash list. |

## Automations

| Screenshot | Theme and image size | What happened and what to design |
| --- | --- | --- |
| [05-automations-discovered-draft.png](05-automations-discovered-draft.png) | Moonlight Silver, 1500 × 1000 | Library shows a discovered workflow draft with purpose and registration state. |
| [05-automations-library-dark.png](05-automations-library-dark.png) | Royal Amethyst, 1500 × 1000 | The workflow library in dark mode. Audit hierarchy in a sparse screen with a single draft. |
| [05-automations-runs-activity-link.png](05-automations-runs-activity-link.png) | Moonlight Silver, 1500 × 1000 | The Activity destination opened from Runs. Keep the link language clear about the destination's scope and evidence. |
| [05-automations-runs-tab-hover.png](05-automations-runs-tab-hover.png) | Moonlight Silver, 1500 × 1000 | The Runs tab appears as a sibling view and gives feedback before selection. |
| [05-automations-scheduled-runs-unavailable.png](05-automations-scheduled-runs-unavailable.png) | Moonlight Silver, 1500 × 1000 | Runs explains scheduled-run availability and points to Activity for recorded workspace events. |

## Agents

| Screenshot | Theme and image size | What happened and what to design |
| --- | --- | --- |
| [06-agents-discovered-agent.png](06-agents-discovered-agent.png) | Moonlight Silver, 1500 × 1000 | An external local agent fixture shows a purpose and Registration required on a device-scoped page. |
| [06-agents-library-dark.png](06-agents-library-dark.png) | Royal Amethyst, 1500 × 1000 | The same agent catalog in dark mode. Distinguish registration state from the item identity without implying readiness. |

## Skills

| Screenshot | Theme and image size | What happened and what to design |
| --- | --- | --- |
| [07-skills-library-dark.png](07-skills-library-dark.png) | Royal Amethyst, 1500 × 1000 | The skills inventory in dark mode. Use shared catalog rows with visible labels for discoverability and status. |
| [07-skills-manifest-and-skill-folder.png](07-skills-manifest-and-skill-folder.png) | Moonlight Silver, 1500 × 1000 | The list shows a manifest entry and a folder-based skill, plus skipped-file feedback. Keep entry metadata separate from scan status. |

## Tools

| Screenshot | Theme and image size | What happened and what to design |
| --- | --- | --- |
| [08-tools-bundled-and-discovered.png](08-tools-bundled-and-discovered.png) | Moonlight Silver, 1500 × 1000 | Tools shows search and filters, the discovered-tool disclosure, and bundled groups below it. |
| [08-tools-detail-escape-preserves-search.png](08-tools-detail-escape-preserves-search.png) | Moonlight Silver, 1500 × 1000 | Escape from Gmail detail restores the search and the originating Details context. |
| [08-tools-detail-gmail.png](08-tools-detail-gmail.png) | Moonlight Silver, 1500 × 1000 | Gmail detail shows sending permission, the gmail.send identifier, and Approval required on the send action. |
| [08-tools-detail-google-calendar.png](08-tools-detail-google-calendar.png) | Moonlight Silver, 1500 × 1000 | Calendar detail distinguishes event lookup from the consequential create action and its requirement. |
| [08-tools-detail-google-docs.png](08-tools-detail-google-docs.png) | Moonlight Silver, 1500 × 1000 | Docs detail shows its dependency and the available document action descriptions. Keep approval information close to the relevant action. |
| [08-tools-detail-meeting-follow-ups.png](08-tools-detail-meeting-follow-ups.png) | Moonlight Silver, 1500 × 1000 | The follow-up group lists building blocks for meeting recaps and drafts. Make actions and review requirements explicit. |
| [08-tools-detail-microphone-capture.png](08-tools-detail-microphone-capture.png) | Moonlight Silver, 1500 × 1000 | Device capture detail shows input requirements and the supported device actions. Keep the prerequisites visible before use. |
| [08-tools-detail-transcription.png](08-tools-detail-transcription.png) | Moonlight Silver, 1500 × 1000 | Transcription detail explains requirements and actions for authorized meeting audio. |
| [08-tools-detail-web-research.png](08-tools-detail-web-research.png) | Moonlight Silver, 1500 × 1000 | Web research detail names its source/requirement and the supported search action. Keep the requirement and action readable as separate sections. |
| [08-tools-discovered-disclosure-closed.png](08-tools-discovered-disclosure-closed.png) | Moonlight Silver, 1500 × 1000 | The discovered group collapses while the bundled result count and cards remain available. |
| [08-tools-discovered-disclosure-hover.png](08-tools-discovered-disclosure-hover.png) | Moonlight Silver, 1500 × 1000 | Pointer over Discovered tools. Keep the disclosure triangle and hover feedback easy to locate. |
| [08-tools-gmail-details-hover.png](08-tools-gmail-details-hover.png) | Moonlight Silver, 1500 × 1000 | Hover over a Details control with Gmail searched. Use a predictable icon, label and hit area on every tool group. |
| [08-tools-google-filter-hover.png](08-tools-google-filter-hover.png) | Moonlight Silver, 1500 × 1000 | Pointer over Google Workspace before the filter is selected. Keep hover distinct from applied filtering. |
| [08-tools-google-filter-selected.png](08-tools-google-filter-selected.png) | Moonlight Silver, 1500 × 1000 | The selected Google Workspace filter narrows the library to Docs, Calendar, and Gmail. |
| [08-tools-library-dark.png](08-tools-library-dark.png) | Royal Amethyst, 1500 × 1000 | The same Tools catalog in dark mode shows how local and bundled capabilities are distinguished. |
| [08-tools-manage-connections-hover.png](08-tools-manage-connections-hover.png) | Moonlight Silver, 1500 × 1000 | Pointer over Manage connections in Gmail requirements. Clarify that this link opens account setup. |
| [08-tools-manage-connections-opens-accounts.png](08-tools-manage-connections-opens-accounts.png) | Moonlight Silver, 1500 × 1000 | Manage connections opens Settings → Connections → Accounts for the current workspace. |
| [08-tools-minimum-view-single-column.png](08-tools-minimum-view-single-column.png) | Royal Amethyst, 875 × 650 | At the minimum window, tool cards flow into one column with search and filtering still available. |
| [08-tools-search-cleared.png](08-tools-search-cleared.png) | Moonlight Silver, 1500 × 1000 | Clearing the search restores the full library, including the seven bundled groups. |
| [08-tools-search-matching.png](08-tools-search-matching.png) | Moonlight Silver, 1500 × 1000 | A search for capture narrows the catalog. Keep the query, relevant descriptions and Clear search available. |
| [08-tools-search-no-results.png](08-tools-search-no-results.png) | Moonlight Silver, 1500 × 1000 | The unmatched query shows an empty result with a suggestion to change the search or select All groups. |
| [08-tools-three-column-compact-rail.png](08-tools-three-column-compact-rail.png) | Royal Amethyst, 1500 × 1000 | Available width with the compact rail fits three group columns. Compare scan order and card consistency. |

## Connections

| Screenshot | Theme and image size | What happened and what to design |
| --- | --- | --- |
| [09-connections-account-form-preserved.png](09-connections-account-form-preserved.png) | Moonlight Silver, 1500 × 1000 | Returning to the Accounts section preserves the address typed for that workspace. |
| [09-connections-accounts-dark.png](09-connections-accounts-dark.png) | Royal Amethyst, 1500 × 1000 | The blank account form rendered in dark mode. Check field boundaries and readable disabled states. |
| [09-connections-accounts-empty-email.png](09-connections-accounts-empty-email.png) | Moonlight Silver, 1500 × 1000 | Accounts shows workspace scope, Google setup, and an empty Gmail email with disabled connection actions. |
| [09-connections-accounts-typed-email.png](09-connections-accounts-typed-email.png) | Moonlight Silver, 1500 × 1000 | Typing the synthetic address enables the relevant controls. Keep address and scope visible together. |
| [09-connections-browse-tools-hover.png](09-connections-browse-tools-hover.png) | Moonlight Silver, 1500 × 1000 | Pointer over Browse tools before leaving the connection panel. Make the cross-link recognizable as navigation. |
| [09-connections-browse-tools-navigation.png](09-connections-browse-tools-navigation.png) | Moonlight Silver, 1500 × 1000 | Browse tools opens the library. The destination should feel like the other half of the readiness and discovery journey. |
| [09-connections-dependencies.png](09-connections-dependencies.png) | Moonlight Silver, 1500 × 1000 | The Tool dependencies view explains account readiness and assignment availability separately from Accounts. |
| [09-connections-dependencies-dark.png](09-connections-dependencies-dark.png) | Royal Amethyst, 1500 × 1000 | Dependencies in dark mode. Keep control selection and requirement text easy to read. |
| [09-connections-dependency-list-all-three.png](09-connections-dependency-list-all-three.png) | Moonlight Silver, 1500 × 1000 | The three Google Workspace groups and their requirements are visible together. Use shared names with the Tools library. |
| [09-connections-fixture-gmail-check-cancelled.png](09-connections-fixture-gmail-check-cancelled.png) | Moonlight Silver, 1500 × 1000 | Cancelling the simulated check leaves the email present and gives a condition-specific recovery message. |
| [09-connections-fixture-gmail-check-no-connection.png](09-connections-fixture-gmail-check-no-connection.png) | Moonlight Silver, 1500 × 1000 | The simulated check found no saved connection. Keep the next eligible account action reachable. |
| [09-connections-fixture-gmail-check-pending.png](09-connections-fixture-gmail-check-pending.png) | Moonlight Silver, 1500 × 1000 | The simulated Gmail connection check is pending. Keep status and cancellation next to the relevant service. |
| [09-connections-fixture-google-setup-checking.png](09-connections-fixture-google-setup-checking.png) | Moonlight Silver, 1500 × 1000 | The simulated Google readiness request is pending. Place progress next to Check Google setup. |
| [09-connections-fixture-google-setup-missing-client.png](09-connections-fixture-google-setup-missing-client.png) | Moonlight Silver, 1500 × 1000 | The simulated setup check reports a missing local configuration. Show a concrete next step in the Google panel. |
| [09-connections-gmail-connect-hover.png](09-connections-gmail-connect-hover.png) | Moonlight Silver, 1500 × 1000 | Pointer over Connect Gmail while the demo address is filled. Put the intended sending scope and account near the action. |
| [09-connections-google-setup-control-hover.png](09-connections-google-setup-control-hover.png) | Moonlight Silver, 1500 × 1000 | Pointer over Check Google setup. Present this as a readiness check distinct from account connection. |

## Browser Sessions

| Screenshot | Theme and image size | What happened and what to design |
| --- | --- | --- |
| [10-browser-sessions-activity-link.png](10-browser-sessions-activity-link.png) | Moonlight Silver, 1500 × 1000 | The Activity route opened from Browser Sessions. Keep the link predictable even when the originating feature is pending. |
| [10-browser-sessions-pending-dark.png](10-browser-sessions-pending-dark.png) | Royal Amethyst, 1500 × 1000 | The same pending sessions panel in dark mode. Maintain a readable reason and clear destination action. |
| [10-browser-sessions-saved-sessions-unavailable.png](10-browser-sessions-saved-sessions-unavailable.png) | Moonlight Silver, 1500 × 1000 | Browser Sessions shows workspace scope, current availability, and View activity. |

## Data

| Screenshot | Theme and image size | What happened and what to design |
| --- | --- | --- |
| [11-data-export-activity-link.png](11-data-export-activity-link.png) | Moonlight Silver, 1500 × 1000 | View activity from Export & restore opens recorded events. |
| [11-data-export-restore.png](11-data-export-restore.png) | Moonlight Silver, 1500 × 1000 | Export & restore describes pending portable backups. Keep wording honest about current functionality. |
| [11-data-overview-dark.png](11-data-overview-dark.png) | Royal Amethyst, 1500 × 1000 | The Data overview in dark mode. Give counts consistent alignment and visual weight. |
| [11-data-overview-local-records.png](11-data-overview-local-records.png) | Moonlight Silver, 1500 × 1000 | Overview shows local records and device-wide workspace and event counts. |
| [11-data-retention.png](11-data-retention.png) | Moonlight Silver, 1500 × 1000 | The Retention panel states the capability's current availability. |
| [11-data-retention-tab-hover.png](11-data-retention-tab-hover.png) | Moonlight Silver, 1500 × 1000 | Pointer over Retention before selection. Distinguish a hover cue from the active tab underline. |
| [11-data-storage-cleanup.png](11-data-storage-cleanup.png) | Moonlight Silver, 1500 × 1000 | Storage & cleanup explains that reporting and cleanup are pending and gives the available Activity link. |

## Security

| Screenshot | Theme and image size | What happened and what to design |
| --- | --- | --- |
| [12-security-approvals.png](12-security-approvals.png) | Moonlight Silver, 1500 × 1000 | Approvals explains the queue's current availability. Reserve approval controls for real reviewed requests. |
| [12-security-events-activity-link.png](12-security-events-activity-link.png) | Moonlight Silver, 1500 × 1000 | Open Activity navigates to the workspace event stream without changing user authorization. |
| [12-security-overview.png](12-security-overview.png) | Moonlight Silver, 1500 × 1000 | Overview shows the device scope and the current permission and approval availability. |
| [12-security-overview-dark.png](12-security-overview-dark.png) | Royal Amethyst, 1500 × 1000 | The same Security overview in dark mode. Use attention styling according to a real consequence or status. |
| [12-security-permissions.png](12-security-permissions.png) | Moonlight Silver, 1500 × 1000 | Permissions identifies the grant-management space and its current availability. |
| [12-security-security-events.png](12-security-security-events.png) | Moonlight Silver, 1500 × 1000 | Security events shows an Open Activity path to records that actually exist. |

## General settings

| Screenshot | Theme and image size | What happened and what to design |
| --- | --- | --- |
| [13-settings-dark-theme-list-scrolled.png](13-settings-dark-theme-list-scrolled.png) | Moonlight Silver, 1500 × 1000 | Scrolling the bounded dark-theme popup reveals more presets. Keep its trigger and menu context easy to locate. |
| [13-settings-dark-theme-list-top.png](13-settings-dark-theme-list-top.png) | Moonlight Silver, 1500 × 1000 | Dark-theme menu shows its own selection and swatches while the current light appearance is visible. |
| [13-settings-general-dark.png](13-settings-general-dark.png) | Royal Amethyst, 1500 × 1000 | General in Royal Amethyst. Compare section spacing, selected mode and semantic contrast. |
| [13-settings-general-light.png](13-settings-general-light.png) | Moonlight Silver, 1500 × 1000 | General groups Appearance, Tools on this device and Shortcuts in Moonlight Silver. |
| [13-settings-general-minimum-scroll.png](13-settings-general-minimum-scroll.png) | Royal Amethyst, 875 × 650 | Scrolling at minimum width reveals the shortcut section and preserves the shell. |
| [13-settings-general-minimum-top.png](13-settings-general-minimum-top.png) | Royal Amethyst, 875 × 650 | The top of General fits the minimum viewport. Check both selectors and route tabs. |
| [13-settings-light-picker-hover.png](13-settings-light-picker-hover.png) | Moonlight Silver, 1500 × 1000 | Pointer over the saved light-theme selector. Treat appearance controls as normal desktop preference fields. |
| [13-settings-light-theme-list.png](13-settings-light-theme-list.png) | Moonlight Silver, 1500 × 1000 | Light-theme menu opens with named palettes and swatches. Test readability and keyboard visibility. |

## App assistant

| Screenshot | Theme and image size | What happened and what to design |
| --- | --- | --- |
| [13a-app-assistant-assistant-dark.png](13a-app-assistant-assistant-dark.png) | Royal Amethyst, 1500 × 1000 | The same built-in assistant panel in dark mode. Keep the explanation and Open Home action legible. |
| [13a-app-assistant-built-in-assistant.png](13a-app-assistant-built-in-assistant.png) | Moonlight Silver, 1500 × 1000 | App assistant identifies the built-in conversation and meeting review entry point. |
| [13a-app-assistant-open-home-destination.png](13a-app-assistant-open-home-destination.png) | Moonlight Silver, 1500 × 1000 | Open Home returns to the dashboard with the conversation entry point available. |
| [13a-app-assistant-open-home-hover.png](13a-app-assistant-open-home-hover.png) | Moonlight Silver, 1500 × 1000 | Pointer over Open Home. The link should communicate where to go next to start model chat. |

## Profile

| Screenshot | Theme and image size | What happened and what to design |
| --- | --- | --- |
| [14-profile-edited.png](14-profile-edited.png) | Moonlight Silver, 1500 × 1000 | The display name field shows the typed synthetic name and focus. Keep the form calm and readable. |
| [14-profile-empty-dark.png](14-profile-empty-dark.png) | Royal Amethyst, 1500 × 1000 | The optional display name is empty in dark mode. Use a visible field label and short explanation. |
| [14-profile-greeting-reflected.png](14-profile-greeting-reflected.png) | Moonlight Silver, 1500 × 1000 | Returning Home reflects the synthetic display name in the greeting. Keep the workspace identity separate. |

## Model chat and meeting transcripts

| Screenshot | Theme and image size | What happened and what to design |
| --- | --- | --- |
| [15-model-chat-custom-endpoint-entered.png](15-model-chat-custom-endpoint-entered.png) | Moonlight Silver, 1500 × 1000 | The placeholder HTTPS destination is readable and belongs to the chosen model route. |
| [15-model-chat-custom-provider-form.png](15-model-chat-custom-provider-form.png) | Moonlight Silver, 1500 × 1000 | The OpenAI-compatible route exposes its HTTPS endpoint field in addition to the model selection. |
| [15-model-chat-fixture-key-check-no-key.png](15-model-chat-fixture-key-check-no-key.png) | Moonlight Silver, 1500 × 1000 | The simulated credential check reports that the route has no saved key. Display status without revealing entered values. |
| [15-model-chat-fixture-local-provider-error-retains-draft.png](15-model-chat-fixture-local-provider-error-retains-draft.png) | Moonlight Silver, 1500 × 1000 | The simulated local provider fails with a concrete message and preserves the user's input for another attempt. |
| [15-model-chat-fixture-local-provider-pending.png](15-model-chat-fixture-local-provider-pending.png) | Moonlight Silver, 1500 × 1000 | The simulated local model request shows Working and Stop waiting. Keep the input and work state understandable. |
| [15-model-chat-fixture-local-provider-stopped.png](15-model-chat-fixture-local-provider-stopped.png) | Moonlight Silver, 1500 × 1000 | Stopping the simulated local request shows a stopped state and retains the conversation context. |
| [15-model-chat-fixture-meeting-draft-response.png](15-model-chat-fixture-meeting-draft-response.png) | Moonlight Silver, 1500 × 1000 | The synthetic meeting-transcript result is visible as a draft with its source text and provider label. |
| [15-model-chat-local-provider-draft.png](15-model-chat-local-provider-draft.png) | Moonlight Silver, 1500 × 1000 | A demo model ID and message are filled. Keep the workspace, provider and next action visible. |
| [15-model-chat-local-provider-empty.png](15-model-chat-local-provider-empty.png) | Moonlight Silver, 1500 × 1000 | Model chat opens on Ollama with Model ID, current workspace and a disabled Send locally until the form is ready. |
| [15-model-chat-masked-key-field.png](15-model-chat-masked-key-field.png) | Moonlight Silver, 1500 × 1000 | A demo value is masked in the credential field. Check that save, status and removal controls remain distinguishable. |
| [15-model-chat-meeting-transcript-tab.png](15-model-chat-meeting-transcript-tab.png) | Moonlight Silver, 1500 × 1000 | The meeting tab reveals transcript-specific controls and the output language. |
| [15-model-chat-model-provider-menu.png](15-model-chat-model-provider-menu.png) | Moonlight Silver, 1500 × 1000 | The provider menu exposes the available model routes. Show the selected provider distinctly from alternatives. |
| [15-model-chat-model-scroll-lower.png](15-model-chat-model-scroll-lower.png) | Moonlight Silver, 1500 × 1000 | The lower region of the model dialog shows the actions after scrolling. Keep the modal title, Close, and path back discoverable. |
| [15-model-chat-ollama-credentials-open.png](15-model-chat-ollama-credentials-open.png) | Moonlight Silver, 1500 × 1000 | Opening Model and credentials for Ollama explains local model setup. |
| [15-model-chat-remote-permission-off-hover.png](15-model-chat-remote-permission-off-hover.png) | Moonlight Silver, 1500 × 1000 | Pointer over the remote-model control while it is off. Clarify the effect and keep remote state visible. |
| [15-model-chat-remote-provider-blocked.png](15-model-chat-remote-provider-blocked.png) | Moonlight Silver, 1500 × 1000 | Local Models Only leaves remote Send to provider disabled. Put policy explanation close to the consequence. |
| [15-model-chat-remote-provider-top.png](15-model-chat-remote-provider-top.png) | Moonlight Silver, 1500 × 1000 | Selecting OpenAI in the fixture exposes the remote-model permission context with the workspace still visible. |
| [15-model-chat-switch-back-local-conversation.png](15-model-chat-switch-back-local-conversation.png) | Moonlight Silver, 1500 × 1000 | The user switches back to the workspace's local transcript. Keep local and model routes distinct inside the same dialog. |

## Appearance presets

The same Preferences screen was captured after selecting each of the 32 installed palettes. Compare semantic surface separation, secondary text, selection and focus across presets. The appearance catalog is independent of the proposed visual study.

| Screenshot | Theme and image size | What happened and what to design |
| --- | --- | --- |
| [16-theme-andromeda.png](16-theme-andromeda.png) | Andromeda, 1500 × 1000 | Andromeda selected in General → Appearance. Use the same layout to compare this palette's canvas, surfaces, text and selection treatment. |
| [16-theme-atom-one-dark.png](16-theme-atom-one-dark.png) | Atom One Dark, 1500 × 1000 | Atom One Dark selected in General → Appearance. Use the same layout to compare this palette's canvas, surfaces, text and selection treatment. |
| [16-theme-atom-one-light.png](16-theme-atom-one-light.png) | Atom One Light, 1500 × 1000 | Atom One Light selected in General → Appearance. Use the same layout to compare this palette's canvas, surfaces, text and selection treatment. |
| [16-theme-ayu-light.png](16-theme-ayu-light.png) | Ayu Light, 1500 × 1000 | Ayu Light selected in General → Appearance. Use the same layout to compare this palette's canvas, surfaces, text and selection treatment. |
| [16-theme-ayu-mirage.png](16-theme-ayu-mirage.png) | Ayu Mirage, 1500 × 1000 | Ayu Mirage selected in General → Appearance. Use the same layout to compare this palette's canvas, surfaces, text and selection treatment. |
| [16-theme-bearded-anthracite.png](16-theme-bearded-anthracite.png) | Bearded Anthracite, 1500 × 1000 | Bearded Anthracite selected in General → Appearance. Use the same layout to compare this palette's canvas, surfaces, text and selection treatment. |
| [16-theme-catppuccin-latte.png](16-theme-catppuccin-latte.png) | Catppuccin Latte, 1500 × 1000 | Catppuccin Latte selected in General → Appearance. Use the same layout to compare this palette's canvas, surfaces, text and selection treatment. |
| [16-theme-catppuccin-mocha.png](16-theme-catppuccin-mocha.png) | Catppuccin Mocha, 1500 × 1000 | Catppuccin Mocha selected in General → Appearance. Use the same layout to compare this palette's canvas, surfaces, text and selection treatment. |
| [16-theme-cobalt2.png](16-theme-cobalt2.png) | Cobalt2, 1500 × 1000 | Cobalt2 selected in General → Appearance. Use the same layout to compare this palette's canvas, surfaces, text and selection treatment. |
| [16-theme-darcula.png](16-theme-darcula.png) | Darcula, 1500 × 1000 | Darcula selected in General → Appearance. Use the same layout to compare this palette's canvas, surfaces, text and selection treatment. |
| [16-theme-dracula.png](16-theme-dracula.png) | Dracula, 1500 × 1000 | Dracula selected in General → Appearance. Use the same layout to compare this palette's canvas, surfaces, text and selection treatment. |
| [16-theme-github-dark.png](16-theme-github-dark.png) | GitHub Dark, 1500 × 1000 | GitHub Dark selected in General → Appearance. Use the same layout to compare this palette's canvas, surfaces, text and selection treatment. |
| [16-theme-github-light.png](16-theme-github-light.png) | GitHub Light, 1500 × 1000 | GitHub Light selected in General → Appearance. Use the same layout to compare this palette's canvas, surfaces, text and selection treatment. |
| [16-theme-gruvbox-dark.png](16-theme-gruvbox-dark.png) | Gruvbox Dark, 1500 × 1000 | Gruvbox Dark selected in General → Appearance. Use the same layout to compare this palette's canvas, surfaces, text and selection treatment. |
| [16-theme-gruvbox-light.png](16-theme-gruvbox-light.png) | Gruvbox Light, 1500 × 1000 | Gruvbox Light selected in General → Appearance. Use the same layout to compare this palette's canvas, surfaces, text and selection treatment. |
| [16-theme-light-owl.png](16-theme-light-owl.png) | Light Owl, 1500 × 1000 | Light Owl selected in General → Appearance. Use the same layout to compare this palette's canvas, surfaces, text and selection treatment. |
| [16-theme-min-dark.png](16-theme-min-dark.png) | Min Dark, 1500 × 1000 | Min Dark selected in General → Appearance. Use the same layout to compare this palette's canvas, surfaces, text and selection treatment. |
| [16-theme-monokai-pro.png](16-theme-monokai-pro.png) | Monokai Pro, 1500 × 1000 | Monokai Pro selected in General → Appearance. Use the same layout to compare this palette's canvas, surfaces, text and selection treatment. |
| [16-theme-moonlight-silver.png](16-theme-moonlight-silver.png) | Moonlight Silver, 1500 × 1000 | Moonlight Silver selected in General → Appearance. Use the same layout to compare this palette's canvas, surfaces, text and selection treatment. |
| [16-theme-night-owl.png](16-theme-night-owl.png) | Night Owl, 1500 × 1000 | Night Owl selected in General → Appearance. Use the same layout to compare this palette's canvas, surfaces, text and selection treatment. |
| [16-theme-noctis-lux.png](16-theme-noctis-lux.png) | Noctis Lux, 1500 × 1000 | Noctis Lux selected in General → Appearance. Use the same layout to compare this palette's canvas, surfaces, text and selection treatment. |
| [16-theme-nord.png](16-theme-nord.png) | Nord, 1500 × 1000 | Nord selected in General → Appearance. Use the same layout to compare this palette's canvas, surfaces, text and selection treatment. |
| [16-theme-one-dark-pro.png](16-theme-one-dark-pro.png) | One Dark Pro, 1500 × 1000 | One Dark Pro selected in General → Appearance. Use the same layout to compare this palette's canvas, surfaces, text and selection treatment. |
| [16-theme-one-monokai.png](16-theme-one-monokai.png) | One Monokai, 1500 × 1000 | One Monokai selected in General → Appearance. Use the same layout to compare this palette's canvas, surfaces, text and selection treatment. |
| [16-theme-palenight.png](16-theme-palenight.png) | Palenight, 1500 × 1000 | Palenight selected in General → Appearance. Use the same layout to compare this palette's canvas, surfaces, text and selection treatment. |
| [16-theme-panda.png](16-theme-panda.png) | Panda, 1500 × 1000 | Panda selected in General → Appearance. Use the same layout to compare this palette's canvas, surfaces, text and selection treatment. |
| [16-theme-royal-amethyst.png](16-theme-royal-amethyst.png) | Royal Amethyst, 1500 × 1000 | Royal Amethyst selected in General → Appearance. Use the same layout to compare this palette's canvas, surfaces, text and selection treatment. |
| [16-theme-shades-of-purple.png](16-theme-shades-of-purple.png) | Shades of Purple, 1500 × 1000 | Shades of Purple selected in General → Appearance. Use the same layout to compare this palette's canvas, surfaces, text and selection treatment. |
| [16-theme-synthwave-84.png](16-theme-synthwave-84.png) | SynthWave '84, 1500 × 1000 | SynthWave '84 selected in General → Appearance. Use the same layout to compare this palette's canvas, surfaces, text and selection treatment. |
| [16-theme-tokyo-night.png](16-theme-tokyo-night.png) | Tokyo Night, 1500 × 1000 | Tokyo Night selected in General → Appearance. Use the same layout to compare this palette's canvas, surfaces, text and selection treatment. |
| [16-theme-winter-dark.png](16-theme-winter-dark.png) | Winter Is Coming Dark, 1500 × 1000 | Winter Is Coming Dark selected in General → Appearance. Use the same layout to compare this palette's canvas, surfaces, text and selection treatment. |
| [16-theme-winter-light.png](16-theme-winter-light.png) | Winter Is Coming Light, 1500 × 1000 | Winter Is Coming Light selected in General → Appearance. Use the same layout to compare this palette's canvas, surfaces, text and selection treatment. |
