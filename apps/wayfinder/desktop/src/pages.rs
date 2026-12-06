use eframe::egui::{Frame, RichText, ScrollArea, Stroke, Ui};

use crate::{bold, theme::palette, workspaces::Workspaces};

pub fn show(ui: &mut Ui, page: &'static str, workspaces: &Workspaces) -> Option<&'static str> {
    let sections: &[(&str, &str)] = match page {
        "Artifacts" => &[
            (
                "Library",
                "Artifact previews and file management require the artifact store.",
            ),
            (
                "Collections",
                "Collections require saved artifact references.",
            ),
            ("Trash", "Artifact recovery requires the artifact store."),
        ],
        "Automations" => &[
            (
                "Library",
                "Workflow drafts and published versions require the automation store.",
            ),
            (
                "Runs",
                "Recorded events are available in Activity. Automation execution is pending.",
            ),
        ],
        "Agents" => &[(
            "Library",
            "Agent definitions and workspace availability require the agent registry.",
        )],
        "Skills" => &[(
            "Library",
            "Skill packages, versions and workspace associations require the skill registry.",
        )],
        "Tools" => &[(
            "Tool groups",
            "Tool actions and workspace availability require the tool registry.",
        )],
        "Connections" => &[
            ("Accounts", "No connections configured."),
            (
                "Tool Dependencies",
                "Account assignments require connected providers and registered tools.",
            ),
        ],
        "Browser Sessions" => &[(
            "Saved sessions",
            "Saved profiles and visible sign-in handoff require the browser runtime.",
        )],
        "Data" => &[
            (
                "Overview",
                "Workspace records and recent activity are stored locally.",
            ),
            (
                "Storage & Cleanup",
                "Storage measurement and cleanup are pending.",
            ),
            ("Retention", "Retention controls are pending."),
            (
                "Export & Restore",
                "Portable backups and restore previews are pending.",
            ),
        ],
        "Security" => &[
            (
                "Overview",
                "Security controls require the permission and approval store.",
            ),
            ("Permissions", "There is no grant editor in this build."),
            ("Approvals", "The approval queue requires the task runtime."),
            (
                "Security Events",
                "Open Activity to see the recorded events available in this build.",
            ),
        ],
        _ => return None,
    };
    let theme = palette(ui.ctx());
    let selection = ui.id().with((page, "section"));
    let mut section = ui.data_mut(|data| data.get_temp::<usize>(selection).unwrap_or_default());
    ui.heading(RichText::new(page).font(bold(28.0)));
    ui.label(
        RichText::new(workspaces.active_name().unwrap_or("No workspace selected"))
            .color(theme.muted),
    );
    ui.add_space(10.0);
    if sections.len() > 1 {
        ui.horizontal_wrapped(|ui| {
            for (index, (title, _)) in sections.iter().enumerate() {
                ui.selectable_value(&mut section, index, *title);
            }
        });
        ui.data_mut(|data| data.insert_temp(selection, section));
        ui.add_space(8.0);
    }
    let (title, status) = sections[section];
    ScrollArea::vertical()
        .id_salt(page)
        .show(ui, |ui| {
            Frame::new()
                .fill(theme.surface)
                .stroke(Stroke::new(1.0_f32, theme.border))
                .corner_radius(12)
                .inner_margin(16)
                .show(ui, |ui| {
                    ui.set_min_width(ui.available_width());
                    ui.heading(title);
                    if page == "Data" && section == 0 {
                        ui.label(workspaces.status());
                        if workspaces.ready() {
                            ui.label(format!("{} active workspaces", workspaces.count()));
                            ui.label(format!(
                                "{} recent activity events loaded",
                                workspaces.global_activity.len()
                            ));
                        }
                    } else {
                        ui.label(RichText::new(status).color(theme.muted));
                    }
                    let destination = match page {
                        "Connections" => ("Tool groups", "Tools"),
                        "Tools" => ("Manage connections", "Connections"),
                        "Data" | "Security" | "Automations" | "Browser Sessions" => {
                            ("View activity", "Activity")
                        }
                        _ => return None,
                    };
                    ui.add_space(8.0);
                    ui.button(destination.0).clicked().then_some(destination.1)
                })
                .inner
        })
        .inner
}
