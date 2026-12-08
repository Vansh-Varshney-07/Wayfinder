use std::{borrow::Cow, num::NonZeroU32, path::PathBuf, time::Duration};

use eframe::egui::{
    self, Align, Button, Color32, FontId, Frame, Layout, Margin, Rect, RichText, ScrollArea, Sense,
    Stroke, TextEdit, TextureId, Ui, pos2, vec2,
};

use crate::{
    bold, native,
    theme::{Palette, palette},
    ui_parts,
};

/// A read-only snapshot supplied by the future Home data source.
#[derive(Default)]
pub struct DashboardSnapshot {
    pub running: Vec<DashboardItem>,
    pub attention: Vec<DashboardItem>,
    pub scheduled: Vec<DashboardItem>,
    pub completed: Vec<DashboardItem>,
    pub recent_activity: Vec<DashboardItem>,
    pub workspaces: Vec<DashboardItem>,
}

pub struct DashboardItem {
    pub title: String,
    pub status: String,
    pub summary: String,
    pub details: Vec<(String, String)>,
    pub progress: Option<MeasuredProgress>,
}

pub struct MeasuredProgress {
    pub completed: u32,
    pub total: NonZeroU32,
}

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

    fn items(self, snapshot: &DashboardSnapshot) -> &[DashboardItem] {
        match self {
            Self::Running => &snapshot.running,
            Self::Attention => &snapshot.attention,
            Self::Scheduled => &snapshot.scheduled,
            Self::Completed => &snapshot.completed,
            Self::Recent => &snapshot.recent_activity,
            Self::Workspace => &snapshot.workspaces,
            Self::Widget | Self::Robot => &[],
        }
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
    dashboard_focus: Option<egui::Id>,
    focus_dashboard_back: bool,
    transition_started: Option<f64>,
    query: String,
    category: Category,
    newest_first: bool,
    chat_open: bool,
    chat_return_focus: Option<egui::Id>,
    focus_draft: bool,
    draft: String,
    attachments: Vec<PathBuf>,
    messages: Vec<Message>,
}

impl Home {
    pub fn show(
        &mut self,
        ui: &mut Ui,
        logo: TextureId,
        snapshot: &DashboardSnapshot,
        window: Option<&eframe::Frame>,
        profile_name: &str,
        workspace_name: Option<&str>,
    ) {
        let bounds = ui.available_rect_before_wrap();
        let p = palette(ui.ctx());
        let compact = bounds.height() < 485.0;
        ambient(ui, bounds, p);
        if !compact && self.expanded.is_none() && self.query.trim().is_empty() {
            welcome_mark(ui, logo, bounds);
        }
        let (greeting, clock) = native::local_time();
        ui.ctx().request_repaint_after(Duration::from_secs(15));
        let name = profile_name.trim();
        let title = if name.is_empty() {
            Cow::Borrowed(greeting)
        } else {
            Cow::Owned(format!("{greeting}, {name}"))
        };
        ui.heading(RichText::new(title).font(bold(if compact { 24.0 } else { 32.0 })));
        ui.horizontal_wrapped(|ui| {
            if !clock.is_empty() {
                ui_parts::supporting_text(ui, clock);
                ui.separator();
            }
            let scope = workspace_name.map_or_else(
                || "No workspace selected".to_owned(),
                |workspace| format!("Active workspace: {workspace}"),
            );
            ui_parts::supporting_text(ui, scope);
        });

        ui.add_space(if compact { 7.0 } else { 18.0 });
        let composer_height = if compact { 44.0 } else { 52.0 };
        let board_height = (ui.available_height() - composer_height - 13.0).max(0.0);
        ui.allocate_ui(vec2(ui.available_width(), board_height), |ui| {
            if !self.query.trim().is_empty() {
                self.search(ui, board_height);
            } else if let Some(card) = self.expanded {
                let inset = self.board_transition(ui);
                self.expanded_card(ui, card, card.items(snapshot), board_height - inset);
            } else {
                let inset = self.board_transition(ui);
                ScrollArea::vertical()
                    .id_salt("home dashboard cards")
                    .max_height((board_height - inset).max(0.0))
                    .auto_shrink([false, false])
                    .show(ui, |ui| self.grid(ui, snapshot));
            }
        });

        ui.add_space(10.0);
        self.composer(ui, composer_height, window);
        if self.chat_open {
            self.chat(ui.ctx(), window, workspace_name);
        } else {
            ui_parts::restore_modal_focus(ui.ctx(), &mut self.chat_return_focus);
        }
    }

    pub fn search_input(&mut self, ui: &mut Ui, width: f32) {
        let p = palette(ui.ctx());
        let hint = if width < 245.0 {
            "Search this session"
        } else {
            "Search this session · Ctrl+K"
        };
        let response = ui
            .add_sized(
                [width, 36.0],
                TextEdit::singleline(&mut self.query)
                    .id_salt("home search")
                    .hint_text(RichText::new(hint).color(p.muted))
                    .margin(Margin {
                        left: 32,
                        right: 10,
                        top: 8,
                        bottom: 8,
                    }),
            )
            .on_hover_text("Search messages and attachment names in this session · Ctrl+K");
        let center = response.rect.left_center() + vec2(15.0, -1.0);
        let stroke = Stroke::new(1.4_f32, p.muted);
        ui.painter().circle_stroke(center, 4.6, stroke);
        ui.painter()
            .line_segment([center + vec2(3.7, 3.7), center + vec2(7.0, 7.0)], stroke);
        ui_parts::name_editor(&response, "Search this Home session", &self.query);
        ui_parts::focus_ring(ui, &response, 8);
        if !self.chat_open
            && ui.ctx().memory(|memory| memory.top_modal_layer().is_none())
            && ui.input_mut(|input| input.consume_key(egui::Modifiers::CTRL, egui::Key::K))
        {
            response.request_focus();
        }
    }

    fn board_transition(&mut self, ui: &mut Ui) -> f32 {
        let Some(start) = self.transition_started else {
            return 0.0;
        };
        let duration = f64::from(ui.style().animation_time);
        let elapsed = ui.input(|input| input.time) - start;
        if duration <= 0.0 || elapsed >= duration {
            self.transition_started = None;
            return 0.0;
        }
        let remaining = 1.0 - egui::emath::easing::quadratic_out((elapsed / duration) as f32);
        let inset = remaining * 5.0;
        ui.add_space(inset);
        ui.multiply_opacity(1.0 - remaining * 0.22);
        ui.ctx().request_repaint();
        inset
    }

    fn select_card(&mut self, ui: &Ui, card: Option<Card>) {
        self.expanded = card;
        self.transition_started = Some(ui.input(|input| input.time));
        ui.ctx().request_repaint();
    }

    fn grid(&mut self, ui: &mut Ui, snapshot: &DashboardSnapshot) {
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
                    let preview =
                        self.card(ui, card, card.items(snapshot), card_width, columns == 2);
                    if preview.clicked() && !card.is_placeholder() {
                        self.dashboard_focus = Some(preview.id);
                        self.focus_dashboard_back = true;
                        self.select_card(ui, Some(card));
                    }
                }
            });
        }
    }

    fn card(
        &self,
        ui: &mut Ui,
        card: Card,
        items: &[DashboardItem],
        width: f32,
        compact: bool,
    ) -> egui::Response {
        let theme = palette(ui.ctx());
        let pad = if compact { 10.0 } else { 14.0 };
        let gap = if compact { 4.0 } else { 7.0 };
        let icon_space = if compact { 28.0 } else { 33.0 };
        let content_width = (width - 2.0 * pad - icon_space).max(1.0);
        let arrow_width = if card.is_placeholder() { 0.0 } else { 13.0 };
        let heading = ui.painter().layout(
            card.title().to_owned(),
            bold(if compact { 12.5 } else { 14.0 }),
            theme.text,
            (content_width - arrow_width).max(1.0),
        );
        let recent = self.messages.last().filter(|_| card == Card::Recent);
        let line = |text: &str, max_rows| {
            ui.painter().layout_job(egui::text::LayoutJob {
                wrap: egui::text::TextWrapping {
                    max_width: content_width,
                    max_rows,
                    ..Default::default()
                },
                ..egui::text::LayoutJob::simple(
                    text.chars().take(320).collect(),
                    FontId::proportional(if compact { 11.5 } else { 13.0 }),
                    theme.muted,
                    content_width,
                )
            })
        };
        let mut previews = Vec::new();
        const PREVIEW_COUNT: usize = 4;
        if items.is_empty() {
            let preview = match recent {
                Some(message) if !message.text.is_empty() => Cow::Borrowed(message.text.as_str()),
                Some(message) => message
                    .files
                    .first()
                    .map_or(Cow::Borrowed(card.empty()), |file| file_name(file)),
                None => Cow::Borrowed(card.empty()),
            };
            let max_rows = match (recent.is_some(), compact) {
                (true, false) => 5,
                (true, true) | (false, false) => 3,
                (false, true) => 2,
            };
            previews.push(line(&preview, max_rows));
        } else {
            previews.extend(
                items
                    .iter()
                    .take(PREVIEW_COUNT)
                    .map(|item| line(&item.title, 1)),
            );
            if items.len() > PREVIEW_COUNT {
                previews.push(line(&format!("+{} more", items.len() - PREVIEW_COUNT), 1));
            }
        }
        let preview_height = previews.iter().map(|line| line.size().y).sum::<f32>()
            + 3.0 * previews.len().saturating_sub(1) as f32;
        let height = (pad * 2.0 + heading.size().y + gap + preview_height).max(if compact {
            60.0
        } else {
            88.0
        });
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
        let hovered = (response.hovered() || response.has_focus()) && !card.is_placeholder();
        let glow = ui.ctx().animate_bool_with_time(
            response.id.with("card hover"),
            hovered,
            ui.style().animation_time * 0.7,
        );
        let resting_fill = if card.is_placeholder() {
            theme.subtle
        } else {
            theme.surface
        };
        let resting = egui::Rgba::from(resting_fill);
        let fill = Color32::from(resting * (1.0 - glow) + egui::Rgba::from(theme.hover) * glow);
        p.rect(
            rect.shrink(0.75),
            12,
            fill,
            Stroke::new(1.0_f32, theme.border),
            egui::StrokeKind::Inside,
        );
        card_icon(
            ui,
            card,
            rect.left_top() + vec2(pad + 10.0, pad + 10.0),
            !items.is_empty(),
        );
        let top = rect.left_top() + vec2(pad + icon_space, pad);
        let mut preview_top = top + vec2(0.0, heading.size().y + gap);
        p.galley(top, heading, theme.text);
        if !card.is_placeholder() {
            let c = rect.right_top() + vec2(-pad - 2.0, pad + 7.0);
            p.add(egui::Shape::line(
                vec![
                    c + vec2(-2.0, -4.0),
                    c + vec2(2.0, 0.0),
                    c + vec2(-2.0, 4.0),
                ],
                Stroke::new(1.4_f32, theme.muted),
            ));
        }
        for preview in previews {
            let advance = preview.size().y + 3.0;
            p.galley(preview_top, preview, theme.muted);
            preview_top.y += advance;
        }
        ui_parts::focus_ring(ui, &response, 12);
        response
    }

    fn expanded_card(&mut self, ui: &mut Ui, card: Card, items: &[DashboardItem], height: f32) {
        let theme = palette(ui.ctx());
        ui_parts::surface(ui.ctx()).inner_margin(13).show(ui, |ui| {
            ui.set_min_size(vec2(ui.available_width(), (height - 28.0).max(0.0)));
            let back = ui.add(ui_parts::action("← Dashboard"));
            if std::mem::take(&mut self.focus_dashboard_back) {
                back.request_focus();
            }
            ui_parts::focus_ring(ui, &back, 8);
            if back.clicked() {
                self.select_card(ui, None);
                if let Some(anchor) = self.dashboard_focus.take() {
                    ui.ctx().memory_mut(|memory| memory.request_focus(anchor));
                }
            }
            ui.add_space(7.0);
            ui.heading(RichText::new(card.title()).font(bold(22.0)));
            ui.add_space(5.0);
            ScrollArea::vertical()
                .id_salt(("expanded home card", card.title()))
                .max_height((height - 98.0).max(12.0))
                .show(ui, |ui| {
                    let has_local_activity = card == Card::Recent && !self.messages.is_empty();
                    if items.is_empty() && !has_local_activity {
                        ui.label(RichText::new(card.empty()).color(theme.muted));
                    }
                    for item in items {
                        dashboard_detail(ui, item);
                        ui.add_space(7.0);
                    }
                    if has_local_activity {
                        for message in self.messages.iter().rev() {
                            message_content(ui, message);
                            ui.separator();
                        }
                    }
                });
        });
    }

    fn search(&mut self, ui: &mut Ui, height: f32) {
        let theme = palette(ui.ctx());
        ui_parts::surface(ui.ctx()).inner_margin(13).show(ui, |ui| {
            ui.set_min_size(vec2(ui.available_width(), (height - 28.0).max(0.0)));
            ui.horizontal(|ui| {
                ui.heading(RichText::new("Session search").font(bold(20.0)));
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    let clear = ui.add(ui_parts::action("Clear search"));
                    ui_parts::focus_ring(ui, &clear, 8);
                    if clear.clicked() {
                        self.query.clear();
                    }
                });
            });
            ui_parts::supporting_text(ui, "Searches messages and attached file names in this Home session.");
            ui.add_space(5.0);
            ui.horizontal_wrapped(|ui| {
                ui.spacing_mut().interact_size.y = ui_parts::CONTROL_HEIGHT;
                let label = ui.label("Category");
                let combo = egui::ComboBox::from_id_salt("home search category")
                    .selected_text(self.category.label())
                    .show_ui(ui, |ui| {
                        for category in Category::ALL {
                            ui.selectable_value(&mut self.category, category, category.label());
                        }
                    });
                let combo = combo.response.labelled_by(label.id);
                ui_parts::focus_ring(ui, &combo, 8);
                let sort = ui.checkbox(&mut self.newest_first, "Newest first");
                ui_parts::focus_ring(ui, &sort, 5);
            });
            ui.separator();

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
                .max_height((height - 132.0).max(12.0))
                .show(ui, |ui| {
                    if matches!(self.category, Category::Tasks | Category::Artifacts | Category::Workspaces) {
                        ui_parts::supporting_text(
                            ui,
                            "This category is unavailable in session search. Choose All, Files or Activity.",
                        );
                        return;
                    }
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
                            let result_label = if category == Category::Activity {
                                "Messages"
                            } else {
                                category.label()
                            };
                            ui.label(RichText::new(result_label).font(bold(14.0)));
                            for hit in hits {
                                ui.label(hit);
                            }
                        }
                    }
                    if !found {
                        ui.label(
                            RichText::new("No matches. Change the search text or category.").color(theme.muted),
                        );
                    }
                });
        });
    }

    fn open_chat(&mut self, opener: egui::Id) {
        self.chat_open = true;
        self.focus_draft = true;
        self.chat_return_focus = Some(opener);
    }

    fn composer(&mut self, ui: &mut Ui, height: f32, window: Option<&eframe::Frame>) {
        let p = palette(ui.ctx());
        ui_parts::surface(ui.ctx())
            .inner_margin(Margin::symmetric(9, 5))
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 5.0;
                    let button_height = (height - 10.0).max(24.0);
                    let controls = 50.0 + 61.0 + 58.0 + 3.0 * ui.spacing().item_spacing.x;
                    let width = (ui.available_width() - controls).max(50.0);
                    let draft = ui.add_sized(
                        [width, button_height],
                        TextEdit::singleline(&mut self.draft)
                            .frame(false)
                            .hint_text(RichText::new("Write a local message…").color(p.muted))
                            .margin(Margin::symmetric(9, 5)),
                    );
                    ui_parts::name_editor(&draft, "Local chat message", &self.draft);
                    ui_parts::focus_ring(ui, &draft, 7);
                    let enter =
                        draft.lost_focus() && ui.input(|input| input.key_pressed(egui::Key::Enter));
                    let chat = ui
                        .add_sized([50.0, button_height], Button::new("Chat"))
                        .on_hover_text("Open local conversation");
                    ui_parts::focus_ring(ui, &chat, 8);
                    if chat.clicked() {
                        self.open_chat(chat.id);
                    }
                    let attach = ui
                        .add_sized([61.0, button_height], Button::new("Attach"))
                        .on_hover_text("Attach a file");
                    attach.widget_info(|| {
                        egui::WidgetInfo::labeled(egui::WidgetType::Button, true, "Attach a file")
                    });
                    ui_parts::focus_ring(ui, &attach, 8);
                    if attach.clicked() {
                        self.open_chat(attach.id);
                        self.attach(window);
                    }
                    let can_send = !self.draft.trim().is_empty() || !self.attachments.is_empty();
                    let send = ui
                        .add_enabled_ui(can_send, |ui| {
                            ui.add_sized(
                                [58.0, button_height],
                                ui_parts::primary_action(ui, "Send"),
                            )
                        })
                        .inner
                        .on_hover_text("Add this message to the local conversation");
                    ui_parts::focus_ring(ui, &send, 9);
                    if can_send && (send.clicked() || enter) {
                        self.submit();
                        self.open_chat(draft.id);
                    }
                });
            });
    }

    fn chat(
        &mut self,
        ctx: &egui::Context,
        window: Option<&eframe::Frame>,
        workspace: Option<&str>,
    ) {
        let theme = palette(ctx);
        let screen = ctx.content_rect();
        let width = (screen.width() * 0.60)
            .max(390.0)
            .min(screen.width() - 32.0);
        let height = (screen.height() * 0.60)
            .max(300.0)
            .min(screen.height() - 36.0);
        let response =
            ui_parts::dialog(ctx, egui::Id::new(("home chat", workspace))).show(ctx, |ui| {
                ui.set_width(width);
                ui.horizontal(|ui| {
                    ui.heading(RichText::new("Wayfinder chat").font(bold(22.0)));
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        let close = ui.add(ui_parts::action("Close"));
                        ui_parts::focus_ring(ui, &close, 8);
                        if close.clicked() {
                            self.chat_open = false;
                        }
                    });
                });
                ui.label(
                    RichText::new(match workspace {
                        Some(name) => format!("Workspace: {name} · Local conversation"),
                        None => "No workspace selected · Local conversation".into(),
                    })
                    .size(12.0)
                    .color(theme.muted),
                );
                ui_parts::supporting_text(ui, "Messages and attachments stay in this session.");
                ui.add_space(4.0);
                ui.separator();
                ScrollArea::vertical()
                    .id_salt("home conversation")
                    .stick_to_bottom(true)
                    .auto_shrink([false, false])
                    .max_height(
                        (height
                            - if self.attachments.is_empty() {
                                184.0
                            } else {
                                222.0
                            })
                        .max(70.0),
                    )
                    .show(ui, |ui| {
                        if self.messages.is_empty() {
                            ui.add_space(10.0);
                            ui_parts::supporting_text(ui, "Start with a message or attach a file.");
                        }
                        for message in &self.messages {
                            Frame::new()
                                .fill(theme.subtle)
                                .corner_radius(8)
                                .inner_margin(Margin::symmetric(11, 8))
                                .show(ui, |ui| {
                                    ui.label(RichText::new("You").font(bold(13.0)));
                                    message_content(ui, message);
                                });
                            ui.add_space(8.0);
                        }
                    });
                ui.separator();
                if !self.attachments.is_empty() {
                    ScrollArea::horizontal().max_height(27.0).show(ui, |ui| {
                        ui.horizontal(|ui| {
                            let mut remove = None;
                            for (index, file) in self.attachments.iter().enumerate() {
                                let remove_label = format!("Remove attachment {}", file_name(file));
                                let chip = ui
                                    .button(format!("{}  ×", file_name(file)))
                                    .on_hover_text(&remove_label);
                                chip.widget_info(|| {
                                    egui::WidgetInfo::labeled(
                                        egui::WidgetType::Button,
                                        true,
                                        &remove_label,
                                    )
                                });
                                ui_parts::focus_ring(ui, &chip, 7);
                                if chip.clicked() {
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
                    TextEdit::multiline(&mut self.draft)
                        .hint_text(RichText::new("Write a message…").color(theme.muted))
                        .margin(Margin::symmetric(10, 8)),
                );
                ui_parts::name_editor(&editor, "Local chat message", &self.draft);
                if self.focus_draft {
                    editor.request_focus();
                    self.focus_draft = false;
                }
                ui_parts::focus_ring(ui, &editor, 7);
                ui.horizontal(|ui| {
                    let attach = ui.add(ui_parts::action("Attach"));
                    ui_parts::focus_ring(ui, &attach, 8);
                    if attach.clicked() {
                        self.attach(window);
                    }
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        let send = ui.add_enabled(
                            !self.draft.trim().is_empty() || !self.attachments.is_empty(),
                            ui_parts::primary_action(ui, "Send"),
                        );
                        ui_parts::focus_ring(ui, &send, 8);
                        if send.clicked() {
                            self.submit();
                            editor.request_focus();
                        }
                    });
                });
            });
        if !self.chat_open || response.should_close() {
            self.chat_open = false;
            ctx.request_repaint();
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

fn file_name(path: &std::path::Path) -> std::borrow::Cow<'_, str> {
    path.file_name()
        .unwrap_or(path.as_os_str())
        .to_string_lossy()
}

fn dashboard_detail(ui: &mut Ui, item: &DashboardItem) {
    let theme = palette(ui.ctx());
    Frame::new()
        .fill(theme.subtle)
        .corner_radius(8)
        .inner_margin(10)
        .show(ui, |ui| {
            ui.set_min_width(ui.available_width());
            ui.label(RichText::new(&item.title).font(bold(16.0)));
            if !item.status.is_empty() {
                ui.label(RichText::new(&item.status).color(theme.accent_ink));
            }
            if !item.summary.is_empty() {
                ui.label(&item.summary);
            }
            if let Some(progress) = &item.progress
                && progress.completed <= progress.total.get()
            {
                let total = progress.total.get();
                ui.add(
                    egui::ProgressBar::new(progress.completed as f32 / total as f32)
                        .desired_width(220.0_f32.min(ui.available_width()))
                        .fill(theme.primary),
                );
                ui.label(
                    RichText::new(format!("{} of {} complete", progress.completed, total))
                        .color(theme.muted),
                );
            }
            if !item.details.is_empty() {
                ui.add_space(4.0);
                for (label, value) in &item.details {
                    ui.label(RichText::new(format!("{label} · {value}")).color(theme.muted));
                }
            }
        });
}

fn message_content(ui: &mut Ui, message: &Message) {
    let theme = palette(ui.ctx());
    if !message.text.is_empty() {
        ui.label(&message.text);
    }
    for file in &message.files {
        ui.label(RichText::new(file_name(file)).color(theme.muted));
    }
}

fn ambient(ui: &Ui, bounds: Rect, theme: Palette) {
    let mut mesh = egui::Mesh::default();
    let radius = bounds.width().max(bounds.height()) * 0.82;
    let center = bounds.center() + vec2(bounds.width() * 0.28, bounds.height() * 0.20);
    mesh.colored_vertex(center, theme.silver.gamma_multiply(0.72));
    for i in 0..=40 {
        let angle = i as f32 * std::f32::consts::TAU / 40.0;
        let v = egui::Vec2::angled(angle);
        mesh.colored_vertex(
            center + vec2(v.x, v.y * 0.63) * radius,
            Color32::TRANSPARENT,
        );
        if i > 0 {
            mesh.add_triangle(0, i, i + 1);
        }
    }
    ui.painter().add(egui::Shape::mesh(mesh));
}

fn welcome_mark(ui: &Ui, logo: TextureId, bounds: Rect) {
    let center = bounds.lerp_inside(vec2(0.50, 0.65));
    let size = (bounds.width() * 0.15).clamp(68.0, 140.0);
    ui.painter().image(
        logo,
        Rect::from_center_size(center, vec2(size, size)),
        Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)),
        Color32::WHITE.gamma_multiply(0.28),
    );
}

fn card_icon(ui: &Ui, card: Card, center: egui::Pos2, populated: bool) {
    let theme = palette(ui.ctx());
    let painter = ui.painter();
    let ink = if card == Card::Attention && populated {
        theme.attention
    } else if populated && !card.is_placeholder() {
        theme.accent_ink
    } else {
        theme.muted
    };
    let stroke = Stroke::new(1.4_f32, ink);
    let line = |points: &[(f32, f32)]| {
        painter.add(egui::Shape::line(
            points.iter().map(|&(x, y)| center + vec2(x, y)).collect(),
            stroke,
        ));
    };
    painter.rect_filled(
        Rect::from_center_size(center, vec2(22.0, 22.0)),
        6,
        theme.control,
    );
    match card {
        Card::Running => line(&[(-3.0, -5.0), (6.0, 0.0), (-3.0, 5.0), (-3.0, -5.0)]),
        Card::Attention => {
            line(&[(0.0, -6.0), (6.0, 5.0), (-6.0, 5.0), (0.0, -6.0)]);
            line(&[(0.0, -1.8), (0.0, 0.8)]);
            painter.circle_filled(center + vec2(0.0, 2.8), 0.7, ink);
        }
        Card::Scheduled => {
            painter.rect_stroke(
                Rect::from_center_size(center + vec2(0.0, 1.0), vec2(10.0, 9.0)),
                1,
                stroke,
                egui::StrokeKind::Inside,
            );
            line(&[(-3.0, -6.0), (-3.0, -2.0)]);
            line(&[(3.0, -6.0), (3.0, -2.0)]);
        }
        Card::Completed => {
            painter.circle_stroke(center, 6.0, stroke);
            line(&[(-3.0, 0.0), (-1.0, 2.0), (3.5, -2.5)]);
        }
        Card::Recent => line(&[
            (-6.0, 0.0),
            (-3.0, 0.0),
            (-1.0, -4.0),
            (1.0, 4.0),
            (3.0, 0.0),
            (6.0, 0.0),
        ]),
        Card::Workspace => {
            painter.rect_stroke(
                Rect::from_center_size(center - vec2(0.0, 0.7), vec2(10.0, 7.0)),
                1,
                stroke,
                egui::StrokeKind::Inside,
            );
            line(&[(-6.0, 4.5), (6.0, 4.5)]);
        }
        Card::Widget => {
            for x in [-5.0, 1.0] {
                for y in [-5.0, 1.0] {
                    painter.rect_filled(
                        Rect::from_min_size(center + vec2(x, y), vec2(4.0, 4.0)),
                        1,
                        ink,
                    );
                }
            }
        }
        Card::Robot => {
            painter.rect_stroke(
                Rect::from_center_size(center + vec2(0.0, 0.8), vec2(11.0, 8.0)),
                2,
                stroke,
                egui::StrokeKind::Inside,
            );
            line(&[(0.0, -3.5), (0.0, -6.0)]);
            painter.circle_filled(center - vec2(2.2, 0.2), 0.9, ink);
            painter.circle_filled(center + vec2(2.2, -0.2), 0.9, ink);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn board_motion_eases_in_and_can_be_disabled() {
        let ctx = egui::Context::default();
        let mut home = Home {
            transition_started: Some(0.0),
            ..Home::default()
        };
        ctx.style_mut(|style| style.animation_time = 0.17);
        let measure = |home: &mut Home, time| {
            let mut inset = 0.0;
            let _ = ctx.run(
                egui::RawInput {
                    time: Some(time),
                    ..Default::default()
                },
                |ctx| {
                    egui::CentralPanel::default().show(ctx, |ui| inset = home.board_transition(ui));
                },
            );
            inset
        };
        let early = measure(&mut home, 0.01);
        let late = measure(&mut home, 0.12);
        assert!(early > late && late > 0.0);
        assert_eq!(measure(&mut home, 0.18), 0.0);

        ctx.style_mut(|style| style.animation_time = 0.0);
        home.transition_started = Some(0.18);
        assert_eq!(measure(&mut home, 0.19), 0.0);
        assert!(home.transition_started.is_none());
    }

    #[test]
    fn four_running_task_names_are_visible_and_details_appear_on_expand() {
        let ctx = egui::Context::default();
        crate::configure_ui(&ctx);
        crate::Theme::Amethyst.apply(&ctx);
        let mut home = Home::default();
        let snapshot = DashboardSnapshot {
            running: (1..=4)
                .map(|index| DashboardItem {
                    title: format!("Task {index}"),
                    status: "Running".into(),
                    summary: format!("Preparing output {index}"),
                    details: vec![("Stage".into(), format!("Step {index}"))],
                    progress: (index == 1).then_some(MeasuredProgress {
                        completed: 2,
                        total: NonZeroU32::new(5).unwrap(),
                    }),
                })
                .collect(),
            ..DashboardSnapshot::default()
        };
        let input = || egui::RawInput {
            screen_rect: Some(Rect::from_min_size(egui::Pos2::ZERO, vec2(900.0, 520.0))),
            ..Default::default()
        };
        let preview = ctx.run(input(), |ctx| {
            egui::CentralPanel::default().show(ctx, |ui| {
                home.card(
                    ui,
                    Card::Running,
                    Card::Running.items(&snapshot),
                    240.0,
                    false,
                );
            });
        });
        let expanded = ctx.run(input(), |ctx| {
            egui::CentralPanel::default().show(ctx, |ui| {
                home.expanded_card(ui, Card::Running, Card::Running.items(&snapshot), 480.0);
            });
        });
        let has_text = |frame: &egui::FullOutput, label: &str| {
            frame.shapes.iter().any(|shape| matches!(&shape.shape, egui::Shape::Text(text) if text.galley.text() == label))
        };
        for index in 1..=4 {
            assert!(has_text(&preview, &format!("Task {index}")));
            assert!(has_text(&expanded, &format!("Task {index}")));
        }
        assert!(!has_text(&preview, "Stage · Step 1"));
        assert!(has_text(&expanded, "Stage · Step 1"));
        assert!(has_text(&expanded, "2 of 5 complete"));
        assert!(Card::Scheduled.items(&snapshot).is_empty());
    }

    #[test]
    fn card_height_grows_when_its_preview_wraps() {
        let ctx = egui::Context::default();
        crate::configure_ui(&ctx);
        crate::Theme::Amethyst.apply(&ctx);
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
                let short = empty.card(ui, Card::Recent, &[], 180.0, false);
                let long = filled.card(ui, Card::Recent, &[], 180.0, false);
                assert!(long.rect.height() > short.rect.height());
            });
        });
    }

    #[test]
    fn dashboard_keeps_all_cards_and_composer_visible_at_minimum_window_size() {
        let ctx = egui::Context::default();
        crate::configure_ui(&ctx);
        crate::Theme::Amethyst.apply(&ctx);
        let logo = ctx.load_texture(
            "test watermark",
            egui::ColorImage::filled([1, 1], Color32::WHITE),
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
                .show(ctx, |ui| {
                    home.show(ui, logo.id(), &DashboardSnapshot::default(), None, "", None)
                });
        };
        let _ = ctx.run(input(), &mut render);
        let frame = ctx.run(input(), &mut render);
        for label in Card::ALL
            .map(Card::title)
            .into_iter()
            .chain(["Write a local message…"])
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
        let opener = egui::Id::new("test chat opener");
        home.open_chat(opener);
        home.draft = "  Find my draft  ".into();
        home.chat_open = false;
        home.open_chat(opener);
        assert_eq!(home.draft, "  Find my draft  ");
        home.submit();
        assert_eq!(home.messages[0].text, "Find my draft");
        assert!(home.draft.is_empty());
        assert_eq!(Card::Running.empty(), "No running tasks.");
    }
}
