use std::sync::LazyLock;

use eframe::egui::{self, RichText, ScrollArea, Ui};
use serde_json::Value;

use crate::{
    bold,
    icons::Icon,
    resource_library::{Kind, ResourceLibrary},
    theme::palette,
    ui_parts,
};

const MANIFEST: &str = include_str!("../../Googleagent/tool_library.json");
static LIBRARY: LazyLock<Value> = LazyLock::new(|| {
    let manifest: Value = serde_json::from_str(MANIFEST).expect("bundled tool library JSON");
    assert_eq!(manifest["version"].as_u64(), Some(1));
    manifest
});

fn groups() -> &'static [Value] {
    LIBRARY["groups"].as_array().expect("bundled tool groups")
}

fn actions(group: &Value) -> &[Value] {
    group["actions"].as_array().expect("bundled tool actions")
}

fn text(value: &Value) -> &str {
    value.as_str().expect("bundled tool text")
}

fn needs_connection(group: &Value) -> bool {
    group["connection"].as_bool().unwrap_or(false)
}

fn matches(group: &Value, query: &str) -> bool {
    ["name", "description", "source", "requires"]
        .into_iter()
        .map(|key| text(&group[key]))
        .chain(
            actions(group)
                .iter()
                .flat_map(|action| [text(&action[0]), text(&action[1])]),
        )
        .any(|field| field.to_lowercase().contains(query))
}

#[derive(Default)]
pub struct ToolLibrary {
    query: String,
    google_only: bool,
    selected: Option<(usize, egui::Id)>,
    returned_to: Option<egui::Id>,
}

impl ToolLibrary {
    pub fn show(
        &mut self,
        ui: &mut Ui,
        workspace: Option<&str>,
        resources: &ResourceLibrary,
    ) -> Option<&'static str> {
        if let Some((index, opener)) = self.selected {
            return self.detail(ui, workspace, &groups()[index], opener);
        }
        ui_parts::page_intro(
            ui,
            "Tools",
            "Find actions and check what they require.",
            workspace,
        );
        ui.horizontal_wrapped(|ui| {
            let search = ui.add(
                egui::TextEdit::singleline(&mut self.query)
                    .hint_text("Search groups and actions")
                    .desired_width(374.0_f32.min((ui.available_width() - 24.0).max(110.0)))
                    .margin(egui::Margin::symmetric(12, 8)),
            );
            ui_parts::name_editor(&search, "Search tools", &self.query);
            ui_parts::focus_ring(ui, &search, 8);
            if !self.query.is_empty() {
                let clear = ui.add(ui_parts::action("Clear search"));
                ui_parts::focus_ring(ui, &clear, 8);
                if clear.clicked() {
                    self.query.clear();
                    search.request_focus();
                }
            }
            ui_parts::choice(ui, &mut self.google_only, false, "All groups");
            ui_parts::choice(ui, &mut self.google_only, true, "Google Workspace");
        });
        ui.add_space(12.0);
        let count = resources.count();
        if count > 0 {
            let discovered = egui::CollapsingHeader::new(format!("Discovered tools ({count})"))
                .id_salt("local tools folder")
                .default_open(true)
                .show(ui, |ui| resources.show(ui, Kind::Tools));
            ui_parts::focus_ring(ui, &discovered.header_response, 8);
            ui.add_space(7.0);
        }
        let query = self.query.trim().to_lowercase();
        let visible: Vec<_> = groups()
            .iter()
            .enumerate()
            .filter(|(_, group)| {
                (!self.google_only || needs_connection(group)) && matches(group, &query)
            })
            .collect();
        if visible.is_empty() {
            ui_parts::empty_panel(
                ui,
                Icon::Search,
                "No matching tool groups",
                "Try a different search or select All groups.",
                |_| {},
            );
            return None;
        }
        ui_parts::supporting_text(
            ui,
            format!(
                "{} tool {}",
                visible.len(),
                if visible.len() == 1 {
                    "group"
                } else {
                    "groups"
                }
            ),
        );
        ui.add_space(7.0);
        let columns = if ui.available_width() >= 900.0 {
            3
        } else if ui.available_width() >= 640.0 {
            2
        } else {
            1
        };
        ScrollArea::vertical()
            .id_salt("tool group list")
            .show(ui, |ui| {
                for row in visible.chunks(columns) {
                    if columns == 1 {
                        let (index, group) = row[0];
                        self.card(ui, index, group, false);
                    } else {
                        ui.columns(columns, |columns| {
                            for (column, (index, group)) in columns.iter_mut().zip(row) {
                                self.card(column, *index, group, true);
                            }
                        });
                    }
                    ui.add_space(10.0);
                }
            });
        None
    }

    fn card(&mut self, ui: &mut Ui, index: usize, group: &Value, wide: bool) {
        ui.push_id(index, |ui| {
            ui_parts::panel(ui, |ui| {
                let name = text(&group["name"]);
                let icon = match name {
                    "Google Docs" => Icon::Artifacts,
                    "Google Calendar" => Icon::Calendar,
                    "Gmail" => Icon::Connections,
                    "Web research" => Icon::Browser,
                    "Transcription" => Icon::Chat,
                    "Meeting follow-ups" => Icon::CheckCircle,
                    _ => Icon::Tools,
                };
                ui_parts::icon_heading(ui, icon, name);
                ui_parts::supporting_text(ui, text(&group["source"]));
                ui.add_space(7.0);
                let start = ui.cursor().top();
                ui.label(text(&group["description"]));
                if wide {
                    ui.add_space((42.0 - (ui.cursor().top() - start)).max(0.0));
                }
                ui.separator();
                let count = actions(group).len();
                let open = ui
                    .horizontal(|ui| {
                        ui_parts::supporting_text(
                            ui,
                            format!("{count} {}", if count == 1 { "action" } else { "actions" }),
                        );
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            ui.add(ui_parts::icon_action(ui, "Details", Icon::Next, false))
                        })
                        .inner
                    })
                    .inner;
                open.widget_info(|| {
                    egui::WidgetInfo::labeled(
                        egui::WidgetType::Button,
                        true,
                        format!("{name} details"),
                    )
                });
                ui_parts::focus_ring(ui, &open, 8);
                if self.returned_to == Some(open.id) {
                    open.request_focus();
                    open.scroll_to_me_animation(None, egui::style::ScrollAnimation::none());
                    self.returned_to = None;
                }
                if open.clicked() {
                    self.selected = Some((index, open.id));
                }
            })
        });
    }

    fn detail(
        &mut self,
        ui: &mut Ui,
        workspace: Option<&str>,
        group: &Value,
        opener: egui::Id,
    ) -> Option<&'static str> {
        let back = ui.add(ui_parts::icon_action(
            ui,
            "All tool groups",
            Icon::Back,
            false,
        ));
        ui_parts::focus_ring(ui, &back, 8);
        let initial = ui.id().with(("tool detail focus", text(&group["name"])));
        if !ui.data(|data| data.get_temp::<bool>(initial).unwrap_or(false)) {
            back.request_focus();
            ui.data_mut(|data| data.insert_temp(initial, true));
        }
        if back.clicked() || ui.input(|input| input.key_pressed(egui::Key::Escape)) {
            self.selected = None;
            self.returned_to = Some(opener);
            ui.data_mut(|data| data.remove::<bool>(initial));
            ui.ctx().request_repaint();
            return None;
        }
        ui.add_space(9.0);
        let name = text(&group["name"]);
        ui_parts::reveal(ui, "tool detail", name);
        ui_parts::page_intro(ui, name, text(&group["description"]), workspace);
        ScrollArea::vertical().id_salt(("tool detail", name)).show(ui, |ui| {
            let mut destination = None;
            ui_parts::panel(ui, |ui| {
                ui_parts::icon_heading(ui, Icon::Settings, "Requirements");
                ui_parts::supporting_text(ui, text(&group["requires"]));
                if needs_connection(group) {
                    ui.add_space(7.0);
                    let link = ui.add(ui_parts::icon_action(ui, "Manage connections", Icon::Arrow, false));
                    ui_parts::focus_ring(ui, &link, 8);
                    if link.clicked() { destination = Some("Connections"); }
                }
            });
            ui.add_space(ui_parts::SECTION_GAP);
            ui_parts::section_heading(ui, "Actions");
            ui_parts::supporting_text(ui, "Browse these actions here. Tool execution happens through supported workflows.");
            ui.add_space(8.0);
            ui_parts::panel(ui, |ui| {
                for (index, action) in actions(group).iter().enumerate() {
                    if index > 0 { ui.separator(); }
                    ui.add_space(5.0);
                    ui.label(RichText::new(text(&action[1])).font(bold(14.0)));
                    ui.horizontal_wrapped(|ui| {
                        ui_parts::supporting_text(ui, text(&action[0]));
                        if action[2] == true {
                            ui.label(RichText::new("Approval required").color(palette(ui.ctx()).attention).size(13.0));
                        }
                    });
                    ui.add_space(5.0);
                }
            });
            destination
        }).inner
    }
}

pub fn dependencies(ui: &mut Ui) {
    ui_parts::panel(ui, |ui| {
        ui_parts::icon_heading(ui, Icon::Connections, "Google Workspace dependencies");
        ui_parts::supporting_text(
            ui,
            "Account assignment and per-action readiness checks are pending.",
        );
        for group in groups().iter().filter(|group| needs_connection(group)) {
            ui.separator();
            ui.label(RichText::new(text(&group["name"])).font(bold(14.0)));
            ui_parts::supporting_text(ui, text(&group["requires"]));
        }
    });
}
