// All writes run inside the library owner's IMMEDIATE transaction. A crash
// publishes either the receipt and its document together or neither.
use super::*;

fn fingerprint(workspace: &str, task: &str, name: &str, text: &str) -> String {
    let mut digest = Sha256::new();
    for part in ["library.markdown.v1", workspace, task, name, text] {
        digest.update((part.len() as u64).to_be_bytes());
        digest.update(part.as_bytes());
    }
    format!("{:x}", digest.finalize())
}

fn event(db: &Connection, w: &str, id: &str, kind: &str, summary: &str, now: i64) -> Result<()> {
    db.execute(
        "INSERT INTO activity_event(workspace_id,id,task_id,kind,redacted_summary,recorded_at_ms)
        VALUES (?,lower(hex(randomblob(16))),?,?,?,?)",
        params![w, id, kind, summary, now],
    )?;
    Ok(())
}

#[allow(clippy::too_many_arguments)]
pub(super) fn prepare(
    db: &Connection,
    root: &Path,
    w: &str,
    id: &str,
    name: &str,
    text: &str,
    defer: bool,
    now: i64,
) -> Result<Reply> {
    writable_workspace(db, w)?;
    let name = validate_name(name, 120)?;
    validate_text(text)?;
    if !id_valid(id) || text.trim().is_empty() {
        return Err("Choose a nonempty document and a valid request.".into());
    }
    let hash = fingerprint(w, id, &name, text);
    let existing = db
        .query_row(
            "SELECT fingerprint,deferred,result FROM library_copy_v1 WHERE workspace=? AND task=?",
            params![w, id],
            |r| {
                Ok((
                    r.get::<_, String>(0)?,
                    r.get::<_, bool>(1)?,
                    r.get::<_, Option<String>>(2)?,
                ))
            },
        )
        .optional()?;
    if let Some((old, was_deferred, result)) = existing {
        if old != hash || was_deferred != defer {
            return Err("This request has changed. Start a new review.".into());
        }
        if let Some(output) = result {
            return Ok(Reply {
                document: Some(document(db, root, w, &output)?),
                id: Some(id.into()),
                ..Reply::default()
            });
        }
        return review(db, w, id);
    }
    if defer {
        let pending: i64 = db.query_row(
            "SELECT count(*) FROM library_copy_v1 WHERE workspace=? AND body IS NOT NULL",
            [w],
            |r| r.get(0),
        )?;
        if pending >= 20 {
            return Err("Resolve a pending Library review in Activity first.".into());
        }
    }
    db.execute("INSERT INTO task(workspace_id,id,title,state,stage,persistence_class,created_at_ms)
       VALUES (?,?,'Save Markdown copy','needs_attention','Review the copy before saving','durable',?)",params![w,id,now])?;
    db.execute("INSERT INTO library_copy_v1(workspace,task,fingerprint,deferred,name,body) VALUES (?,?,?,?,?,?)",params![w,id,hash,defer,name,text])?;
    if defer {
        event(
            db,
            w,
            id,
            "copy_review",
            "Waiting for review in this workspace",
            now,
        )?;
        return Ok(Reply {
            id: Some(id.into()),
            ..Reply::default()
        });
    }
    decide(db, root, w, id, &hash, true, now)
}

pub(super) fn review(db: &Connection, w: &str, id: &str) -> Result<Reply> {
    writable_workspace(db, w)?;
    let (name, text, hash): (String, String, String) = db.query_row(
        "SELECT c.name,c.body,c.fingerprint FROM library_copy_v1 c
        JOIN task t ON t.workspace_id=c.workspace AND t.id=c.task
        WHERE c.workspace=? AND c.task=? AND t.state='needs_attention' AND c.body IS NOT NULL",
        params![w, id],
        |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)),
    )?;
    if fingerprint(w, id, &name, &text) != hash {
        return Err("The stored review has changed.".into());
    }
    Ok(Reply {
        draft: Some(Draft {
            name,
            text,
            revision: 0,
        }),
        id: Some(id.into()),
        message: Some(hash),
        ..Reply::default()
    })
}

pub(super) fn decide(
    db: &Connection,
    root: &Path,
    w: &str,
    id: &str,
    hash: &str,
    approve: bool,
    now: i64,
) -> Result<Reply> {
    let mut reply = review(db, w, id)?;
    let current = reply.message.take().ok_or("Review unavailable.")?;
    crate::approvals::require_review(db, w, id, &current, hash)?;
    let draft = reply.draft.take().ok_or("Review unavailable.")?;
    let (state, stage, kind) = if approve {
        let output = insert_document(
            db,
            root,
            w,
            &draft.name,
            "md",
            &draft.text,
            "created",
            None,
            now,
        )?;
        db.execute(
            "UPDATE library_item SET source_task=? WHERE workspace_id=? AND id=?",
            params![id, w, output],
        )?;
        let verified = document(db, root, w, &output)?;
        if verified.text != draft.text || verified.warning.is_some() {
            return Err("Could not verify the saved copy.".into());
        }
        reply.document = Some(verified);
        ("completed", "Saved and verified in Library", "copy_saved")
    } else {
        (
            "cancelled",
            "Declined without creating a document",
            "copy_declined",
        )
    };
    let output = reply.document.as_ref().map(|d| &d.item.id);
    db.execute(
        "UPDATE library_copy_v1 SET name=NULL,body=NULL,result=? WHERE workspace=? AND task=?",
        params![output, w, id],
    )?;
    if db.execute("UPDATE task SET state=?,stage=?,revision=revision+1,finished_at_ms=max(created_at_ms,?) WHERE workspace_id=? AND id=? AND state='needs_attention'",params![state,stage,now,w,id])?!=1{
        return Err("This review was already resolved.".into());
    }
    event(db, w, id, kind, stage, now)?;
    Ok(reply)
}

pub(crate) fn initialize(db: &Connection) -> rusqlite::Result<()> {
    db.execute_batch(
        "CREATE TABLE IF NOT EXISTS library_copy_v1(
        workspace TEXT NOT NULL, task TEXT NOT NULL, fingerprint TEXT NOT NULL,
        deferred INTEGER NOT NULL, name TEXT, body TEXT, result TEXT,
        PRIMARY KEY(workspace,task),FOREIGN KEY(workspace,task) REFERENCES task(workspace_id,id)
    ) STRICT;",
    )
}
