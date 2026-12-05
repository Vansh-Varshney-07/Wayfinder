#![cfg_attr(all(target_os = "windows", not(test)), windows_subsystem = "windows")]

mod brand;
mod home;
mod native;

use eframe::egui::{
    self, Align, Align2, Button, Color32, ColorImage, CornerRadius, FontData, FontFamily, FontId,
    Frame, Layout, Margin, Pos2, Rect, Response, RichText, Sense, Shape, Stroke, TextureHandle, Ui,
    Vec2, pos2, vec2,
};

const MIDNIGHT: Color32 = Color32::from_rgb(23, 25, 35);
const SECONDARY: Color32 = Color32::from_rgb(37, 40, 58);
const ACCENT: Color32 = Color32::from_rgb(155, 135, 245);
const BACKGROUND: Color32 = Color32::from_rgb(247, 248, 252);
const TEXT: Color32 = Color32::from_rgb(32, 35, 56);
const MUTED: Color32 = Color32::from_rgb(91, 97, 121);
const WHITE: Color32 = Color32::from_rgb(249, 249, 255);
const ICON_TINT: Color32 = Color32::from_rgb(216, 211, 250);
const ACTIVE: Color32 = Color32::from_rgb(60, 53, 101);
const DIVIDER: Color32 = Color32::from_rgb(222, 221, 242);
const BUTTON_TINT: Color32 = Color32::from_rgb(237, 234, 253);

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

fn bold(size: f32) -> FontId {
    FontId::new(size, FontFamily::Name("Inter Bold".into()))
}

fn set_theme(ctx: &egui::Context) {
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

    let mut visuals = egui::Visuals::light();
    visuals.override_text_color = Some(TEXT);
    visuals.window_fill = BACKGROUND;
    visuals.window_stroke = Stroke::new(1.0_f32, DIVIDER);
    visuals.widgets.hovered.weak_bg_fill = BUTTON_TINT;
    visuals.widgets.active.weak_bg_fill = BUTTON_TINT;
    ctx.set_visuals(visuals);
    ctx.style_mut(|style| {
        style.animation_time = if native::animations_enabled() {
            0.17
        } else {
            0.0
        };
    });
}

struct Shell {
    logo: TextureHandle,
    agents_open: bool,
    sidebar_open: bool,
    dashboard: home::DashboardSnapshot,
    home: home::Home,
    current: &'static str,
}

impl Shell {
    fn new(cc: &eframe::CreationContext<'_>) -> Self {
        set_theme(&cc.egui_ctx);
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
            dashboard: home::DashboardSnapshot::default(),
            home: home::Home::default(),
            current: "Home",
        }
    }

    fn sidebar(&mut self, ctx: &egui::Context) {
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
            .frame(Frame::new().fill(MIDNIGHT).inner_margin(Margin {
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
                let grip_tint = if grip.hovered() || grip.dragged() || grip.has_focus() {
                    ACCENT
                } else {
                    ICON_TINT
                };
                ui.painter().vline(
                    grip_rect.right() - 1.0,
                    ui.max_rect().y_range(),
                    Stroke::new(1.0_f32, ACTIVE),
                );
                let direction = if self.sidebar_open { -1.0 } else { 1.0 };
                ui.painter().add(Shape::line(
                    vec![
                        edge + vec2(-direction * 2.0, -5.0),
                        edge + vec2(direction * 2.0, 0.0),
                        edge + vec2(-direction * 2.0, 5.0),
                    ],
                    Stroke::new(1.5_f32, grip_tint),
                ));

                let (rect, brand) =
                    ui.allocate_exact_size(vec2(ui.available_width(), 54.0), Sense::click());
                brand.widget_info(|| {
                    egui::WidgetInfo::labeled(egui::WidgetType::Button, true, "Wayfinder home")
                });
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
                        bold(23.0),
                        WHITE,
                    );
                }

                let compact = ui.available_height() < 500.0;
                let row = if compact { 34.0 } else { 44.0 };
                let child = if compact { 27.0 } else { 36.0 };
                ui.add_space(if compact { 4.0 } else { 12.0 });
                for label in ["Home", "Activity", "Artifacts", "Automations"] {
                    if nav(ui, label, self.current == label, show_labels, false, row).clicked() {
                        self.current = label;
                    }
                }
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
                        ICON_TINT,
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
                ui.with_layout(Layout::bottom_up(Align::Min), |ui| {
                    for label in ["Settings", "Security"] {
                        if nav(ui, label, self.current == label, show_labels, false, row).clicked()
                        {
                            self.current = label;
                        }
                    }
                });
            });
    }

    fn header(&mut self, ctx: &egui::Context) {
        egui::TopBottomPanel::top("workspace toolbar")
            .frame(
                Frame::new()
                    .fill(BACKGROUND)
                    .inner_margin(Margin::symmetric(15, 10)),
            )
            .show(ctx, |ui| {
                let height = 39.0;
                ui.horizontal(|ui| {
                    ui.allocate_ui_with_layout(
                        vec2(ui.available_width(), height),
                        Layout::right_to_left(Align::Center),
                        |ui| {
                            let profile = ui.add_sized(
                                [height, height],
                                Button::new("").fill(MIDNIGHT).corner_radius(30),
                            );
                            profile.widget_info(|| {
                                egui::WidgetInfo::labeled(egui::WidgetType::Button, true, "Profile")
                            });
                            profile_icon(ui, profile.rect.center());
                            if profile.clicked() {
                                self.current = "Profile";
                            }
                            ui.add_space(10.0);

                            let workspace = ui.add_sized(
                                [158.0, height],
                                Button::new("")
                                    .fill(BUTTON_TINT)
                                    .stroke(Stroke::new(1.0_f32, DIVIDER))
                                    .corner_radius(28),
                            );
                            workspace.widget_info(|| {
                                egui::WidgetInfo::labeled(
                                    egui::WidgetType::Button,
                                    true,
                                    "Workspace",
                                )
                            });
                            let center = workspace.rect.center();
                            for y in [-8.0, 1.0] {
                                for x in [-61.0, -52.0] {
                                    ui.painter().rect_filled(
                                        Rect::from_min_size(center + vec2(x, y), vec2(7.0, 7.0)),
                                        2,
                                        TEXT,
                                    );
                                }
                            }
                            ui.painter().text(
                                center + vec2(-37.0, 0.0),
                                Align2::LEFT_CENTER,
                                "Workspace",
                                FontId::proportional(16.0),
                                TEXT,
                            );
                            chevron(
                                ui,
                                workspace.rect.right_center() - vec2(18.0, 0.0),
                                true,
                                TEXT,
                            );
                            egui::Popup::menu(&workspace)
                                .align(egui::RectAlign::BOTTOM_END)
                                .show(|ui| {
                                    for label in ["Workspace", "Connections"] {
                                        if ui
                                            .add_sized(
                                                [147.0, 34.0],
                                                Button::new(RichText::new(label).size(16.0)),
                                            )
                                            .clicked()
                                        {
                                            self.current = label;
                                            ui.close();
                                        }
                                    }
                                });
                        },
                    );
                });
            });
    }

    fn render(&mut self, ctx: &egui::Context, window: Option<&eframe::Frame>) {
        self.sidebar(ctx);
        self.header(ctx);
        egui::CentralPanel::default()
            .frame(
                Frame::new()
                    .fill(BACKGROUND)
                    .inner_margin(Margin::symmetric(20, 10)),
            )
            .show(ctx, |ui| {
                if self.current == "Home" {
                    self.home.show(ui, self.logo.id(), &self.dashboard, window);
                } else {
                    ui.heading(RichText::new(self.current).font(bold(28.0)));
                }
            });
    }
}

impl eframe::App for Shell {
    fn update(&mut self, ctx: &egui::Context, frame: &mut eframe::Frame) {
        self.render(ctx, Some(frame));
    }

    fn save(&mut self, storage: &mut dyn eframe::Storage) {
        storage.set_string("sidebar_open", self.sidebar_open.to_string());
    }

    fn persist_egui_memory(&self) -> bool {
        false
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
    let (rect, response) =
        ui.allocate_exact_size(vec2(ui.available_width(), height), Sense::click());
    response.widget_info(|| {
        egui::WidgetInfo::selected(egui::WidgetType::Button, true, selected, label)
    });
    let radius = height * 0.24;
    if selected {
        ui.painter().rect_filled(rect, radius, ACTIVE);
        let bar = Rect::from_min_max(
            rect.left_top() + vec2(1.0, 5.0),
            pos2(rect.left() + 4.0, rect.bottom() - 5.0),
        );
        ui.painter().rect_filled(bar, CornerRadius::same(2), ACCENT);
    } else if response.hovered() || response.has_focus() {
        ui.painter().rect_filled(rect, radius, SECONDARY);
    }
    if !nested {
        let center = rect.left_center() + vec2(21.0, 0.0);
        match label {
            "Security" | "Settings" => footer_icon(ui, center, label),
            "Agents" => profile_icon(ui, center),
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
            WHITE,
        );
        response
    } else {
        response.on_hover_text(label)
    }
}

fn nav_icon(ui: &Ui, center: Pos2, label: &str) {
    let stroke = Stroke::new(1.55_f32, ICON_TINT);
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
    let stroke = Stroke::new(2.0_f32, ICON_TINT);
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

fn profile_icon(ui: &Ui, center: Pos2) {
    let stroke = Stroke::new(2.1_f32, WHITE);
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

    #[test]
    fn redesigned_navigation_opens_menus_and_returns_home() {
        let ctx = egui::Context::default();
        set_theme(&ctx);
        ctx.style_mut(|style| style.animation_time = 0.0);
        let mut shell = Shell {
            logo: ctx.load_texture(
                "test logo",
                ColorImage::filled([1, 1], WHITE),
                Default::default(),
            ),
            agents_open: false,
            sidebar_open: true,
            dashboard: home::DashboardSnapshot::default(),
            home: home::Home::default(),
            current: "Home",
        };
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
        let initial = frame(&mut shell, vec![]);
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

        let collapsed = click(&mut shell, pos2(221.0, 400.0));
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

        let menu = click(&mut shell, pos2(1045.0, 29.0));
        assert!(menu.shapes.iter().filter(|shape| matches!(&shape.shape, Shape::Text(text) if text.galley.text() == "Workspace")).count() >= 2);
        click(&mut shell, label_center(&menu, "Connections"));
        assert_eq!(shell.current, "Connections");

        let closed = frame(&mut shell, vec![]);
        assert!(!contains_label(&closed, "Tools"));
        let expanded = click(&mut shell, label_center(&closed, "Agents"));
        assert!(shell.agents_open);
        click(&mut shell, label_center(&expanded, "Tools"));
        assert_eq!(shell.current, "Tools");

        let profile = click(&mut shell, pos2(1158.0, 29.0));
        assert_eq!(shell.current, "Profile");
        let settings = click(&mut shell, label_center(&profile, "Settings"));
        assert_eq!(shell.current, "Settings");
        click(&mut shell, label_center(&settings, "Wayfinder"));
        assert_eq!(shell.current, "Home");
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
