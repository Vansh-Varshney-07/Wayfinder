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
            Self::Widget => "Open five workspace shortcuts.",
            Self::Completed => "No completed tasks.",
            Self::Recent => "No activity in this session.",
            Self::Workspace => "No workspace selected.",
            Self::Robot => "Open your workspace Assistant.",
        }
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

pub enum HomeAction {
    Workspaces(egui::Response),
    Activity { workspace_only: bool },
    Navigate(&'static str),
    Assistant(egui::Id),
}

const SHORTCUTS: [(&str, &str); 10] = [
    ("Library", "Artifacts"),
    ("Activity", "Activity"),
    ("Automations", "Automations"),
    ("Tools", "Tools"),
    ("Memory", "Memory"),
    ("Connections", "Connections"),
    ("Browser Sessions", "Browser Sessions"),
    ("Security", "Security"),
    ("Data", "Data"),
    ("Manage", "Manage"),
];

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
    attachments: Vec<PathBuf>,
    widget_shortcuts: Option<[usize; 5]>,
    editing_widget: bool,
    conversation: bool,
    configuring_model: bool,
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
        self.provider_chat.poll();
        let compact = ui.available_height() < 485.0;
        let mut action = self.welcome(ui, profile_name, workspace_name, compact);
        ui.add_space(if compact { 7.0 } else { 18.0 });
        let composer_height = if compact { 78.0 } else { 100.0 }
            + if self.attachments.is_empty() {
                0.0
            } else {
                32.0
            }
            + if self.provider_chat.status().is_empty() {
                0.0
            } else {
                21.0
            };
        let board_height = (ui.available_height() - composer_height - 13.0).max(0.0);
        ui.allocate_ui(vec2(ui.available_width(), board_height), |ui| {
            if !self.query.trim().is_empty() {
                self.search(ui, board_height);
            } else if self.configuring_model || self.conversation {
                self.chat_content(ui, board_height, true);
            } else if let Some(card) = self.expanded {
                let inset = self.board_transition(ui);
                if let Some(next) =
                    self.expanded_card(ui, card, card.items(snapshot), board_height - inset)
                {
                    action = Some(next);
                }
            } else {
                let inset = self.board_transition(ui);
                ui.label(RichText::new("Workspace dashboard").font(bold(15.0)));
                ui.add_space(6.0);
                ScrollArea::vertical()
                    .id_salt("home dashboard cards")
                    .max_height((board_height - inset - 27.0).max(0.0))
                    .auto_shrink([false, false])
                    .show(ui, |ui| {
                        if let Some(next) = self.grid(ui, snapshot) {
                            action = Some(next);
                        }
                    });
            }
        });

        ui.add_space(10.0);
        self.composer(ui, compact, window);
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
        let hero = tint(p.surface, p.selected, 0.75);
        Frame::new()
            .fill(hero)
            .stroke(Stroke::new(1.0_f32, tint(p.border, p.accent, 0.15)))
            .corner_radius(11)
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
                                        34.0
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
        if ui.ctx().memory(|memory| memory.top_modal_layer().is_none())
            && ui.input_mut(|input| input.consume_key(egui::Modifiers::CTRL, egui::Key::K))
        {
            response.request_focus();
        }
    }

    fn board_transition(&mut self, ui: &mut Ui) -> f32 {
        let Some(start) = self.transition_started else {
            return 0.0;
        };
        let progress = crate::motion::progress(ui.ctx(), start, crate::motion::VIEW);
        if progress >= 1.0 {
            self.transition_started = None;
            return 0.0;
        }
        let remaining = 1.0 - crate::motion::ease_out(progress);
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

    fn grid(&mut self, ui: &mut Ui, snapshot: &DashboardSnapshot) -> Option<HomeAction> {
        let mut action = None;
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
                    if card == Card::Robot && header.clicked() {
                        action = Some(HomeAction::Assistant(header.id));
                    } else if header.clicked() || item.is_some() {
                        self.dashboard_item = item;
                        self.dashboard_focus = Some(header.id);
                        self.focus_dashboard_back = true;
                        self.select_card(ui, Some(card));
                    }
                }
            });
        }
        action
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
        let height = if compact { 64.0 } else { 149.0 };
        let pad = if compact { 9.0 } else { 12.0 };
        let (rect, slot) = ui.allocate_exact_size(vec2(width, height), Sense::hover());
        let header_bottom = rect.top() + if compact { 31.0 } else { 39.0 };
        let header_rect = Rect::from_min_max(rect.min, egui::pos2(rect.right(), header_bottom));
        let header = ui.interact(header_rect, slot.id.with("expand"), Sense::click());
        header.widget_info(|| {
            egui::WidgetInfo::labeled(
                egui::WidgetType::Button,
                true,
                match card {
                    Card::Recent => "View history".into(),
                    Card::Robot => "Open Assistant from companion".into(),
                    _ => format!("Expand {}", card.title()),
                },
            )
        });
        let glow = ui.ctx().animate_bool_with_time(
            header.id.with("preview hover"),
            header.hovered() || header.has_focus(),
            ui.style().animation_time * 0.7,
        );
        let base = if matches!(card, Card::Widget | Card::Robot) {
            theme.subtle
        } else {
            theme.surface
        };
        let fill = tint(base, theme.hover, glow);
        let painter = ui.painter().with_clip_rect(rect);
        painter.rect(
            rect.shrink(0.75),
            12,
            fill,
            Stroke::new(1.0_f32, theme.border),
            egui::StrokeKind::Inside,
        );
        let center = header_rect.left_center();
        card_icon(ui, card, center + vec2(pad + 9.0, 0.0), !items.is_empty());
        let title_at = center + vec2(pad + 27.0, 0.0);
        painter
            .with_clip_rect(Rect::from_min_max(
                rect.min,
                egui::pos2(rect.right() - 27.0, header_bottom),
            ))
            .text(
                title_at,
                egui::Align2::LEFT_CENTER,
                card.title(),
                bold(if compact { 12.5 } else { 14.0 }),
                theme.text,
            );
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
        let populated = !items.is_empty();
        if card == Card::Robot && !compact {
            let size = 59.0;
            let sprite = Rect::from_center_size(
                feed.center_top() + vec2(0.0, 32.0 - 3.0 * glow),
                vec2(size, size),
            );
            painter.image(
                icons::companion(ui.ctx()),
                sprite,
                Rect::from_min_max(egui::Pos2::ZERO, egui::pos2(1.0, 1.0)),
                Color32::WHITE,
            );
            feed_ui.add_space(63.0);
        }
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
                if card == Card::Widget {
                    let mut destination = None;
                    let edit = ui.add(ui_parts::action(if self.editing_widget {
                        "Done"
                    } else {
                        "Edit shortcuts"
                    }));
                    ui_parts::focus_ring(ui, &edit, 8);
                    if edit.clicked() {
                        self.editing_widget = !self.editing_widget;
                    }
                    let shortcuts = self.widget_shortcuts.get_or_insert([0, 1, 2, 3, 4]);
                    ScrollArea::vertical()
                        .id_salt("widget shortcuts")
                        .max_height((height - 110.0).max(28.0))
                        .show(ui, |ui| {
                            ui.horizontal_wrapped(|ui| {
                                for (index, shortcut) in shortcuts.iter_mut().enumerate() {
                                    let (name, route) = SHORTCUTS[*shortcut];
                                    if self.editing_widget {
                                        egui::ComboBox::from_id_salt(("widget shortcut", index))
                                            .selected_text(name)
                                            .show_ui(ui, |ui| {
                                                for (slot, &(label, _)) in
                                                    SHORTCUTS.iter().enumerate()
                                                {
                                                    ui.selectable_value(shortcut, slot, label);
                                                }
                                            });
                                    } else {
                                        let button = ui.add(ui_parts::icon_action(
                                            ui,
                                            name,
                                            Icon::page(route),
                                            false,
                                        ));
                                        ui_parts::focus_ring(ui, &button, 8);
                                        if button.clicked() {
                                            destination = Some(HomeAction::Navigate(route));
                                        }
                                    }
                                }
                            });
                        });
                    return destination;
                }
                ScrollArea::vertical()
                    .id_salt(("expanded home card", card.title()))
                    .max_height((height - 98.0).max(12.0))
                    .show(ui, |ui| {
                        if items.is_empty() {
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
            ui_parts::supporting_text(ui, "Searches this model conversation and locally staged file names.");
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
                ui_parts::checkbox(ui, &mut self.newest_first, "Newest first");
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
                        let mut hits: Vec<&str> = if category == Category::Files {
                            self.attachments.iter().filter_map(|file| file.file_name()?.to_str()).collect()
                        } else {
                            self.provider_chat.turns().iter().flat_map(|(question, answer)| [question.as_str(), answer.as_str()]).collect()
                        };
                        hits.retain(|hit| !hit.is_empty() && matches(hit));
                        if self.newest_first {
                            hits.reverse();
                        }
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

    pub fn assistant(
        &mut self,
        ui: &mut Ui,
        height: f32,
        window: Option<&eframe::Frame>,
        scope: &str,
    ) -> bool {
        self.provider_chat.poll();
        let close = ui
            .horizontal(|ui| {
                ui_parts::section_heading(ui, "Wayfinder Assistant");
                let button = ui.add(ui_parts::action("Close"));
                ui_parts::focus_ring(ui, &button, 8);
                button.clicked()
            })
            .inner;
        ui_parts::supporting_text(ui, scope);
        ui.push_id("app-wide assistant", |ui| {
            self.chat_content(ui, height, false);
            self.composer(ui, ui.available_width() < 490.0, window);
        });
        close
    }

    pub fn close_assistant(&mut self) {
        self.configuring_model = false;
        self.provider_chat.clear_key_entry();
    }

    fn chat_content(&mut self, ui: &mut Ui, height: f32, show_dashboard: bool) {
        ui.horizontal_wrapped(|ui| {
            if show_dashboard {
                let dashboard = ui.add(ui_parts::icon_action(ui, "Dashboard", Icon::Back, false));
                ui_parts::focus_ring(ui, &dashboard, 8);
                if dashboard.clicked() {
                    self.configuring_model = false;
                    self.conversation = false;
                    self.provider_chat.clear_key_entry();
                }
            }
            ui_parts::section_heading(
                ui,
                if self.configuring_model {
                    "Model settings"
                } else {
                    "Conversation"
                },
            );
        });
        ui.add_space(4.0);
        let provider = self.provider_chat.provider_name();
        ScrollArea::vertical()
            .id_salt(if self.configuring_model {
                "home model settings"
            } else {
                "home conversation"
            })
            .stick_to_bottom(!self.configuring_model)
            .max_height((height - 48.0).max(18.0))
            .show(ui, |ui| {
                if self.configuring_model {
                    ui_parts::panel(ui, |ui| self.provider_chat.configure(ui));
                } else {
                    for (question, answer) in self.provider_chat.turns() {
                        Self::turn(ui, "You", question);
                        Self::turn(ui, provider, answer);
                    }
                    if let Some(prompt) = self.provider_chat.pending_prompt() {
                        Self::turn(ui, "You", prompt);
                    }
                    if self.provider_chat.turns().is_empty()
                        && self.provider_chat.pending_prompt().is_none()
                    {
                        ui_parts::supporting_text(ui, "Send a message to start this conversation.");
                    }
                }
            });
    }

    fn turn(ui: &mut Ui, speaker: &str, text: &str) {
        ui_parts::panel(ui, |ui| {
            ui.label(RichText::new(speaker).font(bold(13.0)));
            ui.add(egui::Label::new(text).wrap().selectable(true));
        });
        ui.add_space(6.0);
    }

    fn composer(&mut self, ui: &mut Ui, compact: bool, window: Option<&eframe::Frame>) {
        let p = palette(ui.ctx());
        ui_parts::surface(ui.ctx())
            .corner_radius(16)
            .inner_margin(Margin::symmetric(10, 5))
            .show(ui, |ui| {
                ui.set_min_width(ui.available_width());
                let hint = self.provider_chat.hint();
                let editor = ScrollArea::vertical()
                    .id_salt("composer text scroll")
                    .max_height(if compact { 31.0 } else { 47.0 })
                    .show(ui, |ui| {
                        ui.add_enabled(
                            self.provider_chat.available()
                                && !self.provider_chat.waiting_for_reply(),
                            TextEdit::multiline(&mut self.provider_chat.prompt)
                                .id_salt("home composer draft")
                                .frame(false)
                                .desired_width(ui.available_width())
                                .desired_rows(if compact { 1 } else { 2 })
                                .return_key(Some(egui::KeyboardShortcut::new(
                                    egui::Modifiers::SHIFT,
                                    egui::Key::Enter,
                                )))
                                .char_limit(24000)
                                .margin(Margin::symmetric(5, 6))
                                .hint_text(RichText::new(hint).color(p.muted)),
                        )
                    })
                    .inner;
                ui_parts::name_editor(&editor, "Message Wayfinder", &self.provider_chat.prompt);
                ui_parts::focus_ring(ui, &editor, 8);
                let enter = editor.has_focus()
                    && ui.input_mut(|input| {
                        input.consume_key(egui::Modifiers::NONE, egui::Key::Enter)
                    });
                if !self.attachments.is_empty() {
                    let mut remove = None;
                    ScrollArea::horizontal()
                        .id_salt("staged attachments")
                        .max_height(29.0)
                        .show(ui, |ui| {
                            ui.horizontal(|ui| {
                                ui_parts::supporting_text(ui, "Staged locally");
                                for (index, file) in self.attachments.iter().enumerate() {
                                    let name = file_name(file);
                                    let chip = ui.button(format!("{name} ×")).on_hover_text(
                                        format!("Remove {name}. This file is kept on this device."),
                                    );
                                    ui_parts::focus_ring(ui, &chip, 7);
                                    if chip.clicked() {
                                        remove = Some(index);
                                    }
                                }
                            });
                        });
                    if let Some(index) = remove {
                        self.attachments.remove(index);
                    }
                }
                let status = self.provider_chat.status();
                if !self.provider_chat.memory_result.is_empty() {
                    ScrollArea::vertical()
                        .id_salt("iron-web-command-result")
                        .max_height(120.0)
                        .show(ui, |ui| {
                            ui.label(&self.provider_chat.memory_result);
                        });
                }
                if !status.is_empty() {
                    ui.add(
                        egui::Label::new(RichText::new(status).size(12.0).color(p.muted))
                            .truncate(),
                    )
                    .on_hover_text(status);
                }
                ui.horizontal(|ui| {
                    let attach = ui
                        .add_enabled(
                            window.is_some() && self.provider_chat.available(),
                            Button::new(icons::image(ui.ctx(), Icon::Plus, 17.0, p.text))
                                .min_size(vec2(31.0, 31.0))
                                .frame(false),
                        )
                        .on_hover_text("Stage a file locally");
                    attach.widget_info(|| {
                        egui::WidgetInfo::labeled(
                            egui::WidgetType::Button,
                            attach.enabled(),
                            "Stage a file locally",
                        )
                    });
                    ui_parts::focus_ring(ui, &attach, 8);
                    if attach.clicked() {
                        self.attach(window);
                    }
                    if self.provider_chat.picker(ui)
                        && self.provider_chat.blocked_reason().is_some()
                    {
                        self.configuring_model = true;
                        self.query.clear();
                    }
                    let config = ui
                        .add_enabled(
                            self.provider_chat.available(),
                            ui_parts::icon_action(
                                ui,
                                if compact { "" } else { "Model settings" },
                                Icon::Settings,
                                false,
                            ),
                        )
                        .on_hover_text("Model settings");
                    config.widget_info(|| {
                        egui::WidgetInfo::selected(
                            egui::WidgetType::Button,
                            config.enabled(),
                            self.configuring_model,
                            "Model settings",
                        )
                    });
                    ui_parts::focus_ring(ui, &config, 8);
                    if config.clicked() {
                        self.configuring_model = !self.configuring_model;
                        if !self.configuring_model {
                            self.provider_chat.clear_key_entry();
                        }
                        self.query.clear();
                    }
                    if !self.conversation && !self.provider_chat.turns().is_empty() {
                        let show = ui
                            .add(ui_parts::icon_action(
                                ui,
                                if compact { "" } else { "Conversation" },
                                Icon::Chat,
                                false,
                            ))
                            .on_hover_text("Show conversation");
                        show.widget_info(|| {
                            egui::WidgetInfo::labeled(
                                egui::WidgetType::Button,
                                true,
                                "Show conversation",
                            )
                        });
                        ui_parts::focus_ring(ui, &show, 8);
                        if show.clicked() {
                            self.configuring_model = false;
                            self.conversation = true;
                            self.query.clear();
                        }
                    }
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        let waiting = self.provider_chat.waiting_for_reply();
                        let ready = self.provider_chat.available()
                            && !self.provider_chat.prompt.trim().is_empty()
                            && !self.provider_chat.busy();
                        let action = if waiting { "Stop" } else { "Send message" };
                        let tooltip = if waiting {
                            "Stop waiting for the model"
                        } else {
                            self.provider_chat.send_hint()
                        };
                        let button = ui
                            .add_enabled(
                                waiting || ready,
                                Button::new("")
                                    .min_size(vec2(33.0, 33.0))
                                    .fill(p.primary)
                                    .corner_radius(17),
                            )
                            .on_hover_text(tooltip);
                        button.widget_info(|| {
                            egui::WidgetInfo::labeled(
                                egui::WidgetType::Button,
                                button.enabled(),
                                action,
                            )
                        });
                        let center = button.rect.center();
                        if waiting {
                            ui.painter().rect_filled(
                                Rect::from_center_size(center, vec2(10.0, 10.0)),
                                2,
                                p.on_primary,
                            );
                        } else {
                            icons::paint_rotated(
                                ui.painter(),
                                Icon::Arrow,
                                center,
                                17.0,
                                -std::f32::consts::FRAC_PI_2,
                                if button.enabled() {
                                    p.on_primary
                                } else {
                                    p.muted
                                },
                            );
                        }
                        ui_parts::focus_ring(ui, &button, 17);
                        if waiting && button.clicked() {
                            self.provider_chat.stop();
                            editor.request_focus();
                        } else if !waiting && ready && (enter || button.clicked()) {
                            if self.provider_chat.submit(ui.ctx()) {
                                self.query.clear();
                                self.configuring_model = false;
                                self.provider_chat.clear_key_entry();
                                self.conversation = true;
                            } else {
                                self.query.clear();
                                self.configuring_model = true;
                            }
                            ui.ctx().request_repaint();
                        }
                    });
                });
            });
    }

    fn attach(&mut self, window: Option<&eframe::Frame>) {
        if let Some(file) = window.and_then(native::choose_attachment)
            && !self.attachments.contains(&file)
        {
            self.attachments.push(file);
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
        assert_eq!(measure(&mut home, 0.20), 0.0);

        ctx.style_mut(|style| style.animation_time = 0.0);
        home.transition_started = Some(0.20);
        assert_eq!(measure(&mut home, 0.21), 0.0);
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
        let items = [DashboardItem {
            title: "A longer title with several useful details for the card preview".into(),
            status: "Recorded".into(),
            summary: String::new(),
            details: vec![],
            progress: None,
        }];
        let _ = ctx.run(egui::RawInput::default(), |ctx| {
            egui::CentralPanel::default().show(ctx, |ui| {
                for compact in [false, true] {
                    let short = ui.scope(|ui| empty.card(ui, Card::Recent, &[], 180.0, compact));
                    let long = ui.scope(|ui| empty.card(ui, Card::Recent, &items, 180.0, compact));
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
            .chain(["Message Wayfinder…"])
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
    fn home_composer_keeps_draft_when_model_is_unconfigured() {
        let ctx = egui::Context::default();
        let mut home = Home::default();
        home.set_workspace("fixture");
        home.provider_chat.prompt = "Keep this draft".into();
        assert!(!home.provider_chat.submit(&ctx));
        assert_eq!(home.provider_chat.prompt, "Keep this draft");
        assert!(home.provider_chat.turns().is_empty());
    }
}
