#![cfg_attr(all(target_os = "windows", not(test)), windows_subsystem = "windows")]

mod activity;
mod brand;
mod chat_page;
mod home;
mod icons;
mod library;
mod approvals;
mod meeting_artifacts;
mod memory_gateway;
mod motion;
mod native;
mod organisation_ui;
mod pages;
mod provider_chat;
mod provider_worker;
mod resource_library;
mod theme;
mod tool_library;
mod ui_parts;
mod workspace_organisation;
mod workspace_store;
mod workspaces;

use std::time::{Duration, Instant};

use icons::Icon;
use theme::{Theme, palette};

#[cfg(test)]
use eframe::egui::Shape;
use eframe::egui::{
    self, Align, Align2, Button, Color32, FontData, FontFamily, FontId, Frame, Layout, Margin,
    Pos2, Rect, Response, RichText, Sense, Stroke, Ui, pos2, vec2,
};

fn main() -> eframe::Result {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([1200.0, 800.0])
            .with_min_inner_size([700.0, 520.0])
            .with_clamp_size_to_monitor_size(true)
            .with_icon(egui::IconData {
                rgba: brand::logo(64),
                width: 64,
                height: 64,
            }),
        centered: true,
        persist_window: false,
        ..Default::default()
    };
    eframe::run_native(
        "Wayfinder",
        options,
        Box::new(|cc| Ok(Box::new(Shell::new(cc)))),
    )
}

#[cfg(windows)]
fn handle_window_shortcuts(ctx: &egui::Context) {
    let fullscreen = ctx.input(|input| {
        let toggle = input.events.iter().any(|event| {
            matches!(event, egui::Event::Key {
                key: egui::Key::F11,
                pressed: true,
                repeat: false,
                modifiers,
                ..
            } if modifiers.is_none())
        });
        toggle.then(|| !input.viewport().fullscreen.unwrap_or_default())
    });
    if let Some(fullscreen) = fullscreen {
        ctx.send_viewport_cmd(egui::ViewportCommand::Fullscreen(fullscreen));
    }
}

fn bold(size: f32) -> FontId {
    FontId::new(size, FontFamily::Name("Inter Bold".into()))
}

fn configure_ui(ctx: &egui::Context) {
    icons::install(ctx);
    let mut fonts = egui::FontDefinitions::default();
    fonts.font_data.insert(
        "Inter".into(),
        FontData::from_static(include_bytes!("../assets/Inter-Regular.ttf")).into(),
    );
    fonts.font_data.insert(
        "Inter Bold".into(),
        FontData::from_static(include_bytes!("../assets/Inter-Bold.ttf")).into(),
    );
    fonts
        .families
        .entry(FontFamily::Proportional)
        .or_default()
        .insert(0, "Inter".into());
    fonts.families.insert(
        FontFamily::Name("Inter Bold".into()),
        vec!["Inter Bold".into(), "Inter".into()],
    );
    ctx.set_fonts(fonts);

    ctx.all_styles_mut(|style| {
        style.spacing.button_padding = vec2(11.0, 4.0);
    });
    motion::set_enabled(ctx, native::animations_enabled());
}

const SIDEBAR_COMPACT: f32 = 60.0;
const SIDEBAR_MIN: f32 = 176.0;
const SIDEBAR_DEFAULT: f32 = 184.0;
const SIDEBAR_MAX: f32 = 336.0;
const MANAGE_GROUPS: [(&str, &[(&str, &str)]); 4] = [
    (
        "Workspace & access",
        &[
            ("Workspaces", "Select or manage a workspace"),
            ("Connections", "Set up accounts and inspect dependencies"),
            (
                "Browser Sessions",
                "Inspect saved browser session availability",
            ),
            ("Security", "View permission and approval availability"),
        ],
    ),
    (
        "Assistant & capabilities",
        &[
            ("App assistant", "Inspect the built-in assistant"),
            ("Agents", "Browse discovered agents"),
            ("Skills", "Browse reusable procedures"),
            ("Tools", "Inspect tools, actions and requirements"),
        ],
    ),
    (
        "Memory & local data",
        &[
            ("Memory", "Use workspace-scoped Iron Web commands"),
            (
                "Data",
                "Inspect local records, storage and backup availability",
            ),
        ],
    ),
    (
        "App preferences",
        &[
            ("Settings", "Change appearance and inspect shortcuts"),
            ("Profile", "Change your local display name"),
        ],
    ),
];

struct SidebarDrag {
    offset: f32,
    width: f32,
    was_open: bool,
}

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
enum SettingsPage {
    General,
    Home,
    Models,
    Connections,
    Assistant,
}

enum SearchTarget {
    Page(&'static str),
    Workspace(String),
    Task(activity::ActivityTab, String),
    Document(String),
    Chat(usize, usize),
}

struct Shell {
    chats: chat_page::Chats,
    models: chat_page::Models,
    workspace_details: Option<String>,
    search_query: String,
    search_submit: bool,
    capability_group_open: bool,
    home_layout: home::HomeLayout,
    manage_group: usize,
    manage_query: String,
    focus_manage_query: bool,

    sidebar_open: bool,
    sidebar_width: f32,
    sidebar_drawn: f32,
    sidebar_drag: Option<SidebarDrag>,
    sidebar_transition: Option<(f64, f32)>,
    theme: Theme,
    light_theme: Theme,
    dark_theme: Theme,
    next_motion_check: Option<Instant>,
    theme_transition: Option<(f64, theme::Palette)>,
    profile_name: String,
    workspaces: workspaces::Workspaces,
    activity: activity::Activity,
    settings_page: SettingsPage,
    tool_dependencies: bool,
    tools: tool_library::ToolLibrary,
    resources: resource_library::ResourceLibrary,
    startup_until: Option<Instant>,
    dashboard: home::DashboardSnapshot,
    home: home::Home,
    current: &'static str,
}

impl Shell {
    fn navigate(&mut self, route: &'static str) {
        let route = if route == "Customize Home" {
            self.settings_page = SettingsPage::Home;
            "Settings"
        } else {
            route
        };
        if route == "Activity" {
            self.activity.open_scope(false);
        }
        if route == "Chats"
            && self.current != "Chats"
            && let Some(workspace) = self.workspaces.active_id()
        {
            self.chats.start(workspace, &self.models);
        }
        if route == "New workspace" && self.current != route {
            self.workspaces.begin_new_page();
        }
        self.current = route;
        self.search_query.clear();
        self.search_submit = false;
    }

    fn search_page(&mut self, ui: &mut Ui) {
        let query = self.search_query.trim().to_lowercase();
        let words: Vec<_> = query.split_whitespace().collect();
        let mut results = Vec::new();
        let mut add = |label: &str, category: &'static str, target: SearchTarget| {
            let name = label.to_lowercase();
            if words.iter().all(|word| name.contains(word)) {
                let rank = if name == query {
                    0
                } else if name.starts_with(&query) {
                    1
                } else {
                    2
                };
                results.push((rank, label.to_owned(), category, target));
            }
        };
        for (label, route) in [
            ("Home", "Home"),
            ("Chats", "Chats"),
            ("Activity", "Activity"),
            ("Library", "Library"),
            ("Automations", "Automations"),
            ("Workspaces", "Workspaces"),
            ("New workspace", "New workspace"),
            ("Agents", "Agents"),
            ("Skills", "Skills"),
            ("Tools", "Tools"),
            ("Connections", "Connections"),
            ("Browser Sessions", "Browser Sessions"),
            ("Data", "Data"),
            ("Security", "Security"),
            ("Appearance and themes", "Settings"),
            ("Customize Home", "Customize Home"),
            ("Models", "Models"),
            ("Settings", "Settings"),
        ] {
            add(label, "Page", SearchTarget::Page(route));
        }
        for (id, name) in self.workspaces.names() {
            add(name, "Workspace", SearchTarget::Workspace(id.to_owned()));
        }
        if let Some(dashboard) = self.workspaces.active_dashboard() {
            for (tab, tasks) in activity::ActivityTab::TASKS.into_iter().zip([
                &dashboard.running,
                &dashboard.attention,
                &dashboard.scheduled,
                &dashboard.completed,
            ]) {
                for task in tasks {
                    if let Some(id) = &task.task_id {
                        add(&task.title, "Task", SearchTarget::Task(tab, id.clone()));
                    }
                }
            }
        }
        for file in &self.workspaces.library {
            add(
                &file.name,
                "Document",
                SearchTarget::Document(file.id.clone()),
            );
        }
        if let Some(workspace) = self.workspaces.active_id() {
            for (project, chat, title) in self.chats.labels(workspace) {
                add(title, "Chat", SearchTarget::Chat(project, chat));
            }
        }
        results.sort_by_key(|(rank, _, _, _)| *rank);
        let submit = std::mem::take(&mut self.search_submit);
        let unique = results.len() == 1
            || (results.first().is_some_and(|result| result.0 == 0)
                && results.get(1).is_none_or(|result| result.0 > 0));
        ui_parts::page_heading(
            ui,
            "Search",
            "Open a matching page or a record in the current workspace.",
        );
        if results.is_empty() {
            ui_parts::supporting_text(ui, "No matching results.");
            return;
        }
        let mut selected = None;
        egui::ScrollArea::vertical()
            .id_salt("workspace search results")
            .show(ui, |ui| {
                for (index, (_, label, category, target)) in
                    results.into_iter().take(40).enumerate()
                {
                    let row = ui.add(ui_parts::action(&format!("{label}  ·  {category}")));
                    ui_parts::focus_ring(ui, &row, 8);
                    if row.clicked() || (submit && unique && index == 0) {
                        selected = Some(target);
                        break;
                    }
                }
            });
        if let Some(target) = selected {
            match target {
                SearchTarget::Page("Models") => {
                    self.settings_page = SettingsPage::Models;
                    self.navigate("Settings");
                }
                SearchTarget::Page(route) => {
                    if route == "Settings" {
                        self.settings_page = SettingsPage::General;
                    }
                    self.navigate(route);
                }
                SearchTarget::Workspace(id) => {
                    self.workspace_details = Some(id);
                    self.navigate("Workspaces");
                }
                SearchTarget::Task(tab, task) => {
                    self.navigate("Activity");
                    self.activity.open_tasks(tab, Some(task));
                }
                SearchTarget::Document(id) => {
                    if let Some(workspace) = self.workspaces.active_id().map(str::to_owned) {
                        self.workspaces.send(workspace_store::Request::Library(
                            library::Command::Open { workspace, id },
                        ));
                    }
                    self.navigate("Library");
                }
                SearchTarget::Chat(project, chat) => {
                    if let Some(workspace) = self.workspaces.active_id() {
                        self.chats.open(workspace, project, chat);
                        self.current = "Chats";
                        self.search_query.clear();
                    }
                }
            }
        }
    }

    fn new(cc: &eframe::CreationContext<'_>) -> Self {
        configure_ui(&cc.egui_ctx);
        let preference = cc.storage.and_then(|storage| storage.get_string("theme"));
        let theme = Theme::from_preference(preference.as_deref());
        let read_theme = |key| {
            let value = cc.storage.and_then(|storage| storage.get_string(key));
            value.map(|id| Theme::from_preference(Some(&id)))
        };
        let light_theme = if theme.is_light() {
            theme
        } else {
            read_theme("light_theme")
                .filter(|mode| mode.is_light())
                .unwrap_or(Theme::Moonlight)
        };
        let dark_theme = if theme.is_light() {
            read_theme("dark_theme")
                .filter(|mode| !mode.is_light())
                .unwrap_or_default()
        } else {
            theme
        };
        theme.apply(&cc.egui_ctx);
        Self {
            chats: chat_page::Chats::load(
                cc.storage
                    .and_then(|storage| storage.get_string("workspace_projects")),
            ),
            models: chat_page::Models::load(
                cc.storage
                    .and_then(|storage| storage.get_string("model_picker")),
            ),
            workspace_details: None,
            search_query: String::new(),
            search_submit: false,
            capability_group_open: false,
            home_layout: home::HomeLayout::load(
                cc.storage
                    .and_then(|storage| storage.get_string("home_layout")),
            ),
            manage_group: 0,
            manage_query: String::new(),
            focus_manage_query: false,

            sidebar_open: cc
                .storage
                .and_then(|storage| storage.get_string("sidebar_open"))
                .as_deref()
                != Some("false"),
            sidebar_width: cc
                .storage
                .and_then(|storage| storage.get_string("sidebar_width"))
                .and_then(|value| value.parse::<f32>().ok())
                .filter(|width| width.is_finite())
                .unwrap_or(SIDEBAR_DEFAULT)
                .clamp(SIDEBAR_MIN, SIDEBAR_MAX),
            sidebar_drawn: SIDEBAR_DEFAULT,
            sidebar_drag: None,
            sidebar_transition: None,
            theme,
            light_theme,
            dark_theme,
            next_motion_check: None,
            theme_transition: None,
            profile_name: cc
                .storage
                .and_then(|storage| storage.get_string("profile_name"))
                .unwrap_or_default(),
            workspaces: workspaces::Workspaces::new(workspace_store::StoreClient::start({
                let ctx = cc.egui_ctx.clone();
                move || ctx.request_repaint()
            })),
            activity: activity::Activity::default(),
            settings_page: SettingsPage::General,
            tool_dependencies: false,
            tools: tool_library::ToolLibrary::default(),
            resources: resource_library::ResourceLibrary::new(),
            startup_until: Some(Instant::now() + Duration::from_secs(2)),
            dashboard: home::DashboardSnapshot::default(),
            home: home::Home::default(),
            current: "Home",
        }
    }

    fn toggle_sidebar(&mut self, ctx: &egui::Context) {
        self.sidebar_open = !self.sidebar_open;
        self.sidebar_transition = Some((ctx.input(|input| input.time), self.sidebar_drawn));
        ctx.request_repaint();
    }

    fn resize_sidebar(&mut self, ctx: &egui::Context, divider: egui::Id, max_width: f32) {
        // Read the divider's previous hit target before laying out this frame.
        let Some(grip) = ctx.read_response(divider) else {
            return;
        };
        let key = |key| ctx.input_mut(|input| input.consume_key(egui::Modifiers::NONE, key));
        if grip.double_clicked() {
            self.sidebar_open = true;
            self.sidebar_width = SIDEBAR_DEFAULT;
            self.sidebar_transition = None;
        } else if self.sidebar_drag.is_some() && key(egui::Key::Escape) {
            if let Some(drag) = self.sidebar_drag.take() {
                self.sidebar_open = drag.was_open;
                self.sidebar_width = drag.width;
                ctx.stop_dragging();
            }
        } else if grip.dragged() || grip.drag_stopped() {
            if let Some(pointer) = grip
                .interact_pointer_pos()
                .or_else(|| ctx.pointer_latest_pos())
            {
                let drag = self.sidebar_drag.get_or_insert_with(|| SidebarDrag {
                    offset: self.sidebar_drawn
                        - ctx.input(|input| {
                            input
                                .pointer
                                .press_origin()
                                .map_or(pointer.x, |origin| origin.x)
                        }),
                    width: self.sidebar_width,
                    was_open: self.sidebar_open,
                });
                let desired = pointer.x + drag.offset;
                self.sidebar_open = desired >= (SIDEBAR_COMPACT + SIDEBAR_MIN) / 2.0;
                if self.sidebar_open {
                    self.sidebar_width = desired.clamp(SIDEBAR_MIN, max_width);
                } else {
                    self.sidebar_width = drag.width;
                }
                self.sidebar_transition = None;
            }
            if grip.drag_stopped() {
                self.sidebar_drag = None;
            }
        }
        if grip.has_focus() {
            let width = self.sidebar_width.min(max_width);
            let next = if key(egui::Key::Home) {
                (false, self.sidebar_width)
            } else if key(egui::Key::End) {
                (true, max_width)
            } else if key(egui::Key::ArrowLeft) && self.sidebar_open {
                if width <= SIDEBAR_MIN {
                    (false, self.sidebar_width)
                } else {
                    (true, (width - 12.0).max(SIDEBAR_MIN))
                }
            } else if key(egui::Key::ArrowRight) {
                if self.sidebar_open {
                    (true, (width + 12.0).min(max_width))
                } else {
                    (true, self.sidebar_width)
                }
            } else {
                return;
            };
            self.sidebar_open = next.0;
            self.sidebar_width = next.1;
            self.sidebar_transition = None;
        }
    }

    fn sidebar(&mut self, ctx: &egui::Context) {
        let p = palette(ctx);
        let max_width = (ctx.content_rect().width() - 440.0).clamp(SIDEBAR_MIN, SIDEBAR_MAX);
        let divider = egui::Id::new("sidebar divider");
        self.resize_sidebar(ctx, divider, max_width);
        let target = if self.sidebar_open {
            self.sidebar_width.min(max_width)
        } else {
            SIDEBAR_COMPACT
        };
        let width = match self.sidebar_transition {
            Some((time, from)) => {
                let elapsed = motion::progress(ctx, time, motion::RAIL);
                if elapsed < 1.0 {
                    egui::lerp(from..=target, motion::layout(elapsed))
                } else {
                    self.sidebar_transition = None;
                    target
                }
            }
            None => target,
        };
        self.sidebar_drawn = width;
        let edge_x = ctx.available_rect().left() + width - 1.0;
        let label_opacity = if self.sidebar_drag.is_some() {
            if self.sidebar_open { 1.0 } else { 0.0 }
        } else {
            ctx.animate_bool_with_time(
                egui::Id::new("sidebar labels"),
                self.sidebar_open,
                if motion::enabled(ctx) {
                    motion::LABEL
                } else {
                    0.0
                },
            )
        };
        egui::SidePanel::left("navigation")
            .resizable(false)
            .show_separator_line(false)
            .exact_width(width)
            .frame(
                Frame::new()
                    .fill(p.sidebar)
                    .inner_margin(Margin::symmetric(10, 8)),
            )
            .show(ctx, |ui| {
                let grip_rect = Rect::from_min_max(
                    pos2(edge_x - 7.0, ui.max_rect().top()),
                    pos2(edge_x + 1.0, ui.max_rect().bottom()),
                );
                let grip = ui
                    .interact(grip_rect, divider, Sense::click_and_drag())
                    .on_hover_cursor(egui::CursorIcon::ResizeHorizontal)
                    .on_hover_text(
                        "Resize sidebar · Left/Right · Home/End · Double-click to reset",
                    );
                grip.widget_info(|| {
                    egui::WidgetInfo::slider(true, f64::from(width), "Resize sidebar")
                });
                if grip.has_focus() {
                    ctx.memory_mut(|memory| {
                        memory.set_focus_lock_filter(
                            divider,
                            egui::EventFilter {
                                horizontal_arrows: true,
                                ..Default::default()
                            },
                        )
                    });
                }
                ui.painter().vline(
                    edge_x,
                    ui.max_rect().y_range().expand(8.0),
                    Stroke::new(1.0_f32, p.border),
                );
                if grip.hovered() || grip.dragged() || grip.has_focus() {
                    ui.painter().vline(
                        edge_x - 2.0,
                        ui.max_rect().y_range(),
                        Stroke::new(2.0_f32, p.accent),
                    );
                }
                let (rect, brand) =
                    ui.allocate_exact_size(vec2(ui.available_width(), 44.0), Sense::click());
                brand.widget_info(|| {
                    egui::WidgetInfo::labeled(egui::WidgetType::Button, true, "Wayfinder home")
                });
                if brand.hovered() {
                    ui.painter().rect_filled(rect, 8, p.hover);
                }
                ui_parts::focus_ring(ui, &brand, 8);
                if brand.clicked() {
                    self.navigate("Home");
                }
                let logo = rect.left_center() + vec2(22.0, 0.0);
                icons::paint(ui.painter(), Icon::Mark, logo, 29.0, p.accent_ink);
                paint_rail_label(
                    ui,
                    rect,
                    logo + vec2(24.0, 0.0),
                    "Wayfinder",
                    bold(17.0),
                    label_opacity,
                    p.text,
                );

                let row = if ui.available_height() < 500.0 {
                    36.0
                } else {
                    44.0
                };
                ui.add_space(8.0);
                for (label, route) in [
                    ("Home", "Home"),
                    ("Chats", "Chats"),
                    ("Activity", "Activity"),
                    ("Library", "Library"),
                    ("Automations", "Automations"),
                ] {
                    let selected = self.current == route;
                    if nav(ui, label, selected, label_opacity, row).clicked() {
                        self.navigate(route);
                    }
                }
                ui.separator();
                let group = nav(
                    ui,
                    "Agents, Skills & Tools",
                    self.capability_group_open,
                    label_opacity,
                    row,
                );
                if group.clicked() {
                    self.capability_group_open = !self.capability_group_open;
                }
                if self.capability_group_open {
                    for route in ["Agents", "Skills", "Tools"] {
                        if nav(ui, route, self.current == route, label_opacity, 35.0).clicked() {
                            self.navigate(route);
                        }
                    }
                }
                if nav(ui, "Manage", self.current == "Manage", label_opacity, row).clicked() {
                    self.navigate("Manage");
                }
                if nav(
                    ui,
                    "Settings",
                    self.current == "Settings",
                    label_opacity,
                    row,
                )
                .clicked()
                {
                    self.settings_page = SettingsPage::General;
                    self.navigate("Settings");
                }
            });
    }

    fn manage(&mut self, ui: &mut Ui) {
        ui_parts::page_intro(
            ui,
            "Manage",
            "Configure your workspace and this application.",
            self.workspaces.active_name(),
        );
        let search = ui.add(
            egui::TextEdit::singleline(&mut self.manage_query)
                .hint_text("Find features")
                .char_limit(100)
                .desired_width(264.0),
        );
        ui_parts::name_editor(&search, "Find features", &self.manage_query);
        ui_parts::focus_ring(ui, &search, 8);
        if std::mem::take(&mut self.focus_manage_query) {
            search.request_focus();
        }
        ui.add_space(8.0);
        ui.horizontal_wrapped(|ui| {
            for (index, (label, _)) in MANAGE_GROUPS.iter().enumerate() {
                let choice = ui.add(
                    Button::new(*label)
                        .selected(index == self.manage_group)
                        .min_size(vec2(0.0, 36.0)),
                );
                ui_parts::focus_ring(ui, &choice, 8);
                if choice.clicked() {
                    self.manage_group = index;
                    self.manage_query.clear();
                }
            }
        });
        ui.add_space(12.0);
        let query = self.manage_query.trim().to_lowercase();
        let (heading, group) = MANAGE_GROUPS[self.manage_group];
        let entries = if query.is_empty() {
            group.to_vec()
        } else {
            MANAGE_GROUPS
                .iter()
                .flat_map(|(_, items)| items.iter().copied())
                .chain([
                    ("Home", "Start or resume work"),
                    ("Library", "Browse workspace documents"),
                    ("Activity", "Inspect recorded events"),
                    ("Automations", "Browse workflow drafts"),
                ])
                .filter(|(title, description)| {
                    title.to_lowercase().contains(&query)
                        || description.to_lowercase().contains(&query)
                })
                .collect()
        };
        egui::ScrollArea::vertical().show(ui, |ui| {
            ui_parts::panel(ui, |ui| {
                ui_parts::section_heading(
                    ui,
                    if query.is_empty() {
                        heading
                    } else {
                        "Search results"
                    },
                );
                if entries.is_empty() {
                    ui_parts::supporting_text(ui, "No features match this search.");
                }
                for (label, description) in entries {
                    ui.separator();
                    let response = device_link(ui, label, description);
                    if response.clicked() {
                        if label == "App assistant" || label == "Settings" {
                            self.settings_page = if label == "App assistant" {
                                SettingsPage::Assistant
                            } else {
                                SettingsPage::General
                            };
                            self.current = "Settings";
                        } else {
                            self.current = if label == "Library" { "Library" } else { label };
                        }
                    }
                }
            });
        });
    }

    fn header(&mut self, ctx: &egui::Context) {
        let p = palette(ctx);
        egui::TopBottomPanel::top("workspace toolbar")
            .show_separator_line(true)
            .frame(
                Frame::new()
                    .fill(p.canvas)
                    .inner_margin(Margin::symmetric(16, 8)),
            )
            .show(ctx, |ui| {
                let height = 36.0;
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    let viewing_profile = self.current == "Profile";
                    let profile = ui
                        .add_sized(
                            [height, height],
                            Button::new("").selected(viewing_profile).corner_radius(9),
                        )
                        .on_hover_text("Profile");
                    profile.widget_info(|| {
                        egui::WidgetInfo::selected(
                            egui::WidgetType::Button,
                            true,
                            viewing_profile,
                            "Profile",
                        )
                    });
                    icons::paint(
                        ui.painter(),
                        Icon::User,
                        profile.rect.center(),
                        19.0,
                        if viewing_profile {
                            p.accent_ink
                        } else {
                            p.muted
                        },
                    );
                    ui_parts::focus_ring(ui, &profile, 9);
                    if profile.clicked() {
                        self.navigate("Profile");
                    }
                    ui.add_space(6.0);

                    let active = self.workspaces.active_name();
                    let tooltip = active.map_or_else(
                        || "Workspaces".to_owned(),
                        |name| format!("Workspaces · Active: {name}"),
                    );
                    let workspace_text = active.unwrap_or("Workspaces").to_owned();
                    let workspace_width = if ui.available_width() < 570.0 {
                        127.0
                    } else {
                        146.0
                    };
                    let (_, rect) = ui.allocate_space(vec2(workspace_width, height));
                    let workspace = ui
                        .interact(rect, egui::Id::new("workspace picker"), Sense::click())
                        .on_hover_text(tooltip.clone());
                    if workspace.clicked() {
                        self.navigate("Workspaces");
                    }
                    let open = self.current == "Workspaces";
                    ui.painter().rect(
                        rect,
                        7,
                        if open {
                            p.selected
                        } else if workspace.hovered() {
                            p.hover
                        } else {
                            p.surface
                        },
                        Stroke::new(1.0_f32, if open { p.accent } else { p.border }),
                        egui::StrokeKind::Inside,
                    );
                    workspace.widget_info(|| {
                        egui::WidgetInfo::selected(egui::WidgetType::Button, true, open, &tooltip)
                    });
                    let workspace_left = workspace.rect.left_center();
                    icons::paint(
                        ui.painter(),
                        Icon::Layers,
                        workspace_left + vec2(15.0, 0.0),
                        17.0,
                        p.muted,
                    );
                    let title = ui_parts::ellipsized(
                        ui,
                        &workspace_text,
                        bold(12.5),
                        p.text,
                        workspace_width - 53.0,
                    );
                    ui.painter().galley(
                        workspace_left + vec2(27.0, -0.5 * title.size().y),
                        title,
                        p.text,
                    );
                    let turn = ctx.animate_bool_with_time(
                        workspace.id.with("picker caret"),
                        open,
                        ui.style().animation_time,
                    );
                    let caret = workspace.rect.right_center() - vec2(11.0, 0.0);
                    icons::paint_rotated(
                        ui.painter(),
                        Icon::Down,
                        caret,
                        14.0,
                        turn * std::f32::consts::PI,
                        p.muted,
                    );
                    ui_parts::focus_ring(ui, &workspace, 9);
                    ui.add_space(7.0);

                    Frame::new()
                        .fill(p.control)
                        .stroke(Stroke::new(1.0_f32, p.border))
                        .corner_radius(9)
                        .inner_margin(3)
                        .show(ui, |ui| {
                            ui.spacing_mut().item_spacing.x = 1.0;
                            for mode in [Theme::Amethyst, Theme::Moonlight] {
                                let preferred = if mode.is_light() {
                                    self.light_theme
                                } else {
                                    self.dark_theme
                                };
                                let active = self.theme.is_light() == mode.is_light();
                                let (_, rect) = ui.allocate_space(vec2(30.0, 28.0));
                                let button = ui
                                    .interact(
                                        rect,
                                        egui::Id::new(("theme choice", mode.preference())),
                                        Sense::click(),
                                    )
                                    .on_hover_text(preferred.label());
                                let fill = if active {
                                    p.selected
                                } else if button.hovered() {
                                    p.hover
                                } else {
                                    p.control
                                };
                                ui.painter().rect_filled(rect, 6, fill);
                                if active {
                                    let base = rect.center_bottom() - vec2(0.0, 3.0);
                                    ui.painter().line_segment(
                                        [base - vec2(3.0, 0.0), base + vec2(3.0, 0.0)],
                                        Stroke::new(1.5_f32, p.accent),
                                    );
                                }
                                ui_parts::focus_ring(ui, &button, 6);
                                button.widget_info(|| {
                                    egui::WidgetInfo::selected(
                                        egui::WidgetType::Button,
                                        true,
                                        active,
                                        preferred.label(),
                                    )
                                });
                                icons::paint(
                                    ui.painter(),
                                    if mode.is_light() {
                                        Icon::Sun
                                    } else {
                                        Icon::Moon
                                    },
                                    button.rect.center() - vec2(0.0, 1.0),
                                    18.0,
                                    if active { p.accent_ink } else { p.muted },
                                );
                                if button.clicked() {
                                    self.select_theme(ctx, preferred);
                                }
                            }
                        });
                    ui.add_space(7.0);
                    ui.with_layout(Layout::left_to_right(Align::Center), |ui| {
                        let label = if self.sidebar_open {
                            "Collapse sidebar"
                        } else {
                            "Expand sidebar"
                        };
                        let (_, toggle_rect) = ui.allocate_space(vec2(32.0, height));
                        let toggle = ui
                            .interact(toggle_rect, egui::Id::new("sidebar toggle"), Sense::click())
                            .on_hover_text(label);
                        toggle.widget_info(|| {
                            egui::WidgetInfo::selected(
                                egui::WidgetType::Button,
                                true,
                                self.sidebar_open,
                                label,
                            )
                        });
                        ui.painter().rect(
                            toggle_rect,
                            7,
                            if toggle.hovered() { p.hover } else { p.surface },
                            Stroke::new(1.0_f32, p.border),
                            egui::StrokeKind::Inside,
                        );
                        icons::paint(
                            ui.painter(),
                            if self.sidebar_open {
                                Icon::PanelClose
                            } else {
                                Icon::PanelOpen
                            },
                            toggle_rect.center(),
                            21.0,
                            p.text,
                        );
                        ui_parts::focus_ring(ui, &toggle, 7);
                        if toggle.clicked() {
                            self.toggle_sidebar(ctx);
                        }
                        let wide = ui.available_width() >= 205.0;
                        let new_workspace = ui
                            .add(ui_parts::icon_action(
                                ui,
                                if wide { "New workspace" } else { "" },
                                Icon::Plus,
                                false,
                            ))
                            .on_hover_text("New workspace");
                        new_workspace.widget_info(|| {
                            egui::WidgetInfo::labeled(
                                egui::WidgetType::Button,
                                true,
                                "New workspace",
                            )
                        });
                        ui_parts::focus_ring(ui, &new_workspace, 8);
                        if new_workspace.clicked() {
                            self.navigate("New workspace");
                        }
                        if ui.available_width() > 20.0 {
                            let width = 298.0_f32.min(ui.available_width());
                            let hint = if width < 150.0 {
                                "Search"
                            } else {
                                "Search workspace"
                            };
                            let search = ui.add_sized(
                                [width, 34.0],
                                egui::TextEdit::singleline(&mut self.search_query)
                                    .hint_text(hint)
                                    .char_limit(180),
                            );
                            ui_parts::name_editor(&search, "Search workspace", &self.search_query);
                            ui_parts::focus_ring(ui, &search, 7);
                            if ctx.memory(|memory| memory.top_modal_layer().is_none())
                                && ui.input_mut(|input| {
                                    input.consume_key(egui::Modifiers::CTRL, egui::Key::K)
                                })
                            {
                                search.request_focus();
                            }
                            self.search_submit |= search.lost_focus()
                                && ui.input(|input| input.key_pressed(egui::Key::Enter));
                            if search.has_focus()
                                && ui.input(|input| input.key_pressed(egui::Key::Escape))
                            {
                                self.search_query.clear();
                            }
                        }
                    });
                });
            });
    }

    fn landing(&self, ctx: &egui::Context) -> bool {
        let p = palette(ctx);
        egui::CentralPanel::default()
            .frame(Frame::new().fill(p.canvas))
            .show(ctx, |ui| {
                let center = ui.max_rect().center();
                let painter = ui.painter();
                painter.circle_filled(center - vec2(0.0, 18.0), 65.0, p.control);
                icons::paint(
                    painter,
                    Icon::Mark,
                    center - vec2(0.0, 18.0),
                    84.0,
                    p.accent_ink,
                );
                painter.text(
                    center + vec2(0.0, 77.0),
                    Align2::CENTER_CENTER,
                    "Wayfinder",
                    bold(36.0),
                    p.text,
                );
                painter.text(
                    center + vec2(0.0, 113.0),
                    Align2::CENTER_CENTER,
                    "Starting…",
                    FontId::proportional(14.0),
                    p.muted,
                );
                ui.scope_builder(
                    egui::UiBuilder::new().max_rect(Rect::from_center_size(
                        center + vec2(0.0, 150.0),
                        vec2(166.0, 34.0),
                    )),
                    |ui| {
                        let open = ui.add(ui_parts::icon_action(
                            ui,
                            "Continue to Home",
                            Icon::Arrow,
                            true,
                        ));
                        ui_parts::focus_ring(ui, &open, 7);
                        open.clicked()
                    },
                )
                .inner
            })
            .inner
    }

    fn settings(&mut self, ui: &mut Ui) {
        ui_parts::page_heading(
            ui,
            "Settings",
            "Preferences for this Wayfinder installation.",
        );
        ui.horizontal_wrapped(|ui| {
            for (page, title) in [
                (SettingsPage::General, "General"),
                (SettingsPage::Home, "Home"),
                (SettingsPage::Models, "Models"),
                (SettingsPage::Connections, "Connections"),
                (SettingsPage::Assistant, "App assistant"),
            ] {
                ui_parts::tab(ui, &mut self.settings_page, page, title);
            }
        });
        ui.separator();
        ui.add_space(ui_parts::SECTION_GAP - 5.0);
        ui_parts::reveal(ui, "settings section", self.settings_page);
        if self.settings_page == SettingsPage::Home {
            egui::ScrollArea::vertical()
                .id_salt("settings home")
                .show(ui, |ui| {
                    self.home_layout.show(ui);
                    if ui.add(ui_parts::action("Back to Home")).clicked() {
                        self.navigate("Home");
                    }
                });
            return;
        }
        if self.settings_page == SettingsPage::Models {
            egui::ScrollArea::vertical()
                .id_salt("settings models")
                .show(ui, |ui| {
                    self.models.show_settings(ui);
                });
            return;
        }
        if self.settings_page == SettingsPage::Assistant {
            ui_parts::panel(ui, |ui| {
                ui_parts::icon_heading(ui, Icon::Agents, "Wayfinder assistant");
                ui_parts::supporting_text(
                    ui,
                    "Built-in assistant for workspace chat and meeting transcript review.",
                );
                ui.add_space(9.0);
                ui.label("Model and provider");
                ui_parts::supporting_text(
                    ui,
                    "Choose a default in Models or select a model for an individual chat.",
                );
                ui.add_space(9.0);
                let home = ui.add(ui_parts::icon_action(ui, "Open Chats", Icon::Arrow, false));
                ui_parts::focus_ring(ui, &home, 8);
                if home.clicked() {
                    self.navigate("Chats");
                }
            });
            return;
        }
        if self.settings_page == SettingsPage::Connections {
            let mut show_tools = false;
            egui::ScrollArea::vertical()
                .id_salt("connections setup")
                .show(ui, |ui| {
                    ui.horizontal_wrapped(|ui| {
                        ui_parts::choice(ui, &mut self.tool_dependencies, false, "Accounts");
                        ui_parts::choice(
                            ui,
                            &mut self.tool_dependencies,
                            true,
                            "Tool dependencies",
                        );
                    });
                    ui.add_space(12.0);
                    if self.tool_dependencies {
                        tool_library::dependencies(ui);
                    } else if let Some((workspace, home, _)) = self.workspaces.active_home() {
                        ui_parts::supporting_text(ui, format!("Accounts for {workspace}"));
                        ui.add_space(7.0);
                        home.show_google_setup(ui);
                    } else {
                        let workspace = ui_parts::empty_panel(
                            ui,
                            Icon::Connections,
                            "Choose a workspace",
                            "Google account connections are scoped to a workspace.",
                            |ui| {
                                ui.add_space(7.0);
                                let choose = ui.add(ui_parts::icon_action(
                                    ui,
                                    "Choose workspace",
                                    Icon::Layers,
                                    true,
                                ));
                                ui_parts::focus_ring(ui, &choose, 8);
                                choose.clicked().then_some(choose)
                            },
                        );
                        if workspace.is_some_and(|anchor| anchor.clicked()) {
                            self.navigate("Workspaces");
                        }
                    }
                    ui.add_space(12.0);
                    let library = ui.add(ui_parts::icon_action(
                        ui,
                        "Browse tools",
                        Icon::Arrow,
                        false,
                    ));
                    ui_parts::focus_ring(ui, &library, 8);
                    show_tools = library.clicked();
                });
            if show_tools {
                self.current = "Tools";
            }
            return;
        }
        egui::ScrollArea::vertical()
            .id_salt("general settings")
            .show(ui, |ui| {
                ui_parts::panel(ui, |ui| {
                    ui_parts::section_heading(ui, "Appearance");
                    ui_parts::supporting_text(
                        ui,
                        format!("Current theme · {}", self.theme.label()),
                    );
                    for (light, label) in [(false, "Dark themes"), (true, "Light themes")] {
                        ui.add_space(8.0);
                        let picker = egui::ComboBox::new(label, label)
                            .selected_text(
                                if light {
                                    self.light_theme
                                } else {
                                    self.dark_theme
                                }
                                .label(),
                            )
                            .width(210.0_f32.min(ui.available_width() * 0.64))
                            .height(240.0)
                            .show_ui(ui, |ui| {
                                for mode in Theme::all().filter(|mode| mode.is_light() == light) {
                                    ui.horizontal(|ui| {
                                        let (_, swatches) = ui.allocate_space(vec2(36.0, 17.0));
                                        for (index, color) in
                                            mode.swatches().into_iter().enumerate()
                                        {
                                            let dot = swatches.left_center()
                                                + vec2(6.0 + index as f32 * 12.0, 0.0);
                                            ui.painter().circle_filled(dot, 4.5, color);
                                            ui.painter().circle_stroke(
                                                dot,
                                                4.5,
                                                Stroke::new(1.0_f32, palette(ui.ctx()).border),
                                            );
                                        }
                                        let choice =
                                            ui.selectable_label(self.theme == mode, mode.label());
                                        ui_parts::focus_ring(ui, &choice, 5);
                                        if choice.has_focus() && choice.gained_focus() {
                                            choice.scroll_to_me_animation(
                                                None,
                                                egui::style::ScrollAnimation::none(),
                                            );
                                        }
                                        if choice.clicked() {
                                            self.select_theme(ui.ctx(), mode);
                                        }
                                    });
                                }
                            });
                        ui_parts::focus_ring(ui, &picker.response, 8);
                    }
                });
                ui.add_space(ui_parts::SECTION_GAP);
                ui_parts::section_heading(ui, "Tools on this device");
                ui_parts::panel(ui, |ui| {
                    for (index, (page, copy)) in [
                        ("Data", "Storage, retention and backups"),
                        ("Browser Sessions", "Saved browser sessions"),
                        ("Security", "Permissions and approvals"),
                    ]
                    .into_iter()
                    .enumerate()
                    {
                        if index > 0 {
                            ui.separator();
                        }
                        if device_link(ui, page, copy).clicked() {
                            self.current = page;
                            ui.ctx().request_repaint();
                        }
                    }
                });
                ui.add_space(ui_parts::SECTION_GAP);
                ui_parts::panel(ui, |ui| {
                    ui_parts::section_heading(ui, "Shortcuts");
                    ui.add_space(4.0);
                    shortcut_row(ui, "Focus Home search", "Ctrl+K");
                    if cfg!(windows) {
                        shortcut_row(ui, "Toggle fullscreen", "F11");
                    }
                    ui.separator();
                    ui_parts::supporting_text(ui, concat!("Wayfinder ", env!("CARGO_PKG_VERSION")));
                });
            });
    }

    fn select_theme(&mut self, ctx: &egui::Context, mode: Theme) {
        if self.theme == mode {
            return;
        }
        self.theme_transition = (self.theme.is_light() == mode.is_light() && motion::enabled(ctx))
            .then(|| (ctx.input(|input| input.time), palette(ctx)));
        self.theme = mode;
        if mode.is_light() {
            self.light_theme = mode;
        } else {
            self.dark_theme = mode;
        }
        ctx.request_repaint();
    }

    fn save_themes(&self, storage: &mut dyn eframe::Storage) {
        storage.set_string("theme", self.theme.preference().into());
        storage.set_string("light_theme", self.light_theme.preference().into());
        storage.set_string("dark_theme", self.dark_theme.preference().into());
    }

    fn render(&mut self, ctx: &egui::Context, window: Option<&eframe::Frame>) {
        #[cfg(windows)]
        handle_window_shortcuts(ctx);

        if let Some(until) = self.startup_until {
            let remaining = until.saturating_duration_since(Instant::now());
            if !remaining.is_zero() {
                if self.landing(ctx) {
                    self.startup_until = None;
                    ctx.request_repaint();
                }
                ctx.request_repaint_after(remaining);
                return;
            }
            self.startup_until = None;
        }
        if self.workspaces.poll(ctx) {
            ui_parts::clear_dialog_motion(ctx);
            if self.current == "New workspace" {
                self.workspace_details = self.workspaces.active_id().map(str::to_owned);
                self.navigate("Workspaces");
            } else {
                self.navigate("Home");
            }
        }
        let mut browser = std::mem::take(&mut self.workspaces.browser);
        browser.pump(ctx, &mut self.workspaces);
        if browser.has_draft() && ctx.input(|i| i.viewport().close_requested()) {
            self.navigate("Library");
        }
        self.workspaces.browser = browser;
        if ctx.memory(|memory| memory.top_modal_layer().is_none())
            && ctx.input_mut(|input| {
                input.consume_key(egui::Modifiers::CTRL | egui::Modifiers::SHIFT, egui::Key::K)
            })
        {
            self.navigate("Manage");
            self.manage_query.clear();
            self.focus_manage_query = true;
        }
        if self.current == "Home" || self.current == "Activity" {
            self.workspaces.refresh_dashboard(ctx);
        }
        if let Some((started, previous)) = self.theme_transition {
            let progress = motion::progress(ctx, started, motion::THEME);
            self.theme
                .blend_surfaces(ctx, previous, motion::ease_out(progress));
            if progress >= 1.0 {
                self.theme_transition = None;
            }
        }
        let before = self.theme;
        self.sidebar(ctx);
        self.header(ctx);
        let p = palette(ctx);
        egui::CentralPanel::default()
            .frame(
                Frame::new()
                    .fill(p.canvas)
                    .inner_margin(Margin::symmetric(24, 16)),
            )
            .show(ctx, |ui| {
                let route = self.current;
                let workspace = self.workspaces.active_id();
                ui_parts::reveal(ui, "shell page", (route, workspace));
                self.resources
                    .open(resource_library::Kind::for_page(self.current));
                if !self.search_query.trim().is_empty() {
                    self.search_page(ui);
                    return;
                }
                if self.current == "Home" {
                    let projects = self
                        .workspaces
                        .active_id()
                        .map_or_else(Vec::new, |id| self.chats.overview(id));
                    let editor_scope =
                        egui::Id::new(("home workspace", self.workspaces.active_id()));
                    let action =
                        if let Some((name, home, dashboard)) = self.workspaces.active_home() {
                            ui.push_id(editor_scope, |ui| {
                                home.dashboard_page(
                                    ui,
                                    dashboard,
                                    &self.profile_name,
                                    Some(name),
                                    &projects,
                                    &self.home_layout,
                                )
                            })
                            .inner
                        } else {
                            self.home.dashboard_page(
                                ui,
                                &self.dashboard,
                                &self.profile_name,
                                None,
                                &[],
                                &self.home_layout,
                            )
                        };
                    match action {
                        Some(home::HomeAction::Workspaces(anchor)) => {
                            if anchor.clicked() {
                                self.navigate("Workspaces");
                            }
                        }
                        Some(home::HomeAction::Navigate(route)) => {
                            self.navigate(route);
                            ctx.request_repaint();
                        }
                        Some(home::HomeAction::TaskActivity(tab, task)) => {
                            self.navigate("Activity");
                            self.activity.open_tasks(tab, task);
                            ctx.request_repaint();
                        }
                        None => {}
                    }
                    return;
                }
                let width_limit = match self.current {
                    "Chats" => 1380.0,
                    "Tools" => 1360.0,
                    "Activity" | "Manage" | "Library" | "Automations" => 960.0,
                    "Profile" => 560.0,
                    _ => 760.0,
                };
                let size = vec2(ui.available_width().min(width_limit), ui.available_height());
                ui.allocate_ui_with_layout(size, Layout::top_down(Align::Min), |ui| {
                    ui.set_width(size.x);
                    match self.current {
                        "Chats" => {
                            if let (Some(workspace), Some(name)) =
                                (self.workspaces.active_id(), self.workspaces.active_name())
                            {
                                self.chats
                                    .show(ui, workspace, name, window, &mut self.models);
                            } else {
                                ui_parts::page_heading(
                                    ui,
                                    "Chats",
                                    "Choose a workspace to start a conversation.",
                                );
                                if ui.add(ui_parts::action("Open Workspaces")).clicked() {
                                    self.navigate("Workspaces");
                                }
                            }
                        }
                        "Workspaces" => {
                            if organisation_ui::workspaces(
                                ui,
                                &mut self.workspaces,
                                &mut self.workspace_details,
                            ) {
                                self.navigate("New workspace");
                            }
                        }
                        "New workspace" => {
                            if self.workspaces.show_new_page(ui) {
                                self.navigate("Workspaces");
                            }
                        }
                        "Manage" => self.manage(ui),
                        "Memory" => {
                            ui_parts::page_intro(
                                ui,
                                "Memory",
                                "Remember, recall or forget notes in the active workspace.",
                                self.workspaces.active_name(),
                            );
                            ui_parts::panel(ui, |ui| {
                                ui_parts::section_heading(ui, "Workspace memory commands");
                                ui_parts::supporting_text(
                                    ui,
                                    "/remember <note> · /recall <words> · /forget <id>",
                                );
                                let assistant = ui.add(ui_parts::icon_action(
                                    ui,
                                    "Open Assistant",
                                    Icon::Chat,
                                    true,
                                ));
                                ui_parts::focus_ring(ui, &assistant, 8);
                                if assistant.clicked() {
                                    self.navigate("Chats");
                                }
                            });
                        }
                        "Settings" => self.settings(ui),
                        "Activity" => {
                            if self
                                .activity
                                .show(ui, &self.workspaces)
                                .is_some_and(|anchor| anchor.clicked())
                            {
                                self.navigate("Workspaces");
                            }
                        }
                        "Profile" => {
                            ui_parts::page_heading(ui, "Profile", "Local display preferences");
                            ui_parts::panel(ui, |ui| {
                                let label =
                                    ui.label(RichText::new("Display name").font(bold(16.0)));
                                ui.add_space(4.0);
                                let input = ui
                                    .add(
                                        egui::TextEdit::singleline(&mut self.profile_name)
                                            .desired_width(ui.available_width().min(308.0))
                                            .char_limit(48)
                                            .hint_text(RichText::new("Optional").color(p.muted))
                                            .margin(Margin::symmetric(10, 7)),
                                    )
                                    .labelled_by(label.id);
                                ui_parts::focus_ring(ui, &input, 6);
                                ui_parts::supporting_text(ui, "Shown in your greeting on Home.");
                            });
                        }
                        "Connections" => {
                            self.settings_page = SettingsPage::Connections;
                            self.tool_dependencies = false;
                            self.current = "Settings";
                            self.settings(ui);
                        }
                        "Library" => {
                            organisation_ui::library(ui, window, &mut self.workspaces);
                        }
                        "Tools" => {
                            if let Some(destination) =
                                self.tools
                                    .show(ui, self.workspaces.active_name(), &self.resources)
                            {
                                self.current = destination;
                            }
                        }
                        page => {
                            if let Some(destination) =
                                pages::show(ui, page, &self.workspaces, &self.resources)
                            {
                                self.current = destination;
                            }
                        }
                    }
                });
            });
        self.workspaces.create_dialog(ctx);
        ui_parts::finish_dialog_motion(ctx);
        if self.theme != before && self.theme_transition.is_none() {
            self.theme.apply(ctx);
        }
    }
}

impl eframe::App for Shell {
    fn update(&mut self, ctx: &egui::Context, frame: &mut eframe::Frame) {
        let now = Instant::now();
        if self.next_motion_check.is_none_or(|next| now >= next) {
            let active = native::animations_enabled();
            if motion::enabled(ctx) != active {
                motion::set_enabled(ctx, active);
            }
            self.next_motion_check = Some(now + Duration::from_millis(250));
        }
        ctx.request_repaint_after(Duration::from_millis(250));
        let before = self.theme;
        self.render(ctx, Some(frame));
        if self.theme != before
            && let Some(storage) = frame.storage_mut()
        {
            self.save_themes(storage);
            storage.flush();
        }
    }

    fn save(&mut self, storage: &mut dyn eframe::Storage) {
        storage.set_string("model_picker", self.models.save());
        storage.set_string("workspace_projects", self.chats.save());
        storage.set_string("home_layout", self.home_layout.save());
        storage.set_string("sidebar_open", self.sidebar_open.to_string());
        storage.set_string("sidebar_width", self.sidebar_width.round().to_string());
        self.save_themes(storage);
        storage.set_string("profile_name", self.profile_name.trim().to_owned());
    }

    fn persist_egui_memory(&self) -> bool {
        false
    }
}

fn shortcut_row(ui: &mut Ui, label: &str, keys: &str) {
    let p = palette(ui.ctx());
    ui.horizontal(|ui| {
        ui.label(label);
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            Frame::new()
                .fill(p.subtle)
                .stroke(Stroke::new(1.0_f32, p.border))
                .corner_radius(5)
                .inner_margin(Margin::symmetric(7, 3))
                .show(ui, |ui| {
                    ui.label(RichText::new(keys).size(12.0).color(p.muted))
                });
        });
    });
}

fn device_link(ui: &mut Ui, title: &str, copy: &str) -> Response {
    let p = palette(ui.ctx());
    let (rect, response) = ui.allocate_exact_size(vec2(ui.available_width(), 56.0), Sense::click());
    response.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, true, title));
    if response.hovered() {
        ui.painter().rect_filled(rect, 7, p.hover);
    }
    ui_parts::focus_ring(ui, &response, 7);
    let icon = rect.left_center() + vec2(18.0, 0.0);
    ui.painter()
        .rect_filled(Rect::from_center_size(icon, vec2(29.0, 29.0)), 6, p.subtle);
    icons::paint(ui.painter(), Icon::page(title), icon, 18.0, p.accent_ink);
    ui.painter().text(
        icon + vec2(23.0, -8.0),
        Align2::LEFT_CENTER,
        title,
        bold(13.0),
        p.text,
    );
    let description = ui_parts::ellipsized(
        ui,
        copy,
        FontId::proportional(12.0),
        p.muted,
        (rect.width() - 76.0).max(1.0),
    );
    let position = icon + vec2(23.0, 9.0 - description.size().y / 2.0);
    ui.painter().galley(position, description, p.muted);
    icons::paint(
        ui.painter(),
        Icon::Next,
        rect.right_center() - vec2(12.0, 0.0),
        15.0,
        p.muted,
    );
    response
}

fn paint_rail_label(
    ui: &Ui,
    rect: Rect,
    start: Pos2,
    text: &str,
    font: FontId,
    opacity: f32,
    color: Color32,
) {
    if opacity > 0.0 {
        ui.painter().with_clip_rect(rect.shrink(2.0)).text(
            start - vec2((1.0 - opacity) * 4.0, 0.0),
            Align2::LEFT_CENTER,
            text,
            font,
            color.gamma_multiply(opacity),
        );
    }
}

fn nav(ui: &mut Ui, label: &str, selected: bool, opacity: f32, height: f32) -> Response {
    let p = palette(ui.ctx());
    let (rect, response) =
        ui.allocate_exact_size(vec2(ui.available_width(), height), Sense::click());
    response.widget_info(|| {
        egui::WidgetInfo::selected(egui::WidgetType::Button, true, selected, label)
    });
    let hover = ui.ctx().animate_bool_with_time(
        response.id.with("navigation feedback"),
        response.hovered() || response.has_focus(),
        ui.style().animation_time * 0.7,
    );
    if selected {
        ui.painter().rect(
            rect,
            7,
            p.selected,
            Stroke::new(1.0_f32, theme::tint(p.border, p.accent, 0.22)),
            egui::StrokeKind::Inside,
        );
    } else if hover > 0.0 {
        ui.painter()
            .rect_filled(rect, 7, p.hover.gamma_multiply(hover));
    }
    ui_parts::focus_ring(ui, &response, 7);
    let center = rect.left_center() + vec2(22.0, 0.0);
    icons::paint(
        ui.painter(),
        Icon::page(label),
        center,
        20.0,
        if selected { p.accent_ink } else { p.muted },
    );
    let text_rect = rect;
    paint_rail_label(
        ui,
        text_rect,
        center + vec2(18.0, 0.0),
        label,
        if selected {
            bold(13.0)
        } else {
            FontId::proportional(13.0)
        },
        opacity,
        p.text,
    );
    if opacity < 0.4 {
        response.on_hover_text(label)
    } else {
        response
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn test_shell(ctx: &egui::Context) -> Shell {
        configure_ui(ctx);
        Theme::Amethyst.apply(ctx);
        ctx.style_mut(|style| style.animation_time = 0.0);
        Shell {
            chats: chat_page::Chats::default(),
            models: chat_page::Models::default(),
            workspace_details: None,
            search_query: String::new(),
            search_submit: false,
            capability_group_open: false,
            home_layout: home::HomeLayout::default(),
            manage_group: 0,
            manage_query: String::new(),
            focus_manage_query: false,

            sidebar_open: true,
            sidebar_width: SIDEBAR_DEFAULT,
            sidebar_drawn: SIDEBAR_DEFAULT,
            sidebar_drag: None,
            sidebar_transition: None,
            theme: Theme::Amethyst,
            light_theme: Theme::Moonlight,
            dark_theme: Theme::Amethyst,
            next_motion_check: None,
            theme_transition: None,
            profile_name: String::new(),
            workspaces: workspaces::Workspaces::new(workspace_store::StoreClient::in_memory()),
            activity: activity::Activity::default(),
            settings_page: SettingsPage::General,
            tool_dependencies: false,
            tools: tool_library::ToolLibrary::default(),
            resources: resource_library::ResourceLibrary::default(),
            startup_until: None,
            dashboard: home::DashboardSnapshot::default(),
            home: home::Home::default(),
            current: "Home",
        }
    }

    #[test]
    fn sidebar_reversal_reuses_last_geometry_and_reduced_motion_settles() {
        let ctx = egui::Context::default();
        let mut shell = test_shell(&ctx);
        motion::set_enabled(&ctx, true);
        let run = |shell: &mut Shell, time, toggle| {
            let _ = ctx.run(
                egui::RawInput {
                    time: Some(time),
                    ..Default::default()
                },
                |ctx| {
                    if toggle {
                        shell.toggle_sidebar(ctx);
                    }
                    shell.sidebar(ctx);
                },
            );
            shell.sidebar_drawn
        };
        assert_eq!(run(&mut shell, 0.00, true), SIDEBAR_DEFAULT);
        let middle = run(&mut shell, 0.10, false);
        assert!(middle > SIDEBAR_COMPACT && middle < SIDEBAR_DEFAULT);
        assert_eq!(run(&mut shell, 0.11, true), middle);
        assert!(run(&mut shell, 0.17, false) > middle);
        motion::set_enabled(&ctx, false);
        assert_eq!(run(&mut shell, 0.18, false), SIDEBAR_DEFAULT);
        assert!(shell.sidebar_transition.is_none());
    }

    #[test]
    fn tool_library_search_details_and_back_work_at_minimum_size() {
        let ctx = egui::Context::default();
        let mut shell = test_shell(&ctx);
        shell.current = "Tools";
        let frame = |shell: &mut Shell, events| {
            ctx.run(
                egui::RawInput {
                    screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(700.0, 520.0))),
                    events,
                    ..Default::default()
                },
                |ctx| shell.render(ctx, None),
            )
        };
        let key = |key| egui::Event::Key {
            key,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: egui::Modifiers::NONE,
        };
        let click = |shell: &mut Shell, pos| {
            let mut results = None;
            for pressed in [true, false] {
                results = Some(frame(
                    shell,
                    vec![
                        egui::Event::PointerMoved(pos),
                        egui::Event::PointerButton {
                            pos,
                            button: egui::PointerButton::Primary,
                            pressed,
                            modifiers: egui::Modifiers::NONE,
                        },
                    ],
                ));
            }
            results.unwrap()
        };
        let initial = frame(&mut shell, vec![]);
        assert!(contains_label(&initial, "7 tool groups"));
        click(
            &mut shell,
            label_center(&initial, "Search groups and actions"),
        );
        let filtered = frame(&mut shell, vec![egui::Event::Text("GMAIL.SEND".into())]);
        assert!(contains_label(&filtered, "1 tool group"));
        assert!(contains_label(&filtered, "Gmail"));
        click(&mut shell, label_center(&filtered, "Details"));
        let details = frame(&mut shell, vec![]);
        assert!(contains_label(&details, "gmail.send"));
        assert!(contains_label(&details, "Approval required"));
        frame(&mut shell, vec![key(egui::Key::Escape)]);
        let restored = frame(&mut shell, vec![]);
        assert!(contains_label(&restored, "1 tool group"));
        let _ = frame(&mut shell, vec![key(egui::Key::Enter)]);
        let details = frame(&mut shell, vec![]);
        assert!(contains_label(&details, "gmail.send"));
        click(&mut shell, label_center(&details, "Manage connections"));
        let settings = frame(&mut shell, vec![]);
        assert!(contains_label(&settings, "Choose a workspace"));
        let dependencies = click(&mut shell, label_center(&settings, "Tool dependencies"));
        assert!(contains_label(
            &dependencies,
            "Google Workspace dependencies"
        ));
    }

    #[test]
    fn library_preview_is_plain_text_and_escape_returns_at_minimum_size() {
        let ctx = egui::Context::default();
        let mut shell = test_shell(&ctx);
        shell.current = "Library";
        let frame = |shell: &mut Shell, events| {
            ctx.run(
                egui::RawInput {
                    screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(700.0, 520.0))),
                    events,
                    ..Default::default()
                },
                |ctx| shell.render(ctx, None),
            )
        };
        let empty = frame(&mut shell, vec![]);
        assert!(contains_label(&empty, "No documents yet"));
        shell
            .workspaces
            .send(workspace_store::Request::Create("Research".into()));
        let _ = frame(&mut shell, vec![]);
        shell.current = "Library";
        let active = shell.workspaces.active_id().unwrap().to_owned();
        let item = library::Item {
            id: "b".repeat(32),
            workspace: active,
            workspace_name: "Research".into(),
            name: "meeting-notes.txt".into(),
            format: "txt".into(),
            origin: "imported".into(),
            source_name: None,
            source_task: None,
            created: 1,
            updated: 1,
            opened: None,
            favorite: false,
            trashed: None,
            revision: 1,
            version: "c".repeat(32),
            bytes: 22,
            excerpt: String::new(),
            collections: vec![],
        };
        shell.workspaces.management =
            Some(workspace_store::ManagementReply::Library(library::Reply {
                document: Some(library::Document {
                    item,
                    text: "<b>Supplier review</b>".into(),
                    warning: None,
                }),
                ..Default::default()
            }));
        let preview = frame(&mut shell, vec![]);
        assert!(contains_label(&preview, "<b>Supplier review</b>"));
        assert!(contains_label(&preview, "Back to Library"));
        let _ = frame(
            &mut shell,
            vec![egui::Event::Key {
                key: egui::Key::Escape,
                physical_key: None,
                pressed: true,
                repeat: false,
                modifiers: egui::Modifiers::NONE,
            }],
        );
        assert!(shell.workspaces.browser.document.is_none());
    }

    #[cfg(windows)]
    #[test]
    fn f11_toggles_fullscreen_once_per_press() {
        let ctx = egui::Context::default();
        let mut shell = test_shell(&ctx);
        shell.current = "Activity";
        let mut frame = |fullscreen, pressed, modifiers| {
            let mut input = egui::RawInput {
                screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(1200.0, 800.0))),
                events: vec![egui::Event::Key {
                    key: egui::Key::F11,
                    physical_key: None,
                    pressed,
                    repeat: false,
                    modifiers,
                }],
                ..Default::default()
            };
            input
                .viewports
                .get_mut(&egui::ViewportId::ROOT)
                .unwrap()
                .fullscreen = Some(fullscreen);
            let output = ctx.run(input, |ctx| shell.render(ctx, None));
            output.viewport_output[&egui::ViewportId::ROOT]
                .commands
                .iter()
                .filter_map(|command| match command {
                    egui::ViewportCommand::Fullscreen(fullscreen) => Some(*fullscreen),
                    _ => None,
                })
                .collect::<Vec<_>>()
        };
        let none = egui::Modifiers::NONE;
        assert_eq!(frame(false, true, none), [true]);
        assert!(frame(true, true, none).is_empty());
        assert!(frame(true, false, none).is_empty());
        assert_eq!(frame(true, true, none), [false]);
        assert!(frame(false, false, none).is_empty());
        assert!(frame(false, true, egui::Modifiers::SHIFT).is_empty());
        assert_eq!(shell.current, "Activity");
    }

    #[test]
    fn redesigned_navigation_opens_menus_and_returns_home() {
        let ctx = egui::Context::default();
        let mut shell = test_shell(&ctx);
        let frame = |shell: &mut Shell, events| {
            ctx.run(
                egui::RawInput {
                    screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(1200.0, 800.0))),
                    events,
                    ..Default::default()
                },
                |ctx| shell.render(ctx, None),
            )
        };
        shell.startup_until = Some(Instant::now() + Duration::from_secs(2));
        let landing = frame(&mut shell, vec![]);
        assert!(contains_label(&landing, "Starting…"));
        assert!(!contains_label(&landing, "Running Tasks"));
        shell.startup_until = Some(Instant::now());
        let initial = frame(&mut shell, vec![]);
        assert!(!contains_label(&initial, "Starting…"));
        let click = |shell: &mut Shell, pos| {
            let _ = frame(shell, vec![egui::Event::PointerMoved(pos)]);
            for pressed in [true, false] {
                let _ = frame(
                    shell,
                    vec![
                        egui::Event::PointerMoved(pos),
                        egui::Event::PointerButton {
                            pos,
                            button: egui::PointerButton::Primary,
                            pressed,
                            modifiers: egui::Modifiers::NONE,
                        },
                    ],
                );
            }
            frame(shell, vec![])
        };
        let activity = click(&mut shell, label_center(&initial, "Running Tasks"));
        assert_eq!(shell.current, "Activity");
        assert!(contains_label(&activity, "History"));
        let _ = click(&mut shell, label_center(&activity, "Home"));
        let center = |id| {
            ctx.read_response(egui::Id::new(id))
                .expect("control rendered")
                .rect
                .center()
        };
        let collapsed = click(&mut shell, center("sidebar toggle"));
        assert!(!shell.sidebar_open);
        assert!(!contains_label(&collapsed, "Library"));
        for _ in 0..30 {
            let _ = frame(&mut shell, vec![]);
        }
        let target = center("sidebar toggle");
        let restored = click(&mut shell, target);
        assert!(
            shell.sidebar_open,
            "expand at {target:?}, control now {:?}",
            center("sidebar toggle")
        );
        let _ = label_center(&restored, "Library");
        assert!((shell.sidebar_drawn - SIDEBAR_DEFAULT).abs() < 0.1);

        let _ = frame(&mut shell, vec![]);
        let start = center("sidebar divider");
        let end = start + vec2(34.0, 0.0);
        let _ = frame(&mut shell, vec![egui::Event::PointerMoved(start)]);
        let _ = frame(
            &mut shell,
            vec![egui::Event::PointerButton {
                pos: start,
                button: egui::PointerButton::Primary,
                pressed: true,
                modifiers: egui::Modifiers::NONE,
            }],
        );
        let _ = frame(&mut shell, vec![egui::Event::PointerMoved(end)]);
        let _ = frame(
            &mut shell,
            vec![egui::Event::PointerButton {
                pos: end,
                button: egui::PointerButton::Primary,
                pressed: false,
                modifiers: egui::Modifiers::NONE,
            }],
        );
        assert!(shell.sidebar_open);
        assert!(
            (shell.sidebar_width - (SIDEBAR_DEFAULT + 34.0)).abs() < 2.0,
            "expected drag from {start:?} to {end:?} to resize, actual {}",
            shell.sidebar_width
        );
        let resized_toggle = center("sidebar toggle");
        click(&mut shell, resized_toggle);
        assert!(!shell.sidebar_open, "collapse toggle at {resized_toggle:?}");
        let _ = frame(&mut shell, vec![]);
        let compact_toggle = center("sidebar toggle");
        click(&mut shell, compact_toggle);
        assert!(shell.sidebar_open, "expand toggle at {compact_toggle:?}");
        let _ = frame(&mut shell, vec![]);
        assert!((shell.sidebar_drawn - shell.sidebar_width).abs() < 0.1);
        let expanded_width = shell.sidebar_width;
        ctx.memory_mut(|memory| memory.request_focus(egui::Id::new("sidebar divider")));
        let _ = frame(&mut shell, vec![]);
        let _ = frame(&mut shell, vec![]);
        for (key, expected) in [
            (egui::Key::ArrowLeft, expanded_width - 12.0),
            (egui::Key::ArrowRight, expanded_width),
        ] {
            for pressed in [true, false] {
                let _ = frame(
                    &mut shell,
                    vec![egui::Event::Key {
                        key,
                        physical_key: None,
                        pressed,
                        repeat: false,
                        modifiers: egui::Modifiers::NONE,
                    }],
                );
            }
            assert!(
                (shell.sidebar_width - expected).abs() < 0.1,
                "{key:?}: {}",
                shell.sidebar_width
            );
        }

        let home = frame(&mut shell, vec![]);
        let workspace_page = click(&mut shell, label_center(&home, "Choose workspace"));
        assert_eq!(shell.current, "Workspaces");
        assert!(contains_label(
            &workspace_page,
            "Create a workspace to get started."
        ));
        click(&mut shell, label_center(&workspace_page, "New workspace"));
        assert_eq!(shell.current, "New workspace");
        let input = frame(&mut shell, vec![egui::Event::Text("Research".into())]);
        click(&mut shell, label_center(&input, "Create workspace"));
        assert_eq!(shell.workspaces.active_name(), Some("Research"));
        shell.navigate("Chats");
        let chat = frame(&mut shell, vec![]);
        assert!(contains_label(&chat, "New chat"));
        assert!(contains_label(&chat, "Select model"));
        shell.search_query = "Settings".into();
        shell.search_submit = true;
        let _ = frame(&mut shell, vec![]);
        assert_eq!(shell.current, "Settings");
        shell.navigate("Activity");
        shell.activity.open_scope(false);
        let global = frame(&mut shell, vec![]);
        assert!(contains_label(&global, "All workspaces"));
        assert!(contains_label(&global, "Workspace created"));
        let scoped = click(&mut shell, label_center(&global, "Current workspace"));
        assert!(contains_label(&scoped, "Research"));
        let _ = click(&mut shell, label_center(&scoped, "Table"));
        let minimum = Rect::from_min_size(Pos2::ZERO, vec2(700.0, 520.0));
        let mut minimum_frame = || {
            ctx.run(
                egui::RawInput {
                    screen_rect: Some(minimum),
                    ..Default::default()
                },
                |ctx| shell.render(ctx, None),
            )
        };
        let _ = minimum_frame();
        let narrow = minimum_frame();
        assert!(
            narrow.shapes.iter().any(|shape| matches!(&shape.shape,
                Shape::Text(text) if text.galley.text() == "Event type"
                    && minimum.contains_rect(text.visual_bounding_rect())
                    && shape.clip_rect.contains_rect(text.visual_bounding_rect()))),
            "the Activity table must fit inside the full shell at minimum width",
        );

        shell.navigate("New workspace");
        let _ = frame(&mut shell, vec![]);
        let typed = frame(&mut shell, vec![egui::Event::Text("Design".into())]);
        click(&mut shell, label_center(&typed, "Create workspace"));
        shell.navigate("Workspaces");
        let detail = frame(&mut shell, vec![]);
        click(&mut shell, label_center(&detail, "All workspaces"));
        let list = frame(&mut shell, vec![]);
        let selected = click(&mut shell, label_center(&list, "Research"));
        click(&mut shell, label_center(&selected, "Activate workspace"));
        assert_eq!(shell.workspaces.active_name(), Some("Research"));
        shell.navigate("Workspaces");
        let detail = frame(&mut shell, vec![]);
        click(&mut shell, label_center(&detail, "All workspaces"));
        let list = frame(&mut shell, vec![]);
        let selected = click(&mut shell, label_center(&list, "Design"));
        let settings = click(&mut shell, label_center(&selected, "settings"));
        let review = click(&mut shell, label_center(&settings, "Archive workspace…"));
        click(&mut shell, label_center(&review, "Confirm archive"));
        assert_eq!(shell.workspaces.count(), 1);
        assert_eq!(shell.workspaces.active_name(), Some("Research"));
        shell.navigate("Home");

        let closed = frame(&mut shell, vec![]);
        assert!(!contains_label(&closed, "Tools"));
        let manage = click(&mut shell, label_center(&closed, "Manage"));
        let expanded = click(
            &mut shell,
            label_center(&manage, "Assistant & capabilities"),
        );
        click(&mut shell, label_center(&expanded, "Tools"));
        assert_eq!(shell.current, "Tools");

        let profile = click(&mut shell, pos2(1158.0, 29.0));
        assert_eq!(shell.current, "Profile");
        let surface = palette(&ctx).surface;
        assert!(
            profile.shapes.iter().any(|shape| matches!(&shape.shape,
            Shape::Rect(rect) if rect.fill == surface && (rect.rect.width() - 560.0).abs() <= 1.5))
        );
        let manage = click(&mut shell, label_center(&profile, "Manage"));
        let preferences = click(&mut shell, label_center(&manage, "App preferences"));
        let settings = click(&mut shell, label_center(&preferences, "Settings"));
        assert_eq!(shell.current, "Settings");
        let connections = click(&mut shell, label_center(&settings, "Connections"));
        assert!(contains_label(&connections, "Connect Gmail"));
        assert!(contains_label(&connections, "Check connection"));
        click(&mut shell, label_center(&connections, "Wayfinder"));
        assert_eq!(shell.current, "Home");

        let theme_position = |mode: Theme| {
            ctx.read_response(egui::Id::new(("theme choice", mode.preference())))
                .expect("theme control was rendered")
                .rect
                .center()
        };
        let light = click(&mut shell, theme_position(Theme::Moonlight));
        assert_eq!(shell.theme, Theme::Moonlight);
        assert!(!ctx.style().visuals.dark_mode);
        assert!(!contains_label(&light, "Message Wayfinder…"));
        let cards = click(&mut shell, label_center(&light, "Running Tasks"));
        assert!(contains_label(&cards, "History"));
        click(&mut shell, theme_position(Theme::Amethyst));
        assert_eq!(shell.theme, Theme::Amethyst);
        assert!(ctx.style().visuals.dark_mode);

        let home = frame(&mut shell, vec![]);
        let manage = click(&mut shell, label_center(&home, "Manage"));
        let settings = click(&mut shell, label_center(&manage, "Settings"));
        let general = click(&mut shell, label_center(&settings, "General"));
        let picker = click(&mut shell, label_center(&general, "Moonlight Silver"));
        click(&mut shell, label_center(&picker, "Ayu Light"));
        let ayu = Theme::from_preference(Some("ayu-light"));
        assert_eq!(shell.theme, ayu);
        assert_eq!(shell.light_theme, ayu);
        click(&mut shell, theme_position(Theme::Amethyst));
        assert_eq!(shell.theme, Theme::Amethyst);
        click(&mut shell, theme_position(Theme::Moonlight));
        assert_eq!(shell.theme, ayu);
        click(&mut shell, theme_position(Theme::Amethyst));
        let settings = frame(&mut shell, vec![]);
        click(&mut shell, label_center(&settings, "Wayfinder"));

        let compact_home = |shell: &mut Shell, events| {
            ctx.run(
                egui::RawInput {
                    screen_rect: Some(minimum),
                    events,
                    ..Default::default()
                },
                |ctx| shell.render(ctx, None),
            )
        };
        let _ = compact_home(&mut shell, vec![]);
        let home = compact_home(&mut shell, vec![]);
        assert!(home.shapes.iter().any(|shape| matches!(&shape.shape,
            Shape::Text(text) if matches!(text.galley.text(), "Search workspace" | "Search")
                && shape.clip_rect.contains_rect(text.visual_bounding_rect()))));
        let _ = compact_home(
            &mut shell,
            vec![egui::Event::Key {
                key: egui::Key::K,
                physical_key: None,
                pressed: true,
                repeat: false,
                modifiers: egui::Modifiers::CTRL,
            }],
        );
        let searching = compact_home(&mut shell, vec![egui::Event::Text("research".into())]);
        assert!(contains_label(&searching, "Search"));
        assert!(contains_label(&searching, "Research  ·  Workspace"));
    }

    fn label_center(frame: &egui::FullOutput, label: &str) -> Pos2 {
        frame
            .shapes
            .iter()
            .find_map(|shape| match &shape.shape {
                Shape::Text(text) if text.galley.text() == label => {
                    Some(text.visual_bounding_rect().center())
                }
                _ => None,
            })
            .unwrap_or_else(|| panic!("{label} was not rendered"))
    }

    fn contains_label(frame: &egui::FullOutput, label: &str) -> bool {
        frame
            .shapes
            .iter()
            .any(|shape| matches!(&shape.shape, Shape::Text(text) if text.galley.text() == label))
    }
}
