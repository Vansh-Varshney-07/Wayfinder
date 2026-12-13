use eframe::egui::{self, Align, Layout, RichText, ScrollArea, Ui};

use crate::{
    bold,
    icons::Icon,
    resource_library::{Kind, ResourceLibrary},
    theme::palette,
    ui_parts,
    workspaces::Workspaces,
};

type Section = (
    &'static str,
    &'static str,
    &'static str,
    Option<(&'static str, &'static str)>,
);
const ACTIVITY: Option<(&str, &str)> = Some(("View activity", "Activity"));

#[allow(
    dead_code,
    reason = "Legacy meeting artifacts view retained for the desktop checkpoint"
)]
pub fn artifacts(ui: &mut Ui, frame: Option<&eframe::Frame>, workspaces: &mut Workspaces) {
    ui_parts::page_intro(
        ui,
        "Library",
        "Files and documents saved in this workspace.",
        Some(workspaces.active_name().unwrap_or("No workspace selected")),
    );
    let selection = egui::Id::new(("Wayfinder sections", "Artifacts"));
    let mut section = ui.data(|data| data.get_temp::<usize>(selection).unwrap_or_default());
    ui.horizontal_wrapped(|ui| {
        for (index, label) in ["Library", "Collections", "Trash"].into_iter().enumerate() {
            ui_parts::tab(ui, &mut section, index, label);
        }
    });
    ui.data_mut(|data| data.insert_temp(selection, section));
    ui.separator();
    ui.add_space(ui_parts::SECTION_GAP - 5.0);
    if section != 0 {
        let (title, message) = if section == 1 {
            (
                "Collections are pending",
                "Creating and browsing artifact collections is unavailable in this build.",
            )
        } else {
            (
                "Artifact recovery is pending",
                "Restoring deleted artifacts is unavailable in this build.",
            )
        };
        ui_parts::empty_panel(ui, Icon::page("Artifacts"), title, message, |_| {});
        return;
    }
    let enabled = workspaces.artifact_actions_available();
    let import = ui.add_enabled(
        enabled && frame.is_some(),
        ui_parts::icon_action(ui, "Import meeting text", Icon::page("Artifacts"), true),
    );
    ui_parts::focus_ring(ui, &import, 7);
    if import.clicked()
        && let Some(source) = frame.and_then(crate::native::choose_meeting_text)
    {
        workspaces.import_artifact(source);
        import.request_focus();
    }
    if let Some(error) = workspaces.artifact_error() {
        ui_parts::supporting_text(ui, error);
    }
    ui.add_space(10.0);
    if workspaces.artifacts.is_empty() {
        let message = if workspaces.active_name().is_some() {
            "Import a UTF-8 transcript or meeting notes file to see it here."
        } else {
            "Select a workspace to see or import its meeting artifacts."
        };
        let workspace_picker = ui_parts::empty_panel(
            ui,
            Icon::page("Artifacts"),
            "No meeting artifacts",
            message,
            |ui| {
                if workspaces.active_name().is_none() && workspaces.ready() {
                    ui.add_space(8.0);
                    let choose = ui.add(ui_parts::icon_action(
                        ui,
                        "Choose workspace",
                        Icon::Layers,
                        true,
                    ));
                    ui_parts::focus_ring(ui, &choose, 8);
                    return Some(choose);
                }
                None
            },
        );
        if let Some(anchor) = workspace_picker {
            workspaces.popup(&anchor);
        }
    }
    let mut selected = None;
    let filter_id = egui::Id::new(("library filter", workspaces.active_id()));
    let mut query = ui.data(|data| data.get_temp::<String>(filter_id).unwrap_or_default());
    if !workspaces.artifacts.is_empty() {
        let search = ui.add(
            egui::TextEdit::singleline(&mut query)
                .hint_text("Filter saved files")
                .char_limit(160),
        );
        ui_parts::name_editor(&search, "Filter saved files", &query);
        ui_parts::focus_ring(ui, &search, 8);
        if search.changed() {
            ui.data_mut(|data| data.insert_temp(filter_id, query.clone()));
        }
        ui.add_space(8.0);
    }
    let query = query.trim().to_lowercase();
    let matching = workspaces
        .artifacts
        .iter()
        .filter(|artifact| artifact.name.to_lowercase().contains(&query));
    if !query.is_empty() && matching.clone().next().is_none() {
        ui_parts::supporting_text(ui, "No saved files match this filter.");
    }
    ScrollArea::vertical()
        .id_salt("meeting library")
        .show(ui, |ui| {
            let width = ((ui.available_width() - 12.0) / 2.0).clamp(110.0, 300.0);
            ui.horizontal_wrapped(|ui| {
                for artifact in matching {
                    ui.push_id(&artifact.id, |ui| {
                        ui.allocate_ui_with_layout(
                            egui::vec2(width, 74.0),
                            Layout::top_down(Align::Min),
                            |ui| {
                                ui_parts::panel(ui, |ui| {
                                    let preview = ui.add_enabled(
                                        enabled,
                                        ui_parts::icon_action(
                                            ui,
                                            &artifact.name,
                                            Icon::page("Artifacts"),
                                            false,
                                        ),
                                    );
                                    ui_parts::focus_ring(ui, &preview, 7);
                                    if preview.clicked() {
                                        selected = Some((artifact.id.clone(), preview.id));
                                    }
                                    ui_parts::supporting_text(ui, "Text document");
                                });
                            },
                        );
                    });
                }
            });
        });
    let return_focus = ui.id().with("meeting artifact preview anchor");
    let pending_focus = ui.id().with("meeting artifact focus restore");
    let mut restore = ui.data_mut(|data| {
        data.remove_temp::<Option<egui::Id>>(pending_focus)
            .flatten()
    });
    ui_parts::restore_modal_focus(ui.ctx(), &mut restore);
    if let Some((id, anchor)) = selected {
        ui.data_mut(|data| data.insert_temp(return_focus, anchor));
        workspaces.preview_artifact(id);
    }
    if let Some(preview) = &workspaces.artifact_preview {
        let id = ui.id().with(("meeting text preview", &preview.artifact.id));
        let dialog = ui_parts::dialog(ui.ctx(), id, |ui| {
            ui.set_width((ui.ctx().content_rect().width() - 92.0).clamp(240.0, 600.0));
            ui_parts::section_heading(ui, &preview.artifact.name);
            if preview.shortened {
                ui_parts::supporting_text(ui, "Showing the first 64 KB of this text file.");
            }
            ScrollArea::vertical().max_height(300.0).show(ui, |ui| {
                ui.add(
                    egui::Label::new(preview.text.as_str())
                        .selectable(true)
                        .wrap(),
                );
            });
            let close = ui.button("Close preview");
            ui_parts::focus_ring(ui, &close, 6);
            let initialized = id.with("initial focus");
            if !ui.data(|data| data.get_temp::<bool>(initialized).unwrap_or(false)) {
                close.request_focus();
                ui.data_mut(|data| data.insert_temp(initialized, true));
            }
            close.clicked()
        });
        if dialog.inner || dialog.should_close() {
            workspaces.artifact_preview = None;
            let anchor = ui.data_mut(|data| {
                data.remove::<bool>(id.with("initial focus"));
                data.get_temp::<egui::Id>(return_focus)
            });
            restore = anchor;
        }
    }
    if restore.is_some() {
        ui.data_mut(|data| data.insert_temp(pending_focus, restore));
    }
}

pub fn show(
    ui: &mut Ui,
    page: &'static str,
    workspaces: &Workspaces,
    resources: &ResourceLibrary,
) -> Option<&'static str> {
    let introduction = match page {
        "Automations" => "Recurring workflows and their runs.",
        "Agents" => "Discover reusable agents on this device.",
        "Skills" => "Reusable instructions for agents.",
        "Browser Sessions" => "Browser sessions saved for this workspace.",
        "Data" => "Workspace records and recent activity on this device.",
        "Security" => "Permissions, approvals and recorded events.",
        _ => "",
    };
    let scope = if matches!(page, "Data" | "Security" | "Agents" | "Skills") {
        "This device"
    } else {
        workspaces.active_name().unwrap_or("No workspace selected")
    };
    ui_parts::page_intro(ui, page, introduction, Some(scope));
    sections(ui, page, workspaces, resources)
}

fn sections(
    ui: &mut Ui,
    page: &'static str,
    workspaces: &Workspaces,
    resources: &ResourceLibrary,
) -> Option<&'static str> {
    let sections: &[Section] = match page {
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
            if section == 0
                && let Some(kind) = Kind::for_page(page)
            {
                resources.show(ui, kind);
                None
            } else if page == "Data" && section == 0 {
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
