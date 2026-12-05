#![cfg_attr(target_os = "windows", windows_subsystem = "windows")]

mod brand;

use eframe::egui::{
    self, Align, Button, Color32, ColorImage, FontId, Frame, Layout, Margin, Pos2, Rect, Response,
    RichText, Sense, Stroke, TextureHandle, Ui, Vec2, pos2, vec2,
};

const fn color([r, g, b]: [u8; 3]) -> Color32 {
    Color32::from_rgb(r, g, b)
}

const PAPER: Color32 = color(brand::PAPER);
const FOREST: Color32 = color(brand::FOREST);
const BOTTLE: Color32 = color(brand::BOTTLE);
const LINE: Color32 = Color32::from_rgb(215, 215, 183);
const SOFT_GREEN: Color32 = Color32::from_rgb(175, 207, 183);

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

struct Shell {
    logo: TextureHandle,
    agents_open: bool,
    current: Option<&'static str>,
}

impl Shell {
    fn new(cc: &eframe::CreationContext<'_>) -> Self {
        cc.egui_ctx.set_visuals(egui::Visuals::light());
        let logo = cc.egui_ctx.load_texture(
            "Wayfinder compass",
            ColorImage::from_rgba_unmultiplied([128, 128], &brand::logo(128)),
            egui::TextureOptions::LINEAR,
        );
        Self {
            logo,
            agents_open: true,
            current: None,
        }
    }

    fn header(&mut self, ctx: &egui::Context) {
        egui::TopBottomPanel::top("header")
            .frame(
                Frame::new()
                    .fill(PAPER)
                    .inner_margin(Margin::symmetric(22, 12)),
            )
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    let home = ui
                        .add(
                            Button::image(egui::Image::new((self.logo.id(), vec2(42.0, 42.0))))
                                .frame(false),
                        )
                        .on_hover_text("Wayfinder home");
                    home.widget_info(|| {
                        egui::WidgetInfo::labeled(egui::WidgetType::Button, true, "Wayfinder home")
                    });
                    if home.clicked() {
                        self.current = None;
                    }
                    ui.add_space(3.0);
                    ui.label(RichText::new("Wayfinder").size(32.0).strong().color(FOREST));

                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        let profile = ui
                            .add_sized([42.0, 42.0], Button::new("").fill(FOREST).corner_radius(21))
                            .on_hover_text("Profile");
                        profile.widget_info(|| {
                            egui::WidgetInfo::labeled(egui::WidgetType::Button, true, "Profile")
                        });
                        draw_profile(ui, profile.rect.center(), PAPER);
                        egui::Popup::menu(&profile).show(|ui| {
                            if ui.button("Profile").clicked() {
                                self.current = Some("Profile");
                                ui.close();
                            }
                        });
                        ui.add_space(8.0);
                        let workspace = ui.add_sized(
                            [148.0, 42.0],
                            Button::new(
                                RichText::new("Workspace   ")
                                    .size(15.0)
                                    .strong()
                                    .color(PAPER),
                            )
                            .fill(BOTTLE)
                            .corner_radius(12),
                        );
                        workspace.widget_info(|| {
                            egui::WidgetInfo::labeled(egui::WidgetType::Button, true, "Workspace")
                        });
                        draw_chevron(ui, workspace.rect.right_center() - vec2(25.0, 0.0), true);
                        egui::Popup::menu(&workspace)
                            .frame(Frame::new().fill(BOTTLE).corner_radius(10).inner_margin(6))
                            .show(|ui| {
                                ui.visuals_mut().widgets.hovered.weak_bg_fill = FOREST;
                                ui.visuals_mut().widgets.active.weak_bg_fill = FOREST;
                                let item = Button::new(RichText::new("Connections").color(PAPER));
                                if ui.add_sized([136.0, 30.0], item).clicked() {
                                    self.current = Some("Connections");
                                    ui.close();
                                }
                            });
                    });
                });
            });
    }

    fn sidebar(&mut self, ctx: &egui::Context) {
        let width = (ctx.content_rect().width() * 0.2).max(148.0);
        egui::SidePanel::left("navigation")
            .resizable(false)
            .exact_width(width)
            .frame(
                Frame::new()
                    .fill(FOREST)
                    .inner_margin(Margin::symmetric(12, 16)),
            )
            .show(ctx, |ui| {
                if nav(
                    ui,
                    "Activity",
                    Icon::Activity,
                    self.current == Some("Activity"),
                    0.0,
                )
                .clicked()
                {
                    self.current = Some("Activity");
                }
                if nav(
                    ui,
                    "Automations",
                    Icon::Automations,
                    self.current == Some("Automations"),
                    0.0,
                )
                .clicked()
                {
                    self.current = Some("Automations");
                }
                ui.add_space(5.0);
                let agents = nav(ui, "Agents", Icon::Agents, false, 0.0);
                draw_chevron(
                    ui,
                    agents.rect.right_center() - vec2(13.0, 0.0),
                    self.agents_open,
                );
                if agents.clicked() {
                    self.agents_open = !self.agents_open;
                }
                if self.agents_open {
                    for label in ["Agents", "Skills", "Tools"] {
                        if nav(ui, label, Icon::None, self.current == Some(label), 30.0).clicked() {
                            self.current = Some(label);
                        }
                    }
                }
                ui.with_layout(Layout::bottom_up(Align::Min), |ui| {
                    if nav(
                        ui,
                        "Settings",
                        Icon::Settings,
                        self.current == Some("Settings"),
                        0.0,
                    )
                    .clicked()
                    {
                        self.current = Some("Settings");
                    }
                    if nav(
                        ui,
                        "Security",
                        Icon::Security,
                        self.current == Some("Security"),
                        0.0,
                    )
                    .clicked()
                    {
                        self.current = Some("Security");
                    }
                    ui.painter().hline(
                        ui.max_rect().x_range(),
                        ui.cursor().bottom() - 8.0,
                        Stroke::new(1.0_f32, Color32::from_rgb(54, 108, 75)),
                    );
                });
            });
    }
}

impl eframe::App for Shell {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        self.header(ctx);
        self.sidebar(ctx);
        egui::CentralPanel::default()
            .frame(
                Frame::new()
                    .fill(PAPER)
                    .inner_margin(Margin::same(26))
                    .stroke(Stroke::new(1.0_f32, LINE)),
            )
            .show(ctx, |ui| {
                if let Some(title) = self.current {
                    ui.heading(RichText::new(title).size(28.0).strong().color(FOREST));
                }
            });
    }
}

#[derive(Clone, Copy)]
enum Icon {
    Activity,
    Automations,
    Agents,
    Security,
    Settings,
    None,
}

fn nav(ui: &mut Ui, label: &str, icon: Icon, selected: bool, indent: f32) -> Response {
    let (rect, response) = ui.allocate_exact_size(vec2(ui.available_width(), 41.0), Sense::click());
    response.widget_info(|| {
        egui::WidgetInfo::selected(egui::WidgetType::Button, true, selected, label)
    });
    if selected || response.hovered() || response.has_focus() {
        ui.painter().rect_filled(rect, 8, BOTTLE);
    }
    let center = pos2(rect.left() + 19.0, rect.center().y);
    draw_icon(ui, center, icon);
    ui.painter().text(
        center + vec2(17.0 + indent, 0.0),
        egui::Align2::LEFT_CENTER,
        label,
        FontId::proportional(15.0),
        PAPER,
    );
    response
}

fn draw_chevron(ui: &Ui, center: Pos2, expanded: bool) {
    let points = if expanded {
        [vec2(-3.0, -2.0), vec2(0.0, 1.0), vec2(3.0, -2.0)]
    } else {
        [vec2(-1.0, -3.0), vec2(2.0, 0.0), vec2(-1.0, 3.0)]
    };
    ui.painter().add(egui::Shape::line(
        points.map(|p| center + p).to_vec(),
        Stroke::new(1.5_f32, SOFT_GREEN),
    ));
}

fn draw_icon(ui: &Ui, c: Pos2, icon: Icon) {
    let p = ui.painter();
    let stroke = Stroke::new(1.5_f32, SOFT_GREEN);
    let path = |points: &[(f32, f32)]| {
        let points = points.iter().map(|&(x, y)| c + vec2(x, y)).collect();
        p.add(egui::Shape::line(points, stroke));
    };
    match icon {
        Icon::Activity => path(&[
            (-8.0, 0.0),
            (-4.0, 0.0),
            (-1.0, -6.0),
            (2.0, 6.0),
            (5.0, 0.0),
            (8.0, 0.0),
        ]),
        Icon::Automations => path(&[
            (2.0, -8.0),
            (-6.0, 1.0),
            (-0.5, 1.0),
            (-2.0, 8.0),
            (6.0, -1.0),
            (0.5, -1.0),
            (2.0, -8.0),
        ]),
        Icon::Agents => draw_profile(ui, c, SOFT_GREEN),
        Icon::Security => path(&[
            (0.0, -8.0),
            (7.0, -5.0),
            (6.0, 2.0),
            (3.0, 6.0),
            (0.0, 8.0),
            (-3.0, 6.0),
            (-6.0, 2.0),
            (-7.0, -5.0),
            (0.0, -8.0),
        ]),
        Icon::Settings => {
            let outline = (0..=32)
                .map(|i| {
                    let angle = (i as f32) * std::f32::consts::TAU / 32.0;
                    let radius = if i % 4 < 2 { 8.0 } else { 6.4 };
                    c + Vec2::angled(angle) * radius
                })
                .collect();
            p.add(egui::Shape::line(outline, stroke));
            p.circle_stroke(c, 2.5, stroke);
        }
        Icon::None => {}
    }
}

fn draw_profile(ui: &Ui, c: Pos2, tint: Color32) {
    let p = ui.painter();
    let stroke = Stroke::new(1.5_f32, tint);
    p.circle_stroke(c - vec2(0.0, 3.3), 3.2, stroke);
    let bounds = Rect::from_center_size(c + vec2(0.0, 7.0), vec2(15.0, 10.0));
    let arc = (0..=16)
        .map(|i| {
            let angle = std::f32::consts::PI * (i as f32) / 16.0;
            bounds.center()
                + vec2(
                    angle.cos() * bounds.width() / 2.0,
                    -angle.sin() * bounds.height() / 2.0,
                )
        })
        .collect();
    p.add(egui::Shape::line(arc, stroke));
}
