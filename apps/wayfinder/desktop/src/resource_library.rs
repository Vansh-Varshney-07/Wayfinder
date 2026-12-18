use std::{io, path::PathBuf};
#[path = "../../resource_scan.rs"]
mod resource_scan;
use crate::{bold, ui_parts, workspace_store};
use eframe::egui::{self, RichText, Ui};
pub use resource_scan::Kind;
use resource_scan::{MAX_ENTRIES, Scan, scan_user_folder};

impl Kind {
    pub fn for_page(page: &str) -> Option<Self> {
        match page {
            "Tools" => Some(Self::Tools),
            "Skills" => Some(Self::Skills),
            "Agents" => Some(Self::Agents),
            "Automations" => Some(Self::Automations),
            _ => None,
        }
    }

    fn empty_message(self) -> &'static str {
        match self {
            Self::Skills => "No skills found.",
            Self::Automations => "No automation drafts found.",
            Self::Tools => "No tools found.",
            Self::Agents => "No agents found.",
        }
    }
}

#[derive(Default)]
pub struct ResourceLibrary {
    root: Option<PathBuf>,
    current: Option<Kind>,
    scan: Option<io::Result<Scan>>,
}

impl ResourceLibrary {
    pub fn new() -> Self {
        Self {
            root: workspace_store::app_path().ok(),
            ..Self::default()
        }
    }

    pub fn open(&mut self, kind: Option<Kind>) {
        if self.current != kind {
            self.current = kind;
            self.scan = kind.map(|kind| scan_user_folder(self.root.as_deref(), kind));
        }
    }

    pub fn count(&self) -> usize {
        match &self.scan {
            Some(Ok(scan)) => scan.entries.len(),
            _ => 0,
        }
    }

    pub fn show(&self, ui: &mut Ui, kind: Kind) {
        ui_parts::panel(ui, |ui| {
            let Some(Ok(scan)) = &self.scan else {
                ui_parts::supporting_text(
                    ui,
                    "Couldn’t load resources. Reopen this page to try again.",
                );
                return;
            };
            if scan.entries.is_empty() {
                ui_parts::supporting_text(ui, kind.empty_message());
            }
            if scan.skipped > 0 {
                ui_parts::supporting_text(
                    ui,
                    format!("Skipped {} invalid or unsupported entries.", scan.skipped),
                );
            }
            if scan.limited {
                ui_parts::supporting_text(
                    ui,
                    format!("Only the first {MAX_ENTRIES} folder entries were scanned."),
                );
            }
            if !scan.entries.is_empty() {
                egui::ScrollArea::vertical()
                    .id_salt(kind.folder())
                    .max_height(146.0)
                    .show(ui, |ui| {
                        for (index, entry) in scan.entries.iter().enumerate() {
                            if index > 0 {
                                ui.separator();
                            }
                            ui.label(RichText::new(&entry.name).font(bold(14.0)));
                            ui_parts::supporting_text(ui, &entry.description);
                            ui_parts::supporting_text(ui, "Registration required");
                        }
                    });
            }
        });
    }
}
