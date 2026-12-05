#![cfg_attr(all(target_os = "windows", not(test)), windows_subsystem = "windows")]

mod brand;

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
            .with_min_inner_size([700.0, 460.0])
            .with_clamp_size_to_monitor_size(true)
            .with_icon(egui::IconData {
                rgba: brand::logo(64),
                width: 64,
                height: 64,
            }),
        centered: true,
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
}

struct Shell {
    logo: TextureHandle,
    agents_open: bool,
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
            agents_open: true,
            current: "Activity",
        }
    }

    fn sidebar(&mut self, ctx: &egui::Context) {
        let width = (ctx.content_rect().width() * 0.223).clamp(196.0, 340.0);
        egui::SidePanel::left("navigation")
            .resizable(false)
            .show_separator_line(false)
            .exact_width(width)
            .frame(
                Frame::new()
                    .fill(MIDNIGHT)
                    .inner_margin(Margin::symmetric(12, 9)),
            )
            .show(ctx, |ui| {
                let (brand_rect, home) =
                    ui.allocate_exact_size(vec2(ui.available_width(), 68.0), Sense::click());
                home.widget_info(|| {
                    egui::WidgetInfo::labeled(egui::WidgetType::Button, true, "Wayfinder home")
                });
                if home.clicked() {
                    self.current = "Activity";
                }
                let logo_center = pos2(brand_rect.left() + 31.0, brand_rect.center().y);
                ui.painter().image(
                    self.logo.id(),
                    Rect::from_center_size(logo_center, vec2(45.0, 45.0)),
                    Rect::from_min_max(Pos2::ZERO, pos2(1.0, 1.0)),
                    Color32::WHITE,
                );
                let title_size = if width < 220.0 { 23.0 } else { 30.0 };
                ui.painter().text(
                    logo_center + vec2(35.0, 0.0),
                    Align2::LEFT_CENTER,
                    "Wayfinder",
                    bold(title_size),
                    WHITE,
                );

                let compact = ui.available_height() < 460.0;
                let row_height = if compact { 35.0 } else { 58.0 };
                let child_height = if compact { 29.0 } else { 45.0 };
                ui.add_space(if compact { 3.0 } else { 15.0 });
                for label in ["Activity", "Automations"] {
                    if nav(ui, label, self.current == label, 50.0, row_height).clicked() {
                        self.current = label;
                    }
                }
                let agents = nav(ui, "Agents", false, 50.0, row_height);
                chevron(
                    ui,
                    agents.rect.right_center() - vec2(17.0, 0.0),
                    self.agents_open,
                    ICON_TINT,
                );
                if agents.clicked() {
                    self.agents_open = !self.agents_open;
                }
                if self.agents_open {
                    let start = ui.cursor().top() + 5.0;
                    for label in ["Agents", "Skills", "Tools"] {
                        if nav(ui, label, self.current == label, 84.0, child_height).clicked() {
                            self.current = label;
                        }
                    }
                    let guide = ui.max_rect().left() + 48.0;
                    ui.painter().vline(
                        guide,
                        start..=ui.cursor().top() - 6.0,
                        Stroke::new(1.5_f32, ACTIVE),
                    );
                }

                ui.with_layout(Layout::bottom_up(Align::Min), |ui| {
                    ui.add_space(if compact { 0.0 } else { 22.0 });
                    let height = if compact { 33.0 } else { 49.0 };
                    for label in ["Settings", "Security"] {
                        let row = nav(ui, label, self.current == label, 62.0, height);
                        footer_icon(ui, row.rect.left_center() + vec2(27.0, 0.0), label);
                        if row.clicked() {
                            self.current = label;
                        }
                    }
                    let range = (ui.max_rect().left() + 9.0)..=(ui.max_rect().right() - 9.0);
                    ui.painter().hline(
                        range,
                        ui.cursor().bottom() - 7.0,
                        Stroke::new(1.0_f32, ACTIVE),
                    );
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
                let height = if ctx.content_rect().height() < 560.0 {
                    41.0
                } else {
                    53.0
                };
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
                            [174.0, height],
                            Button::new("")
                                .fill(BUTTON_TINT)
                                .stroke(Stroke::new(1.0_f32, DIVIDER))
                                .corner_radius(28),
                        );
                        workspace.widget_info(|| {
                            egui::WidgetInfo::labeled(egui::WidgetType::Button, true, "Workspace")
                        });
                        let center = workspace.rect.center();
                        for y in [-8.0, 1.0] {
                            for x in [-65.0, -56.0] {
                                ui.painter().rect_filled(
                                    Rect::from_min_size(center + vec2(x, y), vec2(7.0, 7.0)),
                                    2,
                                    TEXT,
                                );
                            }
                        }
                        ui.painter().text(
                            center + vec2(-40.0, 0.0),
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
                                let item = Button::new(RichText::new("Connections").size(16.0));
                                if ui.add_sized([147.0, 34.0], item).clicked() {
                                    self.current = "Connections";
                                    ui.close();
                                }
                            });
                    },
                );
                ui.painter().hline(
                    ui.max_rect().x_range(),
                    ui.max_rect().bottom() + 9.0,
                    Stroke::new(1.0_f32, DIVIDER),
                );
            });
    }

    fn render(&mut self, ctx: &egui::Context) {
        self.sidebar(ctx);
        self.header(ctx);
        egui::CentralPanel::default()
            .frame(Frame::new().fill(BACKGROUND).inner_margin(Margin::same(24)))
            .show(ctx, |ui| {
                if self.current == "Activity" {
                    welcome(ui);
                } else {
                    ui.heading(RichText::new(self.current).font(bold(28.0)));
                }
            });
    }
}

impl eframe::App for Shell {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        self.render(ctx);
    }
}

fn welcome(ui: &mut Ui) {
    let artwork = (ui.available_height() * 0.34).clamp(105.0, 208.0);
    let heading = if ui.available_width() < 460.0 {
        26.0
    } else {
        34.0
    };
    let start = ((ui.available_height() - artwork - 112.0) / 2.0).max(0.0);
    ui.add_space(start);
    ui.vertical_centered(|ui| {
        let (rect, _) = ui.allocate_exact_size(vec2(artwork, artwork), Sense::hover());
        let p = ui.painter();
        let center = rect.center();
        let r = artwork * 0.425;
        p.circle_stroke(
            center - vec2(6.0, 1.0),
            r,
            Stroke::new(2.0_f32, BUTTON_TINT),
        );
        p.circle_stroke(
            center,
            r,
            Stroke::new(2.5_f32, Color32::from_rgb(216, 209, 251)),
        );
        p.circle_filled(
            center + vec2(-r * 0.16, r * 0.24),
            r * 0.59,
            Color32::from_rgba_unmultiplied(155, 135, 245, 12),
        );
        let tip = center + vec2(r * 0.48, -r * 0.47);
        let tail = center + vec2(-r * 0.47, -r * 0.04);
        let fold = center + vec2(-r * 0.04, r * 0.06);
        let lower = center + vec2(r * 0.11, r * 0.51);
        p.add(Shape::convex_polygon(
            vec![tail, tip, fold],
            Color32::from_rgb(185, 170, 250),
            Stroke::NONE,
        ));
        p.add(Shape::convex_polygon(
            vec![fold, tip, lower],
            ACCENT,
            Stroke::NONE,
        ));
        for (star, size) in [
            (center + vec2(r * 0.98, -r * 0.87), r * 0.17),
            (center + vec2(-r * 1.1, r * 0.64), r * 0.14),
        ] {
            let points = (0..8).map(|i| {
                let angle = i as f32 * std::f32::consts::FRAC_PI_4;
                star + Vec2::angled(angle) * if i % 2 == 0 { size } else { size * 0.36 }
            });
            // A triangle fan keeps the concave sparkle sharp at every DPI.
            let mut mesh = egui::Mesh::default();
            mesh.colored_vertex(star, Color32::from_rgb(191, 178, 252));
            for point in points {
                mesh.colored_vertex(point, Color32::from_rgb(191, 178, 252));
            }
            for i in 0..8 {
                mesh.add_triangle(0, i + 1, (i + 1) % 8 + 1);
            }
            p.add(Shape::mesh(mesh));
        }
        ui.add_space(21.0);
        ui.heading(RichText::new("Welcome to Wayfinder").font(bold(heading)));
        ui.add_space(6.0);
        ui.label(
            RichText::new("Select an option from the sidebar to get started.")
                .size(16.0)
                .color(MUTED),
        );
    });
}

fn nav(ui: &mut Ui, label: &str, selected: bool, indent: f32, height: f32) -> Response {
    let (rect, response) =
        ui.allocate_exact_size(vec2(ui.available_width(), height), Sense::click());
    response.widget_info(|| {
        egui::WidgetInfo::selected(egui::WidgetType::Button, true, selected, label)
    });
    let radius = height * 0.28;
    if selected {
        ui.painter().rect_filled(rect, radius, ACTIVE);
        let bar = Rect::from_min_max(
            rect.left_top() + vec2(0.0, 3.0),
            pos2(rect.left() + 5.0, rect.bottom() - 3.0),
        );
        ui.painter().rect_filled(bar, CornerRadius::same(3), ACCENT);
    } else if response.hovered() || response.has_focus() {
        ui.painter().rect_filled(rect, radius, SECONDARY);
    }
    ui.painter().text(
        rect.left_center() + vec2(indent, 0.0),
        Align2::LEFT_CENTER,
        label,
        if selected {
            bold(16.0)
        } else {
            FontId::proportional(16.0)
        },
        WHITE,
    );
    response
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
        let mut shell = Shell {
            logo: ctx.load_texture(
                "test logo",
                ColorImage::filled([1, 1], WHITE),
                Default::default(),
            ),
            agents_open: true,
            current: "Activity",
        };
        let frame = |shell: &mut Shell, events| {
            ctx.run(
                egui::RawInput {
                    screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(1200.0, 800.0))),
                    events,
                    ..Default::default()
                },
                |ctx| shell.render(ctx),
            )
        };
        let _ = frame(&mut shell, vec![]);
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
        let menu = click(&mut shell, pos2(1020.0, 36.0));
        click(&mut shell, label_center(&menu, "Connections"));
        assert_eq!(shell.current, "Connections");

        click(&mut shell, pos2(110.0, 246.0));
        assert!(!shell.agents_open);
        let expanded = click(&mut shell, pos2(110.0, 246.0));
        assert!(shell.agents_open);
        click(&mut shell, label_center(&expanded, "Tools"));
        assert_eq!(shell.current, "Tools");

        let profile = click(&mut shell, pos2(1158.0, 36.0));
        assert_eq!(shell.current, "Profile");
        let settings = click(&mut shell, label_center(&profile, "Settings"));
        assert_eq!(shell.current, "Settings");
        click(&mut shell, label_center(&settings, "Wayfinder"));
        assert_eq!(shell.current, "Activity");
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
}
