use rusqlite::{Connection, params};

/// Called inside the action transaction after reconstructing the current intent.
pub(crate) fn require_review(
    db: &Connection,
    workspace: &str,
    task: &str,
    current: &str,
    presented: &str,
) -> Result<(), &'static str> {
    if current.is_empty() || current != presented {
        return Err("This review is out of date. Refresh before continuing.");
    }
    let pending: bool = db
        .query_row(
            "SELECT EXISTS(SELECT 1 FROM task
         WHERE workspace_id=? AND id=? AND state='needs_attention')",
            params![workspace, task],
            |row| row.get(0),
        )
        .map_err(|_| "Could not verify the pending review.")?;
    if !pending {
        return Err("This task is no longer waiting for review.");
    }
    Ok(())
}
