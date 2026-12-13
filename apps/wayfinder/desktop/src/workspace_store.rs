use std::{
    fs::{self, File, OpenOptions},
    path::{Path, PathBuf},
    sync::mpsc::{self, Receiver, Sender},
    time::{Duration, SystemTime, UNIX_EPOCH},
};

use rusqlite::{Connection, OptionalExtension, TransactionBehavior, params};

use crate::meeting_artifacts::{self, Artifact, ArtifactError, Preview};

type StoreResult<T> = Result<T, Box<dyn std::error::Error>>;
const ACTIVITY_LIMIT: i64 = 250;

pub struct WorkspaceRow {
    pub id: String,
    pub name: String,
    pub selected: bool,
}

pub struct ActivityEvent {
    pub id: String,
    #[allow(
        dead_code,
        reason = "Retained for the legacy desktop checkpoint and its tests"
    )]
    pub task_id: Option<String>,
    pub workspace: String,
    pub kind: String,
    pub summary: String,
    pub when: String,
}

pub struct TaskRow {
    pub id: String,
    pub title: String,
    pub state: String,
    pub stage: Option<String>,
    pub recorded: Option<String>,
    #[allow(
        dead_code,
        reason = "Retained for the legacy desktop checkpoint and its tests"
    )]
    pub conversation: Option<String>,
}

#[derive(Default)]
pub struct Snapshot {
    pub library: Vec<crate::library::Item>,
    pub organisation: Vec<crate::workspace_organisation::Workspace>,
    pub workspaces: Vec<WorkspaceRow>,
    pub global_activity: Vec<ActivityEvent>,
    pub workspace_activity: Vec<ActivityEvent>,
    pub tasks: Vec<TaskRow>,
    pub artifacts: Vec<Artifact>,
    pub artifact_preview: Option<Preview>,
    pub management: Option<ManagementReply>,
}

#[expect(
    clippy::large_enum_variant,
    reason = "Only one management reply is consumed at a time"
)]
pub enum ManagementReply {
    Library(crate::library::Reply),
    Workspace(crate::workspace_organisation::Reply),
}

pub enum Request {
    Refresh,
    Create(String),
    Select(String),
    Delete {
        id: String,
        confirmation: String,
    },
    #[allow(
        dead_code,
        reason = "Retained for the legacy desktop checkpoint and its tests"
    )]
    ImportMeetingArtifact {
        workspace: String,
        source: PathBuf,
    },
    #[allow(
        dead_code,
        reason = "Retained for the legacy desktop checkpoint and its tests"
    )]
    PreviewMeetingArtifact {
        workspace: String,
        id: String,
    },
    Library(crate::library::Command),
    Workspace(crate::workspace_organisation::Command),
    ImportLibrary {
        workspace: String,
        source: PathBuf,
    },
    ExportLibrary {
        workspace: String,
        id: String,
        revision: i64,
        destination: PathBuf,
    },
}

#[derive(Debug)]
struct DeletionError(&'static str);

impl std::fmt::Display for DeletionError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.0)
    }
}

impl std::error::Error for DeletionError {}

pub type Reply = Result<Snapshot, String>;

pub struct StoreClient {
    requests: Sender<Request>,
    replies: Receiver<Reply>,
    #[cfg(test)]
    memory: Option<Store>,
    #[cfg(test)]
    test_replies: std::collections::VecDeque<Reply>,
}

impl StoreClient {
    pub fn start(repaint: impl Fn() + Send + 'static) -> Self {
        let (requests, receiver) = mpsc::channel();
        let (sender, replies) = mpsc::sync_channel(1);
        std::thread::spawn(move || {
            let publish = |reply| {
                let sent = sender.send(reply).is_ok();
                repaint();
                sent
            };
            let mut store = match app_path().and_then(|root| Store::open(&root)) {
                Ok(store) => store,
                Err(error) => {
                    eprintln!("Wayfinder workspace storage: {error}");
                    let _ = publish(Err("Could not open workspace data. Close other Wayfinder windows and restart. Existing records were kept.".into()));
                    return;
                }
            };
            if !publish(store.snapshot().map_err(report)) {
                return;
            }
            while let Ok(request) = receiver.recv() {
                if !publish(store.apply(request).map_err(report)) {
                    break;
                }
            }
        });
        Self {
            requests,
            replies,
            #[cfg(test)]
            memory: None,
            #[cfg(test)]
            test_replies: Default::default(),
        }
    }

    pub fn send(&mut self, request: Request) -> Result<(), &'static str> {
        #[cfg(test)]
        if let Some(store) = self.memory.as_mut() {
            self.test_replies
                .push_back(store.apply(request).map_err(report));
            return Ok(());
        }
        self.requests
            .send(request)
            .map_err(|_| "Workspace storage is unavailable. Restart Wayfinder and try again.")
    }

    pub fn poll(&mut self) -> Option<Reply> {
        #[cfg(test)]
        if let Some(reply) = self.test_replies.pop_front() {
            return Some(reply);
        }
        match self.replies.try_recv() {
            Ok(reply) => Some(reply),
            Err(mpsc::TryRecvError::Empty) => None,
            Err(mpsc::TryRecvError::Disconnected) => Some(Err(
                "Workspace storage is unavailable. Restart Wayfinder and try again.".into(),
            )),
        }
    }

    #[cfg(test)]
    pub fn in_memory() -> Self {
        Self::in_memory_with_artifacts(None)
    }

    #[cfg(test)]
    pub fn in_memory_with_artifacts(artifact_root: Option<PathBuf>) -> Self {
        let (requests, _) = mpsc::channel();
        let (_, replies) = mpsc::sync_channel(1);
        let store = Store {
            db: Connection::open_in_memory().unwrap(),
            _owner: None,
            artifact_root,
        };
        store.initialize().unwrap();
        Self {
            requests,
            replies,
            test_replies: [store.snapshot().map_err(report)].into(),
            memory: Some(store),
        }
    }
}

pub(crate) struct Store {
    pub(crate) db: Connection,
    _owner: Option<File>,
    artifact_root: Option<PathBuf>,
}

impl Store {
    pub(crate) fn open(root: &Path) -> StoreResult<Self> {
        fs::create_dir_all(root)?;
        let owner = OpenOptions::new()
            .read(true)
            .write(true)
            .create(true)
            .truncate(false)
            .open(root.join("workspace-store.lock"))?;
        match owner.try_lock() {
            Ok(()) => {}
            Err(std::fs::TryLockError::WouldBlock) => {
                return Err("This workspace is open in another Wayfinder instance. Close the other copy, including any running in the Windows tray, then choose Retry.".into());
            }
            Err(std::fs::TryLockError::Error(error)) => return Err(error.into()),
        }
        let store = Self {
            db: Connection::open(root.join("workspaces.sqlite3"))?,
            _owner: Some(owner),
            artifact_root: Some(root.to_owned()),
        };
        store.initialize()?;
        crate::library::initialize_copy_tasks(&store.db)?;
        if crate::library::discard_unpublished(&store.db, root).is_err() {
            eprintln!("Wayfinder could not finish cleaning unpublished Library revisions.");
        }
        if meeting_artifacts::discard_unpublished(&store.db, root).is_err() {
            eprintln!("Wayfinder could not finish cleaning up unpublished meeting artifacts.");
        }
        Ok(store)
    }

    fn initialize(&self) -> StoreResult<()> {
        self.db.busy_timeout(Duration::from_secs(2))?;
        self.db.pragma_update(None, "foreign_keys", true)?;
        let version: i64 = self
            .db
            .pragma_query_value(None, "user_version", |row| row.get(0))?;
        if version > 3 {
            return Err("Workspace schema is newer than this build".into());
        }
        let integrity: String = self
            .db
            .query_row("PRAGMA quick_check(1)", [], |row| row.get(0))?;
        if integrity != "ok" {
            return Err("Workspace database failed its integrity check".into());
        }
        if self._owner.is_some() {
            let journal: String = self
                .db
                .query_row("PRAGMA journal_mode=WAL", [], |row| row.get(0))?;
            if journal != "wal" {
                return Err("Workspace database could not enable WAL".into());
            }
            self.db.pragma_update(None, "synchronous", "FULL")?;
        }
        if version == 0 {
            self.db
                .execute_batch(include_str!("../db/migrations/0001_home_workspaces.sql"))?;
        }
        if version < 2 {
            self.db
                .execute_batch(include_str!("../db/migrations/0002_meeting_artifacts.sql"))?;
        }
        if version < 3 {
            self.db
                .execute_batch(include_str!("../db/migrations/0003_workspace_library.sql"))?;
        }
        Ok(())
    }

    pub(crate) fn snapshot(&self) -> StoreResult<Snapshot> {
        read_snapshot(&self.db)
    }

    pub(crate) fn apply(&mut self, request: Request) -> StoreResult<Snapshot> {
        let now = i64::try_from(SystemTime::now().duration_since(UNIX_EPOCH)?.as_millis())?;
        let management = match request {
            Request::Library(command) => Some(ManagementReply::Library(crate::library::execute(
                &mut self.db,
                self.artifact_root
                    .as_deref()
                    .ok_or("Library storage is unavailable.")?,
                command,
                now,
            )?)),
            Request::Workspace(command) => Some(ManagementReply::Workspace(
                crate::workspace_organisation::execute(&mut self.db, command, now)?,
            )),
            Request::ImportLibrary { workspace, source } => {
                Some(ManagementReply::Library(crate::library::import(
                    &mut self.db,
                    self.artifact_root
                        .as_deref()
                        .ok_or("Library storage is unavailable.")?,
                    &workspace,
                    &source,
                    now,
                )?))
            }
            Request::ExportLibrary {
                workspace,
                id,
                revision,
                destination,
            } => {
                crate::library::export(
                    &self.db,
                    self.artifact_root
                        .as_deref()
                        .ok_or("Library storage is unavailable.")?,
                    &workspace,
                    &id,
                    revision,
                    &destination,
                )?;
                Some(ManagementReply::Library(crate::library::Reply {
                    message: Some("Exported a verified copy.".into()),
                    ..Default::default()
                }))
            }
            other => return self.apply_workspace(other),
        };
        let mut snapshot = self.snapshot()?;
        snapshot.management = management;
        Ok(snapshot)
    }

    fn apply_workspace(&mut self, request: Request) -> StoreResult<Snapshot> {
        if matches!(request, Request::Refresh) {
            return self.snapshot();
        }
        let root = self.artifact_root.as_deref();
        let tx = self
            .db
            .transaction_with_behavior(TransactionBehavior::Immediate)?;
        let now = i64::try_from(SystemTime::now().duration_since(UNIX_EPOCH)?.as_millis())?;
        let id = match request {
            Request::Refresh => {
                unreachable!("Refresh reads the snapshot before opening a write transaction")
            }
            Request::Create(name) => {
                let name = name.trim();
                if name.is_empty()
                    || name.chars().count() > 48
                    || name.chars().any(char::is_control)
                {
                    return Err("Enter a workspace name between 1 and 48 characters.".into());
                }
                let id: String = tx.query_row(
                    "INSERT INTO workspace (id, name, name_key, created_at_ms) VALUES (lower(hex(randomblob(16))), ?, ?, ?) RETURNING id",
                    params![name, name.to_lowercase(), now],
                    |row| row.get(0),
                )?;
                record(&tx, &id, "workspace_created", "Workspace created", now)?;
                tx.execute(
                    "INSERT INTO workspace_organisation(workspace_id) VALUES (?)",
                    [&id],
                )?;
                id
            }
            Request::Select(id) => id,
            Request::Delete { id, confirmation } => {
                delete_workspace(&tx, &id, &confirmation)?;
                let snapshot = read_snapshot(&tx)?;
                tx.commit()?;
                return Ok(snapshot);
            }
            Request::ImportMeetingArtifact { workspace, source } => {
                let root = root.ok_or(ArtifactError("Artifact storage is unavailable."))?;
                meeting_artifacts::publish(&tx, root, &workspace, &source, now)?;
                crate::library::adopt_legacy(&tx)?;
                record(
                    &tx,
                    &workspace,
                    "artifact_imported",
                    "Imported a meeting text artifact",
                    now,
                )?;
                let snapshot = read_snapshot(&tx)?;
                tx.commit()?;
                return Ok(snapshot);
            }
            Request::PreviewMeetingArtifact { workspace, id } => {
                let root = root.ok_or(ArtifactError("Artifact storage is unavailable."))?;
                let preview = meeting_artifacts::preview(&tx, root, &workspace, id)?;
                let mut snapshot = read_snapshot(&tx)?;
                snapshot.artifact_preview = Some(preview);
                return Ok(snapshot);
            }
            Request::Library(_)
            | Request::Workspace(_)
            | Request::ImportLibrary { .. }
            | Request::ExportLibrary { .. } => unreachable!(),
        };
        let active: Option<String> = tx.query_row(
            "SELECT workspace_id FROM home_selection WHERE singleton = 1",
            [],
            |row| row.get(0),
        )?;
        if active.as_deref() != Some(id.as_str()) {
            tx.execute(
                "UPDATE home_selection SET workspace_id = ? WHERE singleton = 1",
                [&id],
            )?;
            record(&tx, &id, "workspace_selected", "Workspace selected", now)?;
        }
        let snapshot = read_snapshot(&tx)?;
        tx.commit()?;
        Ok(snapshot)
    }
}

fn delete_workspace(db: &Connection, id: &str, confirmation: &str) -> StoreResult<()> {
    let name: Option<String> = db
        .query_row(
            "SELECT name FROM workspace WHERE id = ? AND state = 'active'",
            [id],
            |row| row.get(0),
        )
        .optional()?;
    if name.as_deref() != Some(confirmation) {
        return Err(DeletionError(
            "The workspace name has changed or the workspace is unavailable.",
        )
        .into());
    }
    let has_content: bool = db.query_row(
        "SELECT EXISTS(SELECT 1 FROM task WHERE workspace_id = ?1)
             OR EXISTS(SELECT 1 FROM conversation WHERE workspace_id = ?1)
             OR EXISTS(SELECT 1 FROM meeting_artifact WHERE workspace_id = ?1)
             OR EXISTS(SELECT 1 FROM library_item WHERE workspace_id = ?1)",
        [id],
        |row| row.get(0),
    )?;
    if has_content {
        return Err(DeletionError(
            "This workspace contains tasks, conversations, or artifacts and cannot be deleted in this build.",
        )
        .into());
    }
    let must_switch: bool = db.query_row(
        "SELECT EXISTS(SELECT 1 FROM home_selection WHERE workspace_id = ?1)
            AND EXISTS(SELECT 1 FROM workspace WHERE id <> ?1 AND state = 'active')",
        [id],
        |row| row.get(0),
    )?;
    if must_switch {
        return Err(
            DeletionError("Switch to another workspace before deleting the current one.").into(),
        );
    }
    db.execute(
        "UPDATE home_selection SET workspace_id = NULL WHERE workspace_id = ?",
        [id],
    )?;
    db.execute("DELETE FROM activity_event WHERE workspace_id = ?", [id])?;
    db.execute("DELETE FROM workspace WHERE id = ?", [id])?;
    Ok(())
}

pub(crate) fn app_path() -> StoreResult<PathBuf> {
    if let Some(root) = std::env::var_os("WAYFINDER_DESKTOP_DATA") {
        let root = PathBuf::from(root);
        if !root.is_absolute() {
            return Err("WAYFINDER_DESKTOP_DATA must be an absolute path.".into());
        }
        return Ok(root);
    }
    let base = std::env::var_os("LOCALAPPDATA")
        .filter(|path| !path.is_empty())
        .ok_or("No local application data directory is available")?;
    Ok(PathBuf::from(base).join("Wayfinder"))
}

fn record(db: &Connection, id: &str, kind: &str, summary: &str, now: i64) -> rusqlite::Result<()> {
    db.execute(
        "INSERT INTO activity_event (workspace_id, id, kind, redacted_summary, recorded_at_ms) VALUES (?, lower(hex(randomblob(16))), ?, ?, ?)",
        params![id, kind, summary, now],
    )?;
    Ok(())
}

fn read_snapshot(db: &Connection) -> StoreResult<Snapshot> {
    let workspaces = db
        .prepare(include_str!("../db/queries/list_workspaces.sql"))?
        .query_map([], |row| {
            Ok(WorkspaceRow {
                id: row.get(0)?,
                name: row.get(1)?,
                selected: row.get(2)?,
            })
        })?
        .collect::<rusqlite::Result<Vec<_>>>()?;
    let global_activity = events(db, None)?;
    let selected = workspaces.iter().find(|row| row.selected);
    let mut tasks = Vec::new();
    let mut workspace_activity = Vec::new();
    let mut artifacts = Vec::new();
    if let Some(workspace) = selected {
        artifacts = meeting_artifacts::list(db, &workspace.id)?;
        workspace_activity = events(db, Some(&workspace.id))?;
        let mut query = db.prepare(include_str!("../db/queries/home_tasks.sql"))?;
        for state in [
            "running",
            "needs_attention",
            "completed",
            "queued",
            "paused",
            "failed",
            "cancelled",
        ] {
            let rows = query.query_map(params![workspace.id, state, 100], |row| {
                Ok(TaskRow {
                    id: row.get(0)?,
                    title: row.get(1)?,
                    state: row.get(2)?,
                    stage: row.get(3)?,
                    recorded: row.get(6)?,
                    conversation: row.get(7)?,
                })
            })?;
            tasks.extend(rows.collect::<rusqlite::Result<Vec<_>>>()?);
        }
    }
    Ok(Snapshot {
        library: if let Some(workspace) = selected {
            crate::library::list(
                db,
                &crate::library::Query {
                    workspace: Some(workspace.id.clone()),
                    ..Default::default()
                },
            )?
            .items
        } else {
            vec![]
        },
        organisation: crate::workspace_organisation::list(db)?,
        workspaces,
        global_activity,
        workspace_activity,
        tasks,
        artifacts,
        artifact_preview: None,
        management: None,
    })
}

fn events(db: &Connection, workspace: Option<&str>) -> rusqlite::Result<Vec<ActivityEvent>> {
    let mut query = db.prepare(
        "SELECT w.name, e.kind, e.redacted_summary,
                coalesce(strftime('%Y-%m-%d %H:%M:%S', e.recorded_at_ms / 1000, 'unixepoch', 'localtime'), 'Time unavailable'), e.workspace_id || ':' || e.id, e.task_id
         FROM activity_event e JOIN workspace w ON w.id = e.workspace_id AND w.state = 'active'
         WHERE (?1 IS NULL OR e.workspace_id = ?1)
         ORDER BY e.recorded_at_ms DESC, e.rowid DESC LIMIT ?2",
    )?;
    query
        .query_map(params![workspace, ACTIVITY_LIMIT], |row| {
            Ok(ActivityEvent {
                workspace: row.get(0)?,
                kind: row.get(1)?,
                summary: row.get(2)?,
                when: row.get(3)?,
                id: row.get(4)?,
                task_id: row.get(5)?,
            })
        })?
        .collect()
}

pub(crate) fn report(error: Box<dyn std::error::Error>) -> String {
    if let Some(error) = error.downcast_ref::<ArtifactError>() {
        return error.to_string();
    }
    if let Some(error) = error.downcast_ref::<DeletionError>() {
        return error.to_string();
    }
    if let Some(rusqlite::Error::SqliteFailure(code, _)) = error.downcast_ref::<rusqlite::Error>()
        && code.extended_code == rusqlite::ffi::SQLITE_CONSTRAINT_UNIQUE
    {
        return "A workspace with this name already exists.".into();
    }
    eprintln!("Wayfinder workspace storage: {error}");
    if error.downcast_ref::<rusqlite::Error>().is_none()
        && error.downcast_ref::<std::io::Error>().is_none()
    {
        return error.to_string();
    }
    "Could not update workspace data. Try again.".into()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn meeting_text_survives_reopen_and_preview_is_scoped() {
        let root = std::env::temp_dir().join(format!(
            "wayfinder-artifact-test-{}-{}",
            std::process::id(),
            SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        fs::create_dir(&root).unwrap();
        let mut store = Store::open(&root).unwrap();
        let first = store
            .apply(Request::Create("First".into()))
            .unwrap()
            .workspaces
            .remove(0)
            .id;
        let notes = root.join("meeting-notes.txt");
        fs::write(&notes, "Review the supplier report.").unwrap();
        let published = store
            .apply(Request::ImportMeetingArtifact {
                workspace: first.clone(),
                source: notes.clone(),
            })
            .unwrap();
        let id = published.artifacts[0].id.clone();
        assert_eq!(published.artifacts[0].name, "meeting-notes.txt");
        assert!(
            published
                .workspace_activity
                .iter()
                .any(|entry| entry.kind == "artifact_imported")
        );
        assert!(
            store
                .apply(Request::Delete {
                    id: first.clone(),
                    confirmation: "First".into()
                })
                .is_err()
        );
        let second = store.apply(Request::Create("Second".into())).unwrap();
        assert!(second.artifacts.is_empty());
        let second_id = second
            .workspaces
            .iter()
            .find(|workspace| workspace.selected)
            .unwrap()
            .id
            .clone();
        assert!(
            store
                .apply(Request::ImportMeetingArtifact {
                    workspace: first.clone(),
                    source: notes.clone()
                })
                .is_err()
        );
        assert!(
            store
                .apply(Request::PreviewMeetingArtifact {
                    workspace: second_id,
                    id: id.clone()
                })
                .is_err()
        );
        store.apply(Request::Select(first.clone())).unwrap();
        let binary = root.join("invalid.txt");
        fs::write(&binary, [0, 255]).unwrap();
        assert!(
            store
                .apply(Request::ImportMeetingArtifact {
                    workspace: first.clone(),
                    source: binary
                })
                .is_err()
        );
        assert_eq!(store.snapshot().unwrap().artifacts.len(), 1);
        fs::remove_file(notes).unwrap();
        let orphan = root
            .join("meeting-artifacts")
            .join("ffffffffffffffffffffffffffffffff.txt");
        fs::write(&orphan, "unpublished").unwrap();
        drop(store);

        let mut reopened = Store::open(&root).unwrap();
        assert!(!orphan.exists());
        let state = reopened
            .apply(Request::PreviewMeetingArtifact {
                workspace: first,
                id,
            })
            .unwrap();
        assert_eq!(
            state.artifact_preview.unwrap().text,
            "Review the supplier report."
        );
        drop(reopened);
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn refreshing_reads_new_task_status_in_the_selected_workspace() {
        let mut client = StoreClient::in_memory();
        let store = client.memory.as_mut().unwrap();
        let older = store
            .apply(Request::Create("Other".into()))
            .unwrap()
            .workspaces
            .remove(0);
        let selected = store
            .apply(Request::Create("Current".into()))
            .unwrap()
            .workspaces
            .into_iter()
            .find(|workspace| workspace.selected)
            .unwrap();
        for workspace in [&older.id, &selected.id] {
            store.db.execute(
                "INSERT INTO task (workspace_id, id, title, state, stage, persistence_class, created_at_ms)
                 VALUES (?1, 'task', ?1, 'running', 'Preparing files', 'durable', 0)",
                [workspace],
            ).unwrap();
        }
        let refreshed = store.apply(Request::Refresh).unwrap();
        assert_eq!(refreshed.tasks.len(), 1);
        assert_eq!(refreshed.tasks[0].title, selected.id);
        assert_eq!(refreshed.tasks[0].stage.as_deref(), Some("Preparing files"));
        store
            .db
            .execute(
                "UPDATE task SET state = 'completed' WHERE workspace_id = ?1",
                [&selected.id],
            )
            .unwrap();
        let refreshed = store.apply(Request::Refresh).unwrap();
        assert_eq!(refreshed.tasks[0].state, "completed");
    }

    #[test]
    fn deletion_checks_confirmation_selection_and_content() {
        let mut client = StoreClient::in_memory();
        let store = client.memory.as_mut().unwrap();
        let alpha = store
            .apply(Request::Create("Alpha".into()))
            .unwrap()
            .workspaces
            .remove(0);
        let beta = store
            .apply(Request::Create("Beta".into()))
            .unwrap()
            .workspaces
            .into_iter()
            .find(|row| row.selected)
            .unwrap();
        let delete = |row: &WorkspaceRow, confirmation: &str| Request::Delete {
            id: row.id.clone(),
            confirmation: confirmation.into(),
        };
        assert!(store.apply(delete(&alpha, "alpha")).is_err());
        assert!(store.apply(delete(&beta, "Beta")).is_err());
        store
            .db
            .execute(
                "INSERT INTO conversation VALUES (?, 'c', 'Example', 0)",
                [&alpha.id],
            )
            .unwrap();
        assert!(store.apply(delete(&alpha, "Alpha")).is_err());
        assert_eq!(store.snapshot().unwrap().global_activity.len(), 4);
        store
            .db
            .execute(
                "DELETE FROM conversation WHERE workspace_id = ?",
                [&alpha.id],
            )
            .unwrap();
        let remaining = store.apply(delete(&alpha, "Alpha")).unwrap();
        assert_eq!(remaining.workspaces.len(), 1);
        assert!(remaining.workspaces[0].selected);
        assert_eq!(remaining.global_activity.len(), 2);
        assert!(
            remaining
                .global_activity
                .iter()
                .all(|event| event.workspace == "Beta")
        );
        let empty = store.apply(delete(&beta, "Beta")).unwrap();
        assert!(empty.workspaces.is_empty());
        assert!(empty.global_activity.is_empty());
    }

    #[test]
    fn workspace_selection_and_scoped_activity_survive_reopen() {
        let root = std::env::temp_dir().join(format!(
            "wayfinder-workspace-test-{}-{}",
            std::process::id(),
            SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        fs::create_dir(&root).unwrap();
        let mut store = Store::open(&root).unwrap();
        assert!(Store::open(&root).is_err());
        let initial = store.snapshot().unwrap();
        assert!(initial.workspaces.is_empty());
        let alpha = store.apply(Request::Create("Alpha".into())).unwrap();
        let alpha_id = alpha.workspaces[0].id.clone();
        let beta = store.apply(Request::Create("Beta".into())).unwrap();
        assert_eq!(beta.workspace_activity.len(), 2);
        assert!(
            beta.workspace_activity
                .iter()
                .all(|event| event.workspace == "Beta")
        );
        assert!(store.apply(Request::Create(" alpha ".into())).is_err());
        assert!(store.apply(Request::Select("missing".into())).is_err());
        store.apply(Request::Select(alpha_id.clone())).unwrap();
        let times = store.apply(Request::Select(alpha_id.clone())).unwrap();
        assert_eq!(times.workspace_activity.len(), 3);
        drop(store);

        let store = Store::open(&root).unwrap();
        let reopened = store.snapshot().unwrap();
        assert_eq!(
            reopened
                .workspaces
                .iter()
                .find(|row| row.selected)
                .unwrap()
                .id,
            alpha_id
        );
        assert_eq!(reopened.global_activity.len(), 5);
        assert!(
            reopened
                .workspace_activity
                .iter()
                .all(|event| event.workspace == "Alpha")
        );
        assert_eq!(
            store
                .db
                .query_row("SELECT sqlite_version()", [], |row| row.get::<_, String>(0))
                .unwrap(),
            "3.51.3"
        );
        drop(store);
        fs::remove_file(root.join("workspaces.sqlite3")).unwrap();
        fs::remove_file(root.join("workspace-store.lock")).unwrap();
        fs::remove_dir(root).unwrap();
    }
}
