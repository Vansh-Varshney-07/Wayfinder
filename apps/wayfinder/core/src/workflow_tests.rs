use super::*;
use std::sync::atomic::AtomicUsize;
use std::time::Duration;

static NEXT: AtomicUsize = AtomicUsize::new(0);
struct Fixture {
    app: Arc<Core>,
    root: PathBuf,
    w: String,
    chat: String,
    id: String,
}

impl Fixture {
    fn new() -> Self {
        let root = std::env::temp_dir().join(format!(
            "wf-flow-{}-{}-{}",
            std::process::id(),
            now(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        let app = Arc::new(Core::open(&root).unwrap());
        let w = app.create_workspace("Work".into()).unwrap();
        let chat = app.create_chat(&w, None).unwrap();
        let args = serde_json::from_value(
            json!({"workspace":w,"chat":chat,"provider":"ollama","model":"fixture","text":""}),
        )
        .unwrap();
        let id = app
            .draft_workflow(args, vec!["first".into(), "second".into()])
            .unwrap();
        Self {
            app,
            root,
            w,
            chat,
            id,
        }
    }
    fn view(&self) -> Value {
        self.app.workflow(&self.w, &self.id).unwrap()
    }
    fn cmd(&self, action: &str) -> WorkflowAction {
        WorkflowAction {
            scheduled: false,
            due: None,
            workspace: self.w.clone(),
            task: self.id.clone(),
            revision: self.view()["revision"].as_i64().unwrap(),
            action: action.into(),
            steps: vec![],
            allow_remote: false,
        }
    }
    fn reopen(self) -> Self {
        drop(self.app);
        Self {
            app: Arc::new(Core::open(&self.root).unwrap()),
            ..self
        }
    }
}
fn reply(input: Value, _: &AtomicBool) -> Result<Value> {
    let instruction = input["messages"].as_array().unwrap().last().unwrap()["content"]
        .as_str()
        .unwrap();
    if instruction == "second" {
        return Err("fixture failure".into());
    }
    Ok(json!({"text":format!("Reply to {instruction}")}))
}

#[test]
fn edit_and_retry_preserve_verified_outputs() {
    let f = Fixture::new();
    assert_eq!(f.view()["state"], "needs_attention");
    assert!(f.app.run_workflow(f.cmd("run"), reply).is_err());
    assert_eq!(f.view()["state"], "failed");
    assert_eq!(f.view()["outputs"], json!([2]));
    let f = f.reopen();
    let stale = f.cmd("run");
    let mut edit = f.cmd("edit");
    edit.steps = vec!["replacement".into(), "follow-up".into()];
    f.app.control_workflow(edit).unwrap();
    assert!(f.app.run_workflow(stale, reply).is_err());
    f.app.run_workflow(f.cmd("run"), reply).unwrap();
    assert_eq!(f.view()["state"], "completed");
    assert_eq!(f.view()["outputs"], json!([2, 4, 6]));
    let copy = f.app.review_workflow_copy(&f.w, &f.id).unwrap();
    assert!(copy.document.is_none());
    let task = copy.id.unwrap();
    let review = f
        .app
        .library_command(library::Command::ReviewCopy {
            workspace: f.w.clone(),
            task: task.clone(),
        })
        .unwrap();
    assert_eq!(review.draft.unwrap().text, "Reply to follow-up");
    let saved = f
        .app
        .library_command(library::Command::DecideCopy {
            workspace: f.w.clone(),
            task,
            fingerprint: review.message.unwrap(),
            approve: true,
        })
        .unwrap()
        .document
        .unwrap();
    assert_eq!(saved.text, "Reply to follow-up");
    assert_eq!(
        f.app
            .review_workflow_copy(&f.w, &f.id)
            .unwrap()
            .document
            .unwrap()
            .item
            .id,
        saved.item.id
    );
    assert_eq!(f.view()["outputs"][0], 2);
    assert!(f.app.run_workflow(f.cmd("run"), reply).is_err());
    assert!(f.app.workflow("other", &f.id).is_err());
}

#[test]
fn missing_output_blocks_dispatch_and_empty_reply_is_never_complete() {
    let f = Fixture::new();
    f.app
        .run_workflow(f.cmd("run"), |_, _| Ok(json!({"text":"  "})))
        .unwrap_err();
    assert_eq!(f.view()["outputs"], json!([]));
    assert!(f.app.messages(&f.w, &f.chat).unwrap().is_empty());
    assert!(f.app.run_workflow(f.cmd("run"), reply).is_err());
    assert_eq!(f.view()["outputs"], json!([2]));
    f.app.store().unwrap().db.execute("UPDATE chat_message SET body='' WHERE workspace_id=? AND conversation_id=? AND sequence=2",params![f.w,f.chat]).unwrap();
    let error = f.app.run_workflow(f.cmd("run"), reply).unwrap_err();
    assert!(error.contains("saved reply"));
    assert_eq!(f.view()["state"], "failed");
}

#[test]
fn team_review_only_uses_its_own_completed_messages() {
    let mut f = Fixture::new();
    assert!(f.app.run_workflow(f.cmd("run"), reply).is_err());
    let args=serde_json::from_value(json!({"workspace":f.w,"chat":f.chat,"provider":"ollama","model":"fixture","team":true,"text":"Summarize apples"})).unwrap();
    f.id = f.app.draft_workflow(args, vec![]).unwrap();
    let mut edit = f.cmd("edit");
    edit.steps = vec![
        "draft".into(),
        "/ask-memory private".into(),
        "revise".into(),
    ];
    assert!(f.app.control_workflow(edit).is_err());
    f.app
        .run_workflow(f.cmd("run"), |input, _| {
            let messages = input["messages"].as_array().unwrap();
            assert!(!input.to_string().contains("Reply to first"));
            assert!(input.get("workspace_memory").is_none());
            let last = messages.last().unwrap()["content"].as_str().unwrap();
            let length = if last.starts_with("Drafter:") {
                1
            } else if last.starts_with("Reviewer:") {
                3
            } else {
                5
            };
            assert_eq!(messages.len(), length);
            Ok(json!({"text":"Team result"}))
        })
        .unwrap();
    assert_eq!(f.view()["outputs"], json!([4, 6, 8]));
}

#[test]
fn recurring_review_coalesces_missed_ticks_without_dispatch() {
    for (action, period) in [("schedule_daily",86_400_000i64),("schedule_weekly",604_800_000)] {
        let f = Fixture::new();
        let due = now()+60_000;
        let mut cmd = f.cmd(action);
        cmd.due = Some(due);
        f.app.control_workflow(cmd).unwrap();
        let f = f.reopen();
        let tick = |t| scheduler::evaluate(&mut f.app.store().unwrap().db,t).unwrap();
        let (next, runs) = tick(due+period*3+1);
        assert!(runs.is_empty());
        assert_eq!(next,Some(due+period*4));
        assert_eq!(f.app.snapshot().unwrap()["tasks"][0]["state"],"needs_attention");
        assert_eq!(f.view()["period"],period);
        f.app.control_workflow(f.cmd("unschedule")).unwrap();
        assert_eq!(tick(due+period*5).0,None);
        assert!(f.view()["period"].is_null());
    }
}

#[test]
fn scheduled_review_survives_restart_and_becomes_due_once() {
    let f = Fixture::new();
    let due = now() + 60_000;
    let mut action = f.cmd("schedule");
    action.due = Some(due);
    f.app.control_workflow(action).unwrap();
    let f = f.reopen();
    assert_eq!(f.app.snapshot().unwrap()["tasks"][0]["state"], "scheduled");
    assert!(f.app.run_workflow(f.cmd("run"), reply).is_err());
    let tick = |time| {
        scheduler::evaluate(&mut f.app.store().unwrap().db, time)
            .unwrap()
            .0
    };
    assert_eq!(tick(due - 1), Some(due));
    assert_eq!(tick(due), None);
    assert_eq!(f.view()["state"], "needs_attention");
    tick(due + 1);
    assert_eq!(f.app.task_history(&f.w, &f.id).unwrap().len(), 3);
    assert!(f.app.messages(&f.w, &f.chat).unwrap().is_empty());
}

#[test]
fn hosted_workflow_needs_new_consent_after_failure() {
    let mut f = Fixture::new();
    let args=serde_json::from_value(json!({"workspace":f.w,"chat":f.chat,"provider":"custom","endpoint":"https://example.invalid","model":"fixture","text":""})).unwrap();
    f.id = f.app.draft_workflow(args, vec!["second".into()]).unwrap();
    assert!(
        f.app
            .run_workflow(f.cmd("run"), reply)
            .unwrap_err()
            .contains("Confirm")
    );
    let key = format!("hostedProviders:{}", f.w);
    let mut blocked = f.cmd("run");
    blocked.allow_remote = true;
    assert!(
        f.app
            .run_workflow(blocked, reply)
            .unwrap_err()
            .contains("blocked")
    );
    assert!(f.app.preferences(&key, json!(["unknown"])).is_err());
    assert!(
        f.app
            .preferences("hostedProviders:other", json!(["custom"]))
            .is_err()
    );
    f.app.preferences(&key, json!(["custom"])).unwrap();
    let mut approved = f.cmd("run");
    approved.allow_remote = true;
    assert_eq!(
        f.app.run_workflow(approved, reply).unwrap_err(),
        "fixture failure"
    );
    f.app.preferences(&key, json!([])).unwrap();
    let mut revoked = f.cmd("run");
    revoked.allow_remote = true;
    assert!(
        f.app
            .run_workflow(revoked, reply)
            .unwrap_err()
            .contains("blocked")
    );
    let snapshot = f.app.snapshot().unwrap();
    let events = snapshot["events"].as_array().unwrap();
    assert_eq!(
        events
            .iter()
            .filter(|e| e["kind"] == "permission_changed")
            .count(),
        2
    );
    assert!(!snapshot["events"].to_string().contains("example.invalid"));
    assert!(
        f.app
            .run_workflow(f.cmd("run"), reply)
            .unwrap_err()
            .contains("Confirm")
    );
    assert_eq!(f.view()["state"], "failed");
}

#[test]
fn recovery_requires_confirmation_and_rejects_unapproved_dispatch() {
    let f = Fixture::new();
    {
        let mut store = f.app.store().unwrap();
        let tx = store.db.transaction().unwrap();
        transition(&tx, &f.w, &f.id, "running", "fixture").unwrap();
        tx.commit().unwrap();
    }
    let f = f.reopen();
    assert_eq!(f.view()["state"], "paused");
    let before = f.app.task_history(&f.w, &f.id).unwrap().len();
    let f = f.reopen();
    assert_eq!(f.app.task_history(&f.w, &f.id).unwrap().len(), before);
    f.app.control_workflow(f.cmd("cancel")).unwrap();
    assert!(f.app.run_workflow(f.cmd("run"), reply).is_err());
    let args = serde_json::from_value(
        json!({"workspace":f.w,"chat":f.chat,"provider":"ollama","model":"fixture","text":"hello"}),
    )
    .unwrap();
    f.app
        .preferences(&format!("reviewPlans:{}", f.w), json!(true))
        .unwrap();
    assert_eq!(
        f.app.snapshot().unwrap()["preferences"]["reviewPlans"],
        true
    );
    assert!(f.app.send(args).unwrap_err().contains("Review the plan"));
    assert!(validate(&vec!["x".into(); 13]).is_err());
    assert!(validate(&["/forget something".into()]).is_err());
}

#[test]
fn pause_then_cancel_during_provider_call() {
    static ENTERED: AtomicBool = AtomicBool::new(false);
    static RELEASE: AtomicBool = AtomicBool::new(false);
    fn blocking(_: Value, cancel: &AtomicBool) -> Result<Value> {
        ENTERED.store(true, Ordering::SeqCst);
        for _ in 0..500 {
            if RELEASE.load(Ordering::SeqCst) || cancel.load(Ordering::Relaxed) {
                return Ok(json!({"text":"late reply"}));
            }
            std::thread::sleep(Duration::from_millis(5));
        }
        Err("fixture deadline".into())
    }
    let f = Fixture::new();
    for action in ["pause", "cancel"] {
        ENTERED.store(false, Ordering::SeqCst);
        RELEASE.store(false, Ordering::SeqCst);
        let app = f.app.clone();
        let cmd = f.cmd("run");
        let worker = std::thread::spawn(move || app.run_workflow(cmd, blocking));
        for _ in 0..300 {
            if ENTERED.load(Ordering::SeqCst) {
                break;
            }
            std::thread::sleep(Duration::from_millis(5));
        }
        assert!(ENTERED.load(Ordering::SeqCst));
        f.app.control_workflow(f.cmd(action)).unwrap();
        RELEASE.store(true, Ordering::SeqCst);
        worker.join().unwrap().unwrap();
        assert_eq!(f.view()["outputs"], json!([2]));
        assert_eq!(
            f.view()["state"],
            if action == "pause" {
                "paused"
            } else {
                "cancelled"
            }
        );
    }
}

#[test]
fn local_schedule_is_single_use_and_bound_to_revision() {
    let f = Fixture::new();
    let due = now() + 60000;
    f.app
        .preferences(&format!("localSchedules:{}", f.w), json!(true))
        .unwrap();
    let mut cmd = f.cmd("schedule_local");
    cmd.due = Some(due);
    f.app.control_workflow(cmd).unwrap();
    let f = f.reopen();
    let tick = |t| {
        scheduler::evaluate(&mut f.app.store().unwrap().db, t)
            .unwrap()
            .1
    };
    assert!(tick(due - 1).is_empty());
    let run = tick(due).pop().unwrap();
    assert!(tick(due).is_empty());
    f.app
        .run_workflow(run, |_, _| Ok(json!({"text":"done"})))
        .unwrap();
    assert_eq!(f.view()["state"], "completed");
    assert!(
        provider_policy::scheduled(&json!({"route":{"provider":"google"},"steps":["hello"]}))
            .is_err()
    );
}

#[test]
fn failed_review_delete_rolls_back_grant_task_and_history_before_retry() {
    let f = Fixture::new();
    let due = now() + 60_000;
    f.app
        .preferences(&format!("localSchedules:{}", f.w), json!(true))
        .unwrap();
    let mut cmd = f.cmd("schedule_local");
    cmd.due = Some(due);
    f.app.control_workflow(cmd).unwrap();
    let before = f.view();
    let history = f.app.task_history(&f.w, &f.id).unwrap();
    {
        let mut store = f.app.store().unwrap();
        store
            .db
            .execute_batch(
                "CREATE TEMP TRIGGER abort_review BEFORE DELETE ON workflow_review_v1
                 BEGIN SELECT RAISE(ABORT, 'fixture'); END;",
            )
            .unwrap();
        assert!(scheduler::evaluate(&mut store.db, due).is_err());
        store.db.execute_batch("DROP TRIGGER abort_review").unwrap();
    }
    assert_eq!(f.view(), before);
    assert_eq!(f.app.task_history(&f.w, &f.id).unwrap(), history);
    let f = f.reopen();
    let tick = || {
        scheduler::evaluate(&mut f.app.store().unwrap().db, due)
            .unwrap()
            .1
    };
    assert_eq!(tick().len(), 1);
    assert!(tick().is_empty());
    assert_eq!(f.view()["automatic"], 0);
}

#[test]
fn weekly_local_permission_does_not_return_after_revocation() {
    let f = Fixture::new();
    let key = format!("localSchedules:{}", f.w);
    f.app.preferences(&key, json!(true)).unwrap();
    let due = now() + 60_000;
    let mut cmd = f.cmd("schedule_local_weekly");
    cmd.due = Some(due);
    f.app.control_workflow(cmd).unwrap();
    let tick = |time| scheduler::evaluate(&mut f.app.store().unwrap().db,time).unwrap().1;
    let claimed = tick(due).pop().unwrap();
    f.app.preferences(&key, json!(false)).unwrap();
    f.app.preferences(&key, json!(true)).unwrap();
    assert!(f.app.run_workflow(claimed, reply).is_err());
    assert_eq!(f.view()["automatic"], 0);
    assert_eq!(f.view()["due"], due + 604_800_000);
    assert!(tick(due + 604_800_000).is_empty());
    assert_eq!(f.view()["state"], "needs_attention");
    f.app.control_workflow(f.cmd("unschedule")).unwrap();
    assert_eq!(f.view()["period"],Value::Null);
}

#[test]
fn recurring_local_runs_are_distinct_and_stop_on_failure() {
    let mut f = Fixture::new();
    let due = now() + 60_000;
    let schedule = || {
        let mut cmd = f.cmd("schedule_local_daily");
        cmd.due = Some(due);
        cmd
    };
    assert!(f.app.control_workflow(schedule()).is_err());
    f.app.preferences(&format!("localSchedules:{}", f.w),json!(true)).unwrap();
    f.app.control_workflow(schedule()).unwrap();
    f = f.reopen();
    let tick = |time| scheduler::evaluate(&mut f.app.store().unwrap().db,time).unwrap().1;
    let run = tick(due + 2 * 86_400_000).pop().unwrap();
    assert!(tick(due + 2 * 86_400_000).is_empty());
    f.app.run_workflow(run, |_,_| Ok(json!({"text":"ok"}))).unwrap();
    assert_eq!(f.view()["state"],"completed");
    assert_eq!(f.view()["outputs"],json!([2,4]));
    assert_eq!(f.view()["due"],Value::Null);
    let next = tick(due + 3 * 86_400_000).pop().unwrap();
    let id = next.task.clone();
    assert_ne!(id,f.id);
    assert_eq!(f.app.workflow(&f.w,&id).unwrap()["outputs"],json!([]));
    assert!(f.app.run_workflow(next,reply).is_err());
    assert_eq!(f.app.workflow(&f.w,&id).unwrap()["state"],"failed");
    assert!(tick(due + 4 * 86_400_000).is_empty());
}

#[test]
fn rejected_scheduled_dispatch_reports_failure_without_replaying() {
    let f = Fixture::new();
    f.app
        .preferences(&format!("localSchedules:{}", f.w), json!(true))
        .unwrap();
    let mut cmd = f.cmd("schedule_local");
    cmd.due = Some(now() + 60_000);
    f.app.control_workflow(cmd).unwrap();
    // Simulate a revoked preference after a grant was persisted. The dispatch
    // check must refuse the run before opening a provider connection.
    f.app
        .store()
        .unwrap()
        .db
        .execute_batch(
            "UPDATE workflow_review_v1 SET due=1;
         DELETE FROM desktop_preferences WHERE key LIKE 'localSchedules:%';",
        )
        .unwrap();
    assert!(f.app.run_due_once().is_err());
    assert_eq!(f.view()["state"], "needs_attention");
    assert_eq!(f.view()["automatic"], 0);
    assert_eq!(f.app.run_due_once().unwrap(), 0);
}

#[test]
fn cancelled_schedule_cannot_dispatch() {
    let f = Fixture::new();
    let due = now() + 60000;
    f.app
        .preferences(&format!("localSchedules:{}", f.w), json!(true))
        .unwrap();
    let mut cmd = f.cmd("schedule_local");
    cmd.due = Some(due);
    f.app.control_workflow(cmd).unwrap();
    f.app.control_workflow(f.cmd("unschedule")).unwrap();
    assert_eq!(f.view()["automatic"], 0);
    assert!(
        scheduler::evaluate(&mut f.app.store().unwrap().db, due)
            .unwrap()
            .1
            .is_empty()
    );
    f.app.control_workflow(f.cmd("cancel")).unwrap();
}

#[test]
fn permission_revocation_clears_queued_grants() {
    let f = Fixture::new();
    let due = now() + 60000;
    let schedule = || {
        let mut cmd = f.cmd("schedule_local");
        cmd.due = Some(due);
        f.app.control_workflow(cmd)
    };
    assert!(schedule().is_err());
    let key = format!("localSchedules:{}", f.w);
    f.app.preferences(&key, json!(true)).unwrap();
    schedule().unwrap();
    f.app.preferences(&key, json!(false)).unwrap();
    f.app.preferences(&key, json!(true)).unwrap();
    assert!(
        scheduler::evaluate(&mut f.app.store().unwrap().db, due)
            .unwrap()
            .1
            .is_empty()
    );
    assert_eq!(f.view()["state"], "needs_attention");
    assert!(
        f.app
            .public_pages(&f.w, &["https://example.org/".into()], || panic!("blocked"))
            .is_err()
    );
    let key = format!("publicPages:{}", f.w);
    f.app.preferences(&key, json!(true)).unwrap();
    assert!(
        f.app
            .public_pages(&f.w, &["https://example.org/".into()], || {
                f.app.preferences(&key, json!(false)).unwrap();
                true
            })
            .unwrap_err()
            .contains("Security")
    );
}
