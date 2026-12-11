use std::{collections::BTreeMap, sync::LazyLock};

use rusqlite::{OptionalExtension, TransactionBehavior, params};
use serde::{Deserialize, Serialize};

use crate::{Core, Result, database_error};

const KEY: &str = "keyboardShortcuts";

#[derive(Deserialize)]
struct Command {
    id: String,
    title: String,
    binding: String,
}

#[derive(Deserialize)]
struct Catalog {
    commands: Vec<Command>,
    reserved: Vec<String>,
}

static CATALOG: LazyLock<Catalog> = LazyLock::new(|| {
    serde_json::from_str(include_str!("../../keyboard-commands.json"))
        .expect("valid built-in keyboard command catalog")
});

#[derive(Default, Deserialize, Serialize)]
pub struct ShortcutState {
    revision: u32,
    overrides: BTreeMap<String, Option<String>>,
}

#[derive(Deserialize)]
#[serde(tag = "action", rename_all = "camelCase", deny_unknown_fields)]
pub enum ShortcutEdit {
    Bind { command: String, binding: String, replace: Option<String> },
    Reset { command: String, replace: Option<String> },
    Remove { command: String },
}

fn validate_binding(binding: &str) -> Result<()> {
    let Some(key) = binding.strip_prefix("Ctrl+") else {
        return Err("Start the shortcut with Ctrl.".into());
    };
    let key = key.strip_prefix("Alt+").unwrap_or(key);
    let key = key.strip_prefix("Shift+").unwrap_or(key);
    if !matches!(key.as_bytes(), [b'A'..=b'Z' | b'0'..=b'9' | b',' | b'.']) {
        return Err("Use a letter, number, comma, or period with Ctrl.".into());
    }
    if CATALOG.reserved.iter().any(|reserved| reserved == binding) {
        return Err("That combination is reserved for text editing, Windows, or the webview.".into());
    }
    Ok(())
}

impl ShortcutState {
    fn effective<'a>(&'a self, command: &'a Command) -> Option<&'a str> {
        self.overrides.get(&command.id).map_or(Some(&command.binding), |binding| binding.as_deref())
    }

    fn apply(&mut self, revision: u32, edit: ShortcutEdit) -> Result<()> {
        if revision != self.revision {
            return Err("Shortcuts changed in another window. Review the current bindings and try again.".into());
        }
        let (id, replacement, binding) = match edit {
            ShortcutEdit::Bind { command, binding, replace } => {
                validate_binding(&binding)?;
                (command, replace, Some(binding))
            }
            ShortcutEdit::Reset { command, replace } => {
                let binding = CATALOG.commands.iter().find(|entry| entry.id == command)
                    .ok_or("Unknown Wayfinder command.")?.binding.clone();
                (command, replace, Some(binding))
            }
            ShortcutEdit::Remove { command } => (command, None, None),
        };
        let command = CATALOG.commands.iter().find(|entry| entry.id == id).ok_or("Unknown Wayfinder command.")?;
        let collision = binding.as_deref().and_then(|candidate| {
            CATALOG.commands.iter().find(|other| other.id != id && self.effective(other) == Some(candidate))
        });
        if collision.map(|other| other.id.as_str()) != replacement.as_deref() {
            return Err(collision.map_or_else(|| "The shortcut conflict changed. Review the current bindings.".into(),
                |other| format!("That shortcut is assigned to {}.", other.title)));
        }
        let next = self.revision.checked_add(1).ok_or("Shortcut revision limit reached.")?;
        if let Some(other) = collision {
            self.overrides.insert(other.id.clone(), None);
        }
        if binding.as_deref() == Some(command.binding.as_str()) {
            self.overrides.remove(&id);
        } else {
            self.overrides.insert(id, binding);
        }
        self.revision = next;
        Ok(())
    }
}

impl Core {
    pub fn update_shortcut(&self, revision: u32, edit: ShortcutEdit) -> Result<ShortcutState> {
        let mut store = self.store()?;
        let transaction = store.db.transaction_with_behavior(TransactionBehavior::Immediate).map_err(database_error)?;
        let value: Option<String> = transaction.query_row(
            "SELECT value FROM desktop_preferences WHERE key=?", [KEY], |row| row.get(0),
        ).optional().map_err(database_error)?;
        let mut state = match value {
            Some(value) => serde_json::from_str(&value).map_err(|_| "Saved shortcuts could not be read.")?,
            None => ShortcutState::default(),
        };
        state.apply(revision, edit)?;
        let encoded = serde_json::to_string(&state).map_err(|_| "Could not save shortcuts.")?;
        transaction.execute("INSERT INTO desktop_preferences VALUES (?,?) ON CONFLICT(key) DO UPDATE SET value=excluded.value",
            params![KEY, encoded]).map_err(database_error)?;
        transaction.commit().map_err(database_error)?;
        Ok(state)
    }
}
