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
        VALUES (?,lower(hex(randomblob(16))),?,?||'_'||?,?,?)",
        params![
            w,
            id,
            if id.starts_with("plan-") {
                "plan"
            } else {
                "reply"
            },
            state,
            stage,
            now()
        ],
    )?;
    Ok(())
}

pub fn begin(
    db: &rusqlite::Transaction<'_>,
    w: &str,
    chat: &str,
    plan: bool,
) -> rusqlite::Result<String> {
    let (prefix, title, stage) = if plan {
        ("plan-", "Draft a plan", "Preparing a proposed plan")
    } else {
        ("reply-", "Chat response", "Preparing a reply")
    };
    let id:String=db.query_row("INSERT INTO task(workspace_id,id,conversation_id,title,state,stage,persistence_class,created_at_ms)
        VALUES (?,?||lower(hex(randomblob(16))),?,?,'running',?,'durable',?) RETURNING id",
        params![w,prefix,chat,title,stage,now()],|r|r.get(0))?;
    record(db, w, &id, "running", stage)?;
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
        WHERE workspace_id=? AND id=? AND state='running' AND (id GLOB 'plan-*' OR id GLOB 'reply-*')",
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
            "SELECT workspace_id,id FROM task WHERE state='running' AND (id GLOB 'plan-*' OR id GLOB 'reply-*')",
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
    fn activity_stop_only_targets_the_live_response() {
        let root = std::env::temp_dir().join(format!("wf-stop-{}-{}", std::process::id(), now()));
        let app = Core::open(&root).unwrap();
        let w = app.create_workspace("Work".into()).unwrap();
        let chat = app.create_chat(&w, None).unwrap();
        let job = Arc::new(ChatJob::default());
        let (old, live) = {
            let mut store = app.store().unwrap();
            let tx = store.db.transaction().unwrap();
            let old = begin(&tx, &w, &chat, true).unwrap();
            let live = begin(&tx, &w, &chat, false).unwrap();
            tx.commit().unwrap();
            (old, live)
        };
        job.task.set(live.clone()).unwrap();
        app.jobs
            .lock()
            .unwrap()
            .insert(format!("{w}:{chat}"), job.clone());
        assert!(app.stop_task("other", &live).is_err());
        assert!(app.stop_task(&w, &old).is_err());
        assert!(!job.cancelled.load(Ordering::Relaxed));
        app.stop_task(&w, &live).unwrap();
        assert!(job.cancelled.load(Ordering::Relaxed));
    }

    #[test]
    fn startup_closes_interrupted_replies_and_plans_once() {
        let root = std::env::temp_dir().join(format!("wf-plans-{}-{}", std::process::id(), now()));
        let app = Core::open(&root).unwrap();
        let w = app.create_workspace("Work".into()).unwrap();
        let chat = app.create_chat(&w, None).unwrap();
        let (first, second, reply, stopped) = {
            let mut store = app.store().unwrap();
            let tx = store.db.transaction().unwrap();
            let first = begin(&tx, &w, &chat, true).unwrap();
            let second = begin(&tx, &w, &chat, true).unwrap();
            finish(&tx, &w, &second, "completed", "Fixture complete").unwrap();
            assert!(finish(&tx, &w, &second, "failed", "Stale").is_err());
            let reply = begin(&tx, &w, &chat, false).unwrap();
            let stopped = begin(&tx, &w, &chat, false).unwrap();
            assert!(finish(&tx, "other", &reply, "completed", "Wrong workspace").is_err());
            finish(&tx, &w, &stopped, "cancelled", "Stopped").unwrap();
            assert!(finish(&tx, &w, &stopped, "completed", "Late reply").is_err());
            tx.commit().unwrap();
            (first, second, reply, stopped)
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
            for (id, state) in [(&reply, "failed"), (&stopped, "cancelled")] {
                assert!(
                    rows.iter()
                        .any(|row| row["id"] == *id && row["state"] == state)
                );
                assert_eq!(app.task_history(&w, id).unwrap().len(), 2);
            }
            assert_eq!(app.task_history(&w, &first).unwrap().len(), 2);
        }
    }
}
