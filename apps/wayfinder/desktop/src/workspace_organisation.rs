use rusqlite::{Connection, OptionalExtension, TransactionBehavior, params};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use crate::library::{self, Result};

pub const SECTIONS: &[&str] = &[
    "overview",
    "tasks",
    "files",
    "activity",
    "conversations",
    "settings",
];

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Workspace {
    pub id: String,
    pub name: String,
    pub state: String,
    pub description: String,
    pub icon: String,
    pub pinned: bool,
    pub active: bool,
    pub opened: Option<i64>,
    pub section: String,
    pub revision: i64,
    pub task_count: i64,
    pub document_count: i64,
    pub recent_activity: Option<i64>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Detail {
    pub workspace: Workspace,
    pub tasks: Vec<Value>,
    pub conversations: Vec<Value>,
    pub events: Vec<Value>,
    pub documents: library::Listing,
}

#[derive(Clone, Debug, Serialize, Deserialize, Default)]
pub struct Reply {
    pub workspaces: Vec<Workspace>,
    pub detail: Option<Detail>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(tag = "action", rename_all = "snake_case")]
pub enum Command {
    List,
    Open {
        id: String,
        section: Option<String>,
    },
    Update {
        id: String,
        revision: i64,
        name: String,
        description: String,
        icon: String,
        pinned: bool,
    },
    Pin {
        id: String,
        pinned: bool,
    },
    Archive {
        id: String,
        replacement: Option<String>,
    },
    Restore {
        id: String,
    },
}

pub fn list(db: &Connection) -> Result<Vec<Workspace>> {
    let mut statement = db.prepare(
        "SELECT w.id,w.name,w.state,coalesce(o.description,''),coalesce(o.icon,'folder'),coalesce(o.pinned,0),
         EXISTS(SELECT 1 FROM home_selection h WHERE h.workspace_id=w.id),o.last_opened_at_ms,coalesce(o.last_section,'overview'),coalesce(o.revision,1),
         (SELECT count(*) FROM task t WHERE t.workspace_id=w.id AND t.state IN ('queued','running','paused','needs_attention')),
         (SELECT count(*) FROM library_item i WHERE i.workspace_id=w.id AND i.trashed_at_ms IS NULL),
         (SELECT max(recorded_at_ms) FROM activity_event a WHERE a.workspace_id=w.id)
         FROM workspace w LEFT JOIN workspace_organisation o ON o.workspace_id=w.id
         ORDER BY coalesce(o.pinned,0) DESC,o.last_opened_at_ms DESC,w.name_key,w.id",
    )?;
    Ok(statement
        .query_map([], |r| {
            Ok(Workspace {
                id: r.get(0)?,
                name: r.get(1)?,
                state: r.get(2)?,
                description: r.get(3)?,
                icon: r.get(4)?,
                pinned: r.get(5)?,
                active: r.get(6)?,
                opened: r.get(7)?,
                section: r.get(8)?,
                revision: r.get(9)?,
                task_count: r.get(10)?,
                document_count: r.get(11)?,
                recent_activity: r.get(12)?,
            })
        })?
        .collect::<rusqlite::Result<_>>()?)
}

fn detail(db: &Connection, id: &str) -> Result<Detail> {
    let workspace = list(db)?
        .into_iter()
        .find(|w| w.id == id)
        .ok_or("This workspace is unavailable.")?;
    let mut statement = db.prepare("SELECT id,title,state,stage FROM task WHERE workspace_id=? ORDER BY created_at_ms DESC LIMIT 100")?;
    let tasks=statement.query_map([id],|r|Ok(json!({"id":r.get::<_,String>(0)?,"title":r.get::<_,String>(1)?,"state":r.get::<_,String>(2)?,"stage":r.get::<_,Option<String>>(3)?})))?.collect::<rusqlite::Result<_>>()?;
    let mut statement=db.prepare("SELECT id,title,created_at_ms FROM conversation WHERE workspace_id=? ORDER BY created_at_ms DESC LIMIT 100")?;
    let conversations=statement.query_map([id],|r|Ok(json!({"id":r.get::<_,String>(0)?,"title":r.get::<_,String>(1)?,"created":r.get::<_,i64>(2)?})))?.collect::<rusqlite::Result<_>>()?;
    let mut statement=db.prepare("SELECT id,kind,redacted_summary,recorded_at_ms FROM activity_event WHERE workspace_id=? ORDER BY recorded_at_ms DESC LIMIT 100")?;
    let events=statement.query_map([id],|r|Ok(json!({"id":r.get::<_,String>(0)?,"kind":r.get::<_,String>(1)?,"summary":r.get::<_,String>(2)?,"at":r.get::<_,i64>(3)?})))?.collect::<rusqlite::Result<_>>()?;
    let documents = library::list(
        db,
        &library::Query {
            workspace: Some(id.into()),
            ..Default::default()
        },
    )?;
    Ok(Detail {
        workspace,
        tasks,
        conversations,
        events,
        documents,
    })
}

pub fn execute(db: &mut Connection, command: Command, now: i64) -> Result<Reply> {
    if matches!(command, Command::List) {
        return Ok(Reply {
            workspaces: list(db)?,
            detail: None,
        });
    }
    let tx = db.transaction_with_behavior(TransactionBehavior::Immediate)?;
    let id = match command {
        Command::List => unreachable!(),
        Command::Open { id, section } => {
            library::known_workspace(&tx, &id)?;
            tx.execute(
                "INSERT OR IGNORE INTO workspace_organisation(workspace_id) VALUES (?)",
                [&id],
            )?;
            if let Some(section) = section {
                if !SECTIONS.contains(&section.as_str()) {
                    return Err("Choose an available workspace section.".into());
                }
                tx.execute("UPDATE workspace_organisation SET last_section=?,last_opened_at_ms=? WHERE workspace_id=?",params![section,now,id])?;
            } else {
                tx.execute(
                    "UPDATE workspace_organisation SET last_opened_at_ms=? WHERE workspace_id=?",
                    params![now, id],
                )?;
            }
            id
        }
        Command::Update {
            id,
            revision,
            name,
            description,
            icon,
            pinned,
        } => {
            library::known_workspace(&tx, &id)?;
            let name = library::validate_name(&name, 48)?;
            if description.len() > 2000
                || description
                    .chars()
                    .any(|c| c.is_control() && !matches!(c, '\n' | '\r' | '\t'))
                || !["folder", "book", "briefcase", "code", "research", "home"]
                    .contains(&icon.as_str())
            {
                return Err(
                    "Use a description of up to 2,000 bytes and an available workspace icon."
                        .into(),
                );
            }
            tx.execute(
                "INSERT OR IGNORE INTO workspace_organisation(workspace_id) VALUES (?)",
                [&id],
            )?;
            let changed=tx.execute("UPDATE workspace_organisation SET description=?,icon=?,pinned=?,revision=revision+1 WHERE workspace_id=? AND revision=?",params![description,icon,pinned,id,revision])?;
            if changed != 1 {
                return Err(
                    "Workspace settings changed. Reload them before saving your draft.".into(),
                );
            }
            tx.execute(
                "UPDATE workspace SET name=?,name_key=? WHERE id=?",
                params![name, name.to_lowercase(), id],
            )?;
            id
        }
        Command::Pin { id, pinned } => {
            library::known_workspace(&tx, &id)?;
            tx.execute(
                "INSERT OR IGNORE INTO workspace_organisation(workspace_id) VALUES (?)",
                [&id],
            )?;
            tx.execute("UPDATE workspace_organisation SET pinned=?,revision=revision+1 WHERE workspace_id=?",params![pinned,id])?;
            id
        }
        Command::Archive { id, replacement } => {
            library::known_workspace(&tx, &id)?;
            let busy=tx.query_row("SELECT EXISTS(SELECT 1 FROM task WHERE workspace_id=? AND state IN ('queued','running','paused','needs_attention'))",[&id],|r|r.get::<_,bool>(0))?;
            if busy {
                return Err("This workspace has unfinished tasks. Finish or safely cancel them before archiving.".into());
            }
            let active: Option<String> = tx.query_row(
                "SELECT workspace_id FROM home_selection WHERE singleton=1",
                [],
                |r| r.get(0),
            )?;
            if active.as_deref() == Some(&id) {
                let replacement = replacement
                    .filter(|other| other != &id)
                    .ok_or("Choose a replacement active workspace before archiving.")?;
                let exists = tx.query_row(
                    "SELECT EXISTS(SELECT 1 FROM workspace WHERE id=? AND state='active')",
                    [&replacement],
                    |r| r.get::<_, bool>(0),
                )?;
                if !exists {
                    return Err("The replacement workspace is unavailable.".into());
                }
                tx.execute(
                    "UPDATE home_selection SET workspace_id=? WHERE singleton=1",
                    [replacement],
                )?;
            }
            tx.execute("UPDATE workspace SET state='archived' WHERE id=?", [&id])?;
            id
        }
        Command::Restore { id } => {
            let state: Option<String> = tx
                .query_row("SELECT state FROM workspace WHERE id=?", [&id], |r| {
                    r.get(0)
                })
                .optional()?;
            if state.is_none() {
                return Err("This workspace is unavailable.".into());
            }
            tx.execute("UPDATE workspace SET state='active' WHERE id=?", [&id])?;
            id
        }
    };
    let reply = Reply {
        workspaces: list(&tx)?,
        detail: Some(detail(&tx, &id)?),
    };
    tx.commit()?;
    Ok(reply)
}
