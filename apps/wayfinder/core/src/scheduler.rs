use super::*;

pub(super) fn evaluate(db: &mut rusqlite::Connection, time: i64) -> Result<Option<i64>> {
    let tx = db.transaction().map_err(database_error)?;
    let due = {
        let mut query = tx
            .prepare(
                "SELECT workspace,task FROM workflow_review_v1 WHERE due<=? ORDER BY due LIMIT 64",
            )
            .map_err(database_error)?;
        let rows = query
            .query_map([time], |row| {
                Ok((row.get::<_, String>(0)?, row.get::<_, String>(1)?))
            })
            .map_err(database_error)?;
        rows.collect::<rusqlite::Result<Vec<_>>>()
            .map_err(database_error)?
    };
    for (workspace, task) in due {
        workflow::transition(
            &tx,
            &workspace,
            &task,
            "needs_attention",
            "Scheduled review is due. Approve before running.",
        )?;
        tx.execute(
            "DELETE FROM workflow_review_v1 WHERE workspace=? AND task=?",
            params![workspace, task],
        )
        .map_err(database_error)?;
    }
    let next = tx
        .query_row("SELECT min(due) FROM workflow_review_v1", [], |row| {
            row.get(0)
        })
        .map_err(database_error)?;
    tx.commit().map_err(database_error)?;
    Ok(next)
}

impl Core {
    pub fn start_scheduler(self: &Arc<Self>) {
        let core = Arc::downgrade(self);
        std::thread::spawn(move || {
            let Some(app) = core.upgrade() else { return };
            if app.scheduler.set(std::thread::current()).is_err() {
                return;
            }
            drop(app);
            while let Some(app) = core.upgrade() {
                let delay = app
                    .store()
                    .and_then(|mut store| evaluate(&mut store.db, now()))
                    .map(|due| due.map_or(60_000, |time| (time - now()).clamp(50, 60_000)))
                    .unwrap_or_else(|_| {
                        eprintln!("Could not evaluate scheduled reviews.");
                        10_000
                    });
                drop(app);
                std::thread::park_timeout(std::time::Duration::from_millis(delay as u64));
            }
        });
    }
}
