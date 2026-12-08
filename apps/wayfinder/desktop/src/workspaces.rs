use eframe::egui::{self, Align, Button, Context, Id, Layout, Response, TextEdit, Ui, vec2};

use crate::{
    home::{DashboardItem, DashboardSnapshot, Home},
    theme::palette,
    ui_parts,
    workspace_store::{ActivityEvent, Request, Snapshot, StoreClient},
};

struct Workspace {
    id: String,
    name: String,
    home: Home,
    dashboard: DashboardSnapshot,
}

pub struct Workspaces {
    store: StoreClient,
    initializing: bool,
    pending: bool,
    ready: bool,
    error: Option<String>,
    pub global_activity: Vec<ActivityEvent>,
    pub workspace_activity: Vec<ActivityEvent>,
    entries: Vec<Workspace>,
    active: Option<usize>,
    creating: bool,
    deleting: Option<(String, String)>,
    focus_name: bool,
    dialog_anchor: Option<Id>,
    name: String,
}

impl Workspaces {
    pub fn new(store: StoreClient) -> Self {
        Self {
            store,
            initializing: true,
            pending: false,
            ready: false,
            error: None,
            global_activity: vec![],
            workspace_activity: vec![],
            entries: vec![],
            active: None,
            creating: false,
            deleting: None,
            focus_name: false,
            dialog_anchor: None,
            name: String::new(),
        }
    }

    pub fn status(&self) -> &str {
        if let Some(error) = &self.error {
            error
        } else if self.initializing {
            "Opening the workspace database…"
        } else if self.ready {
            "Local workspace database connected."
        } else {
            "Local workspace database unavailable."
        }
    }

    pub fn ready(&self) -> bool {
        self.ready
    }

    pub fn count(&self) -> usize {
        self.entries.len()
    }

    pub fn poll(&mut self, ctx: &Context) -> bool {
        if !self.initializing && !self.pending {
            return false;
        }
        let Some(reply) = self.store.poll() else {
            return false;
        };
        let switched = self.pending;
        self.initializing = false;
        self.pending = false;
        match reply {
            Ok(snapshot) => {
                self.ready = true;
                self.error = None;
                self.update(snapshot);
                if switched {
                    self.close_dialogs(ctx);
                }
                switched
            }
            Err(error) => {
                self.error = Some(error);
                false
            }
        }
    }

    fn send(&mut self, request: Request) {
        if !self.ready || self.pending {
            return;
        }
        self.error = None;
        match self.store.send(request) {
            Ok(()) => self.pending = true,
            Err(error) => self.error = Some(error.into()),
        }
    }

    fn update(&mut self, snapshot: Snapshot) {
        let mut old: std::collections::HashMap<_, _> = self
            .entries
            .drain(..)
            .map(|row| (row.id, row.home))
            .collect();
        self.active = snapshot.workspaces.iter().position(|row| row.selected);
        self.global_activity = snapshot.global_activity;
        self.workspace_activity = snapshot.workspace_activity;
        self.entries = snapshot
            .workspaces
            .into_iter()
            .map(|row| {
                let home = old.remove(&row.id).unwrap_or_default();
                let dashboard = DashboardSnapshot {
                    workspaces: vec![DashboardItem {
                        title: row.name.clone(),
                        status: "Active workspace".into(),
                        summary: String::new(),
                        details: vec![],
                        progress: None,
                    }],
                    ..DashboardSnapshot::default()
                };
                Workspace {
                    id: row.id,
                    name: row.name,
                    home,
                    dashboard,
                }
            })
            .collect();
        if let Some(workspace) = self.active.and_then(|index| self.entries.get_mut(index)) {
            for task in snapshot.tasks {
                let list = match task.state.as_str() {
                    "running" => &mut workspace.dashboard.running,
                    "needs_attention" => &mut workspace.dashboard.attention,
                    "completed" => &mut workspace.dashboard.completed,
                    _ => continue,
                };
                list.push(DashboardItem {
                    title: task.title,
                    status: task.state.replace('_', " "),
                    summary: task.stage.unwrap_or_default(),
                    details: vec![],
                    progress: None,
                });
            }
            workspace.dashboard.recent_activity = self
                .workspace_activity
                .iter()
                .map(|event| DashboardItem {
                    title: event.summary.clone(),
                    status: event.workspace.clone(),
                    summary: String::new(),
                    details: vec![],
                    progress: None,
                })
                .collect();
        }
    }

    pub fn active_name(&self) -> Option<&str> {
        self.active.map(|index| self.entries[index].name.as_str())
    }

    pub fn active_home(&mut self) -> Option<(&str, &mut Home, &DashboardSnapshot)> {
        let workspace = self.entries.get_mut(self.active?)?;
        Some((&workspace.name, &mut workspace.home, &workspace.dashboard))
    }

    pub fn popup(&mut self, anchor: &Response) {
        let mut chosen = None;
        let mut deleting = None;
        egui::Popup::menu(anchor)
            .align(egui::RectAlign::BOTTOM_END)
            .frame(
                ui_parts::surface(&anchor.ctx)
                    .inner_margin(12)
                    .shadow(palette(&anchor.ctx).shadow),
            )
            .show(|ui| {
                ui.spacing_mut().button_padding = vec2(10.0, 4.0);
                ui.set_width(292.0);
                ui_parts::section_heading(ui, "Workspaces");
                if let Some(name) = self.active_name() {
                    ui_parts::supporting_text(ui, format!("Active: {name}"));
                }
                ui.add_space(5.0);
                if self.initializing || !self.ready {
                    ui_parts::supporting_text(ui, self.status());
                } else if self.entries.is_empty() {
                    ui_parts::supporting_text(ui, "No workspace available");
                } else {
                    egui::ScrollArea::vertical()
                        .max_height(238.0)
                        .show(ui, |ui| {
                            for (index, workspace) in self.entries.iter().enumerate() {
                                ui.horizontal(|ui| {
                                    let name_width = (ui.available_width() - 70.0).max(80.0);
                                    let size = vec2(name_width, ui_parts::CONTROL_HEIGHT);
                                    let active = self.active == Some(index);
                                    let select = ui
                                        .allocate_ui_with_layout(
                                            size,
                                            Layout::left_to_right(Align::Center),
                                            |ui| {
                                                ui.set_width(name_width);
                                                let select = ui.add_enabled(
                                                    !self.pending,
                                                    Button::new((
                                                        &workspace.name,
                                                        egui::Atom::grow(),
                                                    ))
                                                    .selected(active)
                                                    .min_size(size)
                                                    .wrap(),
                                                );
                                                ui_parts::focus_ring(ui, &select, 8);
                                                select
                                            },
                                        )
                                        .inner;
                                    if active {
                                        let mid = select.rect.left_center() + vec2(3.0, 0.0);
                                        ui.painter().line_segment(
                                            [mid - vec2(0.0, 6.0), mid + vec2(0.0, 6.0)],
                                            egui::Stroke::new(1.5_f32, palette(ui.ctx()).accent),
                                        );
                                    }
                                    if select.clicked() {
                                        chosen = Some(workspace.id.clone());
                                        ui.close();
                                    }
                                    let action = format!("Delete workspace {}", workspace.name);
                                    let delete = ui
                                        .add_enabled(!self.pending, ui_parts::action("Delete"))
                                        .on_hover_text(&action);
                                    delete.widget_info(|| {
                                        egui::WidgetInfo::labeled(
                                            egui::WidgetType::Button,
                                            !self.pending,
                                            &action,
                                        )
                                    });
                                    ui_parts::focus_ring(ui, &delete, 8);
                                    if delete.clicked() {
                                        deleting =
                                            Some((workspace.id.clone(), workspace.name.clone()));
                                        ui.close();
                                    }
                                });
                            }
                        });
                }
                if let Some(error) = &self.error
                    && self.ready
                {
                    ui.colored_label(palette(ui.ctx()).attention, error);
                }
                ui.separator();
                ui.add_space(3.0);
                if self.pending {
                    ui_parts::supporting_text(ui, "Saving workspace change…");
                }
                let create = ui.add_enabled(
                    self.ready && !self.pending,
                    ui_parts::primary_action(ui, "Create workspace"),
                );
                ui_parts::focus_ring(ui, &create, 8);
                if create.clicked() {
                    self.creating = true;
                    self.focus_name = true;
                    self.dialog_anchor = Some(anchor.id);
                    self.name.clear();
                    self.error = None;
                    ui.close();
                }
            });
        if let Some(id) = chosen {
            self.send(Request::Select(id));
        }
        if let Some(target) = deleting {
            self.deleting = Some(target);
            self.dialog_anchor = Some(anchor.id);
            self.name.clear();
            self.error = None;
            self.focus_name = true;
        }
    }

    pub fn create_dialog(&mut self, ctx: &Context) {
        if self.deleting.is_some() {
            self.delete_dialog(ctx);
            return;
        }
        if !self.creating {
            ui_parts::restore_modal_focus(ctx, &mut self.dialog_anchor);
            return;
        }
        let result = ui_parts::dialog(ctx, Id::new("new workspace")).show(ctx, |ui| {
            ui.set_width(340.0);
            ui_parts::section_heading(ui, "New workspace");
            ui_parts::supporting_text(
                ui,
                "The new workspace becomes the active workspace on Home.",
            );
            ui.add_space(9.0);
            let label = ui.label("Workspace name");
            let input = ui
                .add_enabled(
                    !self.pending,
                    TextEdit::singleline(&mut self.name)
                        .char_limit(48)
                        .desired_width(f32::INFINITY)
                        .margin(egui::Margin::symmetric(10, 7))
                        .hint_text("e.g. Research"),
                )
                .labelled_by(label.id);
            if self.focus_name {
                input.request_focus();
                self.focus_name = false;
            }
            ui_parts::focus_ring(ui, &input, 6);
            let error = self.name_error();
            if !self.name.trim().is_empty()
                && let Some(error) = error
            {
                ui.colored_label(palette(ctx).attention, error);
            }
            if let Some(error) = &self.error {
                ui.colored_label(palette(ctx).attention, error);
            }
            if self.pending {
                ui_parts::supporting_text(ui, "Creating workspace…");
            }
            ui.add_space(ui_parts::SECTION_GAP);
            let (cancel, create) = ui
                .horizontal(|ui: &mut Ui| {
                    let cancel = ui.add_enabled(!self.pending, ui_parts::action("Cancel"));
                    let create = ui.add_enabled(
                        !self.pending && error.is_none(),
                        ui_parts::primary_action(ui, "Create workspace"),
                    );
                    ui_parts::focus_ring(ui, &cancel, 8);
                    ui_parts::focus_ring(ui, &create, 8);
                    (cancel.clicked(), create.clicked())
                })
                .inner;
            let enter = input.lost_focus() && ui.input(|input| input.key_pressed(egui::Key::Enter));
            (
                cancel,
                create || (enter && !self.pending && error.is_none()),
            )
        });
        let (cancel, create) = result.inner;
        if create {
            self.send(Request::Create(self.name.trim().to_owned()));
            ctx.request_repaint();
        } else if !self.pending && (cancel || result.should_close()) {
            self.close_dialogs(ctx);
        }
    }

    fn delete_dialog(&mut self, ctx: &Context) {
        let Some((id, name)) = self.deleting.clone() else {
            return;
        };
        let must_switch = self.entries.len() > 1
            && self
                .active
                .is_some_and(|index| self.entries[index].id == id);
        let result = ui_parts::dialog(ctx, Id::new("delete workspace")).show(ctx, |ui| {
            ui.set_width(340.0);
            ui_parts::section_heading(ui, "Delete workspace");
            ui.label(format!(
                "Permanently delete {name} and its activity history?"
            ));
            ui.add_space(8.0);
            if must_switch {
                ui.colored_label(
                    palette(ctx).attention,
                    "Switch to another workspace before deleting the current one.",
                );
            } else {
                let label = ui.label("Type the workspace name to confirm.");
                let input = ui
                    .add_enabled(
                        !self.pending,
                        TextEdit::singleline(&mut self.name)
                            .char_limit(48)
                            .margin(egui::Margin::symmetric(10, 7))
                            .desired_width(f32::INFINITY),
                    )
                    .labelled_by(label.id);
                if self.focus_name {
                    input.request_focus();
                    self.focus_name = false;
                }
                ui_parts::focus_ring(ui, &input, 6);
            }
            if let Some(error) = &self.error {
                ui.colored_label(palette(ctx).attention, error);
            }
            if self.pending {
                ui_parts::supporting_text(ui, "Deleting workspace…");
            }
            ui.add_space(ui_parts::SECTION_GAP);
            ui.horizontal(|ui| {
                let cancel = ui.add_enabled(!self.pending, ui_parts::action("Cancel"));
                if self.focus_name {
                    cancel.request_focus();
                    self.focus_name = false;
                }
                ui_parts::focus_ring(ui, &cancel, 8);
                let delete = ui.add_enabled(
                    !must_switch && !self.pending && self.name == name,
                    Button::new(
                        egui::RichText::new("Delete permanently").color(palette(ctx).attention),
                    )
                    .min_size(vec2(0.0, ui_parts::CONTROL_HEIGHT)),
                );
                ui_parts::focus_ring(ui, &delete, 8);
                (cancel.clicked(), delete.clicked())
            })
            .inner
        });
        let (cancel, delete) = result.inner;
        if delete {
            self.send(Request::Delete {
                id,
                confirmation: self.name.clone(),
            });
        } else if !self.pending && (cancel || result.should_close()) {
            self.close_dialogs(ctx);
        }
    }

    fn close_dialogs(&mut self, ctx: &Context) {
        self.creating = false;
        self.deleting = None;
        self.error = None;
        self.focus_name = false;
        ctx.request_repaint();
    }

    fn name_error(&self) -> Option<&'static str> {
        let name = self.name.trim();
        if name.is_empty() || name.chars().count() > 48 || name.chars().any(char::is_control) {
            Some("Enter a name between 1 and 48 characters.")
        } else if self
            .entries
            .iter()
            .any(|entry| entry.name.to_lowercase() == name.to_lowercase())
        {
            Some("A workspace with this name already exists.")
        } else {
            None
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keyboard_cancel_returns_to_workspace_trigger() {
        let ctx = Context::default();
        crate::configure_ui(&ctx);
        let mut workspaces = Workspaces::new(StoreClient::in_memory());
        workspaces.poll(&ctx);
        let opener = Id::new("test workspace trigger");
        workspaces.dialog_anchor = Some(opener);
        workspaces.creating = true;
        workspaces.focus_name = true;
        let mut render = |ctx: &Context| {
            egui::CentralPanel::default().show(ctx, |ui| {
                let (_, rect) = ui.allocate_space(vec2(95.0, 30.0));
                ui.interact(rect, opener, egui::Sense::click());
            });
            workspaces.create_dialog(ctx);
        };
        let _ = ctx.run(egui::RawInput::default(), &mut render);
        assert_ne!(ctx.memory(|state| state.focused()), Some(opener));
        let _ = ctx.run(
            egui::RawInput {
                events: vec![egui::Event::Key {
                    key: egui::Key::Escape,
                    physical_key: None,
                    pressed: true,
                    repeat: false,
                    modifiers: egui::Modifiers::NONE,
                }],
                ..Default::default()
            },
            &mut render,
        );
        let _ = ctx.run(egui::RawInput::default(), &mut render);
        let _ = ctx.run(egui::RawInput::default(), &mut render);
        assert!(!workspaces.creating);
        assert_eq!(ctx.memory(|state| state.focused()), Some(opener));
    }
}
