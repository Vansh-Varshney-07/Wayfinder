use super::*;

pub(super) fn evaluate(
    db: &mut rusqlite::Connection,
    time: i64,
) -> Result<(Option<i64>, Vec<WorkflowAction>)> {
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
    let mut runs = Vec::new();
    for (workspace, task) in due {
        let flow = workflow::read(&tx, &workspace, &task)?;
        let revision = flow["revision"].as_i64().ok_or("Missing revision.")?;
        if let (Some(period), Some(due)) = (flow["period"].as_i64(), flow["due"].as_i64()) {
            // Collapse missed intervals into one reminder, anchored to the original due time.
            let next = time.checked_add(period - (time - due) % period).ok_or("Reminder date overflow.")?;
            workflow::transition(&tx, &workspace, &task, "needs_attention",
                "Recurring review is due. Approve before running.")?;
            tx.execute("UPDATE workflow_review_v1 SET due=? WHERE workspace=? AND task=?",
                params![next,workspace,task]).map_err(database_error)?;
            continue;
        }
        let approved = tx
            .execute(
                "DELETE FROM scheduled_local_v1 WHERE workspace=? AND task=? AND revision=?",
                params![workspace, task, revision],
            )
            .map_err(database_error)?
            == 1;
        if approved && flow["state"] == "queued" && provider_policy::scheduled(&flow).is_ok() {
            runs.push(WorkflowAction {
                scheduled: true,
                workspace: workspace.clone(),
                task: task.clone(),
                revision: revision + 1,
                action: "run".into(),
                steps: vec![],
                due: None,
                allow_remote: false,
            });
        }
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
    Ok((next, runs))
}

impl Core {
    pub fn run_due_once(&self) -> Result<usize> {
        let (_, runs) = evaluate(&mut self.store()?.db, now())?;
        // Evaluation has already committed all claims. Continue with independent
        // runs on failure, but never acknowledge a partial batch as successful.
        let mut completed = 0;
        let mut failed = false;
        for run in runs {
            if self.control_workflow(run).is_err() {
                failed = true;
            } else {
                completed += 1;
            }
        }
        if failed {
            return Err("One or more scheduled workflows require review.".into());
        }
        Ok(completed)
    }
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
                    .map(|(due, runs)| {
                        for run in runs {
                            let Ok(work) = app
                                .clone()
                                .prepare_worker(move |core| core.control_workflow(run))
                            else {
                                eprintln!("No capacity for scheduled workflow. Review Activity.");
                                continue;
                            };
                            let started = std::thread::Builder::new()
                                .name("scheduled-local".into())
                                .spawn(move || {
                                    if work().is_err() {
                                        eprintln!("Scheduled workflow requires review.");
                                    }
                                });
                            if started.is_err() {
                                eprintln!("Scheduled workflow could not start. Review Activity.");
                            }
                        }
                        due.map_or(60_000, |time| (time - now()).clamp(50, 60_000))
                    })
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
