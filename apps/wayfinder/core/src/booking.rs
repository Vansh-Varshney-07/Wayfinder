// Controlled local booking fixture. This module has no network or credential access.
use super::*;
use sha2::{Digest, Sha256};
const SITE: &str = "Reading room · local test site";
const ACCOUNT: &str = "Demo reader";
const SLOT: &str = "Practice room · Tuesday 10 AM · no charge";

fn slot(revision: i64) -> &'static str {
    if revision % 2 == 0 {
        SLOT
    } else {
        "Practice room · Wednesday 2 PM · no charge"
    }
}

fn intent(w: &str, id: &str, revision: i64) -> String {
    let mut payload = format!("reserve-v1|{w}|{id}|{SITE}|{ACCOUNT}|{}", slot(revision));
    if revision > 0 {
        payload.push_str(&format!("|{revision}"));
    }
    format!("{:x}", Sha256::digest(payload))
}

impl Core {
    pub fn booking(&self, w: &str, action: &str, expected: &str) -> Result<Value> {
        let mut store = self.store()?;
        selected_workspace(&store, w)?;
        let tx = store.db.transaction().map_err(database_error)?;
        let current = tx
            .query_row(
                "SELECT task,phase FROM booking_trial_v1 WHERE workspace=?",
                [w],
                |r| Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?)),
            )
            .optional()
            .map_err(database_error)?;
        let (mut id, mut phase) = current.unwrap_or_default();
        let mut revision = tx
            .query_row(
                "SELECT revision FROM booking_choice_v1 WHERE workspace=? AND task=?",
                params![w, id],
                |r| r.get::<_, i64>(0),
            )
            .optional()
            .map_err(database_error)?
            .unwrap_or(0);
        let mut hash = intent(w, &id, revision);
        if matches!(action, "approve" | "decline" | "identify" | "change_slot") {
            approvals::require_review(&tx, w, &id, &hash, expected)?;
        } else if action != "status" && expected != hash {
            return Err("This review is out of date. Refresh before continuing.".into());
        }
        let step = match (phase.as_str(), action) {
            (_, "status") => None,
            ("" | "complete" | "declined", "start") => {
                id = tx
                    .query_row("SELECT lower(hex(randomblob(16)))", [], |r| r.get(0))
                    .map_err(database_error)?;
                revision = 0;
                hash = intent(w, &id, revision);
                tx.execute("INSERT INTO task(workspace_id,id,title,state,persistence_class,created_at_ms) VALUES (?,?,'Reading room test','needs_attention','durable',?)",params![w,id,now()]).map_err(database_error)?;
                tx.execute("INSERT INTO booking_trial_v1 VALUES (?,?,'handoff') ON CONFLICT(workspace) DO UPDATE SET task=excluded.task,phase='handoff'",params![w,id]).map_err(database_error)?;
                Some((
                    "handoff",
                    "needs_attention",
                    "Choose the test account in Browser Sessions",
                ))
            }
            ("handoff", "identify") => Some((
                "review",
                "needs_attention",
                "Review the local reservation in Browser Sessions",
            )),
            ("review" | "handoff", "decline") => {
                Some(("declined", "cancelled", "Declined without submitting"))
            }
            ("review", "change_slot") => {
                revision += 1;
                tx.execute("INSERT INTO booking_choice_v1 VALUES (?,?,?) ON CONFLICT(workspace,task) DO UPDATE SET revision=excluded.revision",
                    params![w,id,revision]).map_err(database_error)?;
                hash = intent(w, &id, revision);
                Some((
                    "review",
                    "needs_attention",
                    "Time changed. Review the updated reservation.",
                ))
            }
            ("review", "approve") => {
                // The fixture accepts a single immutable action per task. Recovery reads
                // this receipt without invoking the action again.
                tx.execute(
                    "INSERT INTO booking_receipt_v1 VALUES (?,?,?,?)",
                    params![w, id, hash, now()],
                )
                .map_err(database_error)?;
                Some((
                    "unknown",
                    "needs_attention",
                    "Needs reconciliation in Browser Sessions",
                ))
            }
            ("unknown", "verify") => {
                tx.query_row("SELECT 1 FROM booking_receipt_v1 WHERE workspace=? AND task=? AND fingerprint=?",params![w,id,hash],|_|Ok(())).map_err(|_|"No matching receipt. Do not resubmit.")?;
                Some(("complete", "completed", "Verified local test receipt"))
            }
            _ => return Err("That step is unavailable. Refresh the test session.".into()),
        };
        if let Some((next, state, stage)) = step {
            let time = now();
            tx.execute(
                "UPDATE booking_trial_v1 SET phase=? WHERE workspace=? AND task=?",
                params![next, w, id],
            )
            .map_err(database_error)?;
            tx.execute("UPDATE task SET state=?,stage=?,revision=revision+1,finished_at_ms=CASE WHEN ?='needs_attention' THEN NULL ELSE max(created_at_ms,?) END WHERE workspace_id=? AND id=?",params![state,stage,state,time,w,id]).map_err(database_error)?;
            let summary = if next == "complete" {
                format!("{stage} · {id}")
            } else {
                stage.into()
            };
            tx.execute("INSERT INTO activity_event(workspace_id,id,task_id,kind,redacted_summary,recorded_at_ms) VALUES (?,lower(hex(randomblob(16))),?,'browser_trial',?,?)",params![w,id,summary,time]).map_err(database_error)?;
            phase = next.into();
        }
        let name: String = tx
            .query_row("SELECT name FROM workspace WHERE id=?", [w], |r| r.get(0))
            .map_err(database_error)?;
        tx.commit().map_err(database_error)?;
        Ok(
            json!({"workspace":name,"phase":phase,"task":id,"fingerprint":hash,"site":SITE,"account":ACCOUNT,"slot":slot(revision),"alternate":slot(revision+1)}),
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn interruption_after_acceptance_requires_reconciliation() {
        let root = std::env::temp_dir().join(format!("wf-trial-{}-{}", std::process::id(), now()));
        let app = Core::open(&root).unwrap();
        let w = app.create_workspace("Practice".into()).unwrap();
        let initial = app.booking(&w, "status", "").unwrap();
        let trial = app
            .booking(&w, "start", initial["fingerprint"].as_str().unwrap())
            .unwrap();
        let hash = trial["fingerprint"].as_str().unwrap();
        assert!(app.booking(&w, "approve", hash).is_err());
        app.booking(&w, "identify", hash).unwrap();
        let changed = app.booking(&w, "change_slot", hash).unwrap();
        assert_ne!(trial["slot"], changed["slot"]);
        assert!(app.booking(&w, "approve", hash).is_err());
        let hash = changed["fingerprint"].as_str().unwrap();
        assert!(app.booking(&w, "approve", "changed").is_err());
        let task = trial["task"].as_str().unwrap();
        let set_state = |state: &str| {
            app.store()
                .unwrap()
                .db
                .execute(
                    "UPDATE task SET state=? WHERE workspace_id=? AND id=?",
                    params![state, w, task],
                )
                .unwrap();
        };
        set_state("cancelled");
        assert!(app.booking(&w, "approve", hash).is_err());
        assert!(app.booking(&w, "decline", hash).is_err());
        set_state("needs_attention");
        let other = app.create_workspace("Other".into()).unwrap();
        assert!(app.booking(&w, "approve", hash).is_err());
        assert!(app.booking(&other, "approve", hash).is_err());
        app.activate_workspace(w.clone()).unwrap();
        app.booking(&w, "approve", hash).unwrap();
        drop(app);
        let app = Core::open(&root).unwrap();
        assert_eq!(app.booking(&w, "status", "").unwrap()["phase"], "unknown");
        assert!(app.booking(&w, "approve", hash).is_err());
        assert_eq!(
            app.booking(&w, "verify", hash).unwrap()["phase"],
            "complete"
        );
        let next = app.booking(&w, "start", hash).unwrap();
        assert!(app.booking(&w, "identify", hash).is_err());
        app.booking(&w, "decline", next["fingerprint"].as_str().unwrap())
            .unwrap();
        assert_eq!(
            app.store()
                .unwrap()
                .db
                .query_row("SELECT count(*) FROM booking_receipt_v1", [], |r| r
                    .get::<_, i64>(0))
                .unwrap(),
            1
        );
        assert_eq!(
            app.snapshot().unwrap()["tasks"].as_array().unwrap().len(),
            2
        );
    }
}
