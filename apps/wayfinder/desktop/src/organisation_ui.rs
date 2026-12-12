//! Native checkpoint controls for the same workspace and Library commands used by Tauri.
use crate::{
    library::{self, Command as L},
    ui_parts,
    workspace_organisation::{self, Command as W},
    workspace_store::{ManagementReply, Request},
    workspaces::Workspaces,
};
use eframe::egui::{self, TextEdit, Ui};
use std::time::{Duration, Instant};

#[derive(Default)]
pub struct Browser {
    pub listing: library::Listing,
    pub document: Option<library::Document>,
    pub detail: Option<workspace_organisation::Detail>,
    versions: Vec<library::Version>,
    query: library::Query,
    scope: Option<String>,
    active_scope: Option<String>,
    loaded: bool,
    search: String,
    workspace_view: usize,
    collection_name: String,
    document_name: String,
    text: String,
    editing: bool,
    dirty: bool,
    base_revision: i64,
    save_after: Option<Instant>,
    status: String,
    session: String,
    replacement: String,
    destination: String,
    moving: bool,
    confirm: bool,
}

impl Browser {
    pub fn has_draft(&self) -> bool {
        self.dirty
    }
    pub fn pump(&mut self, ctx: &egui::Context, workspaces: &mut Workspaces) {
        self.receive(workspaces);
        if self.dirty && ctx.input(|i| i.viewport().close_requested()) {
            ctx.send_viewport_cmd(egui::ViewportCommand::CancelClose);
            self.status = "Save or discard your Library draft before closing.".into();
        }
        if self.dirty
            && self.save_after.is_some_and(|at| Instant::now() >= at)
            && workspaces.artifact_actions_available()
            && self
                .document
                .as_ref()
                .is_some_and(|d| Some(d.item.workspace.as_str()) == workspaces.active_id())
        {
            self.save(workspaces);
        }
        if self.save_after.is_some() {
            ctx.request_repaint_after(Duration::from_millis(100));
        }
    }
    pub fn new() -> Self {
        Self {
            workspace_view: 2,
            ..Default::default()
        }
    }
    fn receive(&mut self, workspaces: &mut Workspaces) {
        if let Some(reply) = workspaces.management.take() {
            match reply {
                ManagementReply::Library(reply) => {
                    if let Some(listing) = reply.listing {
                        self.listing = listing;
                    }
                    if let Some(document) = reply.document {
                        self.active_scope = workspaces.active_id().map(str::to_owned);
                        let same = self
                            .document
                            .as_ref()
                            .is_some_and(|d| d.item.id == document.item.id);
                        if !same
                            || !self.dirty
                            || self.text == document.text
                                && self.document_name == document.item.name
                        {
                            self.text = document.text.clone();
                            self.document_name = document.item.name.clone();
                            self.dirty = false;
                            self.status = "Saved".into();
                        }
                        if let Some(warning) = &document.warning {
                            self.status = warning.clone();
                        }
                        self.document = Some(document);
                        self.base_revision = self.document.as_ref().map_or(0, |d| d.item.revision);
                        if let Some(draft) = reply.draft {
                            self.text = draft.text;
                            self.document_name = draft.name;
                            self.base_revision = draft.revision;
                            self.dirty = true;
                            self.editing = true;
                            self.save_after = None;
                            self.status = "Recovered draft · review and choose Save now".into();
                        }
                    }
                    if !reply.versions.is_empty() {
                        self.versions = reply.versions;
                    }
                    if let Some(message) = reply.message {
                        self.status = message;
                    }
                }
                ManagementReply::Workspace(reply) => {
                    if reply.detail.is_some() {
                        self.detail = reply.detail;
                    }
                }
            }
        }
    }
    fn request(&mut self, workspaces: &mut Workspaces, command: L) {
        workspaces.send(Request::Library(command));
    }
    fn reload(&mut self, workspaces: &mut Workspaces) {
        self.query.workspace = self.scope.clone();
        self.request(
            workspaces,
            L::List {
                query: self.query.clone(),
            },
        );
    }
    fn save(&mut self, workspaces: &mut Workspaces) {
        if let Some(doc) = &self.document {
            self.request(
                workspaces,
                L::Save {
                    workspace: doc.item.workspace.clone(),
                    id: doc.item.id.clone(),
                    revision: self.base_revision,
                    name: self.document_name.clone(),
                    text: self.text.clone(),
                    session: self.session.clone(),
                },
            );
            self.save_after = None;
            self.status = "Saving…".into();
        }
    }
    pub fn library(
        &mut self,
        ui: &mut Ui,
        frame: Option<&eframe::Frame>,
        workspaces: &mut Workspaces,
    ) {
        self.receive(workspaces);
        if !self.dirty && ui.input_mut(|i| i.consume_key(egui::Modifiers::NONE, egui::Key::Escape))
        {
            self.document = None;
            self.versions.clear();
            self.loaded = false;
        }
        if self.active_scope.as_deref() != workspaces.active_id() && !self.dirty {
            self.active_scope = workspaces.active_id().map(str::to_owned);
            self.scope = workspaces.active_id().map(str::to_owned);
            self.loaded = false;
            self.document = None;
            self.query = Default::default();
        }
        if self.session.is_empty() {
            self.session = format!("native-{}", std::process::id());
        }
        if !self.loaded && workspaces.artifact_actions_available() {
            self.reload(workspaces);
            self.loaded = true;
        }
        ui_parts::page_intro(
            ui,
            "Library",
            "Documents, collections and revisions.",
            workspaces.active_name(),
        );
        let enabled = workspaces.artifact_actions_available();
        let can_write =
            enabled && self.scope.is_some() && self.scope.as_deref() == workspaces.active_id();
        if let Some(error) = workspaces.artifact_error() {
            ui.colored_label(ui.visuals().error_fg_color, error);
            if self.dirty {
                self.status = "Save failed · your draft is kept in this window".into();
                self.save_after = None;
            }
        }
        if let Some(doc) = self.document.clone() {
            if let Some(warning) = &doc.warning {
                ui.colored_label(ui.visuals().error_fg_color, warning);
            }
            let writable = workspaces.active_id() == Some(doc.item.workspace.as_str())
                && doc.item.trashed.is_none();
            ui.horizontal_wrapped(|ui| {
                if self.dirty
                    && ui
                        .add_enabled(enabled, ui_parts::action("Save draft as new copy"))
                        .clicked()
                    && let Some(destination) = workspaces.active_id().map(str::to_owned)
                {
                    self.request(
                        workspaces,
                        L::RecoverCopy {
                            source_workspace: doc.item.workspace.clone(),
                            id: doc.item.id.clone(),
                            destination,
                            name: format!(
                                "{} (recovered copy)",
                                self.document_name.chars().take(100).collect::<String>()
                            ),
                            text: self.text.clone(),
                        },
                    );
                }
                if ui
                    .add_enabled(!self.dirty, ui_parts::action("Back to Library"))
                    .clicked()
                {
                    self.document = None;
                    self.versions.clear();
                    self.reload(workspaces);
                }
                if ui
                    .add_enabled(
                        enabled && writable,
                        ui_parts::action(if self.editing { "Preview" } else { "Edit" }),
                    )
                    .clicked()
                {
                    self.editing = !self.editing;
                }
                if ui
                    .add_enabled(
                        enabled && writable && self.dirty,
                        ui_parts::action("Save now"),
                    )
                    .clicked()
                {
                    self.save(workspaces);
                }
                if self.dirty
                    && ui
                        .add_enabled(enabled, ui_parts::action("Discard draft…"))
                        .clicked()
                {
                    self.confirm = true;
                }
                if self.dirty && self.confirm {
                    if ui.button("Confirm discard draft").clicked() {
                        self.request(
                            workspaces,
                            L::DiscardDraft {
                                workspace: doc.item.workspace.clone(),
                                id: doc.item.id.clone(),
                            },
                        );
                        self.text = doc.text.clone();
                        self.document_name = doc.item.name.clone();
                        self.base_revision = doc.item.revision;
                        self.dirty = false;
                        self.confirm = false;
                        self.status = "Draft discarded".into();
                    }
                    if ui.button("Keep editing").clicked() {
                        self.confirm = false;
                    }
                }
                if ui
                    .add_enabled(enabled && !self.dirty, ui_parts::action("History"))
                    .clicked()
                {
                    self.request(
                        workspaces,
                        L::History {
                            workspace: doc.item.workspace.clone(),
                            id: doc.item.id.clone(),
                        },
                    );
                }
                if ui
                    .add_enabled(
                        enabled && !self.dirty && frame.is_some(),
                        ui_parts::action("Export"),
                    )
                    .clicked()
                    && let Some(path) = frame.and_then(|f| {
                        crate::native::save_library(
                            f,
                            &format!("{}.{}", doc.item.name, doc.item.format),
                        )
                    })
                {
                    workspaces.send(Request::ExportLibrary {
                        workspace: doc.item.workspace.clone(),
                        id: doc.item.id.clone(),
                        revision: doc.item.revision,
                        destination: path,
                    });
                }
                ui.label(&self.status);
            });
            ui.separator();
            let changed = if self.editing {
                let name = ui.add_enabled(
                    writable,
                    TextEdit::singleline(&mut self.document_name)
                        .hint_text("Document title")
                        .char_limit(120)
                        .desired_width(f32::INFINITY),
                );
                let text = ui.add_enabled(
                    writable,
                    TextEdit::multiline(&mut self.text)
                        .hint_text("Write your document…")
                        .desired_rows(20)
                        .desired_width(f32::INFINITY),
                );
                name.changed() || text.changed()
            } else {
                ui.heading(&doc.item.name);
                ui.label(if doc.text.is_empty() {
                    "This document is empty. Choose Edit to start writing."
                } else {
                    &doc.text
                });
                false
            };
            if changed {
                self.dirty = true;
                self.status = "Unsaved changes".into();
                self.save_after = Some(Instant::now() + Duration::from_millis(700));
            }
            if self.save_after.is_some_and(|at| Instant::now() >= at) && enabled && writable {
                self.save(workspaces);
            } else if self.save_after.is_some() {
                ui.ctx().request_repaint_after(Duration::from_millis(100));
            }
            ui.add_space(15.0);
            ui.label(format!(
                "{} · {} bytes · {}",
                doc.item.workspace_name,
                doc.item.bytes,
                doc.item.format.to_uppercase()
            ));
            ui.horizontal_wrapped(|ui| {
                if ui
                    .add_enabled(
                        enabled && writable && !self.dirty,
                        ui_parts::action(if doc.item.favorite {
                            "Unfavourite"
                        } else {
                            "Favourite"
                        }),
                    )
                    .clicked()
                {
                    self.request(
                        workspaces,
                        L::Favorite {
                            workspace: doc.item.workspace.clone(),
                            id: doc.item.id.clone(),
                            favorite: !doc.item.favorite,
                        },
                    );
                }
                if ui
                    .add_enabled(
                        enabled && writable && !self.dirty,
                        ui_parts::action("Move to Trash…"),
                    )
                    .clicked()
                {
                    self.confirm = true;
                }
                if self.confirm {
                    ui.label("The document can be restored from Trash.");
                    if ui
                        .add_enabled(enabled, ui_parts::action("Confirm move to Trash"))
                        .clicked()
                    {
                        self.request(
                            workspaces,
                            L::Trash {
                                workspace: doc.item.workspace.clone(),
                                ids: vec![doc.item.id.clone()],
                            },
                        );
                        self.document = None;
                        self.loaded = false;
                        self.confirm = false;
                    }
                    if ui.button("Cancel").clicked() {
                        self.confirm = false;
                    }
                }
            });
            egui::CollapsingHeader::new("Collections").show(ui, |ui| {
                for collection in self
                    .listing
                    .collections
                    .clone()
                    .into_iter()
                    .filter(|c| c.workspace == doc.item.workspace)
                {
                    let mut included = doc.item.collections.contains(&collection.id);
                    if ui
                        .add_enabled(
                            enabled && writable && !self.dirty,
                            egui::Checkbox::new(&mut included, &collection.name),
                        )
                        .changed()
                    {
                        self.request(
                            workspaces,
                            L::Membership {
                                workspace: doc.item.workspace.clone(),
                                id: doc.item.id.clone(),
                                collection: collection.id.clone(),
                                included,
                            },
                        );
                    }
                }
            });
            egui::CollapsingHeader::new("Move or copy to workspace").show(ui, |ui| {
                egui::ComboBox::from_id_salt("library destination")
                    .selected_text(
                        workspaces
                            .organisation
                            .iter()
                            .find(|w| w.id == self.destination)
                            .map(|w| w.name.as_str())
                            .unwrap_or("Choose destination"),
                    )
                    .show_ui(ui, |ui| {
                        for w in &workspaces.organisation {
                            if w.state == "active" && w.id != doc.item.workspace {
                                ui.selectable_value(&mut self.destination, w.id.clone(), &w.name);
                            }
                        }
                    });
                ui.checkbox(&mut self.moving, "Move original to Trash after copying");
                if ui
                    .add_enabled(
                        enabled && writable && !self.dirty && !self.destination.is_empty(),
                        ui_parts::action(if self.moving {
                            "Move document"
                        } else {
                            "Copy document"
                        }),
                    )
                    .clicked()
                {
                    self.request(
                        workspaces,
                        L::Transfer {
                            workspace: doc.item.workspace.clone(),
                            id: doc.item.id.clone(),
                            destination: self.destination.clone(),
                            moving: self.moving,
                            revision: doc.item.revision,
                        },
                    );
                    self.document = None;
                    self.loaded = false;
                }
            });
            for version in self.versions.clone() {
                ui.horizontal_wrapped(|ui| {
                    ui.label(format!(
                        "Revision {} · {} · {}",
                        version.sequence, version.name, version.reason
                    ));
                    if ui
                        .add_enabled(
                            enabled && writable && !self.dirty && !version.current,
                            ui_parts::action("Restore as new revision"),
                        )
                        .clicked()
                    {
                        self.request(
                            workspaces,
                            L::RestoreVersion {
                                workspace: doc.item.workspace.clone(),
                                id: doc.item.id.clone(),
                                version: version.id,
                                revision: doc.item.revision,
                            },
                        );
                        self.versions.clear();
                    }
                });
            }
            return;
        }
        ui.horizontal_wrapped(|ui| {
            egui::ComboBox::from_id_salt("library workspace scope")
                .selected_text(
                    self.scope
                        .as_ref()
                        .and_then(|id| workspaces.organisation.iter().find(|w| &w.id == id))
                        .map(|w| w.name.as_str())
                        .unwrap_or("All workspaces"),
                )
                .show_ui(ui, |ui| {
                    if ui
                        .selectable_value(&mut self.scope, None, "All workspaces")
                        .clicked()
                    {
                        self.query.collection = None;
                        self.loaded = false;
                    }
                    for w in &workspaces.organisation {
                        if ui
                            .selectable_value(&mut self.scope, Some(w.id.clone()), &w.name)
                            .clicked()
                        {
                            self.query.collection = None;
                            self.loaded = false;
                        }
                    }
                });
            for (view, label) in [
                ("all", "All documents"),
                ("recent", "Recent"),
                ("favorites", "Favourites"),
                ("trash", "Trash"),
            ] {
                if ui
                    .selectable_label(self.query.view == view, label)
                    .clicked()
                {
                    self.query.view = view.into();
                    self.query.collection = None;
                    self.reload(workspaces);
                }
            }
            if ui
                .add_enabled(enabled, ui_parts::action("Refresh"))
                .clicked()
            {
                self.reload(workspaces);
            }
        });
        ui.horizontal_wrapped(|ui| {
            let search = ui.add(
                TextEdit::singleline(&mut self.query.search)
                    .hint_text("Search titles and content")
                    .char_limit(200),
            );
            if search.lost_focus() || ui.input(|i| i.key_pressed(egui::Key::Enter)) {
                self.reload(workspaces);
            }
            if ui
                .add_enabled(enabled, ui_parts::action("Search"))
                .clicked()
            {
                self.reload(workspaces);
            }
            egui::ComboBox::from_id_salt("library sort")
                .selected_text(&self.query.sort)
                .show_ui(ui, |ui| {
                    for (id, label) in [
                        ("updated", "Last edited"),
                        ("name", "Name"),
                        ("created", "Created"),
                    ] {
                        if ui
                            .selectable_value(&mut self.query.sort, id.into(), label)
                            .clicked()
                        {
                            self.loaded = false;
                        }
                    }
                });
        });
        ui.horizontal_wrapped(|ui| {
            ui.add(
                TextEdit::singleline(&mut self.document_name)
                    .hint_text("New document name")
                    .char_limit(120),
            );
            if ui
                .add_enabled(
                    can_write && !self.document_name.trim().is_empty(),
                    ui_parts::primary_action(ui, "New document"),
                )
                .clicked()
                && let Some(workspace) = self.scope.clone()
            {
                self.request(
                    workspaces,
                    L::Create {
                        workspace,
                        name: self.document_name.clone(),
                        format: "md".into(),
                        collection: self.query.collection.clone(),
                    },
                );
                self.editing = true;
            }
            if ui
                .add_enabled(
                    can_write && frame.is_some(),
                    ui_parts::action("Import text or Markdown"),
                )
                .clicked()
                && let Some(source) = frame.and_then(crate::native::choose_library)
                && let Some(workspace) = self.scope.clone()
            {
                workspaces.send(Request::ImportLibrary { workspace, source });
            }
        });
        egui::CollapsingHeader::new("Collections").show(ui, |ui| {
            ui.horizontal_wrapped(|ui| {
                ui.add(
                    TextEdit::singleline(&mut self.collection_name)
                        .hint_text("Collection name")
                        .char_limit(64),
                );
                if ui
                    .add_enabled(
                        can_write && !self.collection_name.trim().is_empty(),
                        ui_parts::action("New collection"),
                    )
                    .clicked()
                    && let Some(workspace) = self.scope.clone()
                {
                    self.request(
                        workspaces,
                        L::Collection {
                            workspace,
                            id: None,
                            name: self.collection_name.clone(),
                            parent: self.query.collection.clone(),
                        },
                    );
                    self.loaded = false;
                }
            });
            for collection in self.listing.collections.clone() {
                ui.horizontal(|ui| {
                    if ui
                        .selectable_label(
                            self.query.collection.as_deref() == Some(&collection.id),
                            format!("{} ({})", collection.name, collection.count),
                        )
                        .clicked()
                    {
                        self.query.collection = Some(collection.id.clone());
                        self.reload(workspaces);
                    }
                    if ui
                        .add_enabled(enabled, ui_parts::action("Remove collection"))
                        .clicked()
                        && let Some(workspace) = self.scope.clone()
                    {
                        self.request(
                            workspaces,
                            L::RemoveCollection {
                                workspace,
                                id: collection.id,
                            },
                        );
                        self.query.collection = None;
                        self.loaded = false;
                    }
                });
            }
            ui.small("Removing a collection preserves documents; nested collections are removed.");
        });
        if self.listing.indexing_pending > 0
            && ui
                .add_enabled(enabled, ui_parts::action("Index imported content"))
                .clicked()
            && let Some(workspace) = self.scope.clone()
        {
            self.request(workspaces, L::Index { workspace });
            self.loaded = false;
        }
        if self.listing.items.is_empty() {
            ui.add_space(24.0);
            ui.heading("No documents yet");
            ui.label("Create a document or import UTF-8 text and Markdown, up to 1 MB.");
        }
        let items = self.listing.items.clone();
        let columns = ((ui.available_width() / 240.0) as usize).max(1);
        egui::Grid::new("library thumbnails")
            .num_columns(columns)
            .spacing([16.0, 16.0])
            .show(ui, |ui| {
                for (index, item) in items.iter().enumerate() {
                    ui_parts::panel(ui, |ui| {
                        ui.set_max_width(210.0);
                        ui.small(item.format.to_uppercase());
                        ui.add_sized(
                            [210.0, 75.0],
                            egui::Label::new(item.excerpt.chars().take(140).collect::<String>())
                                .truncate(),
                        );
                        if ui.button(&item.name).clicked() {
                            self.request(
                                workspaces,
                                L::Open {
                                    workspace: item.workspace.clone(),
                                    id: item.id.clone(),
                                },
                            );
                            self.editing = false;
                        }
                        if self.query.view == "trash"
                            && ui
                                .add_enabled(enabled, ui_parts::action("Restore document"))
                                .clicked()
                        {
                            self.request(
                                workspaces,
                                L::Restore {
                                    workspace: item.workspace.clone(),
                                    ids: vec![item.id.clone()],
                                },
                            );
                            self.loaded = false;
                        }
                    });
                    if (index + 1) % columns == 0 {
                        ui.end_row();
                    }
                }
            });
        if self.listing.more
            && ui
                .add_enabled(enabled, ui_parts::action("Next 100 documents"))
                .clicked()
        {
            self.query.offset += 100;
            self.reload(workspaces);
        }
        if self.query.offset > 0 && ui.button("First page").clicked() {
            self.query.offset = 0;
            self.reload(workspaces);
        }
    }

    pub fn workspaces(
        &mut self,
        ui: &mut Ui,
        workspaces: &mut Workspaces,
        selected: &mut Option<String>,
    ) -> bool {
        self.receive(workspaces);
        let enabled = workspaces.artifact_actions_available();
        let mut create = false;
        ui.horizontal_wrapped(|ui| {
            ui_parts::page_heading(ui, "Workspaces", "Give each context a home.");
            create = ui
                .add_enabled(
                    workspaces.ready(),
                    ui_parts::primary_action(ui, "New workspace"),
                )
                .clicked();
        });
        if let Some(error) = workspaces.artifact_error() {
            ui.colored_label(ui.visuals().error_fg_color, error);
        }
        if let Some(id) = selected.clone()
            && self.detail.as_ref().is_none_or(|d| d.workspace.id != id)
            && enabled
        {
            workspaces.send(Request::Workspace(W::Open { id, section: None }));
        }
        if let Some(detail) = self
            .detail
            .clone()
            .filter(|d| selected.as_deref() == Some(&d.workspace.id))
        {
            let w = &detail.workspace;
            ui.horizontal_wrapped(|ui| {
                if ui.button("All workspaces").clicked() {
                    *selected = None;
                    self.detail = None;
                }
                ui.heading(&w.name);
                if w.active {
                    ui.label("Active workspace");
                } else if w.state == "active"
                    && ui
                        .add_enabled(enabled, ui_parts::primary_action(ui, "Activate workspace"))
                        .clicked()
                {
                    workspaces.send(Request::Select(w.id.clone()));
                }
                if ui
                    .add_enabled(
                        enabled,
                        ui_parts::action(if w.pinned { "Unpin" } else { "Pin" }),
                    )
                    .clicked()
                {
                    workspaces.send(Request::Workspace(W::Pin {
                        id: w.id.clone(),
                        pinned: !w.pinned,
                    }));
                }
            });
            ui.horizontal_wrapped(|ui| {
                for section in workspace_organisation::SECTIONS {
                    if ui
                        .selectable_label(w.section == *section, *section)
                        .clicked()
                    {
                        workspaces.send(Request::Workspace(W::Open {
                            id: w.id.clone(),
                            section: Some((*section).into()),
                        }));
                    }
                }
            });
            ui.separator();
            match w.section.as_str() {
                "overview" => {
                    ui.label(&w.description);
                    ui.label(format!(
                        "{} documents · {} unfinished tasks · {} conversations",
                        w.document_count,
                        w.task_count,
                        detail.conversations.len()
                    ));
                    ui.heading("Recent activity");
                    for event in detail.events.iter().take(5) {
                        ui.label(event["summary"].as_str().unwrap_or_default());
                    }
                }
                "files" => {
                    for item in &detail.documents.items {
                        if ui.button(&item.name).clicked() {
                            self.status =
                                "Open Library to edit documents in the active workspace.".into();
                            self.request(
                                workspaces,
                                L::Open {
                                    workspace: w.id.clone(),
                                    id: item.id.clone(),
                                },
                            );
                        }
                    }
                    ui.label(&self.status);
                }
                "tasks" | "conversations" => {
                    for item in if w.section == "tasks" {
                        &detail.tasks
                    } else {
                        &detail.conversations
                    } {
                        ui.label(item["title"].as_str().unwrap_or_default());
                    }
                    if detail.tasks.is_empty() && w.section == "tasks"
                        || detail.conversations.is_empty() && w.section == "conversations"
                    {
                        ui.label("Nothing here yet.");
                    }
                }
                "activity" => {
                    for event in &detail.events {
                        ui.label(event["summary"].as_str().unwrap_or_default());
                    }
                }
                "settings" => {
                    let draft_id = ui.id().with(("workspace settings", &w.id, w.revision));
                    let mut draft = ui
                        .data_mut(|d| d.get_temp::<workspace_organisation::Workspace>(draft_id))
                        .unwrap_or(w.clone());
                    ui.label("Name");
                    ui.add(TextEdit::singleline(&mut draft.name).char_limit(48));
                    ui.label("Description");
                    ui.add(TextEdit::multiline(&mut draft.description).char_limit(2000));
                    ui.checkbox(&mut draft.pinned, "Pinned");
                    if ui
                        .add_enabled(enabled, ui_parts::primary_action(ui, "Save settings"))
                        .clicked()
                    {
                        workspaces.send(Request::Workspace(W::Update {
                            id: w.id.clone(),
                            revision: w.revision,
                            name: draft.name.clone(),
                            description: draft.description.clone(),
                            icon: draft.icon.clone(),
                            pinned: draft.pinned,
                        }));
                    }
                    ui.data_mut(|d| d.insert_temp(draft_id, draft));
                    if w.state == "archived" {
                        if ui
                            .add_enabled(enabled, ui_parts::action("Restore workspace"))
                            .clicked()
                        {
                            workspaces.send(Request::Workspace(W::Restore { id: w.id.clone() }));
                        }
                    } else {
                        if w.active {
                            egui::ComboBox::from_id_salt("archive replacement")
                                .selected_text(
                                    workspaces
                                        .organisation
                                        .iter()
                                        .find(|row| row.id == self.replacement)
                                        .map(|row| row.name.as_str())
                                        .unwrap_or("Replacement active workspace"),
                                )
                                .show_ui(ui, |ui| {
                                    for row in &workspaces.organisation {
                                        if row.id != w.id && row.state == "active" {
                                            ui.selectable_value(
                                                &mut self.replacement,
                                                row.id.clone(),
                                                &row.name,
                                            );
                                        }
                                    }
                                });
                        }
                        ui.small("Archiving preserves documents and history. Unfinished tasks must be resolved.");
                        if ui
                            .add_enabled(
                                enabled && (!w.active || !self.replacement.is_empty()),
                                ui_parts::action("Archive workspace…"),
                            )
                            .clicked()
                        {
                            self.confirm = true;
                        }
                        if self.confirm {
                            ui.horizontal_wrapped(|ui| {
                                if ui.button("Confirm archive").clicked() {
                                    workspaces.send(Request::Workspace(W::Archive {
                                        id: w.id.clone(),
                                        replacement: if w.active {
                                            Some(self.replacement.clone())
                                        } else {
                                            None
                                        },
                                    }));
                                    self.confirm = false;
                                }
                                if ui.button("Cancel").clicked() {
                                    self.confirm = false;
                                }
                            });
                        }
                    }
                }
                _ => {}
            }
            return create;
        }
        ui.horizontal_wrapped(|ui| {
            for (index, label) in ["Pinned", "Recent", "All", "Archived"].iter().enumerate() {
                ui.selectable_value(&mut self.workspace_view, index, *label);
            }
            ui.add(TextEdit::singleline(&mut self.search).hint_text("Search workspaces"));
        });
        if workspaces.organisation.is_empty() {
            ui.label("Create a workspace to get started.");
        }
        for w in workspaces.organisation.clone() {
            if (self.workspace_view == 3) != (w.state == "archived")
                || self.workspace_view == 0 && !w.pinned
                || self.workspace_view == 1 && w.opened.is_none()
                || !format!("{} {}", w.name, w.description)
                    .to_lowercase()
                    .contains(&self.search.to_lowercase())
            {
                continue;
            }
            ui_parts::panel(ui, |ui| {
                if ui.button(&w.name).clicked() {
                    *selected = Some(w.id.clone());
                    workspaces.send(Request::Workspace(W::Open {
                        id: w.id.clone(),
                        section: None,
                    }));
                }
                ui.label(&w.description);
                ui.small(format!(
                    "{} documents · {} unfinished tasks{}",
                    w.document_count,
                    w.task_count,
                    if w.active { " · Active" } else { "" }
                ));
            });
            ui.add_space(10.0);
        }
        create
    }
}

pub fn library(ui: &mut Ui, frame: Option<&eframe::Frame>, workspaces: &mut Workspaces) {
    let mut browser = std::mem::take(&mut workspaces.browser);
    browser.library(ui, frame, workspaces);
    workspaces.browser = browser;
}
pub fn workspaces(ui: &mut Ui, workspaces: &mut Workspaces, selected: &mut Option<String>) -> bool {
    let mut browser = std::mem::take(&mut workspaces.browser);
    let create = browser.workspaces(ui, workspaces, selected);
    workspaces.browser = browser;
    create
}
