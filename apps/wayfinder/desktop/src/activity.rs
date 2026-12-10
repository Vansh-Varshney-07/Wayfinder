use eframe::egui::{
    self, Align, Color32, Frame, Label, Layout, Margin, RichText, ScrollArea, TextEdit, Ui, vec2,
};

use crate::home::DashboardItem;
use crate::icons::{self, Icon};
use crate::{bold, motion, theme::palette, ui_parts, workspaces::Workspaces};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum ActivityTab {
    #[default]
    History,
    Running,
    Attention,
    Scheduled,
    Completed,
}

impl ActivityTab {
    pub const TASKS: [Self; 4] = [
        Self::Running,
        Self::Attention,
        Self::Scheduled,
        Self::Completed,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Self::History => "History",
            Self::Running => "Running Tasks",
            Self::Attention => "Needs Attention",
            Self::Scheduled => "Scheduled",
            Self::Completed => "Completed",
        }
    }
}

#[derive(Default)]
pub struct Activity {
    tab: ActivityTab,
    task_id: Option<String>,
    workspace_only: bool,
    table: bool,
    query: String,
    kind: Option<String>,
}

fn kind_label(kind: &str) -> String {
    match kind {
        "workspace_created" => "Workspace created".into(),
        "workspace_selected" => "Workspace selected".into(),
        _ => kind.replace('_', " "),
    }
}

impl Activity {
    pub fn open_scope(&mut self, workspace_only: bool) {
        self.tab = ActivityTab::History;
        self.workspace_only = workspace_only;
    }

    pub fn open_tasks(&mut self, tab: ActivityTab, task_id: Option<String>) {
        self.tab = tab;
        self.task_id = task_id;
    }

    fn show_tasks(&self, ui: &mut Ui, workspaces: &Workspaces) {
        let Some(snapshot) = workspaces.active_dashboard() else {
            ui_parts::supporting_text(ui, "Choose a workspace to see its tasks.");
            return;
        };
        ui_parts::section_heading(ui, workspaces.active_name().unwrap_or("Workspace"));
        let tasks: &[DashboardItem] = match self.tab {
            ActivityTab::Running => &snapshot.running,
            ActivityTab::Attention => &snapshot.attention,
            ActivityTab::Scheduled => &snapshot.scheduled,
            ActivityTab::Completed => &snapshot.completed,
            ActivityTab::History => return,
        };
        let mut matching = tasks
            .iter()
            .filter(|task| {
                self.task_id
                    .as_ref()
                    .is_none_or(|id| task.task_id.as_ref() == Some(id))
            })
            .peekable();
        if matching.peek().is_none() {
            ui_parts::supporting_text(ui, "No tasks in this view.");
        }
        ScrollArea::vertical()
            .id_salt(("activity task list", self.tab))
            .show(ui, |ui| {
                for task in matching {
                    ui_parts::panel(ui, |ui| {
                        ui_parts::section_heading(ui, &task.title);
                        ui_parts::status_line(ui, &task.status);
                        if !task.summary.is_empty() {
                            ui_parts::supporting_text(ui, &task.summary);
                        }
                        for (label, value) in &task.details {
                            ui.label(format!("{label} · {value}"));
                        }
                    });
                    ui.add_space(6.0);
                }
            });
    }

    pub fn show(&mut self, ui: &mut Ui, workspaces: &Workspaces) -> Option<egui::Response> {
        let p = palette(ui.ctx());
        ui_parts::page_heading(ui, "Activity", "Tasks and recorded events on this device.");
        ui.horizontal_wrapped(|ui| {
            for tab in std::iter::once(ActivityTab::History).chain(ActivityTab::TASKS) {
                if ui_parts::tab(ui, &mut self.tab, tab, tab.label()).clicked() {
                    self.task_id = None;
                }
            }
        });
        ui.add_space(8.0);
        if self.tab != ActivityTab::History {
            self.show_tasks(ui, workspaces);
            return None;
        }
        ui.horizontal_wrapped(|ui| {
            ui_parts::choice(ui, &mut self.workspace_only, false, "All workspaces");
            ui_parts::choice(ui, &mut self.workspace_only, true, "Current workspace");
            ui.separator();
            ui_parts::choice(ui, &mut self.table, false, "Timeline");
            ui_parts::choice(ui, &mut self.table, true, "Table");
        });
        ui.add_space(ui_parts::SECTION_GAP);
        ui_parts::reveal(ui, "activity view", (self.workspace_only, self.table));
        if !workspaces.ready() {
            ui_parts::panel(ui, |ui| {
                ui_parts::section_heading(ui, "Workspace activity");
                ui_parts::supporting_text(ui, workspaces.status());
            });
            return None;
        }
        if self.workspace_only {
            let Some(name) = workspaces.active_name() else {
                return ui_parts::empty_panel(
                    ui,
                    Icon::Folder,
                    "No workspace selected",
                    "Choose a workspace to see its recorded activity.",
                    |ui| {
                        let anchor = ui.add(ui_parts::icon_action(
                            ui,
                            "Choose workspace",
                            Icon::Layers,
                            false,
                        ));
                        ui_parts::focus_ring(ui, &anchor, 7);
                        Some(anchor)
                    },
                );
            };
            ui_parts::section_heading(ui, name);
        } else {
            ui_parts::section_heading(ui, "All workspace events");
        }
        ui.add_space(5.0);
        let events = if self.workspace_only {
            &workspaces.workspace_activity
        } else {
            &workspaces.global_activity
        };
        let kinds: std::collections::BTreeSet<_> = events.iter().map(|event| &event.kind).collect();
        if self
            .kind
            .as_ref()
            .is_some_and(|kind| !kinds.contains(&kind))
        {
            self.kind = None;
        }
        ui_parts::surface(ui.ctx())
            .inner_margin(Margin::symmetric(11, 8))
            .show(ui, |ui| {
                ui.set_min_width(ui.available_width());
                ui.horizontal_wrapped(|ui| {
                    ui.spacing_mut().item_spacing.x = 8.0;
                    ui.spacing_mut().interact_size.y = ui_parts::CONTROL_HEIGHT;
                    let query_width = (ui.available_width() * 0.49).clamp(125.0, 300.0);
                    let query = ui
                        .add_sized(
                            [query_width, ui_parts::CONTROL_HEIGHT],
                            TextEdit::singleline(&mut self.query)
                                .hint_text(RichText::new("Search activity").color(p.muted))
                                .margin(Margin {
                                    left: 29,
                                    right: 8,
                                    top: 6,
                                    bottom: 6,
                                }),
                        )
                        .on_hover_text("Search by event or workspace");
                    ui_parts::name_editor(&query, "Search activity", &self.query);
                    icons::paint(
                        ui.painter(),
                        Icon::Search,
                        query.rect.left_center() + vec2(14.0, 0.0),
                        16.0,
                        p.muted,
                    );
                    ui_parts::focus_ring(ui, &query, 6);
                    let kind = egui::ComboBox::from_id_salt("activity event type")
                        .width(126.0)
                        .selected_text(
                            self.kind
                                .as_deref()
                                .map_or_else(|| "All event types".into(), kind_label),
                        )
                        .show_ui(ui, |ui| {
                            ui.selectable_value(&mut self.kind, None, "All event types");
                            for kind in kinds {
                                ui.selectable_value(
                                    &mut self.kind,
                                    Some(kind.clone()),
                                    kind_label(kind),
                                );
                            }
                        });
                    kind.response.widget_info(|| {
                        egui::WidgetInfo::labeled(
                            egui::WidgetType::ComboBox,
                            true,
                            "Filter by event type",
                        )
                    });
                    ui_parts::focus_ring(ui, &kind.response, 8);
                    if !self.query.is_empty() || self.kind.is_some() {
                        let clear = ui.add(ui_parts::action("Clear filters"));
                        ui_parts::focus_ring(ui, &clear, 8);
                        if clear.clicked() {
                            self.query.clear();
                            self.kind = None;
                        }
                    }
                });
            });
        let search = self.query.trim().to_lowercase();
        let visible = events
            .iter()
            .filter(|event| self.kind.as_ref().is_none_or(|kind| kind == &event.kind))
            .filter(|event| {
                search.is_empty()
                    || [
                        &event.workspace,
                        &event.summary,
                        &event.when,
                        &kind_label(&event.kind),
                    ]
                    .iter()
                    .any(|field| field.to_lowercase().contains(&search))
            })
            .collect::<Vec<_>>();
        ui_parts::supporting_text(
            ui,
            format!(
                "{} {}",
                visible.len(),
                if visible.len() == 1 {
                    "event"
                } else {
                    "events"
                }
            ),
        );
        ui.add_space(ui_parts::SECTION_GAP);
        if visible.is_empty() {
            let (title, copy) = if events.is_empty() {
                (
                    "No activity recorded",
                    "New workspace events will appear here.",
                )
            } else {
                (
                    "No matching activity",
                    "Try a different search or event type.",
                )
            };
            ui_parts::empty_panel(ui, Icon::Activity, title, copy, |_| {});
            return None;
        }
        ScrollArea::vertical()
            .id_salt(("activity records", self.workspace_only, self.table))
            .show(ui, |ui| {
                if self.table {
                    ui_parts::panel(ui, |ui| {
                        let width =
                            (ui.available_width() - 3.0 * TABLE_GAP - 2.0 * TABLE_PAD).max(0.0);
                        let columns = [0.21, 0.24, 0.31, 0.24].map(|share| width * share);
                        table_row(
                            ui,
                            columns,
                            ["Time", "Workspace", "Activity", "Event type"]
                                .map(|label| RichText::new(label).font(bold(13.0))),
                            p.control,
                        );
                        for (index, event) in visible.into_iter().enumerate() {
                            table_row(
                                ui,
                                columns,
                                [
                                    RichText::new(&event.when).size(13.0).color(p.muted),
                                    RichText::new(&event.workspace).size(13.0),
                                    RichText::new(&event.summary).size(13.0),
                                    RichText::new(kind_label(&event.kind))
                                        .size(13.0)
                                        .color(p.muted),
                                ],
                                if index % 2 == 1 {
                                    p.subtle
                                } else {
                                    Color32::TRANSPARENT
                                },
                            );
                        }
                    });
                } else {
                    ui_parts::panel(ui, |ui| {
                        for (index, event) in visible.into_iter().enumerate() {
                            if index > 0 {
                                ui.add_space(4.0);
                                ui.separator();
                                ui.add_space(4.0);
                            }
                            ui.push_id(&event.id, |ui| {
                                if motion::enabled(ui.ctx()) {
                                    ui.style_mut().animation_time = motion::ACTIVITY;
                                }
                                let details = egui::CollapsingHeader::new(
                                    RichText::new(&event.summary).font(bold(14.0)),
                                )
                                .id_salt("event details")
                                .show(ui, |ui| {
                                    egui::Frame::new()
                                        .fill(p.subtle)
                                        .corner_radius(7)
                                        .inner_margin(Margin::symmetric(12, 8))
                                        .show(ui, |ui| {
                                            ui.set_min_width(ui.available_width());
                                            ui.label(
                                                RichText::new("Event details").font(bold(13.0)),
                                            );
                                            ui_parts::supporting_text(
                                                ui,
                                                format!("Event type · {}", kind_label(&event.kind)),
                                            );
                                        });
                                });
                                ui_parts::focus_ring(ui, &details.header_response, 6);
                                ui.horizontal(|ui| {
                                    ui.add_space(17.0);
                                    ui_parts::supporting_text(
                                        ui,
                                        format!("{} · {}", event.workspace, event.when),
                                    );
                                });
                                ui.add_space(4.0);
                            });
                        }
                    });
                }
            });
        None
    }
}

const TABLE_GAP: f32 = 8.0;
const TABLE_PAD: f32 = 8.0;

fn table_row(ui: &mut Ui, columns: [f32; 4], values: [RichText; 4], fill: Color32) {
    Frame::new()
        .fill(fill)
        .corner_radius(4)
        .inner_margin(Margin::symmetric(TABLE_PAD as i8, 6))
        .show(ui, |ui| {
            ui.horizontal_top(|ui| {
                ui.spacing_mut().item_spacing.x = TABLE_GAP;
                for (text, width) in values.into_iter().zip(columns) {
                    ui.allocate_ui_with_layout(
                        vec2(width, 0.0),
                        Layout::top_down(Align::Min),
                        |ui| {
                            ui.set_width(width);
                            ui.add(Label::new(text).wrap());
                        },
                    );
                }
            });
        });
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::workspace_store::{Request, StoreClient};

    #[test]
    fn minimum_width_table_shows_all_columns_with_a_long_workspace_name() {
        let ctx = egui::Context::default();
        crate::configure_ui(&ctx);
        crate::Theme::Amethyst.apply(&ctx);
        let mut store = StoreClient::in_memory();
        assert!(store.poll().unwrap().is_ok());
        let long_name = "Design delivery and project archive 2026";
        store.send(Request::Create(long_name.into())).unwrap();
        let mut workspaces = Workspaces::new(store);
        workspaces.poll(&ctx);
        assert_eq!(workspaces.active_name(), Some(long_name));
        let mut activity = Activity {
            table: true,
            ..Activity::default()
        };
        let input = || egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(
                egui::Pos2::ZERO,
                vec2(700.0, 520.0),
            )),
            ..Default::default()
        };
        let mut render = |ctx: &egui::Context| {
            egui::SidePanel::left("test sidebar")
                .exact_width(188.0)
                .show(ctx, |_| {});
            egui::CentralPanel::default()
                .frame(egui::Frame::new().inner_margin(egui::Margin::symmetric(20, 10)))
                .show(ctx, |ui| activity.show(ui, &workspaces));
        };
        let _ = ctx.run(input(), &mut render);
        let frame = ctx.run(input(), &mut render);
        for label in ["Time", "Workspace", "Activity", "Event type", long_name] {
            assert!(
                frame.shapes.iter().any(|shape| matches!(&shape.shape,
                    egui::Shape::Text(text) if text.galley.text() == label
                        && shape.clip_rect.contains_rect(text.visual_bounding_rect()))),
                "Table label clipped or missing: {label}",
            );
        }
        let names: Vec<_> = frame
            .shapes
            .iter()
            .filter_map(|shape| match &shape.shape {
                egui::Shape::Text(text) if text.galley.text() == long_name => {
                    Some(text.visual_bounding_rect())
                }
                _ => None,
            })
            .collect();
        assert_eq!(names.len(), 2);
        assert!(
            names[0].bottom() <= names[1].top(),
            "long workspace rows overlap"
        );
    }
}
