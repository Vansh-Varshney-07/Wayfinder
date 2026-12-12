// A plan is a proposed document in chat. Completion never authorizes a tool.
use super::*;

fn record(
    db: &rusqlite::Connection,
    w: &str,
    id: &str,
    state: &str,
    stage: &str,
) -> rusqlite::Result<()> {
    db.execute(
        "INSERT INTO activity_event(workspace_id,id,task_id,kind,redacted_summary,recorded_at_ms)
        VALUES (?,lower(hex(randomblob(16))),?,'plan_'||?,?,?)",
        params![w, id, state, stage, now()],
    )?;
    Ok(())
}

pub fn begin(db: &rusqlite::Transaction<'_>, w: &str, chat: &str) -> rusqlite::Result<String> {
    let id:String=db.query_row("INSERT INTO task(workspace_id,id,conversation_id,title,state,stage,persistence_class,created_at_ms)
        VALUES (?,'plan-'||lower(hex(randomblob(16))),?,'Draft a plan','running','Preparing a proposed plan','durable',?) RETURNING id",
        params![w,chat,now()],|r|r.get(0))?;
    record(db, w, &id, "running", "Preparing a proposed plan")?;
    Ok(id)
}

pub fn finish(
    db: &rusqlite::Transaction<'_>,
    w: &str,
    id: &str,
    state: &str,
    stage: &str,
) -> rusqlite::Result<()> {
    let changed = db.execute(
        "UPDATE task SET state=?,stage=?,revision=revision+1,finished_at_ms=max(created_at_ms,?)
        WHERE workspace_id=? AND id=? AND state='running' AND id GLOB 'plan-*'",
        params![state, stage, now(), w, id],
    )?;
    if changed != 1 {
        return Err(rusqlite::Error::QueryReturnedNoRows);
    }
    record(db, w, id, state, stage)
}

pub fn recover(db: &mut rusqlite::Connection) -> rusqlite::Result<()> {
    let tx = db.transaction()?;
    let interrupted = {
        let mut q = tx.prepare(
            "SELECT workspace_id,id FROM task WHERE state='running' AND id GLOB 'plan-*'",
        )?;
        q.query_map([], |r| Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?)))?
            .collect::<rusqlite::Result<Vec<_>>>()?
    };
    for (w, id) in interrupted {
        finish(
            &tx,
            &w,
            &id,
            "failed",
            "Interrupted before a reply was saved. Check the linked chat. No automatic retry.",
        )?;
    }
    tx.commit()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn startup_closes_interrupted_plans_once_and_preserves_completed_plans() {
        let root = std::env::temp_dir().join(format!("wf-plans-{}-{}", std::process::id(), now()));
        let app = Core::open(&root).unwrap();
        let w = app.create_workspace("Work".into()).unwrap();
        let chat = app.create_chat(&w, None).unwrap();
        let (first, second) = {
            let mut store = app.store().unwrap();
            let tx = store.db.transaction().unwrap();
            let first = begin(&tx, &w, &chat).unwrap();
            let second = begin(&tx, &w, &chat).unwrap();
            finish(&tx, &w, &second, "completed", "Fixture complete").unwrap();
            assert!(finish(&tx, &w, &second, "failed", "Stale").is_err());
            tx.commit().unwrap();
            (first, second)
        };
        drop(app);
        for _ in 0..2 {
            let app = Core::open(&root).unwrap();
            let snapshot = app.snapshot().unwrap();
            let rows = snapshot["tasks"].as_array().unwrap();
            assert!(
                rows.iter().any(|r| r["id"] == first
                    && r["state"] == "failed"
                    && r["conversation"] == chat)
            );
            assert!(
                rows.iter()
                    .any(|r| r["id"] == second && r["state"] == "completed")
            );
            assert_eq!(app.task_history(&w, &first).unwrap().len(), 2);
        }
    }
}
