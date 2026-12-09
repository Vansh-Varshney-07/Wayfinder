use std::{
    fs::{self, File, Metadata},
    io::{self, Read},
    path::{Path, PathBuf},
};

use eframe::egui::{self, RichText, Ui};
use serde_json::Value;

use crate::{bold, ui_parts, workspace_store};

const MAX_ENTRIES: usize = 256;
const MAX_MANIFEST_BYTES: u64 = 16 * 1024;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Tools,
    Skills,
    Agents,
    Automations,
}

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

    fn folder(self) -> &'static str {
        match self {
            Self::Tools => "tools",
            Self::Skills => "skills",
            Self::Agents => "agents",
            Self::Automations => "automations",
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

struct Entry {
    name: String,
    description: String,
}

#[derive(Default)]
struct Scan {
    entries: Vec<Entry>,
    skipped: usize,
    limited: bool,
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

fn scan_user_folder(root: Option<&Path>, kind: Kind) -> io::Result<Scan> {
    let root = root.ok_or_else(|| io::Error::other("No local application data directory"))?;
    let library = root.join("library");
    let folder = library.join(kind.folder());
    for dir in [root, &library, &folder] {
        match fs::create_dir(dir) {
            Ok(()) => (),
            Err(error) if error.kind() == io::ErrorKind::AlreadyExists => (),
            Err(error) => return Err(error),
        }
        if !is_plain(dir, Metadata::is_dir) {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "linked library directory",
            ));
        }
    }
    scan_folder(&folder, kind)
}

fn is_plain(path: &Path, check: impl FnOnce(&Metadata) -> bool) -> bool {
    fs::symlink_metadata(path).is_ok_and(|metadata| !is_linked(&metadata) && check(&metadata))
}

fn is_linked(metadata: &Metadata) -> bool {
    #[cfg(windows)]
    {
        use std::os::windows::fs::MetadataExt;
        const FILE_ATTRIBUTE_REPARSE_POINT: u32 = 0x400;
        metadata.file_attributes() & FILE_ATTRIBUTE_REPARSE_POINT != 0
    }
    #[cfg(not(windows))]
    metadata.file_type().is_symlink()
}

fn scan_folder(folder: &Path, kind: Kind) -> io::Result<Scan> {
    let root = fs::canonicalize(folder)?;
    let mut scan = Scan::default();
    for (index, node) in fs::read_dir(folder)?.enumerate() {
        if index == MAX_ENTRIES {
            scan.limited = true;
            break;
        }
        let Ok(node) = node else {
            scan.skipped += 1;
            continue;
        };
        let path = node.path();
        let Some(name) = path.file_name().and_then(|value| value.to_str()) else {
            scan.skipped += 1;
            continue;
        };
        if name.starts_with('.') || name.eq_ignore_ascii_case("README.md") {
            continue;
        }
        match read_entry(&path, &root, kind) {
            Some(entry) => scan.entries.push(entry),
            None => scan.skipped += 1,
        }
    }
    scan.entries
        .sort_by_cached_key(|entry| entry.name.to_lowercase());
    Ok(scan)
}

fn read_entry(path: &Path, root: &Path, kind: Kind) -> Option<Entry> {
    if is_plain(path, Metadata::is_dir) {
        let manifest = path.join("resource.json");
        if kind == Kind::Skills
            && !manifest.exists()
            && file_inside(&path.join("SKILL.md"), root).is_some()
        {
            return Some(Entry {
                name: display_text(path.file_name()?.to_str()?, 96)?,
                description: "Skill package with SKILL.md".into(),
            });
        }
        return read_manifest(&manifest, root, kind);
    }
    if path
        .extension()
        .is_some_and(|value| value.eq_ignore_ascii_case("json"))
    {
        return read_manifest(path, root, kind);
    }
    None
}

fn file_inside(path: &Path, root: &Path) -> Option<PathBuf> {
    if !is_plain(path, Metadata::is_file) {
        return None;
    }
    let resolved = fs::canonicalize(path).ok()?;
    resolved.starts_with(root).then_some(resolved)
}

fn read_manifest(path: &Path, root: &Path, kind: Kind) -> Option<Entry> {
    let path = file_inside(path, root)?;
    let file = File::open(path).ok()?;
    let metadata = file.metadata().ok()?;
    if !metadata.is_file() || is_linked(&metadata) || metadata.len() > MAX_MANIFEST_BYTES {
        return None;
    }
    let mut bytes = Vec::new();
    file.take(MAX_MANIFEST_BYTES + 1)
        .read_to_end(&mut bytes)
        .ok()?;
    if bytes.len() > MAX_MANIFEST_BYTES as usize {
        return None;
    }
    let parsed: Value = serde_json::from_slice(&bytes).ok()?;
    if parsed["version"].as_u64() != Some(1)
        || parsed["kind"].as_str() != Some(kind.folder())
        || (kind == Kind::Agents && parsed["role"].as_str() == Some("app-assistant"))
    {
        return None;
    }
    Some(Entry {
        name: display_text(parsed["name"].as_str()?, 96)?,
        description: display_text(parsed["description"].as_str()?, 320)?,
    })
}

fn display_text(raw: &str, limit: usize) -> Option<String> {
    let raw = raw.trim();
    (!raw.is_empty()
        && raw.chars().count() <= limit
        && !raw.chars().any(|ch| {
            ch.is_control() || matches!(ch, '\u{202a}'..='\u{202e}' | '\u{2066}'..='\u{2069}')
        }))
    .then(|| raw.to_owned())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::{SystemTime, UNIX_EPOCH};

    #[test]
    fn discovers_packages_without_registering_or_reading_instructions() -> io::Result<()> {
        let suffix = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let root = std::env::temp_dir().join(format!(
            "wayfinder-resource-library-{}-{suffix}",
            std::process::id()
        ));
        let verify = || -> io::Result<()> {
            assert!(
                scan_user_folder(Some(&root), Kind::Agents)?
                    .entries
                    .is_empty()
            );
            let agents = root.join("library/agents");
            fs::write(
                agents.join("brief.json"),
                r#"{"version":1,"kind":"agents","name":"Brief writer","description":"Prepares a review brief","command":"ignored.exe"}"#,
            )?;
            fs::write(
                agents.join("app.json"),
                r#"{"version":1,"kind":"agents","name":"Wayfinder","description":"Built in","role":"app-assistant"}"#,
            )?;
            fs::write(
                agents.join("bad.json"),
                r#"{"version":1,"kind":"tools","name":"Wrong folder","description":"Invalid kind"}"#,
            )?;
            fs::write(
                agents.join("large.json"),
                vec![b' '; MAX_MANIFEST_BYTES as usize + 1],
            )?;
            let scan = scan_user_folder(Some(&root), Kind::Agents)?;
            assert_eq!(scan.entries.len(), 1);
            assert_eq!(scan.entries[0].name, "Brief writer");
            assert_eq!(scan.skipped, 3);

            assert!(
                scan_user_folder(Some(&root), Kind::Skills)?
                    .entries
                    .is_empty()
            );
            let skill = root.join("library/skills/Meeting notes");
            fs::create_dir(&skill)?;
            fs::write(
                skill.join("SKILL.md"),
                "This body is never parsed by discovery.",
            )?;
            let scan = scan_user_folder(Some(&root), Kind::Skills)?;
            assert_eq!(scan.entries.len(), 1);
            assert_eq!(scan.entries[0].name, "Meeting notes");
            assert_eq!(scan.entries[0].description, "Skill package with SKILL.md");
            Ok(())
        };
        let result = verify();
        fs::remove_dir_all(root)?;
        result
    }
}
