use std::collections::HashMap;

use eframe::egui::{Align, Layout, ScrollArea, TextEdit, Ui, vec2};
use serde_json::{Value, json};

use crate::{
    home::{DashboardItem, Home},
    icons::Icon,
    provider_chat::PROVIDERS,
    ui_parts,
};

#[derive(Clone, PartialEq, Eq)]
pub struct ModelChoice {
    provider: usize,
    id: String,
}

impl ModelChoice {
    fn read(value: &Value) -> Option<Self> {
        let provider = usize::try_from(value.get(0)?.as_u64()?).ok()?;
        let id = value.get(1)?.as_str()?.trim();
        (!id.is_empty() && id.len() <= 180 && provider < PROVIDERS.len()).then(|| Self {
            provider,
            id: id.into(),
        })
    }

    fn json(&self) -> Value {
        json!([self.provider, self.id])
    }

    pub fn label(&self) -> String {
        format!("{} · {}", PROVIDERS[self.provider].1, self.id)
    }

    fn apply(&self, chat: &mut Home) {
        chat.use_chat_model(self.provider, &self.id);
    }
}

#[derive(Default)]
pub struct Models {
    pub default: Option<ModelChoice>,
    recent: Vec<ModelChoice>,
    favorites: Vec<ModelChoice>,
    query: String,
    provider: usize,
    custom: String,
}

impl Models {
    pub fn load(saved: Option<String>) -> Self {
        let data: Value = saved
            .and_then(|json| serde_json::from_str(&json).ok())
            .unwrap_or_default();
        let read_list = |key: &str| {
            data[key]
                .as_array()
                .into_iter()
                .flatten()
                .filter_map(ModelChoice::read)
                .take(30)
                .collect()
        };
        Self {
            default: ModelChoice::read(&data["default"]),
            recent: read_list("recent"),
            favorites: read_list("favorites"),
            ..Self::default()
        }
    }

    pub fn save(&self) -> String {
        json!({"default": self.default.as_ref().map(ModelChoice::json), "recent": self.recent.iter().map(ModelChoice::json).collect::<Vec<_>>(), "favorites": self.favorites.iter().map(ModelChoice::json).collect::<Vec<_>>()}).to_string()
    }

    fn record(&mut self, selection: &ModelChoice) {
        self.recent.retain(|entry| entry != selection);
        self.recent.insert(0, selection.clone());
        self.recent.truncate(12);
    }

    fn show(&mut self, ui: &mut Ui, current: Option<&ModelChoice>) -> Option<ModelChoice> {
        let query =
            ui.add(TextEdit::singleline(&mut self.query).hint_text("Search models and providers"));
        ui_parts::name_editor(&query, "Search models and providers", &self.query);
        ui_parts::focus_ring(ui, &query, 8);
        let search = self.query.trim().to_lowercase();
        let matches = |model: &ModelChoice| model.label().to_lowercase().contains(&search);
        let mut choice = None;
        let mut favorite = None;
        let available = [ModelChoice {
            provider: 1,
            id: "nvidia/nemotron-3.5-lightning-30b-a3b".into(),
        }];
        ScrollArea::vertical()
            .id_salt("model picker list")
            .max_height(200.0)
            .show(ui, |ui| {
                for (heading, entries) in [
                    ("Favorites", self.favorites.as_slice()),
                    ("Recent", self.recent.as_slice()),
                    ("NVIDIA", available.as_slice()),
                ] {
                    let matching: Vec<_> = entries.iter().filter(|model| matches(model)).collect();
                    if matching.is_empty() {
                        continue;
                    }
                    ui_parts::section_heading(ui, heading);
                    for model in matching {
                        ui.horizontal_wrapped(|ui| {
                            let row = ui.selectable_label(current == Some(model), model.label());
                            ui_parts::focus_ring(ui, &row, 7);
                            if row.clicked() {
                                choice = Some(model.clone());
                            }
                            let pinned = self.favorites.contains(model);
                            if ui
                                .small_button(if pinned {
                                    "Remove favorite"
                                } else {
                                    "Favorite"
                                })
                                .clicked()
                            {
                                favorite = Some(model.clone());
                            }
                        });
                    }
                }
            });
        if let Some(model) = favorite {
            if let Some(index) = self.favorites.iter().position(|entry| *entry == model) {
                self.favorites.remove(index);
            } else {
                self.favorites.insert(0, model);
                self.favorites.truncate(30);
            }
        }
        ui.separator();
        ui_parts::section_heading(ui, "Use a model ID");
        ui.horizontal_wrapped(|ui| {
            for (index, (_, label, _)) in
                PROVIDERS.iter().enumerate().filter(|(_, (_, label, _))| {
                    label.to_lowercase().contains(&search)
                        || search.is_empty()
                        || current.is_some_and(|model| model.id.to_lowercase().contains(&search))
                })
            {
                ui_parts::choice(ui, &mut self.provider, index, label);
            }
        });
        ui.horizontal_wrapped(|ui| {
            let label = ui.label("Model ID");
            ui.add(TextEdit::singleline(&mut self.custom).char_limit(180))
                .labelled_by(label.id);
            let id = self.custom.trim();
            if ui
                .add_enabled(
                    !id.is_empty() && !id.chars().any(char::is_control),
                    ui_parts::action("Use model"),
                )
                .clicked()
            {
                choice = Some(ModelChoice {
                    provider: self.provider,
                    id: id.into(),
                });
            }
        });
        if let Some(model) = &choice {
            self.record(model);
        }
        choice
    }

    pub fn show_settings(&mut self, ui: &mut Ui) {
        let current = self.default.clone();
        ui_parts::supporting_text(
            ui,
            current.as_ref().map_or_else(
                || "Choose the default for new chats.".to_owned(),
                ModelChoice::label,
            ),
        );
        if let Some(choice) = self.show(ui, current.as_ref()) {
            self.default = Some(choice);
        }
    }
}

struct Project {
    name: String,
    chats: Vec<Home>,
}

impl Project {
    fn new(name: String) -> Self {
        Self {
            name,
            chats: Vec::new(),
        }
    }

    fn add_chat(&mut self, workspace: &str, default: Option<&ModelChoice>) -> usize {
        let mut home = Home::default();
        home.set_workspace(workspace);
        if let Some(model) = default {
            model.apply(&mut home);
        }
        self.chats.push(home);
        self.chats.len() - 1
    }
}

struct WorkspaceChats {
    projects: Vec<Project>,
    selected: (usize, usize),
    project_name: Option<String>,
    models_open: bool,
}

impl Default for WorkspaceChats {
    fn default() -> Self {
        Self {
            projects: vec![Project::new("Workspace chats".into())],
            selected: (0, 0),
            project_name: None,
            models_open: false,
        }
    }
}

#[derive(Default)]
pub struct Chats {
    workspaces: HashMap<String, WorkspaceChats>,
}

impl Chats {
    pub fn load(saved: Option<String>) -> Self {
        let stored: HashMap<String, Vec<String>> = saved
            .and_then(|json| serde_json::from_str(&json).ok())
            .unwrap_or_default();
        let workspaces = stored
            .into_iter()
            .map(|(id, names)| {
                let mut book = WorkspaceChats::default();
                for name in names.into_iter().take(80) {
                    if !name.trim().is_empty()
                        && name.chars().count() <= 48
                        && !name.chars().any(char::is_control)
                        && !book
                            .projects
                            .iter()
                            .any(|item| item.name.eq_ignore_ascii_case(&name))
                    {
                        book.projects.push(Project::new(name));
                    }
                }
                (id, book)
            })
            .collect();
        Self { workspaces }
    }

    pub fn save(&self) -> String {
        serde_json::to_string(
            &self
                .workspaces
                .iter()
                .filter(|(_, book)| book.projects.len() > 1)
                .map(|(id, book)| {
                    (
                        id,
                        book.projects
                            .iter()
                            .skip(1)
                            .map(|project| &project.name)
                            .collect::<Vec<_>>(),
                    )
                })
                .collect::<HashMap<_, _>>(),
        )
        .unwrap_or_default()
    }

    pub fn overview(&self, workspace: &str) -> Vec<DashboardItem> {
        self.workspaces
            .get(workspace)
            .into_iter()
            .flat_map(|book| &book.projects)
            .skip(1)
            .map(|project| {
                let chats = project
                    .chats
                    .iter()
                    .filter(|chat| chat.chat_title().is_some())
                    .count();
                DashboardItem {
                    task_id: None,
                    title: project.name.clone(),
                    status: format!("{chats} {}", if chats == 1 { "chat" } else { "chats" }),
                    summary: String::new(),
                    details: Vec::new(),
                    progress: None,
                }
            })
            .collect()
    }

    pub fn start(&mut self, workspace: &str, models: &Models) {
        let book = self.workspaces.entry(workspace.into()).or_default();
        let project = book.selected.0;
        book.selected.1 = book.projects[project].add_chat(workspace, models.default.as_ref());
        book.models_open = false;
    }

    pub fn labels(&self, workspace: &str) -> impl Iterator<Item = (usize, usize, &str)> {
        self.workspaces.get(workspace).into_iter().flat_map(|book| {
            book.projects
                .iter()
                .enumerate()
                .flat_map(|(project, item)| {
                    item.chats
                        .iter()
                        .enumerate()
                        .filter_map(move |(chat, home)| Some((project, chat, home.chat_title()?)))
                })
        })
    }

    pub fn open(&mut self, workspace: &str, project: usize, chat: usize) {
        if let Some(book) = self.workspaces.get_mut(workspace)
            && book
                .projects
                .get(project)
                .is_some_and(|item| chat < item.chats.len())
        {
            book.selected = (project, chat);
            book.models_open = false;
        }
    }

    pub fn show(
        &mut self,
        ui: &mut Ui,
        workspace: &str,
        scope: &str,
        window: Option<&eframe::Frame>,
        models: &mut Models,
    ) {
        let default = models.default.clone();
        let book = self.workspaces.entry(workspace.to_owned()).or_default();
        if book.projects[book.selected.0].chats.is_empty() {
            book.selected.1 = book.projects[book.selected.0].add_chat(workspace, default.as_ref());
        }
        let split = ui.available_width() >= 540.0;
        let show_projects = |ui: &mut Ui, book: &mut WorkspaceChats| {
            ui_parts::section_heading(ui, "Chats");
            ui_parts::supporting_text(ui, scope);
            if ui
                .add(ui_parts::icon_action(ui, "New chat", Icon::Plus, true))
                .clicked()
            {
                let project = book.selected.0;
                book.selected.1 = book.projects[project].add_chat(workspace, default.as_ref());
                book.models_open = false;
            }
            ui.separator();
            ui.horizontal_wrapped(|ui| {
                ui_parts::section_heading(ui, "Projects");
                if ui.add(ui_parts::action("Add project")).clicked() {
                    book.project_name = Some(String::new());
                }
            });
            let mut add = None;
            if let Some(name) = &mut book.project_name {
                ui.add(
                    TextEdit::singleline(name)
                        .hint_text("Project name")
                        .char_limit(48),
                );
                let input = name.trim();
                let unique = !input.is_empty()
                    && !book
                        .projects
                        .iter()
                        .any(|project| project.name.eq_ignore_ascii_case(input));
                if ui
                    .add_enabled(unique, ui_parts::action("Create project"))
                    .clicked()
                {
                    add = Some(input.to_owned());
                }
                if ui.small_button("Cancel").clicked() {
                    book.project_name = None;
                }
            }
            if let Some(name) = add {
                let mut project = Project::new(name);
                project.add_chat(workspace, default.as_ref());
                book.selected = (book.projects.len(), 0);
                book.projects.push(project);
                book.project_name = None;
            }
            ScrollArea::vertical()
                .id_salt("chat projects")
                .max_height(if split { ui.available_height() } else { 125.0 })
                .show(ui, |ui| {
                    for (project, item) in book.projects.iter_mut().enumerate() {
                        if ui
                            .selectable_label(project == book.selected.0, &item.name)
                            .clicked()
                        {
                            if item.chats.is_empty() {
                                item.add_chat(workspace, default.as_ref());
                            }
                            book.selected = (project, item.chats.len() - 1);
                            book.models_open = false;
                        }
                        for (chat, entry) in item.chats.iter().enumerate() {
                            if let Some(title) = entry.chat_title() {
                                let title: String = title.chars().take(44).collect();
                                ui.indent((project, chat), |ui| {
                                    if ui
                                        .selectable_label((project, chat) == book.selected, title)
                                        .clicked()
                                    {
                                        book.selected = (project, chat);
                                        book.models_open = false;
                                    }
                                });
                            }
                        }
                    }
                });
        };
        if !split {
            show_projects(ui, book);
            ui.separator();
        }
        ui.horizontal_top(|ui| {
            if split {
                ui.allocate_ui_with_layout(
                    vec2(185.0, ui.available_height()),
                    Layout::top_down(Align::Min),
                    |ui| {
                        ui.set_max_width(185.0);
                        show_projects(ui, book);
                    },
                );
                ui.separator();
            }
            ui.vertical(|ui| {
                let project = &mut book.projects[book.selected.0];
                let chat = &mut project.chats[book.selected.1];
                let title = chat
                    .chat_title()
                    .map(|title| title.chars().take(60).collect::<String>())
                    .unwrap_or_else(|| "New chat".into());
                ui_parts::page_heading(ui, &title, &project.name);
                let (provider, id) = chat.chat_model();
                let current = (!id.is_empty()).then(|| ModelChoice {
                    provider,
                    id: id.to_owned(),
                });
                let model_label = current
                    .as_ref()
                    .map_or_else(|| "Select model".to_owned(), ModelChoice::label);
                let label = if book.models_open {
                    "Back to conversation"
                } else {
                    &model_label
                };
                if ui
                    .add_enabled(
                        !chat.chat_busy(),
                        ui_parts::icon_action(ui, label, Icon::Settings, false),
                    )
                    .clicked()
                {
                    book.models_open = !book.models_open;
                }
                if book.models_open {
                    if let Some(model) = models.show(ui, current.as_ref()) {
                        model.apply(chat);
                        book.models_open = false;
                    }
                } else {
                    chat.show_chat_page(ui, window);
                }
            });
        });
    }
}
