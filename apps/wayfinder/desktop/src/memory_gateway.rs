use std::path::Path;

use iron_web::{retrieval, storage};
use serde::Serialize;

const COMMANDS: [&str; 3] = ["/remember", "/recall", "/forget"];
#[allow(
    dead_code,
    reason = "Retained for the legacy desktop checkpoint and its tests"
)]
const MODEL_MEMORY_BUDGET: usize = 8_000;

#[derive(Serialize)]
#[allow(
    dead_code,
    reason = "Retained for the legacy desktop checkpoint and its tests"
)]
pub(crate) struct MemoryExcerpt {
    id: i64,
    text: String,
}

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

#[allow(
    dead_code,
    reason = "Retained for the legacy desktop checkpoint and its tests"
)]
pub(crate) fn question(prompt: &str) -> Option<&str> {
    let (command, question) = prompt
        .split_once(char::is_whitespace)
        .unwrap_or((prompt, ""));
    (command == "/ask-memory").then_some(question.trim())
}

fn note_path(
    root: &Path,
    workspace: &str,
) -> Result<std::path::PathBuf, Box<dyn std::error::Error>> {
    if workspace.len() != 32 || !workspace.bytes().all(|byte| byte.is_ascii_hexdigit()) {
        return Err("Invalid workspace identity".into());
    }
    Ok(root.join("memory").join(format!("{workspace}.sqlite3")))
}

#[allow(
    dead_code,
    reason = "Retained for the legacy desktop checkpoint and its tests"
)]
pub(crate) fn model_context_at(
    root: &Path,
    workspace: &str,
    query: &str,
) -> Result<Vec<MemoryExcerpt>, Box<dyn std::error::Error>> {
    let path = note_path(root, workspace)?;
    if !path.try_exists()? {
        return Ok(Vec::new());
    }
    let db = storage::open(&path)?;
    let mut remaining = MODEL_MEMORY_BUDGET;
    Ok(retrieval::search_notes(&db, workspace, query)?
        .into_iter()
        .filter_map(|hit| {
            if hit.text.contains('\0') || hit.text.len() > remaining {
                return None;
            }
            remaining -= hit.text.len();
            Some(MemoryExcerpt {
                id: hit.id,
                text: hit.text,
            })
        })
        .collect())
}

#[allow(
    dead_code,
    reason = "Retained for the legacy desktop checkpoint and its tests"
)]
pub(crate) fn automatic_context(
    root: &Path,
    workspace: &str,
    prompt: &str,
) -> Result<Vec<MemoryExcerpt>, Box<dyn std::error::Error>> {
    let query = prompt
        .split(|ch: char| !ch.is_alphanumeric())
        .map(str::to_lowercase)
        .filter(|term| {
            term.len() >= 3
                && !matches!(
                    term.as_str(),
                    "the"
                        | "what"
                        | "which"
                        | "that"
                        | "this"
                        | "please"
                        | "tell"
                        | "about"
                        | "can"
                        | "could"
                        | "would"
                        | "should"
                        | "our"
                        | "your"
                        | "from"
                        | "and"
                        | "for"
                        | "with"
                        | "was"
                        | "were"
                        | "are"
                        | "how"
                        | "did"
                        | "said"
                        | "earlier"
                )
        })
        .take(24)
        .collect::<Vec<_>>()
        .join(" ");
    if query.is_empty() {
        return Ok(Vec::new());
    }
    model_context_at(root, workspace, &query)
}

#[allow(
    dead_code,
    reason = "Retained for the legacy desktop checkpoint and its tests"
)]
fn is_chat_fact(text: &str) -> bool {
    if text.len() > 1_200
        || text.starts_with('/')
        || text.contains(['?', '\n', '\r', '\0', '`'])
        || text.split_whitespace().count() < 3
    {
        return false;
    }
    let lower = text.to_lowercase();
    let first = lower
        .split(|ch: char| !ch.is_alphanumeric())
        .find(|word| !word.is_empty());
    if matches!(
        first,
        Some(
            "what"
                | "which"
                | "who"
                | "where"
                | "when"
                | "why"
                | "how"
                | "please"
                | "tell"
                | "ask"
                | "write"
                | "make"
                | "create"
                | "do"
                | "does"
                | "did"
                | "can"
                | "could"
                | "would"
                | "reply"
                | "repeat"
                | "respond"
                | "show"
                | "list"
                | "summarize"
                | "explain"
        )
    ) || lower.contains("://")
        || lower.contains("nvapi-")
        || lower
            .split_whitespace()
            .map(|word| word.trim_start_matches(|ch: char| !ch.is_alphanumeric()))
            .any(|word| word.len() > 16 && word.starts_with("sk-"))
        || lower.split(|ch: char| !ch.is_alphanumeric()).any(|word| {
            matches!(
                word,
                "password" | "credential" | "credentials" | "token" | "secret" | "apikey"
            )
        })
        || lower.contains("api key")
    {
        return false;
    }
    [
        " is ",
        " are ",
        " use ",
        " uses ",
        " prefer ",
        " prefers ",
        " has ",
        " have ",
        ": ",
    ]
    .iter()
    .any(|predicate| lower.contains(predicate))
}

#[allow(
    dead_code,
    reason = "Retained for the legacy desktop checkpoint and its tests"
)]
pub(crate) fn record_chat_fact(
    root: &Path,
    workspace: &str,
    chat: &str,
    sequence: i64,
    text: &str,
) -> Result<(), Box<dyn std::error::Error>> {
    if !is_chat_fact(text) {
        return Ok(());
    }
    let path = note_path(root, workspace)?;
    std::fs::create_dir_all(root.join("memory"))?;
    let mut db = storage::open(&path)?;
    db.pragma_update(None, "secure_delete", true)?;
    let event = format!("chat:{chat}:{sequence}");
    storage::save_note_with_event(&mut db, workspace, text, Some(&event))?;
    Ok(())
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
    let path = note_path(root, workspace)?;
    if command != "/remember" && !path.try_exists()? {
        return Ok("This workspace has no saved memory.".into());
    }
    std::fs::create_dir_all(root.join("memory"))?;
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
    fn normal_chat_facts_keep_provenance_and_recall_ignores_questions_and_credentials() {
        let home = std::env::temp_dir().join(format!(
            "wayfinder-auto-memory-{}-{:?}",
            std::process::id(),
            std::thread::current().id()
        ));
        let workspace = "a".repeat(32);
        let other = "b".repeat(32);
        let fact = "The product launch codename is Blue Kite.";
        record_chat_fact(&home, &workspace, "chat-a", 1, fact).unwrap();
        record_chat_fact(&home, &workspace, "chat-a", 1, fact).unwrap();
        record_chat_fact(
            &home,
            &workspace,
            "chat-a",
            3,
            "What is the launch codename?",
        )
        .unwrap();
        record_chat_fact(
            &home,
            &workspace,
            "chat-a",
            5,
            "The product password is synthetic-private.",
        )
        .unwrap();
        let notes =
            automatic_context(&home, &workspace, "What is our product launch codename?").unwrap();
        assert_eq!(notes.len(), 1);
        assert_eq!(notes[0].text, fact);
        assert!(
            automatic_context(&home, &other, "What is our launch codename?")
                .unwrap()
                .is_empty()
        );
        let db = storage::open(&note_path(&home, &workspace).unwrap()).unwrap();
        assert_eq!(
            storage::event_source(&db, &workspace, "chat:chat-a:1", "episode", fact).unwrap(),
            Some(notes[0].id)
        );
        drop(db);
        std::fs::remove_dir_all(home).unwrap();
    }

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
        let excerpts = model_context_at(&root, &one, "Quartz").unwrap();
        assert_eq!(excerpts.len(), 1);
        assert_eq!(excerpts[0].id, 1);
        assert!(excerpts[0].text.contains("Quartz"));
        assert!(model_context_at(&root, &two, "Quartz").unwrap().is_empty());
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
        assert!(model_context_at(&root, &one, "Quartz").unwrap().is_empty());
        assert!(
            run_at(&root, &two, "/recall Birch")
                .unwrap()
                .contains("Birch")
        );
        std::fs::remove_dir_all(root).unwrap();
    }
}
