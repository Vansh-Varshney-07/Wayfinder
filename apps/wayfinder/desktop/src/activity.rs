use eframe::egui::{self, Frame, RichText, ScrollArea, Stroke, TextEdit, Ui};

use crate::{bold, theme::palette, workspaces::Workspaces};

#[derive(Default)]
pub struct Activity {
    workspace_only: bool,
    table: bool,
    query: String,
    kind: Option<String>,
}

fn kind_label(kind: &str) -> String {
    match kind {
        "workspace_created" => "Workspace created".into(),
        "workspace_selected" => "Workspace selected".into(),
        _ => kind.replace('_', " "),
    }
}

impl Activity {
    pub fn show(&mut self, ui: &mut Ui, workspaces: &Workspaces) {
        let theme = palette(ui.ctx());
        ui.heading(RichText::new("Activity").font(bold(28.0)));
        ui.add_space(8.0);
        ui.horizontal_wrapped(|ui| {
            ui.selectable_value(&mut self.workspace_only, false, "Global Activity");
            ui.selectable_value(&mut self.workspace_only, true, "Workspace Activity");
            ui.separator();
            ui.selectable_value(&mut self.table, false, "Timeline");
            ui.selectable_value(&mut self.table, true, "Table");
        });
        if self.workspace_only {
            let Some(name) = workspaces.active_name() else {
                ui.label(
                    RichText::new("Select a workspace to view its activity.").color(theme.muted),
                );
                return;
            };
            ui.label(RichText::new(name).color(theme.accent_ink));
        }
        if !workspaces.ready() {
            ui.label(RichText::new(workspaces.status()).color(theme.muted));
            return;
        }
        ui.add_space(8.0);
        let events = if self.workspace_only {
            &workspaces.workspace_activity
        } else {
            &workspaces.global_activity
        };
        let kinds: std::collections::BTreeSet<_> = events.iter().map(|event| &event.kind).collect();
        if self
            .kind
            .as_ref()
            .is_some_and(|kind| !kinds.contains(&kind))
        {
            self.kind = None;
        }
        ui.horizontal_wrapped(|ui| {
            ui.add(
                TextEdit::singleline(&mut self.query)
                    .hint_text("Search activity")
                    .desired_width(250.0),
            );
            egui::ComboBox::from_id_salt("activity event type")
                .selected_text(
                    self.kind
                        .as_deref()
                        .map_or_else(|| "All event types".into(), kind_label),
                )
                .show_ui(ui, |ui| {
                    ui.selectable_value(&mut self.kind, None, "All event types");
                    for kind in kinds {
                        ui.selectable_value(&mut self.kind, Some(kind.clone()), kind_label(kind));
                    }
                });
            if (!self.query.is_empty() || self.kind.is_some())
                && ui.button("Clear filters").clicked()
            {
                self.query.clear();
                self.kind = None;
            }
        });
        let search = self.query.trim().to_lowercase();
        let visible = events
            .iter()
            .filter(|event| self.kind.as_ref().is_none_or(|kind| kind == &event.kind))
            .filter(|event| {
                search.is_empty()
                    || [
                        &event.workspace,
                        &event.summary,
                        &event.when,
                        &kind_label(&event.kind),
                    ]
                    .iter()
                    .any(|field| field.to_lowercase().contains(&search))
            })
            .collect::<Vec<_>>();
        ui.add_space(8.0);
        if visible.is_empty() {
            ui.label(
                RichText::new(if events.is_empty() {
                    "No activity recorded."
                } else {
                    "No matching activity."
                })
                .color(theme.muted),
            );
            return;
        }
        let scroll = if self.table {
            ScrollArea::both()
        } else {
            ScrollArea::vertical()
        };
        scroll
            .id_salt(("activity records", self.workspace_only, self.table))
            .show(ui, |ui| {
                if self.table {
                    egui::Grid::new("activity table")
                        .striped(true)
                        .min_col_width(100.0)
                        .show(ui, |ui| {
                            for heading in ["Time", "Workspace", "Activity", "Event type"] {
                                ui.label(RichText::new(heading).font(bold(13.0)));
                            }
                            ui.end_row();
                            for event in visible {
                                ui.label(&event.when);
                                ui.label(&event.workspace);
                                ui.label(&event.summary);
                                ui.label(kind_label(&event.kind));
                                ui.end_row();
                            }
                        });
                } else {
                    for event in visible {
                        Frame::new()
                            .fill(theme.surface)
                            .stroke(Stroke::new(1.0_f32, theme.border))
                            .corner_radius(9)
                            .inner_margin(9)
                            .show(ui, |ui| {
                                ui.set_min_width(ui.available_width());
                                egui::CollapsingHeader::new(
                                    RichText::new(&event.summary).font(bold(14.0)),
                                )
                                .id_salt(&event.id)
                                .show(ui, |ui| {
                                    ui.label(format!("Workspace · {}", event.workspace));
                                    ui.label(format!("Recorded · {}", event.when));
                                    ui.label(format!("Event type · {}", kind_label(&event.kind)));
                                });
                                ui.label(
                                    RichText::new(format!(
                                        "{}  ·  {}",
                                        event.workspace, event.when
                                    ))
                                    .color(theme.muted),
                                );
                            });
                        ui.add_space(5.0);
                    }
                }
            });
    }
}
