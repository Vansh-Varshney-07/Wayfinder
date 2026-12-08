use eframe::egui::{Frame, Margin, RichText, ScrollArea, Ui};

use crate::{bold, theme::palette, ui_parts, workspaces::Workspaces};

pub fn show(ui: &mut Ui, page: &'static str, workspaces: &Workspaces) -> Option<&'static str> {
    let context = if matches!(page, "Data" | "Security") {
        "This Wayfinder installation".to_owned()
    } else {
        workspaces.active_name().map_or_else(
            || "No workspace selected".to_owned(),
            |name| format!("Active workspace: {name}"),
        )
    };
    ui_parts::page_heading(ui, page, &context);
    sections(ui, page, workspaces)
}

pub fn sections(ui: &mut Ui, page: &'static str, workspaces: &Workspaces) -> Option<&'static str> {
    let sections: &[(&str, &str)] = match page {
        "Artifacts" => &[
            (
                "Library",
                "Artifact previews and file management are unavailable in this build.",
            ),
            (
                "Collections",
                "Creating and browsing artifact collections is unavailable in this build.",
            ),
            ("Trash", "Artifact recovery is unavailable in this build."),
        ],
        "Automations" => &[
            (
                "Library",
                "Creating and publishing workflows is unavailable in this build.",
            ),
            (
                "Runs",
                "This build can display local events in Activity. Scheduled and automated runs are pending.",
            ),
        ],
        "Agents" => &[(
            "Library",
            "Agent configuration and assignment are unavailable in this build.",
        )],
        "Skills" => &[(
            "Library",
            "Installing and assigning skills is unavailable in this build.",
        )],
        "Tools" => &[(
            "Tool groups",
            "Running and configuring registered tools is unavailable in this build.",
        )],
        "Connections" => &[
            (
                "Accounts",
                "No connections configured. Adding an account is unavailable in this build.",
            ),
            (
                "Tool Dependencies",
                "Assigning accounts to tools is unavailable in this build.",
            ),
        ],
        "Browser Sessions" => &[(
            "Saved sessions",
            "Opening and restoring managed browser sessions is unavailable in this build.",
        )],
        "Data" => &[
            (
                "Overview",
                "Workspace records and recent activity are stored locally.",
            ),
            (
                "Storage & Cleanup",
                "Storage reporting and cleanup are unavailable in this build.",
            ),
            (
                "Retention",
                "Changing how long Wayfinder keeps records is unavailable in this build.",
            ),
            (
                "Export & Restore",
                "Portable backup and restore are unavailable in this build.",
            ),
        ],
        "Security" => &[
            (
                "Overview",
                "This checkpoint saves local workspace data. Permission and approval management is pending.",
            ),
            (
                "Permissions",
                "Editing permissions is unavailable in this build.",
            ),
            (
                "Approvals",
                "The action approval queue is unavailable in this build.",
            ),
            (
                "Security Events",
                "Open Activity to see the recorded events available in this build.",
            ),
        ],
        _ => return None,
    };
    let selection = ui.id().with((page, "section"));
    let mut section = ui.data_mut(|data| data.get_temp::<usize>(selection).unwrap_or_default());
    section = section.min(sections.len() - 1);
    if sections.len() > 1 {
        ui.horizontal_wrapped(|ui| {
            for (index, (title, _)) in sections.iter().enumerate() {
                ui_parts::choice(ui, &mut section, index, title);
            }
        });
        ui.data_mut(|data| data.insert_temp(selection, section));
        ui.add_space(ui_parts::SECTION_GAP);
    }
    let (title, status) = sections[section];
    let theme = palette(ui.ctx());
    ScrollArea::vertical()
        .id_salt(page)
        .show(ui, |ui| {
            ui_parts::panel(ui, |ui| {
                ui_parts::section_heading(ui, title);
                ui.add_space(3.0);
                if page == "Data" && section == 0 {
                    ui_parts::supporting_text(ui, workspaces.status());
                    if workspaces.ready() {
                        ui.add_space(6.0);
                        ui.horizontal_wrapped(|ui| {
                            for (count, label) in [
                                (workspaces.count(), "Workspaces"),
                                (workspaces.global_activity.len(), "Recent events"),
                            ] {
                                Frame::new()
                                    .fill(theme.subtle)
                                    .corner_radius(8)
                                    .inner_margin(Margin::symmetric(12, 8))
                                    .show(ui, |ui| {
                                        ui.set_min_width(102.0);
                                        ui.label(RichText::new(count.to_string()).font(bold(22.0)));
                                        ui_parts::supporting_text(ui, label);
                                    });
                            }
                        });
                    }
                } else {
                    ui_parts::supporting_text(ui, status);
                }
                let destination = match page {
                    "Connections" => ("Tool groups", "Tools"),
                    "Tools" => ("Manage connections", "Connections"),
                    "Data" | "Security" | "Automations" | "Browser Sessions" => {
                        ("View activity", "Activity")
                    }
                    _ => return None,
                };
                ui.add_space(ui_parts::SECTION_GAP);
                let link = ui.add(ui_parts::action(destination.0));
                ui_parts::focus_ring(ui, &link, 8);
                link.clicked().then_some(destination.1)
            })
            .inner
        })
        .inner
}
