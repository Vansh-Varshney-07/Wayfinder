use std::{path::PathBuf, time::Duration};

use eframe::egui::{
    self, Align, Align2, Button, Color32, FontId, Frame, Layout, Margin, Rect, RichText,
    ScrollArea, Sense, Stroke, TextEdit, TextureId, Ui, pos2, vec2,
};

use crate::{ACCENT, ACTIVE, BUTTON_TINT, DIVIDER, MUTED, TEXT, WHITE, bold, native};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Card {
    Running,
    Attention,
    Scheduled,
    Widget,
    Completed,
    Recent,
    Workspace,
    Robot,
}

impl Card {
    const ALL: [Self; 8] = [
        Self::Running,
        Self::Attention,
        Self::Scheduled,
        Self::Widget,
        Self::Completed,
        Self::Recent,
        Self::Workspace,
        Self::Robot,
    ];

    fn title(self) -> &'static str {
        match self {
            Self::Running => "Running Tasks",
            Self::Attention => "Needs Attention",
            Self::Scheduled => "Scheduled",
            Self::Widget => "Widget",
            Self::Completed => "Completed",
            Self::Recent => "Recent Activity",
            Self::Workspace => "Workspace Overview",
            Self::Robot => "Robot",
        }
    }

    fn empty(self) -> &'static str {
        match self {
            Self::Running => "No running tasks.",
            Self::Attention => "No items need attention.",
            Self::Scheduled => "No scheduled work.",
            Self::Widget => "Reserved for shortcuts.",
            Self::Completed => "No completed tasks.",
            Self::Recent => "No activity in this session.",
            Self::Workspace => "No workspace selected.",
            Self::Robot => "Reserved for a companion.",
        }
    }

    fn is_placeholder(self) -> bool {
        matches!(self, Self::Widget | Self::Robot)
    }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
enum Category {
    #[default]
    All,
    Tasks,
    Files,
    Artifacts,
    Workspaces,
    Activity,
}

impl Category {
    const ALL: [Self; 6] = [
        Self::All,
        Self::Tasks,
        Self::Files,
        Self::Artifacts,
        Self::Workspaces,
        Self::Activity,
    ];

    fn label(self) -> &'static str {
        match self {
            Self::All => "All",
            Self::Tasks => "Tasks",
            Self::Files => "Files",
            Self::Artifacts => "Artifacts",
            Self::Workspaces => "Workspaces",
            Self::Activity => "Activity",
        }
    }
}

struct Message {
    text: String,
    files: Vec<PathBuf>,
}

#[derive(Default)]
pub struct Home {
    expanded: Option<Card>,
    query: String,
    category: Category,
    newest_first: bool,
    chat_open: bool,
    focus_draft: bool,
    draft: String,
    attachments: Vec<PathBuf>,
    messages: Vec<Message>,
}

impl Home {
    pub fn show(&mut self, ui: &mut Ui, logo: TextureId, window: Option<&eframe::Frame>) {
        let bounds = ui.available_rect_before_wrap();
        watermark(ui, logo, bounds);
        let compact = bounds.height() < 485.0;
        let (greeting, clock) = native::local_time();
        ui.ctx().request_repaint_after(Duration::from_secs(15));

        ui.horizontal(|ui| {
            ui.vertical(|ui| {
                ui.heading(RichText::new(greeting).font(bold(if compact { 21.0 } else { 27.0 })));
                if !clock.is_empty() {
                    ui.label(RichText::new(clock).size(13.0).color(MUTED));
                }
            });
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                let width = (bounds.width() * 0.43).clamp(128.0, 390.0);
                let response = ui.add_sized(
                    [width, 36.0],
                    TextEdit::singleline(&mut self.query)
                        .id_salt("home search")
                        .hint_text("Search Wayfinder  ·  Ctrl+K"),
                );
                if ui.input_mut(|input| input.consume_key(egui::Modifiers::CTRL, egui::Key::K)) {
                    response.request_focus();
                }
            });
        });

        ui.add_space(if compact { 6.0 } else { 15.0 });
        let composer_height = if compact { 43.0 } else { 58.0 };
        let board_height = (ui.available_height() - composer_height - 13.0).max(0.0);
        ui.allocate_ui(vec2(ui.available_width(), board_height), |ui| {
            if !self.query.trim().is_empty() {
                self.search(ui, board_height);
            } else if let Some(card) = self.expanded {
                self.expanded_card(ui, card, board_height);
            } else {
                ScrollArea::vertical()
                    .id_salt("home dashboard cards")
                    .max_height(board_height)
                    .auto_shrink([false, false])
                    .show(ui, |ui| self.grid(ui));
            }
        });

        ui.add_space(10.0);
        self.composer(ui, composer_height, window);
        if self.chat_open {
            self.chat(ui.ctx(), window);
        }
    }

    fn grid(&mut self, ui: &mut Ui) {
        let width = ui.available_width();
        let columns = if width >= 730.0 { 4 } else { 2 };
        let gap = if columns == 2 { 7.0 } else { 12.0 };
        ui.spacing_mut().item_spacing.y = gap;

        for cards in Card::ALL.chunks(columns) {
            ui.horizontal_top(|ui| {
                ui.spacing_mut().item_spacing.x = gap;
                let available = width - gap * (columns - 1) as f32;
                for (index, &card) in cards.iter().enumerate() {
                    let card_width = if columns == 2 {
                        available / 2.0
                    } else if index == 3 {
                        available * 0.19
                    } else {
                        available * 0.27
                    };
                    if self.card(ui, card, card_width, columns == 2).clicked()
                        && !card.is_placeholder()
                    {
                        self.expanded = Some(card);
                    }
                }
            });
        }
    }

    fn card(&self, ui: &mut Ui, card: Card, width: f32, compact: bool) -> egui::Response {
        let pad = if compact { 9.0 } else { 14.0 };
        let gap = if compact { 4.0 } else { 7.0 };
        let content_width = (width - 2.0 * pad).max(1.0);
        let arrow_width = if card.is_placeholder() { 0.0 } else { 13.0 };
        let heading = ui.painter().layout(
            card.title().to_owned(),
            bold(if compact { 12.0 } else { 15.0 }),
            TEXT,
            (content_width - arrow_width).max(1.0),
        );
        let recent = self.messages.last().filter(|_| card == Card::Recent);
        let preview = match recent {
            Some(message) if !message.text.is_empty() => message.text.as_str().into(),
            Some(message) => message
                .files
                .first()
                .map_or_else(|| card.empty().into(), |file| file_name(file)),
            None => card.empty().into(),
        };
        let max_rows = match (recent.is_some(), compact) {
            (true, false) => 5,
            (true, true) | (false, false) => 3,
            (false, true) => 2,
        };
        let preview = ui.painter().layout_job(egui::text::LayoutJob {
            wrap: egui::text::TextWrapping {
                max_width: content_width,
                max_rows,
                ..Default::default()
            },
            ..egui::text::LayoutJob::simple(
                preview.chars().take(320).collect(),
                FontId::proportional(if compact { 11.0 } else { 13.0 }),
                MUTED,
                content_width,
            )
        });
        let height = pad * 2.0 + heading.size().y + gap + preview.size().y;
        let (rect, response) = ui.allocate_exact_size(
            vec2(width, height),
            if card.is_placeholder() {
                Sense::hover()
            } else {
                Sense::click()
            },
        );
        response.widget_info(|| {
            egui::WidgetInfo::labeled(
                egui::WidgetType::Button,
                !card.is_placeholder(),
                card.title(),
            )
        });
        let p = ui.painter().with_clip_rect(rect.shrink(1.0));
        let hovered = response.hovered() || response.has_focus();
        let fill = if hovered && !card.is_placeholder() {
            BUTTON_TINT
        } else {
            Color32::from_rgba_unmultiplied(255, 255, 255, 208)
        };
        p.rect(
            rect.shrink(0.75),
            12,
            fill,
            Stroke::new(1.0_f32, DIVIDER),
            egui::StrokeKind::Inside,
        );
        let top = rect.left_top() + vec2(pad, pad);
        let preview_top = top + vec2(0.0, heading.size().y + gap);
        p.galley(top, heading, TEXT);
        if !card.is_placeholder() {
            let c = rect.right_top() + vec2(-pad - 2.0, pad + 7.0);
            p.add(egui::Shape::line(
                vec![
                    c + vec2(-2.0, -4.0),
                    c + vec2(2.0, 0.0),
                    c + vec2(-2.0, 4.0),
                ],
                Stroke::new(1.4_f32, MUTED),
            ));
        }
        p.galley(preview_top, preview, MUTED);
        response
    }

    fn expanded_card(&mut self, ui: &mut Ui, card: Card, height: f32) {
        panel().show(ui, |ui| {
            ui.set_min_size(vec2(ui.available_width(), (height - 28.0).max(0.0)));
            if ui.button("← Dashboard").clicked() {
                self.expanded = None;
            }
            ui.add_space(7.0);
            ui.heading(RichText::new(card.title()).font(bold(22.0)));
            ui.add_space(5.0);
            ScrollArea::vertical()
                .id_salt("expanded home card")
                .max_height((height - 98.0).max(12.0))
                .show(ui, |ui| {
                    if card == Card::Recent && !self.messages.is_empty() {
                        for message in self.messages.iter().rev() {
                            message_content(ui, message);
                            ui.separator();
                        }
                    } else {
                        ui.label(RichText::new(card.empty()).color(MUTED));
                    }
                });
        });
    }

    fn search(&mut self, ui: &mut Ui, height: f32) {
        panel().show(ui, |ui| {
            ui.set_min_size(vec2(ui.available_width(), (height - 28.0).max(0.0)));
            ui.horizontal(|ui| {
                ui.heading(RichText::new("Search").font(bold(20.0)));
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if ui.button("Clear").clicked() {
                        self.query.clear();
                    }
                });
            });
            ui.horizontal(|ui| {
                egui::ComboBox::from_id_salt("home search category")
                    .selected_text(self.category.label())
                    .show_ui(ui, |ui| {
                        for category in Category::ALL {
                            ui.selectable_value(&mut self.category, category, category.label());
                        }
                    });
                ui.checkbox(&mut self.newest_first, "Newest first");
            });

            let terms: Vec<String> = self
                .query
                .split_whitespace()
                .map(str::to_lowercase)
                .collect();
            let matches = |value: &str| {
                let value = value.to_lowercase();
                terms.iter().all(|term| value.contains(term))
            };
            let mut results: Vec<_> = self.messages.iter().collect();
            if self.newest_first {
                results.reverse();
            }
            ScrollArea::vertical()
                .id_salt("home search results")
                .max_height((height - 115.0).max(12.0))
                .show(ui, |ui| {
                    let mut found = false;
                    for category in [Category::Activity, Category::Files] {
                        if self.category != Category::All && self.category != category {
                            continue;
                        }
                        let hits: Vec<_> = results
                            .iter()
                            .flat_map(|message| {
                                if category == Category::Files {
                                    message
                                        .files
                                        .iter()
                                        .filter_map(|file| {
                                            file.file_name()
                                                .map(|name| name.to_string_lossy().into_owned())
                                        })
                                        .collect::<Vec<_>>()
                                } else {
                                    vec![message.text.clone()]
                                }
                            })
                            .filter(|hit| !hit.is_empty() && matches(hit))
                            .collect();
                        if !hits.is_empty() {
                            found = true;
                            ui.label(RichText::new(category.label()).font(bold(14.0)));
                            for hit in hits {
                                ui.label(hit);
                            }
                        }
                    }
                    if !found {
                        ui.label(RichText::new("No matches in this Home session.").color(MUTED));
                    }
                });
        });
    }

    fn open_chat(&mut self) {
        self.chat_open = true;
        self.focus_draft = true;
    }

    fn composer(&mut self, ui: &mut Ui, height: f32, window: Option<&eframe::Frame>) {
        panel()
            .inner_margin(Margin::symmetric(9, 5))
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    let button_height = (height - 10.0).max(24.0);
                    let width = (ui.available_width() - 88.0).max(45.0);
                    let opening =
                        Button::new(RichText::new("Ask Wayfinder anything…").color(MUTED))
                            .frame(false);
                    if ui.add_sized([width, button_height], opening).clicked() {
                        self.open_chat();
                    }
                    if ui
                        .add_sized([78.0, button_height], Button::new("Attach"))
                        .clicked()
                    {
                        self.open_chat();
                        self.attach(window);
                    }
                });
            });
    }

    fn chat(&mut self, ctx: &egui::Context, window: Option<&eframe::Frame>) {
        let screen = ctx.content_rect();
        let width = (screen.width() * 0.60)
            .max(390.0)
            .min(screen.width() - 32.0);
        let height = (screen.height() * 0.60)
            .max(300.0)
            .min(screen.height() - 36.0);
        let response = egui::Modal::new(egui::Id::new("home chat"))
            .frame(panel())
            .show(ctx, |ui| {
                ui.set_width(width);
                ui.horizontal(|ui| {
                    ui.heading(RichText::new("Wayfinder chat").font(bold(22.0)));
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if ui.button("Close").clicked() {
                            self.chat_open = false;
                        }
                    });
                });
                ui.label(
                    RichText::new("No workspace selected  ·  Local conversation")
                        .size(12.0)
                        .color(MUTED),
                );
                ui.separator();
                ScrollArea::vertical()
                    .id_salt("home conversation")
                    .stick_to_bottom(true)
                    .min_scrolled_height(height - 164.0)
                    .max_height(height - 164.0)
                    .show(ui, |ui| {
                        if self.messages.is_empty() {
                            ui.label(
                                RichText::new("Start with a message or attach a file.")
                                    .color(MUTED),
                            );
                        }
                        for message in &self.messages {
                            ui.label(RichText::new("You").font(bold(13.0)));
                            message_content(ui, message);
                            ui.add_space(8.0);
                        }
                    });
                ui.separator();
                if !self.attachments.is_empty() {
                    ScrollArea::horizontal().max_height(27.0).show(ui, |ui| {
                        ui.horizontal(|ui| {
                            let mut remove = None;
                            for (index, file) in self.attachments.iter().enumerate() {
                                if ui
                                    .button(format!("{}  ×", file_name(file)))
                                    .on_hover_text("Remove attachment")
                                    .clicked()
                                {
                                    remove = Some(index);
                                }
                            }
                            if let Some(index) = remove {
                                self.attachments.remove(index);
                            }
                        });
                    });
                }
                let editor = ui.add_sized(
                    [width, 58.0],
                    TextEdit::multiline(&mut self.draft).hint_text("Write a message…"),
                );
                if self.focus_draft {
                    editor.request_focus();
                    self.focus_draft = false;
                }
                ui.horizontal(|ui| {
                    if ui.button("Attach").clicked() {
                        self.attach(window);
                    }
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if ui
                            .add_enabled(
                                !self.draft.trim().is_empty() || !self.attachments.is_empty(),
                                Button::new(RichText::new("Send").color(WHITE)).fill(ACTIVE),
                            )
                            .clicked()
                        {
                            self.submit();
                        }
                    });
                });
            });
        if response.should_close() {
            self.chat_open = false;
        }
    }

    fn attach(&mut self, window: Option<&eframe::Frame>) {
        if let Some(file) = window.and_then(native::choose_attachment)
            && !self.attachments.contains(&file)
        {
            self.attachments.push(file);
        }
    }

    fn submit(&mut self) {
        let draft = std::mem::take(&mut self.draft);
        let files = std::mem::take(&mut self.attachments);
        if !draft.trim().is_empty() || !files.is_empty() {
            self.messages.push(Message {
                text: draft.trim().to_owned(),
                files,
            });
        }
    }
}

fn panel() -> Frame {
    Frame::new()
        .fill(WHITE)
        .stroke(Stroke::new(1.0_f32, DIVIDER))
        .corner_radius(12)
        .inner_margin(13)
}

fn file_name(path: &std::path::Path) -> std::borrow::Cow<'_, str> {
    path.file_name()
        .unwrap_or(path.as_os_str())
        .to_string_lossy()
}

fn message_content(ui: &mut Ui, message: &Message) {
    if !message.text.is_empty() {
        ui.label(&message.text);
    }
    for file in &message.files {
        ui.label(RichText::new(file_name(file)).color(MUTED));
    }
}

fn watermark(ui: &Ui, logo: TextureId, bounds: Rect) {
    let center = bounds.center();
    let mark = (bounds.width() * 0.21).clamp(70.0, 175.0);
    ui.painter().image(
        logo,
        Rect::from_center_size(center - vec2(0.0, mark * 0.46), vec2(mark, mark)),
        Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)),
        Color32::WHITE.gamma_multiply(0.24),
    );
    ui.painter().text(
        center + vec2(0.0, mark * 0.44),
        Align2::CENTER_CENTER,
        "Wayfinder",
        bold(mark * 0.43),
        ACCENT.gamma_multiply(0.24),
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn card_height_grows_when_its_preview_wraps() {
        let ctx = egui::Context::default();
        crate::set_theme(&ctx);
        let empty = Home::default();
        let filled = Home {
            messages: vec![Message {
                text: "A longer draft with several useful details that wrap across multiple lines in the card preview.".into(),
                files: vec![],
            }],
            ..Default::default()
        };
        let _ = ctx.run(egui::RawInput::default(), |ctx| {
            egui::CentralPanel::default().show(ctx, |ui| {
                let short = empty.card(ui, Card::Recent, 180.0, false);
                let long = filled.card(ui, Card::Recent, 180.0, false);
                assert!(long.rect.height() > short.rect.height());
            });
        });
    }

    #[test]
    fn dashboard_keeps_all_cards_and_composer_visible_at_minimum_window_size() {
        let ctx = egui::Context::default();
        crate::set_theme(&ctx);
        let logo = ctx.load_texture(
            "test watermark",
            egui::ColorImage::filled([1, 1], WHITE),
            Default::default(),
        );
        let mut home = Home::default();
        let input = || egui::RawInput {
            screen_rect: Some(Rect::from_min_size(egui::Pos2::ZERO, vec2(700.0, 520.0))),
            ..Default::default()
        };
        let mut render = |ctx: &egui::Context| {
            egui::SidePanel::left("test navigation")
                .exact_width(188.0)
                .show(ctx, |_| {});
            egui::TopBottomPanel::top("test toolbar")
                .exact_height(59.0)
                .show(ctx, |_| {});
            egui::CentralPanel::default()
                .frame(Frame::new().inner_margin(Margin::symmetric(20, 10)))
                .show(ctx, |ui| home.show(ui, logo.id(), None));
        };
        let _ = ctx.run(input(), &mut render);
        let frame = ctx.run(input(), &mut render);
        for label in Card::ALL
            .map(Card::title)
            .into_iter()
            .chain(["Ask Wayfinder anything…"])
        {
            assert!(
                frame.shapes.iter().any(|shape| matches!(&shape.shape,
                egui::Shape::Text(text) if text.galley.text() == label &&
                    shape.clip_rect.contains_rect(text.visual_bounding_rect()))),
                "{label} was clipped"
            );
        }
    }

    #[test]
    fn local_chat_retains_draft_and_never_creates_task_status() {
        let mut home = Home::default();
        home.open_chat();
        home.draft = "  Find my draft  ".into();
        home.chat_open = false;
        home.open_chat();
        assert_eq!(home.draft, "  Find my draft  ");
        home.submit();
        assert_eq!(home.messages[0].text, "Find my draft");
        assert!(home.draft.is_empty());
        assert_eq!(Card::Running.empty(), "No running tasks.");
    }
}
