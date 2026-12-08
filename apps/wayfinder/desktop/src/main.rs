#![cfg_attr(all(target_os = "windows", not(test)), windows_subsystem = "windows")]

mod activity;
mod brand;
mod home;
mod native;
mod pages;
mod theme;
mod ui_parts;
mod workspace_store;
mod workspaces;

use std::time::{Duration, Instant};

use theme::{Theme, palette};

use eframe::egui::{
    self, Align, Align2, Button, Color32, ColorImage, CornerRadius, FontData, FontFamily, FontId,
    Frame, Layout, Margin, Pos2, Rect, Response, RichText, Sense, Shape, Stroke, TextureHandle, Ui,
    Vec2, pos2, vec2,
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

    let animation_time = if native::animations_enabled() {
        0.17
    } else {
        0.0
    };
    ctx.all_styles_mut(|style| {
        style.spacing.button_padding = vec2(9.0, 4.0);
        style.animation_time = animation_time;
    });
}

struct Shell {
    logo: TextureHandle,
    agents_open: bool,
    sidebar_open: bool,
    theme: Theme,
    theme_changed_at: Option<f64>,
    profile_name: String,
    workspaces: workspaces::Workspaces,
    activity: activity::Activity,
    connections_settings: bool,
    startup_until: Option<Instant>,
    dashboard: home::DashboardSnapshot,
    home: home::Home,
    current: &'static str,
}

impl Shell {
    fn new(cc: &eframe::CreationContext<'_>) -> Self {
        configure_ui(&cc.egui_ctx);
        let preference = cc.storage.and_then(|storage| storage.get_string("theme"));
        let theme = Theme::from_preference(preference.as_deref());
        theme.apply(&cc.egui_ctx);
        let logo = cc.egui_ctx.load_texture(
            "Wayfinder W mark",
            ColorImage::from_rgba_unmultiplied([128, 128], &brand::logo(128)),
            egui::TextureOptions::LINEAR,
        );
        Self {
            logo,
            agents_open: false,
            sidebar_open: cc
                .storage
                .and_then(|storage| storage.get_string("sidebar_open"))
                .as_deref()
                != Some("false"),
            theme,
            theme_changed_at: None,
            profile_name: cc
                .storage
                .and_then(|storage| storage.get_string("profile_name"))
                .unwrap_or_default(),
            workspaces: workspaces::Workspaces::new(workspace_store::StoreClient::start(
                cc.egui_ctx.clone(),
            )),
            activity: activity::Activity::default(),
            connections_settings: false,
            startup_until: Some(Instant::now() + Duration::from_secs(2)),
            dashboard: home::DashboardSnapshot::default(),
            home: home::Home::default(),
            current: "Home",
        }
    }

    fn sidebar(&mut self, ctx: &egui::Context) {
        let p = palette(ctx);
        let expanded_width = (ctx.content_rect().width() * 0.19).clamp(188.0, 236.0);
        let expansion = ctx.animate_bool_with_easing(
            egui::Id::new("sidebar width"),
            self.sidebar_open,
            egui::emath::easing::quadratic_out,
        );
        let width = egui::lerp(58.0..=expanded_width, expansion);
        let show_labels = self.sidebar_open && expansion >= 0.91;
        egui::SidePanel::left("navigation")
            .resizable(false)
            .show_separator_line(false)
            .exact_width(width)
            .frame(Frame::new().fill(p.sidebar).inner_margin(Margin {
                left: 8,
                right: 14,
                top: 8,
                bottom: 8,
            }))
            .show(ctx, |ui| {
                let edge = ui.max_rect().right_center() + vec2(7.0, 0.0);
                let grip_rect = Rect::from_center_size(edge, vec2(14.0, 52.0));
                let label = if self.sidebar_open {
                    "Collapse sidebar"
                } else {
                    "Expand sidebar"
                };
                let grip = ui
                    .interact(
                        grip_rect,
                        ui.id().with("sidebar edge"),
                        Sense::click_and_drag(),
                    )
                    .on_hover_cursor(egui::CursorIcon::ResizeHorizontal)
                    .on_hover_text(label);
                grip.widget_info(|| {
                    egui::WidgetInfo::labeled(egui::WidgetType::Button, true, label)
                });
                if grip.clicked() {
                    self.sidebar_open = !self.sidebar_open;
                    ctx.request_repaint();
                } else if grip.dragged()
                    && let Some(origin) = ui.input(|input| input.pointer.press_origin())
                    && let Some(pointer) = grip.interact_pointer_pos()
                {
                    let distance = pointer.x - origin.x;
                    if distance.abs() >= 16.0 {
                        let open = distance > 0.0;
                        if self.sidebar_open != open {
                            self.sidebar_open = open;
                            ctx.request_repaint();
                        }
                    }
                }
                ui.painter().vline(
                    grip_rect.right() - 1.0,
                    ui.max_rect().y_range(),
                    Stroke::new(1.0_f32, p.border),
                );
                ui.painter().rect_filled(
                    grip_rect,
                    5,
                    if grip.hovered() || grip.dragged() {
                        p.hover
                    } else {
                        p.sidebar
                    },
                );
                ui.painter().rect_stroke(
                    grip_rect,
                    5,
                    Stroke::new(1.0_f32, p.border),
                    egui::StrokeKind::Inside,
                );
                let direction = if self.sidebar_open { -1.0 } else { 1.0 };
                ui.painter().add(Shape::line(
                    vec![
                        edge + vec2(-direction * 2.0, -4.0),
                        edge + vec2(direction * 2.0, 0.0),
                        edge + vec2(-direction * 2.0, 4.0),
                    ],
                    Stroke::new(1.5_f32, p.muted),
                ));
                ui_parts::focus_ring(ui, &grip, 5);

                let (rect, brand) =
                    ui.allocate_exact_size(vec2(ui.available_width(), 54.0), Sense::click());
                brand.widget_info(|| {
                    egui::WidgetInfo::labeled(egui::WidgetType::Button, true, "Wayfinder home")
                });
                if brand.hovered() {
                    ui.painter().rect_filled(rect, 8, p.hover);
                }
                ui_parts::focus_ring(ui, &brand, 8);
                if brand.clicked() {
                    self.current = "Home";
                }
                let logo_center = rect.left_center() + vec2(21.0, 0.0);
                ui.painter().image(
                    self.logo.id(),
                    Rect::from_center_size(logo_center, vec2(32.0, 32.0)),
                    Rect::from_min_max(Pos2::ZERO, pos2(1.0, 1.0)),
                    Color32::WHITE,
                );
                if show_labels {
                    ui.painter().text(
                        logo_center + vec2(26.0, 0.0),
                        Align2::LEFT_CENTER,
                        "Wayfinder",
                        bold(20.0),
                        p.text,
                    );
                }

                let compact = ui.available_height() < 500.0;
                let row = if compact { 34.0 } else { 38.0 };
                let child = if compact { 27.0 } else { 32.0 };
                ui.add_space(if compact { 4.0 } else { 10.0 });
                for label in ["Home", "Activity", "Artifacts", "Automations"] {
                    if nav(ui, label, self.current == label, show_labels, false, row).clicked() {
                        self.current = label;
                    }
                }
                ui.add_space(if compact { 2.0 } else { 6.0 });
                ui.separator();
                ui.add_space(2.0);
                let agent_section = matches!(self.current, "Agents" | "Skills" | "Tools");
                let agents = nav(
                    ui,
                    "Agents",
                    agent_section && !self.agents_open,
                    show_labels,
                    false,
                    row,
                );
                if show_labels {
                    chevron(
                        ui,
                        agents.rect.right_center() - vec2(15.0, 0.0),
                        self.agents_open,
                        p.muted,
                    );
                }
                if agents.clicked() {
                    if self.sidebar_open {
                        self.agents_open = !self.agents_open;
                    } else {
                        self.sidebar_open = true;
                        self.agents_open = true;
                        ctx.request_repaint();
                    }
                }
                if show_labels && self.agents_open {
                    for label in ["Agents", "Skills", "Tools"] {
                        if nav(ui, label, self.current == label, true, true, child).clicked() {
                            self.current = label;
                        }
                    }
                }
                let bottom_controls = 2.0 * (row + ui.spacing().item_spacing.y);
                let blank = Rect::from_min_max(
                    ui.cursor().min,
                    pos2(
                        ui.max_rect().right(),
                        ui.max_rect().bottom() - bottom_controls,
                    ),
                );
                if blank.is_positive()
                    && ui
                        .interact(
                            blank,
                            ui.id().with("sidebar background"),
                            Sense::click().difference(Sense::focusable_noninteractive()),
                        )
                        .on_hover_cursor(egui::CursorIcon::PointingHand)
                        .on_hover_text(label)
                        .clicked()
                {
                    self.sidebar_open = !self.sidebar_open;
                    ctx.request_repaint();
                }
                ui.with_layout(Layout::bottom_up(Align::Min), |ui| {
                    for label in ["Settings", "Security"] {
                        if nav(ui, label, self.current == label, show_labels, false, row).clicked()
                        {
                            self.current = label;
                        }
                    }
                    ui.separator();
                });
            });
    }

    fn header(&mut self, ctx: &egui::Context) {
        let p = palette(ctx);
        egui::TopBottomPanel::top("workspace toolbar")
            .show_separator_line(true)
            .frame(
                Frame::new()
                    .fill(p.sidebar)
                    .inner_margin(Margin::symmetric(24, 9)),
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
                    profile_icon(
                        ui,
                        profile.rect.center(),
                        if viewing_profile {
                            p.accent_ink
                        } else {
                            p.muted
                        },
                    );
                    ui_parts::focus_ring(ui, &profile, 9);
                    if profile.clicked() {
                        self.current = "Profile";
                    }
                    ui.add_space(6.0);

                    let active = self.workspaces.active_name();
                    let tooltip = active.map_or_else(
                        || "Workspaces".to_owned(),
                        |name| format!("Workspaces · Active: {name}"),
                    );
                    let workspace_width = 129.0;
                    let workspace = ui
                        .add_sized([workspace_width, height], Button::new("").corner_radius(9))
                        .on_hover_text(tooltip.clone());
                    workspace.widget_info(|| {
                        egui::WidgetInfo::labeled(egui::WidgetType::Button, true, &tooltip)
                    });
                    let workspace_left = workspace.rect.left_center();
                    workspace_icon(ui, workspace_left + vec2(16.0, 0.0), p.muted);
                    ui.painter().text(
                        workspace_left + vec2(30.0, 0.0),
                        Align2::LEFT_CENTER,
                        "Workspaces",
                        bold(13.0),
                        p.text,
                    );
                    chevron(
                        ui,
                        workspace.rect.right_center() - vec2(12.0, 0.0),
                        true,
                        p.muted,
                    );
                    ui_parts::focus_ring(ui, &workspace, 9);
                    self.workspaces.popup(&workspace);
                    ui.add_space(7.0);

                    Frame::new()
                        .fill(p.control)
                        .stroke(Stroke::new(1.0_f32, p.border))
                        .corner_radius(9)
                        .inner_margin(3)
                        .show(ui, |ui| {
                            ui.spacing_mut().item_spacing.x = 1.0;
                            for mode in [Theme::Amethyst, Theme::Moonlight] {
                                let active = self.theme == mode;
                                let (_, rect) = ui.allocate_space(vec2(30.0, 28.0));
                                let button = ui
                                    .interact(
                                        rect,
                                        egui::Id::new(("theme choice", mode.preference())),
                                        Sense::click(),
                                    )
                                    .on_hover_text(mode.label());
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
                                        mode.label(),
                                    )
                                });
                                theme_icon(
                                    ui,
                                    button.rect.center() - vec2(0.0, 1.0),
                                    mode,
                                    if active { p.accent_ink } else { p.muted },
                                    fill,
                                );
                                if button.clicked() && !active {
                                    self.theme = mode;
                                    self.theme_changed_at = Some(ui.input(|input| input.time));
                                    ctx.request_repaint();
                                }
                            }
                        });
                    if self.current == "Home" {
                        ui.add_space(8.0);
                        if ui.available_width() > 0.0 {
                            let home = self
                                .workspaces
                                .active_home()
                                .map_or(&mut self.home, |(_, home, _)| home);
                            ui.with_layout(Layout::left_to_right(Align::Center), |ui| {
                                home.search_input(ui, 298.0_f32.min(ui.available_width()));
                            });
                        }
                    }
                });
            });
    }

    fn landing(&self, ctx: &egui::Context) {
        let p = palette(ctx);
        egui::CentralPanel::default()
            .frame(Frame::new().fill(p.canvas))
            .show(ctx, |ui| {
                let center = ui.max_rect().center();
                let painter = ui.painter();
                painter.circle_filled(center - vec2(0.0, 18.0), 65.0, p.control);
                painter.image(
                    self.logo.id(),
                    Rect::from_center_size(center - vec2(0.0, 18.0), vec2(86.0, 86.0)),
                    Rect::from_min_max(Pos2::ZERO, pos2(1.0, 1.0)),
                    Color32::WHITE,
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
            });
    }

    fn settings(&mut self, ui: &mut Ui) {
        ui_parts::page_heading(ui, "Settings", "This Wayfinder installation");
        ui.horizontal_wrapped(|ui| {
            ui_parts::choice(
                ui,
                &mut self.connections_settings,
                false,
                "General settings",
            );
            ui_parts::choice(ui, &mut self.connections_settings, true, "Connections");
        });
        ui.add_space(ui_parts::SECTION_GAP);
        if self.connections_settings {
            if let Some(destination) = pages::sections(ui, "Connections", &self.workspaces) {
                self.current = destination;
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
                        "Choose the color theme for all Wayfinder pages.",
                    );
                    ui.add_space(6.0);
                    ui.horizontal_wrapped(|ui| {
                        for mode in [Theme::Amethyst, Theme::Moonlight] {
                            if ui_parts::choice(ui, &mut self.theme, mode, mode.label()).changed() {
                                self.theme_changed_at = Some(ui.input(|input| input.time));
                                ui.ctx().request_repaint();
                            }
                        }
                    });
                });
                ui.add_space(ui_parts::SECTION_GAP);
                ui_parts::panel(ui, |ui| {
                    ui_parts::section_heading(ui, "Tools on this device");
                    ui.add_space(6.0);
                    ui.horizontal_wrapped(|ui| {
                        for page in ["Data", "Browser Sessions", "Security"] {
                            let link = ui.add(ui_parts::action(page));
                            ui_parts::focus_ring(ui, &link, 8);
                            if link.clicked() {
                                self.current = page;
                            }
                        }
                    });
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

    fn render(&mut self, ctx: &egui::Context, window: Option<&eframe::Frame>) {
        #[cfg(windows)]
        handle_window_shortcuts(ctx);

        if let Some(until) = self.startup_until {
            let remaining = until.saturating_duration_since(Instant::now());
            if !remaining.is_zero() {
                self.landing(ctx);
                ctx.request_repaint_after(remaining);
                return;
            }
            self.startup_until = None;
        }
        if self.workspaces.poll(ctx) {
            self.current = "Home";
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
                if self.current == "Home" {
                    if let Some((name, home, dashboard)) = self.workspaces.active_home() {
                        home.show(
                            ui,
                            self.logo.id(),
                            dashboard,
                            window,
                            &self.profile_name,
                            Some(name),
                        );
                    } else {
                        self.home.show(
                            ui,
                            self.logo.id(),
                            &self.dashboard,
                            window,
                            &self.profile_name,
                            None,
                        );
                    }
                    return;
                }
                let width_limit = match self.current {
                    "Activity" => 930.0,
                    "Profile" => 560.0,
                    _ => 760.0,
                };
                let size = vec2(ui.available_width().min(width_limit), ui.available_height());
                ui.allocate_ui_with_layout(size, Layout::top_down(Align::Min), |ui| {
                    ui.set_width(size.x);
                    match self.current {
                        "Settings" => self.settings(ui),
                        "Activity" => self.activity.show(ui, &self.workspaces),
                        "Profile" => {
                            ui_parts::page_heading(ui, "Profile", "Local display preferences");
                            ui_parts::panel(ui, |ui| {
                                let label =
                                    ui.label(RichText::new("Display name").font(bold(16.0)));
                                ui_parts::supporting_text(ui, "Shown in your greeting on Home.");
                                ui.add_space(8.0);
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
                            });
                        }
                        "Connections" => {
                            self.connections_settings = true;
                            self.current = "Settings";
                            self.settings(ui);
                        }
                        page => {
                            if let Some(destination) = pages::show(ui, page, &self.workspaces) {
                                self.current = destination;
                            }
                        }
                    }
                });
            });
        self.workspaces.create_dialog(ctx);
        if let Some(start) = self.theme_changed_at {
            let duration = f64::from(ctx.style().animation_time);
            let elapsed = ctx.input(|input| input.time) - start;
            if duration > 0.0 && elapsed < duration {
                let faded = 1.0 - (elapsed / duration) as f32;
                ctx.layer_painter(egui::LayerId::new(
                    egui::Order::Foreground,
                    egui::Id::new("theme fade"),
                ))
                .rect_filled(
                    ctx.content_rect(),
                    0,
                    p.canvas.gamma_multiply(faded * 0.16),
                );
                ctx.request_repaint();
            } else {
                self.theme_changed_at = None;
            }
        }
        if self.theme != before {
            self.theme.apply(ctx);
        }
    }
}

impl eframe::App for Shell {
    fn update(&mut self, ctx: &egui::Context, frame: &mut eframe::Frame) {
        let before = self.theme;
        self.render(ctx, Some(frame));
        if self.theme != before
            && let Some(storage) = frame.storage_mut()
        {
            storage.set_string("theme", self.theme.preference().into());
            storage.flush();
        }
    }

    fn save(&mut self, storage: &mut dyn eframe::Storage) {
        storage.set_string("sidebar_open", self.sidebar_open.to_string());
        storage.set_string("theme", self.theme.preference().into());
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

fn workspace_icon(ui: &Ui, center: Pos2, color: Color32) {
    for y in [-7.0, 1.0] {
        for x in [-7.0, 1.0] {
            ui.painter().rect_filled(
                Rect::from_min_size(center + vec2(x, y), vec2(6.0, 6.0)),
                1,
                color,
            );
        }
    }
}

fn theme_icon(ui: &Ui, center: Pos2, mode: Theme, ink: Color32, fill: Color32) {
    let painter = ui.painter();
    match mode {
        Theme::Moonlight => {
            painter.circle_stroke(center, 4.0, Stroke::new(1.3_f32, ink));
            for i in 0..8 {
                let direction = Vec2::angled(i as f32 * std::f32::consts::FRAC_PI_4);
                painter.line_segment(
                    [center + direction * 6.1, center + direction * 8.0],
                    Stroke::new(1.2_f32, ink),
                );
            }
        }
        Theme::Amethyst => {
            painter.circle_filled(center, 6.3, ink);
            painter.circle_filled(center + vec2(3.3, -2.9), 5.5, fill);
        }
    }
}

fn nav(
    ui: &mut Ui,
    label: &str,
    selected: bool,
    expanded: bool,
    nested: bool,
    height: f32,
) -> Response {
    let p = palette(ui.ctx());
    let (rect, response) =
        ui.allocate_exact_size(vec2(ui.available_width(), height), Sense::click());
    response.widget_info(|| {
        egui::WidgetInfo::selected(egui::WidgetType::Button, true, selected, label)
    });
    let radius = 7;
    if selected {
        ui.painter().rect_filled(rect, radius, p.selected);
        let bar = Rect::from_min_max(
            rect.left_top() + vec2(2.0, 8.0),
            pos2(rect.left() + 4.0, rect.bottom() - 8.0),
        );
        ui.painter()
            .rect_filled(bar, CornerRadius::same(2), p.accent);
    } else if response.hovered() || response.has_focus() {
        ui.painter().rect_filled(rect, radius, p.hover);
    }
    ui_parts::focus_ring(ui, &response, radius);
    if !nested {
        let center = rect.left_center() + vec2(21.0, 0.0);
        match label {
            "Security" | "Settings" => footer_icon(ui, center, label),
            "Agents" => profile_icon(ui, center, p.muted),
            _ => nav_icon(ui, center, label),
        }
    }
    if expanded {
        ui.painter().text(
            rect.left_center() + vec2(if nested { 58.0 } else { 42.0 }, 0.0),
            Align2::LEFT_CENTER,
            label,
            if selected {
                bold(14.0)
            } else {
                FontId::proportional(14.0)
            },
            if selected { p.text } else { p.muted },
        );
        response
    } else {
        response.on_hover_text(label)
    }
}

fn nav_icon(ui: &Ui, center: Pos2, label: &str) {
    let p = palette(ui.ctx());
    let stroke = Stroke::new(1.55_f32, p.muted);
    let points: &[(f32, f32)] = match label {
        "Home" => &[
            (-8.0, -1.0),
            (0.0, -8.0),
            (8.0, -1.0),
            (6.0, -1.0),
            (6.0, 7.0),
            (-6.0, 7.0),
            (-6.0, -1.0),
            (-8.0, -1.0),
        ],
        "Activity" => &[
            (-8.0, 0.0),
            (-4.0, 0.0),
            (-1.0, -6.0),
            (2.0, 6.0),
            (5.0, 0.0),
            (8.0, 0.0),
        ],
        "Artifacts" => &[
            (-6.0, -8.0),
            (2.0, -8.0),
            (7.0, -3.0),
            (7.0, 8.0),
            (-6.0, 8.0),
            (-6.0, -8.0),
        ],
        _ => &[
            (2.0, -8.0),
            (-6.0, 1.0),
            (-0.5, 1.0),
            (-2.0, 8.0),
            (6.0, -1.0),
            (0.5, -1.0),
            (2.0, -8.0),
        ],
    };
    ui.painter().add(Shape::line(
        points.iter().map(|&(x, y)| center + vec2(x, y)).collect(),
        stroke,
    ));
    if label == "Artifacts" {
        ui.painter()
            .line_segment([center + vec2(-3.0, 3.0), center + vec2(4.0, 3.0)], stroke);
    }
}

fn chevron(ui: &Ui, center: Pos2, expanded: bool, color: Color32) {
    let points = if expanded {
        [vec2(-5.0, -2.5), vec2(0.0, 2.5), vec2(5.0, -2.5)]
    } else {
        [vec2(-2.5, -5.0), vec2(2.5, 0.0), vec2(-2.5, 5.0)]
    };
    ui.painter().add(Shape::line(
        points.map(|p| center + p).to_vec(),
        Stroke::new(2.0_f32, color),
    ));
}

fn footer_icon(ui: &Ui, center: Pos2, label: &str) {
    let p = palette(ui.ctx());
    let stroke = Stroke::new(2.0_f32, p.muted);
    let p = ui.painter();
    if label == "Security" {
        let shield = [
            (0.0, -10.0),
            (9.0, -6.0),
            (8.0, 3.0),
            (5.0, 7.0),
            (0.0, 11.0),
            (-5.0, 7.0),
            (-8.0, 3.0),
            (-9.0, -6.0),
            (0.0, -10.0),
        ];
        p.add(Shape::line(
            shield.map(|(x, y)| center + vec2(x, y)).to_vec(),
            stroke,
        ));
        p.add(Shape::line(
            vec![
                center + vec2(-3.0, 0.0),
                center + vec2(-0.5, 2.5),
                center + vec2(4.0, -2.0),
            ],
            stroke,
        ));
    } else {
        let outline = (0..=32)
            .map(|i| {
                let angle = i as f32 * std::f32::consts::TAU / 32.0;
                center + Vec2::angled(angle) * if i % 4 < 2 { 10.0 } else { 8.0 }
            })
            .collect();
        p.add(Shape::line(outline, stroke));
        p.circle_stroke(center, 3.4, stroke);
    }
}

fn profile_icon(ui: &Ui, center: Pos2, tint: Color32) {
    let stroke = Stroke::new(2.1_f32, tint);
    ui.painter()
        .circle_stroke(center - vec2(0.0, 5.0), 4.1, stroke);
    let arc = (0..=16)
        .map(|i| {
            let angle = std::f32::consts::PI * i as f32 / 16.0;
            center + vec2(angle.cos() * 8.5, 8.0 - angle.sin() * 6.0)
        })
        .collect();
    ui.painter().add(Shape::line(arc, stroke));
}

#[cfg(test)]
mod tests {
    use super::*;

    fn test_shell(ctx: &egui::Context) -> Shell {
        configure_ui(ctx);
        Theme::Amethyst.apply(ctx);
        ctx.style_mut(|style| style.animation_time = 0.0);
        Shell {
            logo: ctx.load_texture(
                "test logo",
                ColorImage::filled([1, 1], Color32::WHITE),
                Default::default(),
            ),
            agents_open: false,
            sidebar_open: true,
            theme: Theme::Amethyst,
            theme_changed_at: None,
            profile_name: String::new(),
            workspaces: workspaces::Workspaces::new(workspace_store::StoreClient::in_memory()),
            activity: activity::Activity::default(),
            connections_settings: false,
            startup_until: None,
            dashboard: home::DashboardSnapshot::default(),
            home: home::Home::default(),
            current: "Home",
        }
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
        assert!(!shell.agents_open);
        let card = click(&mut shell, label_center(&initial, "Running Tasks"));
        let dashboard = click(&mut shell, label_center(&card, "← Dashboard"));
        let _ = label_center(&dashboard, "Robot");

        let collapsed = click(&mut shell, pos2(115.0, 440.0));
        assert!(!shell.sidebar_open);
        assert!(!contains_label(&collapsed, "Artifacts"));
        let restored = click(&mut shell, pos2(51.0, 400.0));
        assert!(shell.sidebar_open);
        let _ = label_center(&restored, "Artifacts");

        let start = pos2(221.0, 400.0);
        let end = start - vec2(25.0, 0.0);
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
        assert!(!shell.sidebar_open);
        click(&mut shell, pos2(51.0, 400.0));
        assert!(shell.sidebar_open);

        let menu = click(&mut shell, pos2(1116.0, 29.0));
        assert!(contains_label(&menu, "No workspace available"));
        assert!(!contains_label(&menu, "Connections"));
        let dialog = click(&mut shell, label_center(&menu, "Create workspace"));
        assert!(contains_label(&dialog, "New workspace"));
        let typed = frame(&mut shell, vec![egui::Event::Text("Research".into())]);
        click(&mut shell, label_center(&typed, "Create workspace"));
        assert_eq!(shell.workspaces.active_name(), Some("Research"));
        let menu = click(&mut shell, pos2(1116.0, 29.0));
        click(&mut shell, label_center(&menu, "Create workspace"));
        let typed = frame(&mut shell, vec![egui::Event::Text("Design".into())]);
        click(&mut shell, label_center(&typed, "Create workspace"));
        assert_eq!(shell.workspaces.active_name(), Some("Design"));
        let menu = click(&mut shell, pos2(1116.0, 29.0));
        click(&mut shell, label_center(&menu, "Research"));
        assert_eq!(shell.workspaces.active_name(), Some("Research"));

        let dashboard = frame(&mut shell, vec![]);
        let global = click(&mut shell, label_center(&dashboard, "Activity"));
        assert!(contains_label(&global, "Global Activity"));
        assert!(contains_label(&global, "Workspace created"));
        let scoped = click(&mut shell, label_center(&global, "Workspace Activity"));
        assert!(contains_label(&scoped, "Active workspace: Research"));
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

        let menu = click(&mut shell, pos2(1116.0, 29.0));
        let delete_buttons: Vec<_> = menu
            .shapes
            .iter()
            .filter_map(|shape| match &shape.shape {
                Shape::Text(text) if text.galley.text() == "Delete" => {
                    Some(text.visual_bounding_rect().center())
                }
                _ => None,
            })
            .collect();
        assert_eq!(delete_buttons.len(), 2);
        let target = delete_buttons
            .into_iter()
            .min_by(|left, right| {
                let design_y = label_center(&menu, "Design").y;
                (left.y - design_y)
                    .abs()
                    .total_cmp(&(right.y - design_y).abs())
            })
            .unwrap();
        let dialog = click(&mut shell, target);
        assert!(contains_label(&dialog, "Delete workspace"));
        let _ = frame(&mut shell, vec![]);
        let typed = frame(&mut shell, vec![egui::Event::Text("Design".into())]);
        click(&mut shell, label_center(&typed, "Delete permanently"));
        assert_eq!(shell.workspaces.count(), 1);
        assert_eq!(shell.workspaces.active_name(), Some("Research"));

        let closed = frame(&mut shell, vec![]);
        assert!(!contains_label(&closed, "Tools"));
        let expanded = click(&mut shell, label_center(&closed, "Agents"));
        assert!(shell.agents_open);
        click(&mut shell, label_center(&expanded, "Tools"));
        assert_eq!(shell.current, "Tools");

        let profile = click(&mut shell, pos2(1158.0, 29.0));
        assert_eq!(shell.current, "Profile");
        let surface = palette(&ctx).surface;
        assert!(
            profile.shapes.iter().any(|shape| matches!(&shape.shape,
            Shape::Rect(rect) if rect.fill == surface && (rect.rect.width() - 560.0).abs() <= 1.5))
        );
        let settings = click(&mut shell, label_center(&profile, "Settings"));
        assert_eq!(shell.current, "Settings");
        let connections = click(&mut shell, label_center(&settings, "Connections"));
        assert!(contains_label(
            &connections,
            "No connections configured. Adding an account is unavailable in this build."
        ));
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
        let card = click(&mut shell, label_center(&light, "Running Tasks"));
        let _ = label_center(&card, "← Dashboard");
        click(&mut shell, theme_position(Theme::Amethyst));
        assert_eq!(shell.theme, Theme::Amethyst);
        assert!(ctx.style().visuals.dark_mode);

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
            Shape::Text(text) if text.galley.text() == "Search this session"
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
        assert!(contains_label(&searching, "Session search"));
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
