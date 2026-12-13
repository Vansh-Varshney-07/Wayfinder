use super::*;

pub(super) const HOSTED: &[&str] = &["openai", "anthropic", "google", "zai", "custom"];

pub(super) fn validate_list(value: &Value) -> bool {
    let Some(list) = value.as_array() else {
        return false;
    };
    list.len() <= HOSTED.len()
        && list.iter().enumerate().all(|(i, item)| {
            item.as_str().is_some_and(|name| HOSTED.contains(&name)) && !list[..i].contains(item)
        })
}

pub(super) fn authorize(store: &Store, request: &ChatRequest) -> Result<bool> {
    let workspace = &request.workspace;
    selected_workspace(store, workspace)?;
    match request.provider.as_str() {
        "ollama" => Ok(false),
        "nvidia" | "llama" => {
            if !workspace_flag(&store.db, workspace, "nvidiaAllowed", false)? {
                return Err("Approve NVIDIA for this workspace in Settings → Providers.".into());
            }
            Ok(true)
        }
        provider if HOSTED.contains(&provider) => {
            let enabled: bool = store
                .db
                .query_row(
                    "SELECT EXISTS(SELECT 1 FROM desktop_preferences p, json_each(p.value) entry
                    WHERE p.key=? AND entry.value=?)",
                    params![format!("hostedProviders:{workspace}"), provider],
                    |r| r.get(0),
                )
                .map_err(database_error)?;
            if !enabled {
                return Err(
                    "This provider is blocked in Security for the selected workspace.".into(),
                );
            }
            if !request.allow_remote {
                return Err("Review the model and destination before sending.".into());
            }
            Ok(true)
        }
        _ => Err("Unknown model provider.".into()),
    }
}

pub(super) fn update(store: &mut Store, workspace: &str, kind: &str, value: &Value) -> Result<()> {
    selected_workspace(store, workspace)?;
    let key = format!("{kind}:{workspace}");
    let tx = store.db.transaction().map_err(database_error)?;
    let previous: Option<String> = tx
        .query_row(
            "SELECT value FROM desktop_preferences WHERE key=?",
            [&key],
            |row| row.get(0),
        )
        .optional()
        .map_err(database_error)?;
    let encoded = value.to_string();
    if previous.as_deref() == Some(&encoded) {
        return Ok(());
    }
    let summary = match kind {
        "hostedProviders" if validate_list(value) => {
            let labels = PROVIDERS
                .iter()
                .filter(|(id, _, _)| value.as_array().unwrap().iter().any(|item| item == id))
                .map(|(_, name, _)| *name)
                .collect::<Vec<_>>();
            if labels.is_empty() {
                "Blocked all additional hosted providers".to_string()
            } else {
                format!(
                    "Allowed hosted providers alongside the separate NVIDIA setting: {}",
                    labels.join(", ")
                )
            }
        }
        "nvidiaAllowed" | "automaticMemory" | "reviewPlans" | "publicPages" | "localSchedules" => {
            let label = match kind {
                "nvidiaAllowed" => "NVIDIA access",
                "automaticMemory" => "Iron Web memory",
                "publicPages" => "Public page reads",
                "localSchedules" => "Scheduled local runs",
                _ => "Chat review",
            };
            format!(
                "{label} {}",
                if value.as_bool().ok_or("Expected a switch.")? {
                    "enabled"
                } else {
                    "disabled"
                }
            )
        }
        _ => return Err("Invalid workspace policy.".into()),
    };
    if kind == "localSchedules" && value == &json!(false) {
        tx.execute("UPDATE task SET revision=revision+1 WHERE workspace_id=?1 AND id IN (SELECT task FROM scheduled_local_v1 WHERE workspace=?1)",[workspace]).map_err(database_error)?;
        tx.execute(
            "DELETE FROM scheduled_local_v1 WHERE workspace=?",
            [workspace],
        )
        .map_err(database_error)?;
    }
    tx.execute("INSERT INTO desktop_preferences VALUES (?,?) ON CONFLICT(key) DO UPDATE SET value=excluded.value",params![key,encoded]).map_err(database_error)?;
    tx.execute(
        "INSERT INTO activity_event(workspace_id,id,kind,redacted_summary,recorded_at_ms)
        VALUES (?,lower(hex(randomblob(16))),'permission_changed',?,?)",
        params![workspace, summary, now()],
    )
    .map_err(database_error)?;
    tx.commit().map_err(database_error)
}

pub(super) fn scheduled(flow: &Value) -> Result<()> {
    if flow["route"]["provider"] != "ollama"
        || !flow["steps"].as_array().is_some_and(|steps| {
            !steps.is_empty()
                && steps
                    .iter()
                    .all(|s| s.as_str().is_some_and(|v| !v.trim_start().starts_with('/')))
        })
    {
        return Err(
            "Only local Ollama instructions without slash commands can run on a schedule.".into(),
        );
    }
    Ok(())
}

pub(super) fn require(db: &rusqlite::Connection, workspace: &str, kind: &str) -> Result<()> {
    if !workspace_flag(db, workspace, kind, false)? {
        return Err("Enable this action in Security for this workspace first.".into());
    }
    Ok(())
}
