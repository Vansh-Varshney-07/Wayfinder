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

    pub workspaces: Vec<DashboardItem>,
}

pub struct DashboardItem {
    pub task_id: Option<String>,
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

    Completed,

    Workspace,

    Connections,
}

impl Card {
    const ALL: [Self; 6] = [
        Self::Running,
        Self::Attention,
        Self::Scheduled,
        Self::Completed,
        Self::Workspace,
        Self::Connections,
    ];

    fn title(self) -> &'static str {
        match self {
            Self::Running => "Running Tasks",
            Self::Attention => "Needs Attention",
            Self::Scheduled => "Scheduled",

            Self::Completed => "Completed",

            Self::Workspace => "Workspace Overview",

            Self::Connections => "Connections",
        }
    }

    fn empty(self) -> &'static str {
        match self {
            Self::Running => "No running tasks.",
            Self::Attention => "No items need attention.",
            Self::Scheduled => "No scheduled work.",

            Self::Completed => "No completed tasks.",

            Self::Workspace => "No workspace selected.",

            Self::Connections => "Choose a workspace to see connection status.",
        }
    }

    fn items(self, snapshot: &DashboardSnapshot) -> &[DashboardItem] {
        match self {
            Self::Running => &snapshot.running,
            Self::Attention => &snapshot.attention,
            Self::Scheduled => &snapshot.scheduled,
            Self::Completed => &snapshot.completed,

            Self::Workspace => &snapshot.workspaces,

            Self::Connections => &[],
        }
    }

    fn activity_tab(self) -> Option<crate::activity::ActivityTab> {
        use crate::activity::ActivityTab;
        match self {
            Self::Running => Some(ActivityTab::Running),
            Self::Attention => Some(ActivityTab::Attention),
            Self::Scheduled => Some(ActivityTab::Scheduled),
            Self::Completed => Some(ActivityTab::Completed),
            _ => None,
        }
    }
}

pub struct HomeLayout(Vec<(Card, bool)>);

impl Default for HomeLayout {
    fn default() -> Self {
        Self(Card::ALL.into_iter().map(|card| (card, true)).collect())
    }
}

impl HomeLayout {
    pub fn load(value: Option<String>) -> Self {
        let mut layout = Vec::new();
        for entry in value.as_deref().unwrap_or_default().split('|') {
            let (visible, name) = entry.split_once(':').unwrap_or_default();
            if let Some(card) = Card::ALL.into_iter().find(|card| card.title() == name)
                && !layout.iter().any(|(known, _)| card == *known)
            {
                layout.push((card, visible != "0"));
            }
        }
        for card in Card::ALL {
            if !layout.iter().any(|(known, _)| card == *known) {
                layout.push((card, true));
            }
        }
        Self(layout)
    }

    pub fn save(&self) -> String {
        self.0
            .iter()
            .map(|(card, visible)| format!("{}:{}", u8::from(*visible), card.title()))
            .collect::<Vec<_>>()
            .join("|")
    }

    pub fn show(&mut self, ui: &mut Ui) {
        ui_parts::section_heading(ui, "Customize Home");
        ui_parts::supporting_text(ui, "Show, hide, or reorder the Home cards.");
        let mut swap = None;
        let length = self.0.len();
        for (index, (card, visible)) in self.0.iter_mut().enumerate() {
            ui.horizontal_wrapped(|ui| {
                ui_parts::checkbox(ui, visible, card.title());
                let up = ui
                    .add_enabled(index > 0, ui_parts::action("Move up"))
                    .on_hover_text(format!("Move {} up", card.title()));
                if up.clicked() {
                    swap = Some((index, index - 1));
                }
                let down = ui
                    .add_enabled(index + 1 < length, ui_parts::action("Move down"))
                    .on_hover_text(format!("Move {} down", card.title()));
                if down.clicked() {
                    swap = Some((index, index + 1));
                }
            });
        }
        if let Some((from, to)) = swap {
            self.0.swap(from, to);
        }
        if ui.add(ui_parts::action("Reset layout")).clicked() {
            *self = Self::default();
        }
    }

    fn rows(&self, columns: usize) -> Vec<Vec<(Card, usize)>> {
        let mut rows = Vec::new();
        let mut row = Vec::new();
        let mut used = 0;
        for (card, visible) in &self.0 {
            if !visible {
                continue;
            }
            let span = match card {
                Card::Workspace => 2,
                Card::Connections => columns,
                _ => 1,
            };
            if used + span > columns {
                rows.push(std::mem::take(&mut row));
                used = 0;
            }
            row.push((*card, span));
            used += span;
        }
        if !row.is_empty() {
            rows.push(row);
        }
        rows
    }
}

pub enum HomeAction {
    Workspaces(egui::Response),

    Navigate(&'static str),

    TaskActivity(crate::activity::ActivityTab, Option<String>),
}

#[derive(Default)]
pub struct Home {
    attachments: Vec<PathBuf>,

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

    pub fn chat_model(&self) -> (usize, &str) {
        self.provider_chat.selected_model()
    }

    pub fn use_chat_model(&mut self, provider: usize, model: &str) {
        self.provider_chat.select_model(provider, model);
    }

    pub fn chat_title(&self) -> Option<&str> {
        self.provider_chat
            .displayed_turns()
            .next()
            .map(|(_, message, _)| message)
            .or_else(|| self.provider_chat.pending_prompt())
    }

    pub fn chat_busy(&self) -> bool {
        self.provider_chat.busy()
    }

    pub fn show_chat_page(&mut self, ui: &mut Ui, window: Option<&eframe::Frame>) {
        self.provider_chat.poll();
        let compact = ui.available_height() < 470.0;
        if self.chat_title().is_none() && !self.configuring_model {
            ui_parts::supporting_text(ui, "Send a message to start a conversation.");
        }
        let editor_space = if self.attachments.is_empty() {
            126.0
        } else {
            165.0
        };
        let content = (ui.available_height() - editor_space).max(92.0);
        ui.allocate_ui(vec2(ui.available_width(), content), |ui| {
            self.chat_content(ui, content);
        });
        ui.add_space(6.0);
        self.composer(ui, compact, window);
    }

    pub fn dashboard_page(
        &mut self,
        ui: &mut Ui,
        snapshot: &DashboardSnapshot,
        profile_name: &str,
        workspace_name: Option<&str>,
        projects: &[DashboardItem],
        home_layout: &HomeLayout,
    ) -> Option<HomeAction> {
        self.provider_chat.poll();
        let compact = ui.available_height() < 485.0;
        let welcome = self.welcome(ui, profile_name, workspace_name, compact);
        ui.add_space(if compact { 8.0 } else { 18.0 });
        let customize = ui
            .horizontal_wrapped(|ui| {
                ui_parts::section_heading(ui, "Workspace activity");
                ui.add(ui_parts::action("Customize Home")).clicked()
            })
            .inner;
        ui.add_space(5.0);
        let width = ui.available_width();
        let gap = 10.0;
        let layout = home_layout.rows(if width >= 720.0 { 3 } else { 2 });
        let mut action = if customize {
            Some(HomeAction::Navigate("Customize Home"))
        } else {
            welcome
        };
        if layout.is_empty() {
            ui_parts::supporting_text(ui, "Choose which cards to show in Customize Home.");
        }
        let connections = workspace_name.map(|workspace| {
            let account = self.provider_chat.verified_gmail();
            DashboardItem {
                task_id: None,
                title: account
                    .map_or_else(|| "Gmail".into(), |account| format!("Gmail · {account}")),
                status: format!(
                    "{} · {workspace}",
                    if account.is_some() {
                        "Verified this session"
                    } else {
                        "Status unverified"
                    }
                ),
                summary: String::new(),
                details: Vec::new(),
                progress: None,
            }
        });
        ScrollArea::vertical()
            .id_salt("workspace dashboard")
            .show(ui, |ui| {
                for row in layout {
                    ui.horizontal_top(|ui| {
                        ui.spacing_mut().item_spacing.x = gap;
                        let available = width - gap * (row.len().saturating_sub(1) as f32);
                        let units = row.iter().map(|(_, units)| *units).sum::<usize>() as f32;
                        for (card, span) in row {
                            let items = match card {
                                Card::Connections => connections.as_slice(),
                                Card::Workspace if !projects.is_empty() => projects,
                                _ => card.items(snapshot),
                            };
                            let (header, item) =
                                self.card(ui, card, items, available * span as f32 / units, false);
                            if header.clicked() || item.is_some() {
                                action = if let Some(tab) = card.activity_tab() {
                                    Some(HomeAction::TaskActivity(
                                        tab,
                                        item.and_then(|index| items.get(index))
                                            .and_then(|item| item.task_id.clone()),
                                    ))
                                } else if card == Card::Connections {
                                    Some(HomeAction::Navigate("Connections"))
                                } else {
                                    Some(HomeAction::Navigate("Workspaces"))
                                };
                            }
                        }
                    });
                    ui.add_space(6.0);
                }
            });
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
                                    return Some(HomeAction::Navigate("Workspaces"));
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
                format!("Open {}", card.title()),
            )
        });
        let glow = ui.ctx().animate_bool_with_time(
            header.id.with("preview hover"),
            header.hovered() || header.has_focus(),
            ui.style().animation_time * 0.7,
        );
        let fill = tint(theme.surface, theme.hover, glow);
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
        (header, chosen)
    }

    fn chat_content(&mut self, ui: &mut Ui, height: f32) {
        if self.configuring_model {
            ui_parts::section_heading(ui, "Provider setup");
        }
        ui.add_space(4.0);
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
                    for (provider, question, answer) in self.provider_chat.displayed_turns() {
                        Self::turn(ui, "You", question);
                        Self::turn(ui, provider, answer);
                    }
                    if let Some(prompt) = self.provider_chat.pending_prompt() {
                        Self::turn(ui, "You", prompt);
                    }
                    if self.provider_chat.displayed_turns().next().is_none()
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
                    let config = ui
                        .add_enabled(
                            self.provider_chat.available(),
                            ui_parts::icon_action(
                                ui,
                                if compact { "" } else { "Provider setup" },
                                Icon::Settings,
                                false,
                            ),
                        )
                        .on_hover_text("Provider setup");
                    config.widget_info(|| {
                        egui::WidgetInfo::selected(
                            egui::WidgetType::Button,
                            config.enabled(),
                            self.configuring_model,
                            "Provider setup",
                        )
                    });
                    ui_parts::focus_ring(ui, &config, 8);
                    if config.clicked() {
                        self.configuring_model = !self.configuring_model;
                        if !self.configuring_model {
                            self.provider_chat.clear_key_entry();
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
                                self.configuring_model = false;
                                self.provider_chat.clear_key_entry();
                            } else {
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

fn card_icon(ui: &Ui, card: Card, center: egui::Pos2, populated: bool) {
    let p = palette(ui.ctx());
    let icon = match card {
        Card::Running => Icon::Play,
        Card::Attention => Icon::Alert,
        Card::Scheduled => Icon::Calendar,

        Card::Completed => Icon::CheckCircle,

        Card::Workspace => Icon::Folder,

        Card::Connections => Icon::Connections,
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
    fn scroll_reveals_more_running_tasks_in_place() {
        let ctx = egui::Context::default();
        crate::configure_ui(&ctx);
        crate::Theme::Amethyst.apply(&ctx);
        let home = Home::default();
        let snapshot = DashboardSnapshot {
            running: (1..=4)
                .map(|index| DashboardItem {
                    task_id: Some(index.to_string()),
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
        render_card(input());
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
    }

    #[test]
    fn card_height_stays_fixed_when_its_preview_changes() {
        let ctx = egui::Context::default();
        crate::configure_ui(&ctx);
        crate::Theme::Amethyst.apply(&ctx);
        let empty = Home::default();
        let items = [DashboardItem {
            task_id: None,
            title: "A longer title with several useful details for the card preview".into(),
            status: "Recorded".into(),
            summary: String::new(),
            details: vec![],
            progress: None,
        }];
        let _ = ctx.run(egui::RawInput::default(), |ctx| {
            egui::CentralPanel::default().show(ctx, |ui| {
                for compact in [false, true] {
                    let short = ui.scope(|ui| empty.card(ui, Card::Completed, &[], 180.0, compact));
                    let long =
                        ui.scope(|ui| empty.card(ui, Card::Completed, &items, 180.0, compact));
                    assert_eq!(long.response.rect.height(), short.response.rect.height());
                }
            });
        });
    }

    #[test]
    fn dashboard_keeps_task_cards_visible_at_minimum_window_size() {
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
                    home.dashboard_page(
                        ui,
                        &DashboardSnapshot::default(),
                        "",
                        None,
                        &[],
                        &HomeLayout::default(),
                    )
                });
        };
        let _ = ctx.run(input(), &mut render);
        let frame = ctx.run(input(), &mut render);
        for label in ["Running Tasks", "Needs Attention", "Scheduled", "Completed"] {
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
