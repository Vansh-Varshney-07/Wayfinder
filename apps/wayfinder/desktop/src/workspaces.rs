use std::{
    path::PathBuf,
    time::{Duration, Instant},
};

use eframe::egui::{self, Align, Button, Context, Id, Layout, Response, TextEdit, Ui, vec2};

use crate::{
    home::{DashboardItem, DashboardSnapshot, Home},
    icons::{self, Icon},
    meeting_artifacts::{Artifact, Preview},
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
    pub library: Vec<crate::library::Item>,
    pub organisation: Vec<crate::workspace_organisation::Workspace>,
    pub management: Option<crate::workspace_store::ManagementReply>,
    pub browser: crate::organisation_ui::Browser,
    store: StoreClient,
    initializing: bool,
    pending: bool,
    selecting: bool,
    refreshing: bool,
    next_refresh: Instant,
    ready: bool,
    error: Option<String>,
    pub global_activity: Vec<ActivityEvent>,
    pub workspace_activity: Vec<ActivityEvent>,
    pub artifacts: Vec<Artifact>,
    pub artifact_preview: Option<Preview>,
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
            library: vec![],
            organisation: vec![],
            management: None,
            browser: crate::organisation_ui::Browser::new(),
            store,
            initializing: true,
            pending: false,
            selecting: false,
            refreshing: false,
            next_refresh: Instant::now() + Duration::from_secs(2),
            ready: false,
            error: None,
            global_activity: vec![],
            workspace_activity: vec![],
            artifacts: vec![],
            artifact_preview: None,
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
        if !self.initializing && !self.pending && !self.refreshing {
            return false;
        }
        let Some(reply) = self.store.poll() else {
            return false;
        };
        // Refresh is only queued when no write is pending. A subsequent click can
        // queue its write without stealing this read's place in the reply stream.
        if std::mem::take(&mut self.refreshing) {
            if let Ok(snapshot) = reply {
                self.update(snapshot);
            }
            return false;
        }
        let selected = std::mem::take(&mut self.selecting);
        let completed = self.pending;
        self.initializing = false;
        self.pending = false;
        match reply {
            Ok(snapshot) => {
                self.ready = true;
                self.error = None;
                self.update(snapshot);
                if completed && (self.creating || self.deleting.is_some()) {
                    self.close_dialogs(ctx);
                }
                selected
            }
            Err(error) => {
                self.error = Some(error);
                false
            }
        }
    }

    pub fn refresh_dashboard(&mut self, ctx: &Context) {
        if !self.ready || self.active.is_none() || self.refreshing || self.pending {
            return;
        }
        let remaining = self.next_refresh.saturating_duration_since(Instant::now());
        if !remaining.is_zero() {
            ctx.request_repaint_after(remaining);
            return;
        }
        self.next_refresh = Instant::now() + Duration::from_secs(2);
        self.refreshing = self.store.send(Request::Refresh).is_ok();
        ctx.request_repaint_after(Duration::from_secs(2));
    }

    pub(crate) fn send(&mut self, request: Request) {
        if !self.ready || self.pending {
            return;
        }
        self.error = None;
        let selecting = matches!(&request, Request::Select(_) | Request::Create(_));
        match self.store.send(request) {
            Ok(()) => {
                self.pending = true;
                self.selecting = selecting;
            }
            Err(error) => self.error = Some(error.into()),
        }
    }

    fn update(&mut self, snapshot: Snapshot) {
        self.library = snapshot.library;
        self.organisation = snapshot.organisation;
        if snapshot.management.is_some() {
            self.management = snapshot.management;
        }
        let old_scope = self.active.map(|index| self.entries[index].id.clone());
        let mut old: std::collections::HashMap<_, _> = self
            .entries
            .drain(..)
            .map(|row| (row.id, row.home))
            .collect();
        self.active = snapshot.workspaces.iter().position(|row| row.selected);
        let new_scope = self
            .active
            .map(|index| snapshot.workspaces[index].id.as_str());
        if old_scope.as_deref() != new_scope {
            self.artifact_preview = None;
        }
        self.artifacts = snapshot.artifacts;
        if snapshot.artifact_preview.is_some() {
            self.artifact_preview = snapshot.artifact_preview;
        }
        self.global_activity = snapshot.global_activity;
        self.workspace_activity = snapshot.workspace_activity;
        self.entries = snapshot
            .workspaces
            .into_iter()
            .map(|row| {
                let mut home = old.remove(&row.id).unwrap_or_default();
                home.set_workspace(&row.id);
                let dashboard = DashboardSnapshot {
                    workspaces: vec![DashboardItem {
                        task_id: None,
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
                let state = task.state.replace('_', " ");
                let status = match task.recorded {
                    Some(date) => format!("{state} · {date}"),
                    None => state,
                };
                list.push(DashboardItem {
                    task_id: Some(task.id),
                    title: task.title,
                    status,
                    summary: task.stage.unwrap_or_default(),
                    details: vec![],
                    progress: None,
                });
            }
        }
    }

    pub fn active_name(&self) -> Option<&str> {
        self.active.map(|index| self.entries[index].name.as_str())
    }

    pub fn active_id(&self) -> Option<&str> {
        self.active.map(|index| self.entries[index].id.as_str())
    }

    pub fn artifact_actions_available(&self) -> bool {
        self.ready && self.active.is_some() && !self.pending
    }

    pub fn artifact_error(&self) -> Option<&str> {
        self.error.as_deref()
    }

    #[allow(
        dead_code,
        reason = "Retained for the legacy desktop checkpoint and its tests"
    )]
    pub fn import_artifact(&mut self, source: PathBuf) {
        if let Some(index) = self.active {
            self.send(Request::ImportMeetingArtifact {
                workspace: self.entries[index].id.clone(),
                source,
            });
        }
    }

    #[allow(
        dead_code,
        reason = "Retained for the legacy desktop checkpoint and its tests"
    )]
    pub fn preview_artifact(&mut self, id: String) {
        if let Some(index) = self.active {
            self.send(Request::PreviewMeetingArtifact {
                workspace: self.entries[index].id.clone(),
                id,
            });
        }
    }

    pub fn active_home(&mut self) -> Option<(&str, &mut Home, &DashboardSnapshot)> {
        let workspace = self.entries.get_mut(self.active?)?;
        Some((&workspace.name, &mut workspace.home, &workspace.dashboard))
    }

    pub fn active_dashboard(&self) -> Option<&DashboardSnapshot> {
        Some(&self.entries.get(self.active?)?.dashboard)
    }

    pub fn names(&self) -> impl Iterator<Item = (&str, &str)> {
        self.entries
            .iter()
            .map(|workspace| (workspace.id.as_str(), workspace.name.as_str()))
    }

    #[allow(
        dead_code,
        reason = "Retained for the legacy desktop checkpoint and its tests"
    )]
    pub fn show_page(&mut self, ui: &mut Ui, selected: &mut Option<String>) -> bool {
        let mut create = false;
        ui.horizontal_wrapped(|ui| {
            ui_parts::page_heading(ui, "Workspaces", "Manage the scope of your work.");
            let add = ui.add_enabled(
                self.ready && !self.pending,
                ui_parts::primary_action(ui, "New workspace"),
            );
            ui_parts::focus_ring(ui, &add, 8);
            create = add.clicked();
        });
        if !self.ready || self.pending {
            ui_parts::status_line(ui, self.status());
            return create;
        }
        let mut activate = None;
        egui::ScrollArea::vertical()
            .id_salt("workspace page")
            .show(ui, |ui| {
                for workspace in &self.entries {
                    let active = self.active_id() == Some(workspace.id.as_str());
                    ui_parts::panel(ui, |ui| {
                        let row = ui.selectable_label(
                            selected.as_deref() == Some(workspace.id.as_str()),
                            &workspace.name,
                        );
                        ui_parts::focus_ring(ui, &row, 8);
                        if row.clicked() {
                            *selected = Some(workspace.id.clone());
                        }
                        if active {
                            ui_parts::supporting_text(ui, "Active workspace");
                        }
                        if selected.as_deref() == Some(workspace.id.as_str()) {
                            let open =
                                ui.add_enabled(!active, ui_parts::action("Activate workspace"));
                            if open.clicked() {
                                activate = Some(workspace.id.clone());
                            }
                            let delete = ui.add(ui_parts::action("Delete workspace"));
                            if delete.clicked() {
                                self.deleting =
                                    Some((workspace.id.clone(), workspace.name.clone()));
                                self.dialog_anchor = Some(delete.id);
                                self.name.clear();
                                self.error = None;
                                self.focus_name = true;
                            }
                        }
                    });
                    ui.add_space(7.0);
                }
                if self.entries.is_empty() {
                    ui_parts::supporting_text(ui, "Create a workspace to get started.");
                }
            });
        if let Some(id) = activate {
            self.send(Request::Select(id));
        }
        if let Some(error) = &self.error {
            ui_parts::status_line(ui, error);
        }
        create
    }

    pub fn begin_new_page(&mut self) {
        self.name.clear();
        self.error = None;
        self.focus_name = true;
    }

    pub fn show_new_page(&mut self, ui: &mut Ui) -> bool {
        ui_parts::page_heading(
            ui,
            "New workspace",
            "The new workspace becomes active after it is created.",
        );
        ui_parts::panel(ui, |ui| {
            let label = ui.label("Workspace name");
            let input = ui
                .add_enabled(
                    self.ready && !self.pending,
                    TextEdit::singleline(&mut self.name).char_limit(48),
                )
                .labelled_by(label.id);
            ui_parts::focus_ring(ui, &input, 8);
            if std::mem::take(&mut self.focus_name) {
                input.request_focus();
            }
            let valid = self.ready && !self.pending && self.name_error().is_none();
            let enter = input.lost_focus() && ui.input(|input| input.key_pressed(egui::Key::Enter));
            let mut cancel = false;
            ui.horizontal_wrapped(|ui| {
                let submit =
                    ui.add_enabled(valid, ui_parts::primary_action(ui, "Create workspace"));
                if valid && (submit.clicked() || enter) {
                    self.send(Request::Create(self.name.clone()));
                }
                cancel = ui
                    .add_enabled(!self.pending, ui_parts::action("Cancel"))
                    .clicked();
            });
            if let Some(error) = &self.error {
                ui_parts::status_line(ui, error);
            } else if self.pending || !self.ready {
                ui_parts::status_line(ui, self.status());
            }
            cancel
        })
        .inner
    }

    #[allow(
        dead_code,
        reason = "Retained for the legacy desktop checkpoint and its tests"
    )]
    pub fn popup(&mut self, anchor: &Response) {
        let mut chosen = None;
        let mut deleting = None;
        let id = egui::Popup::default_response_id(anchor);
        let was_open = egui::Popup::is_id_open(&anchor.ctx, id);
        let escape = anchor
            .ctx
            .input(|input| input.key_pressed(egui::Key::Escape));
        let popup = egui::Popup::menu(anchor)
            .align(egui::RectAlign::BOTTOM_END)
            .gap(6.0)
            .frame(
                ui_parts::surface(&anchor.ctx)
                    .inner_margin(12)
                    .shadow(palette(&anchor.ctx).shadow),
            )
            .show(|ui| {
                ui.spacing_mut().button_padding = vec2(10.0, 4.0);
                ui.set_width(292.0);
                ui_parts::section_heading(ui, "Workspaces");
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
                                    let p = palette(ui.ctx());
                                    let name_width = (ui.available_width() - 44.0).max(80.0);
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
                                                        icons::image(
                                                            ui.ctx(),
                                                            Icon::Folder,
                                                            17.0,
                                                            p.muted,
                                                        ),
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
                                        icons::paint(
                                            ui.painter(),
                                            Icon::Check,
                                            select.rect.right_center() - vec2(10.0, 0.0),
                                            15.0,
                                            p.accent_ink,
                                        );
                                    }
                                    if !was_open
                                        && self.active.unwrap_or(0) == index
                                        && select.enabled()
                                    {
                                        select.request_focus();
                                    }
                                    if select.clicked() {
                                        chosen = Some(workspace.id.clone());
                                        ui.close();
                                    }
                                    let action = format!("Delete workspace {}", workspace.name);
                                    let (_, rect) = ui.allocate_space(vec2(32.0, 32.0));
                                    let delete = ui
                                        .add_enabled_ui(!self.pending, |ui| {
                                            ui.interact(
                                                rect,
                                                anchor.id.with(("delete", index)),
                                                egui::Sense::click(),
                                            )
                                        })
                                        .inner
                                        .on_hover_text(&action);
                                    if delete.hovered() {
                                        ui.painter().rect_filled(rect, 7, p.hover);
                                    }
                                    icons::paint(
                                        ui.painter(),
                                        Icon::Trash,
                                        rect.center(),
                                        17.0,
                                        if delete.hovered() {
                                            p.attention
                                        } else {
                                            p.muted
                                        },
                                    );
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
                    ui_parts::icon_action(ui, "Create workspace", Icon::Plus, true),
                );
                ui_parts::focus_ring(ui, &create, 8);
                if !was_open && self.entries.is_empty() && create.enabled() {
                    create.request_focus();
                }
                if create.clicked() {
                    self.creating = true;
                    self.focus_name = true;
                    self.dialog_anchor = Some(anchor.id);
                    self.name.clear();
                    self.error = None;
                    ui.close();
                }
            });
        let above = popup
            .as_ref()
            .is_some_and(|menu| menu.response.rect.bottom() <= anchor.rect.top());
        ui_parts::animate_popup(
            anchor,
            popup.as_ref().map(|menu| &menu.response),
            vec2(0.0, if above { 4.0 } else { -4.0 }),
        );
        if was_open && escape && !egui::Popup::is_id_open(&anchor.ctx, id) {
            anchor.request_focus();
        }
        if let Some(id) = chosen {
            self.send(Request::Select(id));
            anchor.request_focus();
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
        let result = ui_parts::dialog(ctx, Id::new("new workspace"), |ui| {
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
        let result = ui_parts::dialog(ctx, Id::new("delete workspace"), |ui| {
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
    fn importing_and_previewing_artifacts_do_not_change_the_route() -> std::io::Result<()> {
        let ctx = Context::default();
        let root =
            std::env::temp_dir().join(format!("wayfinder-artifact-route-{}", std::process::id()));
        std::fs::create_dir(&root)?;
        let verify = || -> std::io::Result<()> {
            let mut workspaces =
                Workspaces::new(StoreClient::in_memory_with_artifacts(Some(root.clone())));
            assert!(!workspaces.poll(&ctx));
            workspaces.send(Request::Create("Research".into()));
            assert!(workspaces.poll(&ctx));
            let source = root.join("demo.txt");
            std::fs::write(&source, "A synthetic meeting note")?;
            workspaces.import_artifact(source);
            assert!(!workspaces.poll(&ctx));
            assert_eq!(workspaces.artifacts.len(), 1);
            workspaces.preview_artifact(workspaces.artifacts[0].id.clone());
            assert!(!workspaces.poll(&ctx));
            assert_eq!(
                workspaces
                    .artifact_preview
                    .as_ref()
                    .map(|preview| preview.text.as_str()),
                Some("A synthetic meeting note")
            );
            Ok(())
        };
        let result = verify();
        std::fs::remove_dir_all(root)?;
        result
    }

    #[test]
    fn background_refresh_does_not_consume_a_workspace_change_or_clear_home_state() {
        let ctx = Context::default();
        let mut workspaces = Workspaces::new(StoreClient::in_memory());
        workspaces.poll(&ctx);
        workspaces.send(Request::Create("Research".into()));
        assert!(workspaces.poll(&ctx));
        workspaces.next_refresh = Instant::now();
        workspaces.refresh_dashboard(&ctx);
        assert!(workspaces.refreshing);
        workspaces.send(Request::Create("Design".into()));
        assert!(!workspaces.poll(&ctx));
        assert!(workspaces.pending);
        assert_eq!(workspaces.active_name(), Some("Research"));
        assert!(workspaces.poll(&ctx));
        assert_eq!(workspaces.active_name(), Some("Design"));
    }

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
