use std::path::Path;

use iron_web::{retrieval, storage};

const COMMANDS: [&str; 3] = ["/remember", "/recall", "/forget"];

pub fn handles(prompt: &str) -> bool {
    prompt
        .split_whitespace()
        .next()
        .is_some_and(|command| COMMANDS.contains(&command))
}

pub fn run(workspace: &str, prompt: &str) -> Result<String, String> {
    let root = crate::workspace_store::app_path()
        .map_err(|_| "No local application data directory is available.".to_owned())?;
    run_at(&root, workspace, prompt).map_err(|_| {
        "Iron Web memory is unavailable. Check access to Wayfinder's local data.".into()
    })
}

pub fn context(workspace: &str, query: &str) -> Result<String, String> {
    run(workspace, &format!("/recall {query}"))
}

pub(crate) fn run_at(
    root: &Path,
    workspace: &str,
    prompt: &str,
) -> Result<String, Box<dyn std::error::Error>> {
    let (command, argument) = prompt
        .split_once(char::is_whitespace)
        .unwrap_or((prompt, ""));
    let argument = argument.trim();
    if argument.is_empty() || argument.chars().count() > 2_000 {
        return Ok("Enter up to 2,000 characters after /remember, /recall, or /forget.".into());
    }
    if workspace.len() != 32 || !workspace.bytes().all(|byte| byte.is_ascii_hexdigit()) {
        return Err("Invalid workspace identity".into());
    }
    let directory = root.join("memory");
    let path = directory.join(format!("{workspace}.sqlite3"));
    if command != "/remember" && !path.try_exists()? {
        return Ok("This workspace has no saved memory.".into());
    }
    std::fs::create_dir_all(directory)?;
    let mut db = storage::open(&path)?;
    db.pragma_update(None, "secure_delete", true)?;
    match command {
        "/remember" => {
            let id = storage::save_note(&mut db, workspace, argument)?;
            Ok(format!("Saved locally to Iron Web as memory #{id}."))
        }
        "/recall" => {
            let hits = retrieval::search_notes(&db, workspace, argument)?;
            if hits.is_empty() {
                return Ok("No matching memory in this workspace.".into());
            }
            Ok(hits
                .into_iter()
                .map(|hit| format!("#{} · {}", hit.id, hit.text))
                .collect::<Vec<_>>()
                .join("\n"))
        }
        "/forget" => {
            let Ok(id) = argument.trim_start_matches('#').parse::<i64>() else {
                return Ok("Enter a memory ID, for example /forget 1.".into());
            };
            if storage::forget_note(&db, workspace, id)? {
                Ok(format!("Removed memory #{id} from this workspace."))
            } else {
                Ok("That memory ID was not found in this workspace.".into())
            }
        }
        _ => Err("Unknown memory command".into()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn notes_survive_reopen_and_are_scoped_and_removable() {
        let root = std::env::temp_dir().join(format!(
            "wayfinder-memory-{}-{:?}",
            std::process::id(),
            std::thread::current().id()
        ));
        let one = "a".repeat(32);
        let two = "b".repeat(32);
        assert!(
            run_at(&root, &one, "/remember Release codename Quartz")
                .unwrap()
                .contains("#1")
        );
        assert!(
            run_at(&root, &two, "/remember Release codename Birch")
                .unwrap()
                .contains("#1")
        );
        assert!(
            run_at(&root, &one, "/recall Quartz")
                .unwrap()
                .contains("Quartz")
        );
        assert!(
            !run_at(&root, &two, "/recall Quartz")
                .unwrap()
                .contains("Quartz")
        );
        assert!(
            run_at(&root, &one, "/forget #1")
                .unwrap()
                .contains("Removed")
        );
        assert!(
            run_at(&root, &one, "/recall Quartz")
                .unwrap()
                .contains("No matching")
        );
        assert!(
            run_at(&root, &two, "/recall Birch")
                .unwrap()
                .contains("Birch")
        );
        std::fs::remove_dir_all(root).unwrap();
    }
}
