use eframe::egui::{self, Align, Layout, RichText, ScrollArea, Ui};

use crate::{bold, icons::Icon, theme::palette, ui_parts, workspaces::Workspaces};

type Section = (
    &'static str,
    &'static str,
    &'static str,
    Option<(&'static str, &'static str)>,
);
const ACTIVITY: Option<(&str, &str)> = Some(("View activity", "Activity"));
const TOOLS: Option<(&str, &str)> = Some(("View tool groups", "Tools"));

pub fn show(ui: &mut Ui, page: &'static str, workspaces: &Workspaces) -> Option<&'static str> {
    let introduction = match page {
        "Artifacts" => "Files and documents created by Wayfinder.",
        "Automations" => "Recurring workflows and their runs.",
        "Agents" => "Agents available to the workspace.",
        "Skills" => "Reusable instructions for agents.",
        "Tools" => "Tools available to the workspace.",
        "Browser Sessions" => "Browser sessions saved for this workspace.",
        "Data" => "Workspace records and recent activity on this device.",
        "Security" => "Permissions, approvals and recorded events.",
        _ => "",
    };
    let scope = if matches!(page, "Data" | "Security") {
        "This device"
    } else {
        workspaces.active_name().unwrap_or("No workspace selected")
    };
    ui_parts::page_intro(ui, page, introduction, Some(scope));
    sections(ui, page, workspaces)
}

pub fn sections(ui: &mut Ui, page: &'static str, workspaces: &Workspaces) -> Option<&'static str> {
    let sections: &[Section] = match page {
        "Artifacts" => &[
            (
                "Library",
                "Artifact previews are pending",
                "File browsing and artifact management are unavailable in this build.",
                None,
            ),
            (
                "Collections",
                "Collections are pending",
                "Creating and browsing artifact collections is unavailable in this build.",
                None,
            ),
            (
                "Trash",
                "Artifact recovery is pending",
                "Restoring deleted artifacts is unavailable in this build.",
                None,
            ),
        ],
        "Automations" => &[
            (
                "Library",
                "Workflow setup is pending",
                "Creating and publishing workflows is unavailable in this build.",
                ACTIVITY,
            ),
            (
                "Runs",
                "Scheduled runs are pending",
                "Activity shows the workspace events recorded by this build.",
                ACTIVITY,
            ),
        ],
        "Agents" => &[(
            "Library",
            "Agent setup is pending",
            "Configuring or assigning agents is unavailable in this build.",
            None,
        )],
        "Skills" => &[(
            "Library",
            "Skill setup is pending",
            "Installing or assigning skills is unavailable in this build.",
            None,
        )],
        "Tools" => &[(
            "Tool groups",
            "Tool configuration is pending",
            "Running or configuring registered tools is unavailable in this build.",
            Some(("Manage connections", "Connections")),
        )],
        "Connections" => &[
            (
                "Accounts",
                "No accounts connected",
                "Adding an account is unavailable in this build.",
                TOOLS,
            ),
            (
                "Tool dependencies",
                "Account assignment is pending",
                "Assigning accounts to tools is unavailable in this build.",
                TOOLS,
            ),
        ],
        "Browser Sessions" => &[(
            "Saved sessions",
            "Session management is pending",
            "Opening and restoring managed browser sessions is unavailable in this build.",
            ACTIVITY,
        )],
        "Data" => &[
            (
                "Overview",
                "Local workspace data",
                "Workspace records are stored on this device.",
                None,
            ),
            (
                "Storage & cleanup",
                "Storage reporting is pending",
                "Reporting and cleaning up storage is unavailable in this build.",
                ACTIVITY,
            ),
            (
                "Retention",
                "Retention settings are pending",
                "Changing how long Wayfinder keeps records is unavailable in this build.",
                ACTIVITY,
            ),
            (
                "Export & restore",
                "Portable backups are pending",
                "Exporting and restoring backups is unavailable in this build.",
                ACTIVITY,
            ),
        ],
        "Security" => &[
            (
                "Overview",
                "Permission and approval controls are pending",
                "Wayfinder currently records workspace activity on this device.",
                ACTIVITY,
            ),
            (
                "Permissions",
                "Permission management is pending",
                "Editing grants is unavailable in this build.",
                None,
            ),
            (
                "Approvals",
                "The approval queue is pending",
                "Reviewing action requests is unavailable in this build.",
                None,
            ),
            (
                "Security events",
                "View events in Activity",
                "Activity shows the workspace events recorded by this build.",
                Some(("Open Activity", "Activity")),
            ),
        ],
        _ => return None,
    };
    let selection = egui::Id::new(("Wayfinder sections", page));
    let mut section = ui.data(|data| data.get_temp::<usize>(selection).unwrap_or_default());
    section = section.min(sections.len() - 1);
    if sections.len() > 1 {
        ui.horizontal_wrapped(|ui| {
            for (index, (label, ..)) in sections.iter().enumerate() {
                ui_parts::tab(ui, &mut section, index, label);
            }
        });
        ui.data_mut(|data| data.insert_temp(selection, section));
        ui.separator();
        ui.add_space(ui_parts::SECTION_GAP - 5.0);
    }
    let (_, title, copy, destination) = sections[section];
    ScrollArea::vertical()
        .id_salt(page)
        .show(ui, |ui| {
            ui_parts::reveal(ui, "page section", section);
            if page == "Data" && section == 0 {
                ui_parts::panel(ui, |ui| {
                    ui_parts::section_heading(ui, title);
                    ui_parts::supporting_text(ui, copy);
                    if workspaces.ready() {
                        ui.add_space(8.0);
                        for (label, count) in [
                            ("Workspaces", workspaces.count()),
                            ("Recent events", workspaces.global_activity.len()),
                        ] {
                            ui.separator();
                            ui.horizontal(|ui| {
                                ui.label(label);
                                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                    ui.label(
                                        RichText::new(count.to_string())
                                            .font(bold(15.0))
                                            .color(palette(ui.ctx()).text),
                                    );
                                });
                            });
                        }
                    } else {
                        ui_parts::supporting_text(ui, workspaces.status());
                    }
                });
                None
            } else {
                ui_parts::empty_panel(ui, Icon::page(page), title, copy, |ui| {
                    let (label, target) = destination?;
                    ui.add_space(9.0);
                    let link = ui.add(ui_parts::icon_action(ui, label, Icon::Arrow, false));
                    ui_parts::focus_ring(ui, &link, 7);
                    link.clicked().then_some(target)
                })
            }
        })
        .inner
}
