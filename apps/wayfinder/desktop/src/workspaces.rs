use eframe::egui::{self, Button, Context, Id, Response, TextEdit, Ui};

use crate::{
    home::{DashboardItem, DashboardSnapshot, Home},
    theme::palette,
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

    pub fn poll(&mut self) -> bool {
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
                    self.creating = false;
                    self.deleting = None;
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
            .show(|ui| {
                ui.set_width(220.0);
                if self.initializing || !self.ready {
                    ui.label(self.status());
                } else if self.entries.is_empty() {
                    ui.label("No workspace available");
                } else {
                    egui::ScrollArea::vertical()
                        .max_height(215.0)
                        .show(ui, |ui| {
                            for (index, workspace) in self.entries.iter().enumerate() {
                                ui.horizontal_wrapped(|ui| {
                                    if ui
                                        .add_enabled(
                                            !self.pending,
                                            Button::new(&workspace.name)
                                                .selected(self.active == Some(index))
                                                .wrap(),
                                        )
                                        .clicked()
                                    {
                                        chosen = Some(workspace.id.clone());
                                        ui.close();
                                    }
                                    if ui
                                        .add_enabled(!self.pending, Button::new("Delete"))
                                        .on_hover_text(format!(
                                            "Delete workspace {}",
                                            workspace.name
                                        ))
                                        .clicked()
                                    {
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
                    ui.label(error);
                }
                ui.separator();
                if ui
                    .add_enabled(self.ready && !self.pending, Button::new("Create a new +"))
                    .clicked()
                {
                    self.creating = true;
                    self.focus_name = true;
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
            return;
        }
        let result = egui::Modal::new(Id::new("new workspace")).show(ctx, |ui| {
            ui.set_width(300.0);
            ui.heading("New workspace");
            let label = ui.label("Workspace name");
            let input = ui
                .add(
                    TextEdit::singleline(&mut self.name)
                        .char_limit(48)
                        .desired_width(f32::INFINITY)
                        .hint_text("e.g. Research"),
                )
                .labelled_by(label.id);
            if self.focus_name {
                input.request_focus();
                self.focus_name = false;
            }
            let error = self.name_error();
            if !self.name.trim().is_empty()
                && let Some(error) = error
            {
                ui.colored_label(palette(ctx).attention, error);
            }
            if let Some(error) = &self.error {
                ui.colored_label(palette(ctx).attention, error);
            }
            ui.add_space(8.0);
            let (cancel, create) = ui
                .horizontal(|ui: &mut Ui| {
                    (
                        ui.add_enabled(!self.pending, Button::new("Cancel"))
                            .clicked(),
                        ui.add_enabled(
                            !self.pending && error.is_none(),
                            Button::new("Create workspace"),
                        )
                        .clicked(),
                    )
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
            self.creating = false;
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
        let result = egui::Modal::new(Id::new("delete workspace")).show(ctx, |ui| {
            ui.set_width(320.0);
            ui.heading("Delete workspace");
            ui.label(format!(
                "Permanently delete {name} and its activity history?"
            ));
            if must_switch {
                ui.label("Switch to another workspace before deleting the current one.");
            } else {
                let label = ui.label("Type the workspace name to confirm.");
                let input = ui
                    .add_enabled(
                        !self.pending,
                        TextEdit::singleline(&mut self.name).char_limit(48),
                    )
                    .labelled_by(label.id);
                if self.focus_name {
                    input.request_focus();
                    self.focus_name = false;
                }
            }
            if let Some(error) = &self.error {
                ui.colored_label(palette(ctx).attention, error);
            }
            ui.horizontal(|ui| {
                let cancel = ui
                    .add_enabled(!self.pending, Button::new("Cancel"))
                    .clicked();
                let delete = ui
                    .add_enabled(
                        !must_switch && !self.pending && self.name == name,
                        Button::new(
                            egui::RichText::new("Delete permanently").color(palette(ctx).attention),
                        ),
                    )
                    .clicked();
                (cancel, delete)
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
            self.deleting = None;
            self.error = None;
        }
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
