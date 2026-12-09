use std::{borrow::Cow, num::NonZeroU32, path::PathBuf, time::Duration};

use eframe::egui::{
    self, Align, Button, Color32, Frame, Layout, Margin, Rect, RichText, ScrollArea, Sense, Stroke,
    TextEdit, Ui, vec2,
};

use crate::{
    bold,
    icons::{self, Icon},
    native,
    theme::{palette, tint},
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

struct ChatExit {
    started: f64,
    shapes: Vec<egui::epaint::ClippedShape>,
}

pub enum HomeAction {
    Workspaces(egui::Response),
    Activity { workspace_only: bool },
}

#[derive(Default)]
pub struct Home {
    expanded: Option<Card>,
    dashboard_item: Option<usize>,
    dashboard_focus: Option<egui::Id>,
    focus_dashboard_back: bool,
    transition_started: Option<f64>,
    query: String,
    category: Category,
    newest_first: bool,
    chat_open: bool,
    chat_exit: Option<ChatExit>,
    chat_return_focus: Option<egui::Id>,
    focus_draft: bool,
    draft: String,
    attachments: Vec<PathBuf>,
    messages: Vec<Message>,
    provider_chat_open: bool,
    provider_chat: crate::provider_chat::ProviderChat,
}

impl Home {
    pub fn set_workspace(&mut self, id: &str) {
        self.provider_chat.set_workspace(id);
    }

    pub fn show_google_setup(&mut self, ui: &mut Ui) {
        self.provider_chat.show_google_setup(ui);
    }

    pub fn show(
        &mut self,
        ui: &mut Ui,
        snapshot: &DashboardSnapshot,
        window: Option<&eframe::Frame>,
        profile_name: &str,
        workspace_name: Option<&str>,
    ) -> Option<HomeAction> {
        let compact = ui.available_height() < 485.0;
        let mut action = self.welcome(ui, profile_name, workspace_name, compact);
        ui.add_space(if compact { 7.0 } else { 18.0 });
        let composer_height = if compact { 44.0 } else { 85.0 };
        let board_height = (ui.available_height() - composer_height - 13.0).max(0.0);
        ui.allocate_ui(vec2(ui.available_width(), board_height), |ui| {
            if !self.query.trim().is_empty() {
                self.search(ui, board_height);
            } else if let Some(card) = self.expanded {
                let inset = self.board_transition(ui);
                if let Some(next) =
                    self.expanded_card(ui, card, card.items(snapshot), board_height - inset)
                {
                    action = Some(next);
                }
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
            self.draw_chat_exit(ui.ctx());
        }
        action
    }

    fn welcome(
        &mut self,
        ui: &mut Ui,
        profile: &str,
        workspace: Option<&str>,
        compact: bool,
    ) -> Option<HomeAction> {
        let p = palette(ui.ctx());
        let (greeting, clock) = native::local_time();
        ui.ctx().request_repaint_after(Duration::from_secs(15));
        let title = if profile.trim().is_empty() {
            greeting.to_owned()
        } else {
            format!("{greeting}, {}", profile.trim())
        };
        let hero = tint(p.surface, p.selected, 0.55);
        Frame::new()
            .fill(hero)
            .stroke(Stroke::new(1.0_f32, tint(p.border, p.accent, 0.15)))
            .corner_radius(if compact { 9 } else { 14 })
            .inner_margin(if compact {
                Margin::symmetric(9, 4)
            } else {
                Margin::symmetric(22, 16)
            })
            .show(ui, |ui| {
                let width = ui.available_width();
                let height = if compact { 41.0 } else { 112.0 };
                let scope_width = if compact {
                    (width * 0.44).clamp(126.0, 218.0)
                } else {
                    (width * 0.38).clamp(182.0, 248.0)
                };
                let position = ui.cursor().min;
                if !compact {
                    let art_width = width.min(440.0);
                    let rect = Rect::from_min_size(
                        position + vec2(width - art_width + 6.0, 0.0),
                        vec2(art_width, height),
                    );
                    icons::contours(ui.painter(), rect, p.accent.gamma_multiply(0.24));
                }
                ui.allocate_ui_with_layout(
                    vec2(width, height),
                    Layout::left_to_right(Align::Center),
                    |ui| {
                        ui.set_min_height(height);
                        let text_width = (width - scope_width - 16.0).max(1.0);
                        ui.allocate_ui_with_layout(
                            vec2(text_width, if compact { 38.0 } else { 61.0 }),
                            Layout::top_down(Align::Min),
                            |ui| {
                                ui.set_width(text_width);
                                ui.add(
                                    egui::Label::new(RichText::new(title).font(bold(if compact {
                                        22.0
                                    } else {
                                        38.0
                                    })))
                                    .truncate(),
                                );
                                if !clock.is_empty() && (!compact || width >= 365.0) {
                                    ui.add(
                                        egui::Label::new(
                                            RichText::new(clock).size(12.0).color(p.muted),
                                        )
                                        .truncate(),
                                    );
                                }
                            },
                        );
                        ui.allocate_ui_with_layout(
                            vec2(
                                scope_width,
                                if compact {
                                    if workspace.is_some() { 41.0 } else { 23.0 }
                                } else {
                                    77.0
                                },
                            ),
                            Layout::top_down(Align::Min),
                            |ui| {
                                ui.set_width(scope_width);
                                if !compact {
                                    ui_parts::supporting_text(ui, "Active workspace");
                                }
                                if !compact || workspace.is_some() {
                                    ui.horizontal(|ui| {
                                        ui.add(icons::image(
                                            ui.ctx(),
                                            Icon::Folder,
                                            16.0,
                                            p.accent_ink,
                                        ));
                                        ui.add(
                                            egui::Label::new(
                                                RichText::new(
                                                    workspace.unwrap_or("No workspace selected"),
                                                )
                                                .font(bold(if compact { 11.0 } else { 15.0 })),
                                            )
                                            .truncate(),
                                        );
                                    });
                                }
                                if !compact {
                                    ui.add_space(2.0);
                                }
                                let label = if workspace.is_none() {
                                    "Choose workspace"
                                } else if compact {
                                    "Overview"
                                } else {
                                    "Workspace overview"
                                };
                                let button = if compact {
                                    ui.add(Button::new(label).min_size(vec2(0.0, 21.0)))
                                } else {
                                    ui.add(ui_parts::icon_action(
                                        ui,
                                        label,
                                        if workspace.is_some() {
                                            Icon::Arrow
                                        } else {
                                            Icon::Layers
                                        },
                                        workspace.is_none(),
                                    ))
                                };
                                ui_parts::focus_ring(ui, &button, 7);
                                if workspace.is_none() {
                                    return Some(HomeAction::Workspaces(button));
                                }
                                if button.clicked() {
                                    self.dashboard_focus = Some(button.id);
                                    self.focus_dashboard_back = true;
                                    self.select_card(ui, Some(Card::Workspace));
                                }
                                None
                            },
                        )
                        .inner
                    },
                )
                .inner
            })
            .inner
    }

    pub fn search_input(&mut self, ui: &mut Ui, width: f32) {
        let p = palette(ui.ctx());
        let hint = if width < 118.0 {
            "Search"
        } else if width < 147.0 {
            "Search session"
        } else if width < 245.0 {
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
        icons::paint(ui.painter(), Icon::Search, center, 17.0, p.muted);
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
        let duration = if ui.style().animation_time > 0.0 {
            0.145
        } else {
            0.0
        };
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
                    let (header, item) =
                        self.card(ui, card, card.items(snapshot), card_width, columns == 2);
                    if header.clicked() || item.is_some() {
                        self.dashboard_item = item;
                        self.dashboard_focus = Some(header.id);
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
    ) -> (egui::Response, Option<usize>) {
        let theme = palette(ui.ctx());
        let height = if compact { 74.0 } else { 119.0 };
        let pad = if compact { 9.0 } else { 12.0 };
        let (rect, slot) = ui.allocate_exact_size(vec2(width, height), Sense::hover());
        let header_bottom = rect.top() + if compact { 31.0 } else { 39.0 };
        let header_rect = Rect::from_min_max(rect.min, egui::pos2(rect.right(), header_bottom));
        let can_expand = !card.is_placeholder();
        let header = ui.interact(
            header_rect,
            slot.id.with("expand"),
            if can_expand {
                Sense::click()
            } else {
                Sense::hover()
            },
        );
        if can_expand {
            header.widget_info(|| {
                egui::WidgetInfo::labeled(
                    egui::WidgetType::Button,
                    true,
                    if card == Card::Recent {
                        "View history".into()
                    } else {
                        format!("Expand {}", card.title())
                    },
                )
            });
        }
        let glow = ui.ctx().animate_bool_with_time(
            header.id.with("preview hover"),
            header.hovered() || header.has_focus(),
            ui.style().animation_time * 0.7,
        );
        let fill = if can_expand {
            crate::theme::tint(theme.surface, theme.hover, glow)
        } else {
            theme.subtle
        };
        let painter = ui.painter().with_clip_rect(rect);
        painter.rect(
            rect.shrink(0.75),
            12,
            fill,
            Stroke::new(1.0_f32, theme.border),
            egui::StrokeKind::Inside,
        );
        let message_count = if card == Card::Recent {
            self.messages.len()
        } else {
            0
        };
        let center = header_rect.left_center();
        card_icon(
            ui,
            card,
            center + vec2(pad + 9.0, 0.0),
            !items.is_empty() || message_count > 0,
        );
        let title_at = center + vec2(pad + 27.0, 0.0);
        painter
            .with_clip_rect(Rect::from_min_max(
                rect.min,
                egui::pos2(
                    rect.right() - if can_expand { 27.0 } else { pad },
                    header_bottom,
                ),
            ))
            .text(
                title_at,
                egui::Align2::LEFT_CENTER,
                card.title(),
                bold(if compact { 12.5 } else { 14.0 }),
                theme.text,
            );
        if can_expand {
            let c = header_rect.right_center() - vec2(pad + 4.0, 0.0);
            icons::paint(&painter, Icon::Next, c, 15.0, theme.muted);
            if card == Card::Recent && width >= 242.0 {
                painter.text(
                    c - vec2(12.0, 0.0),
                    egui::Align2::RIGHT_CENTER,
                    "View history",
                    bold(11.0),
                    theme.accent_ink,
                );
            }
            ui_parts::focus_ring(ui, &header, 9);
        }
        let feed = Rect::from_min_max(
            egui::pos2(rect.left() + pad, header_bottom),
            rect.right_bottom() - vec2(pad, 6.0),
        );
        let mut feed_ui = ui.new_child(
            egui::UiBuilder::new()
                .id_salt((card.title(), "feed"))
                .max_rect(feed)
                .layout(Layout::top_down(Align::Min)),
        );
        feed_ui.set_clip_rect(ui.clip_rect().intersect(feed));
        let mut chosen = None;
        let populated = !items.is_empty() || message_count > 0;
        ui_parts::reveal(&mut feed_ui, "first card items", populated);
        if !populated {
            feed_ui.add_space(3.0);
            feed_ui.label(RichText::new(card.empty()).size(12.0).color(theme.muted));
        } else {
            let scroll = ScrollArea::vertical()
                .id_salt("preview scroll")
                .max_height(feed.height())
                .min_scrolled_height(0.0)
                .auto_shrink([false, false])
                .show(&mut feed_ui, |ui| {
                    ui.spacing_mut().item_spacing.y = 2.0;
                    ui.spacing_mut().button_padding.y = 2.0;
                    let mut row = |index, title: &str, status: &str| {
                        if dashboard_preview_item(ui, title, status) {
                            chosen = Some(index);
                        }
                    };
                    for (index, item) in items.iter().enumerate() {
                        let status = match &item.progress {
                            Some(progress) if progress.completed <= progress.total.get() => {
                                Cow::Owned(format!(
                                    "{} · {}/{}",
                                    item.status, progress.completed, progress.total
                                ))
                            }
                            _ => Cow::Borrowed(item.status.as_str()),
                        };
                        row(index, &item.title, &status);
                    }
                    if message_count > 0 {
                        for (index, message) in self.messages.iter().rev().enumerate() {
                            let title = if message.text.is_empty() {
                                message
                                    .files
                                    .first()
                                    .map_or(Cow::Borrowed("Attachment"), |file| file_name(file))
                            } else {
                                Cow::Borrowed(message.text.lines().next().unwrap_or(&message.text))
                            };
                            row(items.len() + index, &title, "Local chat");
                        }
                    }
                });
            let below = scroll.content_size.y - scroll.state.offset.y - scroll.inner_rect.height();
            if below > 1.0 {
                let edge = scroll.inner_rect;
                let mut fade = egui::Mesh::default();
                fade.colored_vertex(edge.left_bottom() - vec2(0.0, 7.0), Color32::TRANSPARENT);
                fade.colored_vertex(edge.right_bottom() - vec2(0.0, 7.0), Color32::TRANSPARENT);
                fade.colored_vertex(edge.right_bottom(), fill);
                fade.colored_vertex(edge.left_bottom(), fill);
                fade.add_triangle(0, 1, 2);
                fade.add_triangle(0, 2, 3);
                ui.painter()
                    .with_clip_rect(feed)
                    .add(egui::Shape::mesh(fade));
            }
        }
        (
            if card == Card::Recent {
                header.on_hover_text("View history")
            } else {
                header
            },
            chosen,
        )
    }

    fn expanded_card(
        &mut self,
        ui: &mut Ui,
        card: Card,
        items: &[DashboardItem],
        height: f32,
    ) -> Option<HomeAction> {
        let theme = palette(ui.ctx());
        ui_parts::surface(ui.ctx())
            .inner_margin(13)
            .show(ui, |ui| {
                ui.set_min_size(vec2(ui.available_width(), (height - 28.0).max(0.0)));
                let (back, open_activity) = ui
                    .horizontal(|ui| {
                        let back =
                            ui.add(ui_parts::icon_action(ui, "Dashboard", Icon::Back, false));
                        let open = if card == Card::Recent
                            || (card == Card::Workspace && !items.is_empty())
                        {
                            let label = if card == Card::Recent {
                                "Open Activity"
                            } else {
                                "Workspace activity"
                            };
                            let button =
                                ui.add(ui_parts::icon_action(ui, label, Icon::Arrow, false));
                            ui_parts::focus_ring(ui, &button, 7);
                            button.clicked()
                        } else {
                            false
                        };
                        (back, open)
                    })
                    .inner;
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
                        let selected = self.dashboard_item.take();
                        for (index, item) in items.iter().enumerate() {
                            let detail = dashboard_detail(ui, item);
                            if selected == Some(index) {
                                detail.scroll_to_me_animation(
                                    Some(Align::Min),
                                    egui::style::ScrollAnimation::none(),
                                );
                            }
                            ui.add_space(7.0);
                        }
                        if has_local_activity {
                            for (index, message) in self.messages.iter().rev().enumerate() {
                                let detail = ui.group(|ui| message_content(ui, message)).response;
                                if selected == Some(items.len() + index) {
                                    detail.scroll_to_me_animation(
                                        Some(Align::Min),
                                        egui::style::ScrollAnimation::none(),
                                    );
                                }
                                ui.separator();
                            }
                        }
                    });
                open_activity.then_some(HomeAction::Activity {
                    workspace_only: card == Card::Workspace,
                })
            })
            .inner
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
        self.chat_exit = None;
        self.chat_open = true;
        self.focus_draft = true;
        self.chat_return_focus = Some(opener);
    }

    fn composer(&mut self, ui: &mut Ui, height: f32, window: Option<&eframe::Frame>) {
        let p = palette(ui.ctx());
        let compact = height < 60.0;
        ui_parts::surface(ui.ctx())
            .inner_margin(Margin::symmetric(9, 5))
            .show(ui, |ui| {
                let row = |ui: &mut Ui, home: &mut Self| {
                    let width = if compact {
                        (ui.available_width() - 224.0).max(40.0)
                    } else {
                        ui.available_width()
                    };
                    let draft = ui.add_sized(
                        [width, if compact { 32.0 } else { 35.0 }],
                        TextEdit::singleline(&mut home.draft)
                            .frame(false)
                            .hint_text(RichText::new("Write a local message…").color(p.muted))
                            .margin(Margin::symmetric(8, 5)),
                    );
                    ui_parts::name_editor(&draft, "Local chat message", &home.draft);
                    ui_parts::focus_ring(ui, &draft, 7);
                    draft
                };
                if compact {
                    ui.horizontal(|ui| {
                        ui.spacing_mut().item_spacing.x = 4.0;
                        let draft = row(ui, self);
                        self.composer_actions(ui, draft, window);
                    });
                } else {
                    let draft = row(ui, self);
                    ui.horizontal(|ui| {
                        ui_parts::supporting_text(ui, "Local to this session");
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            ui.allocate_ui_with_layout(
                                vec2(225.0, 34.0),
                                Layout::left_to_right(Align::Center),
                                |ui| {
                                    self.composer_actions(ui, draft, window);
                                },
                            );
                        });
                    });
                }
            });
    }

    fn composer_actions(
        &mut self,
        ui: &mut Ui,
        draft: egui::Response,
        window: Option<&eframe::Frame>,
    ) {
        let enter = draft.lost_focus() && ui.input(|input| input.key_pressed(egui::Key::Enter));
        let chat = ui
            .add(ui_parts::icon_action(ui, "Chat", Icon::Chat, false))
            .on_hover_text("Open local conversation");
        ui_parts::focus_ring(ui, &chat, 7);
        if chat.clicked() {
            self.open_chat(chat.id);
        }
        let attach = ui
            .add(ui_parts::icon_action(ui, "Attach", Icon::Attach, false))
            .on_hover_text("Attach a file");
        ui_parts::focus_ring(ui, &attach, 7);
        if attach.clicked() {
            self.open_chat(attach.id);
            self.attach(window);
        }
        let can_send = !self.draft.trim().is_empty() || !self.attachments.is_empty();
        let send = ui.add_enabled(
            can_send,
            ui_parts::icon_action(ui, "Send", Icon::Arrow, true),
        );
        ui_parts::focus_ring(ui, &send, 7);
        if can_send && (send.clicked() || enter) {
            self.submit();
            self.open_chat(draft.id);
        }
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
                    let title = if self.provider_chat_open {
                        "Model chat"
                    } else {
                        "Local chat"
                    };
                    ui.heading(RichText::new(title).font(bold(22.0)));
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        let close = ui.add(ui_parts::icon_action(ui, "Close", Icon::Close, false));
                        ui_parts::focus_ring(ui, &close, 8);
                        if close.clicked() {
                            self.chat_open = false;
                        }
                        if self.provider_chat.available() {
                            let toggle = ui.button(if self.provider_chat_open {
                                "Local conversation"
                            } else {
                                "Model chat"
                            });
                            ui_parts::focus_ring(ui, &toggle, 7);
                            if toggle.clicked() {
                                self.provider_chat_open = !self.provider_chat_open;
                                self.provider_chat.clear_key_entry();
                            }
                        }
                    });
                });
                ui.label(
                    RichText::new(match (workspace, self.provider_chat_open) {
                        (Some(name), true) => format!("Workspace: {name}"),
                        (Some(name), false) => format!("Workspace: {name} · Local conversation"),
                        (None, _) => "No workspace selected · Local conversation".into(),
                    })
                    .size(12.0)
                    .color(theme.muted),
                );
                if self.provider_chat_open {
                    ScrollArea::vertical()
                        .id_salt("model chat controls")
                        .max_height((screen.height() - 126.0).max(210.0))
                        .show(ui, |ui| {
                            self.provider_chat.show(ui, (height - 130.0).max(90.0))
                        });
                    return;
                }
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
                    let attach = ui.add(ui_parts::icon_action(ui, "Attach", Icon::Attach, false));
                    ui_parts::focus_ring(ui, &attach, 8);
                    if attach.clicked() {
                        self.attach(window);
                    }
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        let send = ui.add_enabled(
                            !self.draft.trim().is_empty() || !self.attachments.is_empty(),
                            ui_parts::icon_action(ui, "Send", Icon::Arrow, true),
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
            self.provider_chat.clear_key_entry();
            if ctx.style().animation_time > 0.0 {
                self.chat_exit = Some(ChatExit {
                    started: ctx.input(|input| input.time),
                    shapes: ctx.graphics(|graphics| {
                        graphics
                            .get(response.response.layer_id)
                            .map_or_else(Vec::new, |list| list.all_entries().cloned().collect())
                    }),
                });
            }
            ctx.request_repaint();
        }
    }

    fn draw_chat_exit(&mut self, ctx: &egui::Context) {
        let Some(exit) = &self.chat_exit else {
            return;
        };
        let duration = if ctx.style().animation_time > 0.0 {
            0.125
        } else {
            0.0
        };
        let elapsed = ctx.input(|input| input.time) - exit.started;
        if elapsed >= duration {
            self.chat_exit = None;
            return;
        }
        // Paint the closing dialog without registering widgets or another modal layer.
        let mut painter = ctx.layer_painter(egui::LayerId::new(
            egui::Order::Foreground,
            egui::Id::new("chat exit"),
        ));
        painter.set_opacity(1.0 - (elapsed / duration) as f32);
        for shape in &exit.shapes {
            painter
                .with_clip_rect(shape.clip_rect)
                .add(shape.shape.clone());
        }
        ctx.request_repaint();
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

fn dashboard_preview_item(ui: &mut Ui, title: &str, status: &str) -> bool {
    let theme = palette(ui.ctx());
    let width = ui.available_width();
    let label = ui.add_sized(
        [width, 20.0],
        Button::new((RichText::new(title).size(12.5), egui::Atom::grow()))
            .truncate()
            .frame(false),
    );
    label.widget_info(|| {
        let name = if status.is_empty() {
            title.to_owned()
        } else {
            format!("{title} · {status}")
        };
        egui::WidgetInfo::labeled(egui::WidgetType::Button, true, name)
    });
    if label.gained_focus() {
        label.scroll_to_me_animation(None, egui::style::ScrollAnimation::none());
    }
    ui_parts::focus_ring(ui, &label, 5);
    if !status.is_empty() {
        ui.add(egui::Label::new(RichText::new(status).size(11.0).color(theme.muted)).truncate());
    }
    label.on_hover_text(title).clicked()
}

fn dashboard_detail(ui: &mut Ui, item: &DashboardItem) -> egui::Response {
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
        })
        .response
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

fn card_icon(ui: &Ui, card: Card, center: egui::Pos2, populated: bool) {
    let p = palette(ui.ctx());
    let icon = match card {
        Card::Running => Icon::Play,
        Card::Attention => Icon::Alert,
        Card::Scheduled => Icon::Calendar,
        Card::Widget => Icon::Grid,
        Card::Completed => Icon::CheckCircle,
        Card::Recent => Icon::Activity,
        Card::Workspace => Icon::Folder,
        Card::Robot => Icon::Agents,
    };
    let ink = if card == Card::Attention && populated {
        p.attention
    } else {
        p.accent_ink
    };
    ui.painter().rect_filled(
        Rect::from_center_size(center, vec2(21.0, 21.0)),
        5,
        p.subtle,
    );
    icons::paint(
        ui.painter(),
        icon,
        center,
        17.0,
        if populated { ink } else { p.muted },
    );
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
    fn scroll_reveals_more_running_tasks_in_place_and_expansion_shows_details() {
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
        let selected = std::cell::Cell::new(None);
        let render_card = |input| {
            ctx.run(input, |ctx| {
                egui::CentralPanel::default().show(ctx, |ui| {
                    selected.set(
                        home.card(ui, Card::Running, &snapshot.running, 240.0, false)
                            .1,
                    );
                });
            })
        };
        let preview = render_card(input());
        let mut wheel = input();
        wheel.events.extend([
            egui::Event::PointerMoved(egui::pos2(60.0, 76.0)),
            egui::Event::MouseWheel {
                unit: egui::MouseWheelUnit::Point,
                delta: vec2(0.0, -600.0),
                modifiers: egui::Modifiers::NONE,
            },
        ]);
        render_card(wheel);
        let scrolled = render_card(input());
        assert_eq!(home.expanded, None);
        let last_row = scrolled
            .shapes
            .iter()
            .find_map(|shape| match &shape.shape {
                egui::Shape::Text(text) if text.galley.text() == "Task 4" => {
                    Some(text.visual_bounding_rect().center())
                }
                _ => None,
            })
            .expect("last row is rendered after scrolling");
        let frame_with = |event| egui::RawInput {
            events: vec![egui::Event::PointerMoved(last_row), event],
            ..input()
        };
        for pressed in [true, false] {
            render_card(frame_with(egui::Event::PointerButton {
                pos: last_row,
                button: egui::PointerButton::Primary,
                pressed,
                modifiers: egui::Modifiers::NONE,
            }));
        }
        assert_eq!(selected.get(), Some(3));
        let expanded = ctx.run(input(), |ctx| {
            egui::CentralPanel::default().show(ctx, |ui| {
                home.expanded_card(ui, Card::Running, Card::Running.items(&snapshot), 480.0);
            });
        });
        let has_text = |frame: &egui::FullOutput, label: &str| {
            frame.shapes.iter().any(|shape| matches!(&shape.shape, egui::Shape::Text(text)
                if text.galley.text() == label && shape.clip_rect.intersects(text.visual_bounding_rect())))
        };
        assert!(has_text(&preview, "Task 1"));
        assert!(has_text(&preview, "Running · 2/5"));
        assert!(!has_text(&preview, "Task 4"));
        assert!(has_text(&scrolled, "Task 4"));
        for index in 1..=4 {
            assert!(has_text(&expanded, &format!("Task {index}")));
        }
        assert!(!has_text(&preview, "Stage · Step 1"));
        assert!(has_text(&expanded, "Stage · Step 1"));
        assert!(has_text(&expanded, "2 of 5 complete"));
        assert!(Card::Scheduled.items(&snapshot).is_empty());
    }

    #[test]
    fn card_height_stays_fixed_when_its_preview_changes() {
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
                for compact in [false, true] {
                    let short = ui.scope(|ui| empty.card(ui, Card::Recent, &[], 180.0, compact));
                    let long = ui.scope(|ui| filled.card(ui, Card::Recent, &[], 180.0, compact));
                    assert_eq!(long.response.rect.height(), short.response.rect.height());
                }
            });
        });
    }

    #[test]
    fn dashboard_keeps_all_cards_and_composer_visible_at_minimum_window_size() {
        let ctx = egui::Context::default();
        crate::configure_ui(&ctx);
        crate::Theme::Amethyst.apply(&ctx);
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
                    home.show(ui, &DashboardSnapshot::default(), None, "", None)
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
