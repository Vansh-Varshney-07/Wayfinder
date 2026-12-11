use super::*;
use crate::{
    workspace_organisation::{self, Command as W},
    workspace_store::{Request, Store},
};
use std::time::{SystemTime, UNIX_EPOCH};

struct Fixture {
    store: Store,
    root: PathBuf,
    workspace: String,
}
impl Fixture {
    fn new() -> Self {
        let root = std::env::temp_dir().join(format!(
            "wayfinder-library-{}-{}",
            std::process::id(),
            SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        let mut store = Store::open(&root).unwrap();
        let workspace = store
            .apply(Request::Create("Research".into()))
            .unwrap()
            .workspaces
            .into_iter()
            .find(|w| w.selected)
            .unwrap()
            .id;
        Self {
            store,
            root,
            workspace,
        }
    }
    fn run(&mut self, c: Command) -> Reply {
        execute(&mut self.store.db, &self.root, c, 100_000).unwrap()
    }
    fn create(&mut self) -> Document {
        let workspace = self.workspace.clone();
        self.run(Command::Create {
            workspace,
            name: "Plan".into(),
            format: "md".into(),
            collection: None,
        })
        .document
        .unwrap()
    }
    fn save(&mut self, doc: &Document, text: &str, now: i64) -> Result<Reply> {
        execute(
            &mut self.store.db,
            &self.root,
            Command::Save {
                workspace: doc.item.workspace.clone(),
                id: doc.item.id.clone(),
                revision: doc.item.revision,
                name: doc.item.name.clone(),
                text: text.into(),
                session: "test-session".into(),
            },
            now,
        )
    }
}
impl Drop for Fixture {
    fn drop(&mut self) { /* Windows SQLite handles close with the fixture; temporary roots remain isolated. */
    }
}

#[test]
fn revisions_conflicts_and_drafts_survive_reopen() {
    let mut f = Fixture::new();
    let original = f.create();
    let saved = f
        .save(&original, "<script>plain text</script> # Plan", 100_000)
        .unwrap()
        .document
        .unwrap();
    assert!(f.save(&original, "my conflicting draft", 100_001).is_err());
    let reopened = f.run(Command::Open {
        workspace: f.workspace.clone(),
        id: original.item.id.clone(),
    });
    assert_eq!(reopened.document.unwrap().text, saved.text);
    assert_eq!(reopened.draft.unwrap().text, "my conflicting draft");
    let root = f.root.clone();
    let workspace = f.workspace.clone();
    let id = original.item.id.clone();
    drop(f);
    let mut store = Store::open(&root).unwrap();
    let reply = execute(
        &mut store.db,
        &root,
        Command::Open { workspace, id },
        100_002,
    )
    .unwrap();
    assert_eq!(reply.draft.unwrap().revision, original.item.revision);
    assert_eq!(reply.document.unwrap().text, saved.text);
}

#[test]
fn history_restore_makes_new_revision_and_search_indexes_content() {
    let mut f = Fixture::new();
    let first = f.create();
    let saved = f
        .save(&first, "orchid notebook", 100_000)
        .unwrap()
        .document
        .unwrap();
    let latest = f
        .save(&saved, "violet notebook", 100_500)
        .unwrap()
        .document
        .unwrap();
    let versions = f
        .run(Command::History {
            workspace: f.workspace.clone(),
            id: first.item.id.clone(),
        })
        .versions;
    assert_eq!(versions.len(), 2); // Created + one editing checkpoint, not one per keystroke.
    let restored = f
        .run(Command::RestoreVersion {
            workspace: f.workspace.clone(),
            id: first.item.id.clone(),
            version: first.item.version.clone(),
            revision: latest.item.revision,
        })
        .document
        .unwrap();
    assert_eq!(restored.text, "");
    assert!(restored.item.revision > latest.item.revision);
    assert_ne!(restored.item.version, first.item.version);
    let saved = f
        .save(&restored, "orchid notebook", 160_000)
        .unwrap()
        .document
        .unwrap();
    assert_eq!(
        list(
            &f.store.db,
            &Query {
                workspace: Some(f.workspace.clone()),
                search: "orchid".into(),
                ..Default::default()
            }
        )
        .unwrap()
        .items[0]
            .id,
        saved.item.id
    );
    assert!(
        list(
            &f.store.db,
            &Query {
                workspace: Some(f.workspace.clone()),
                search: "\" OR * NEAR(".into(),
                ..Default::default()
            }
        )
        .is_ok()
    );
}

#[test]
fn collections_are_virtual_scoped_and_acyclic_and_trash_restores_membership() {
    let mut f = Fixture::new();
    let doc = f.create();
    let w = f.workspace.clone();
    let a = f
        .run(Command::Collection {
            workspace: w.clone(),
            id: None,
            name: "Plans".into(),
            parent: None,
        })
        .id
        .unwrap();
    let b = f
        .run(Command::Collection {
            workspace: w.clone(),
            id: None,
            name: "Drafts".into(),
            parent: Some(a.clone()),
        })
        .id
        .unwrap();
    assert!(
        execute(
            &mut f.store.db,
            &f.root,
            Command::Collection {
                workspace: w.clone(),
                id: Some(a.clone()),
                name: "Plans".into(),
                parent: Some(b.clone())
            },
            100_000
        )
        .is_err()
    );
    f.run(Command::Membership {
        workspace: w.clone(),
        id: doc.item.id.clone(),
        collection: b.clone(),
        included: true,
    });
    f.run(Command::Trash {
        workspace: w.clone(),
        ids: vec![doc.item.id.clone()],
    });
    assert!(
        list(
            &f.store.db,
            &Query {
                workspace: Some(w.clone()),
                ..Default::default()
            }
        )
        .unwrap()
        .items
        .is_empty()
    );
    f.run(Command::Restore {
        workspace: w.clone(),
        ids: vec![doc.item.id.clone()],
    });
    let restored = f
        .run(Command::Open {
            workspace: w.clone(),
            id: doc.item.id.clone(),
        })
        .document
        .unwrap();
    assert_eq!(restored.item.collections, vec![b]);
    assert_eq!(restored.item.version, doc.item.version);
    f.run(Command::RemoveCollection {
        workspace: w.clone(),
        id: a,
    });
    assert!(
        f.run(Command::Open {
            workspace: w,
            id: doc.item.id
        })
        .document
        .unwrap()
        .item
        .collections
        .is_empty()
    );
}

#[test]
fn workspace_scope_archive_and_copy_preserve_source() {
    let mut f = Fixture::new();
    let doc = f.create();
    let saved = f
        .save(&doc, "private workspace content", 100_000)
        .unwrap()
        .document
        .unwrap();
    let source = f.workspace.clone();
    let other = f
        .store
        .apply(Request::Create("Writing".into()))
        .unwrap()
        .workspaces
        .into_iter()
        .find(|w| w.selected)
        .unwrap()
        .id;
    assert!(
        execute(
            &mut f.store.db,
            &f.root,
            Command::Open {
                workspace: other.clone(),
                id: doc.item.id.clone()
            },
            100_000
        )
        .is_err()
    );
    assert!(f.save(&saved, "should not publish", 100_001).is_err());
    f.store.apply(Request::Select(source.clone())).unwrap();
    let copy = f
        .run(Command::Transfer {
            workspace: source.clone(),
            id: doc.item.id.clone(),
            destination: other.clone(),
            moving: false,
            revision: saved.item.revision,
        })
        .id
        .unwrap();
    assert_ne!(copy, doc.item.id);
    assert_eq!(
        f.run(Command::Open {
            workspace: other.clone(),
            id: copy
        })
        .document
        .unwrap()
        .text,
        saved.text
    );
    workspace_organisation::execute(
        &mut f.store.db,
        W::Open {
            id: other.clone(),
            section: Some("files".into()),
        },
        100_000,
    )
    .unwrap();
    assert_eq!(
        f.store
            .snapshot()
            .unwrap()
            .workspaces
            .iter()
            .find(|w| w.selected)
            .unwrap()
            .id,
        source
    );
    assert!(
        workspace_organisation::execute(
            &mut f.store.db,
            W::Archive {
                id: source.clone(),
                replacement: None
            },
            100_000
        )
        .is_err()
    );
    workspace_organisation::execute(
        &mut f.store.db,
        W::Archive {
            id: source.clone(),
            replacement: Some(other.clone()),
        },
        100_000,
    )
    .unwrap();
    assert_eq!(list(&f.store.db, &Query::default()).unwrap().total, 1);
    assert_eq!(
        list(
            &f.store.db,
            &Query {
                workspace: Some(source.clone()),
                ..Default::default()
            }
        )
        .unwrap()
        .items
        .len(),
        1
    );
    let detail = workspace_organisation::execute(
        &mut f.store.db,
        W::Open {
            id: other,
            section: None,
        },
        100_001,
    )
    .unwrap()
    .detail
    .unwrap();
    assert_eq!(detail.workspace.section, "files");
}

#[test]
fn external_changes_and_export_overwrite_are_rejected() {
    let mut f = Fixture::new();
    let doc = f.create();
    let saved = f
        .save(&doc, "verified bytes", 100_000)
        .unwrap()
        .document
        .unwrap();
    let output = f.root.join("export.md");
    export(
        &f.store.db,
        &f.root,
        &f.workspace,
        &doc.item.id,
        saved.item.revision,
        &output,
    )
    .unwrap();
    assert_eq!(fs::read_to_string(&output).unwrap(), "verified bytes");
    fs::write(&output, "existing user file").unwrap();
    assert!(
        export(
            &f.store.db,
            &f.root,
            &f.workspace,
            &doc.item.id,
            saved.item.revision,
            &output
        )
        .is_err()
    );
    assert_eq!(fs::read_to_string(output).unwrap(), "existing user file");
    let path: String = f
        .store
        .db
        .query_row(
            "SELECT relative_path FROM library_version WHERE id=?",
            [&saved.item.version],
            |r| r.get(0),
        )
        .unwrap();
    fs::write(f.root.join(path), "external bytes").unwrap();
    assert!(f.save(&saved, "keep my draft", 100_001).is_err());
    let body: String = f
        .store
        .db
        .query_row(
            "SELECT body FROM library_draft WHERE workspace_id=? AND item_id=?",
            params![f.workspace, doc.item.id],
            |r| r.get(0),
        )
        .unwrap();
    assert_eq!(body, "keep my draft");
    let recovery = f.run(Command::Open {
        workspace: f.workspace.clone(),
        id: doc.item.id.clone(),
    });
    assert!(recovery.document.unwrap().warning.is_some());
    assert_eq!(recovery.draft.unwrap().text, "keep my draft");
    let copy = f
        .run(Command::RecoverCopy {
            source_workspace: f.workspace.clone(),
            id: doc.item.id.clone(),
            destination: f.workspace.clone(),
            name: "Recovered plan".into(),
            text: "keep my draft".into(),
        })
        .document
        .unwrap();
    assert_ne!(copy.item.id, doc.item.id);
    assert_eq!(copy.text, "keep my draft");
    assert!(validate_text(&"x".repeat(MAX_BYTES + 1)).is_err());
    assert!(validate_text("binary\0content").is_err());
    assert!(managed_path(&f.root, "../escape.txt").is_err());
}

#[test]
fn migration_adopts_legacy_identity_without_moving_bytes() {
    let root = std::env::temp_dir().join(format!(
        "wayfinder-library-migration-{}",
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    fs::create_dir_all(root.join("meeting-artifacts")).unwrap();
    let w = "a".repeat(32);
    let id = "b".repeat(32);
    let text = "old meeting content";
    let db = Connection::open(root.join("workspaces.sqlite3")).unwrap();
    db.execute_batch(include_str!("../db/migrations/0001_home_workspaces.sql"))
        .unwrap();
    db.execute_batch(include_str!("../db/migrations/0002_meeting_artifacts.sql"))
        .unwrap();
    db.execute(
        "INSERT INTO workspace VALUES (?,'Old workspace','old workspace','active',1)",
        [&w],
    )
    .unwrap();
    db.execute("UPDATE home_selection SET workspace_id=?", [&w])
        .unwrap();
    db.execute(
        "INSERT INTO meeting_artifact VALUES (?,?,'meeting.txt',?,1)",
        params![w, id, text.len() as i64],
    )
    .unwrap();
    fs::write(root.join(format!("meeting-artifacts/{id}.txt")), text).unwrap();
    drop(db);
    let mut store = Store::open(&root).unwrap();
    let reply = execute(
        &mut store.db,
        &root,
        Command::Open {
            workspace: w.clone(),
            id: id.clone(),
        },
        100_000,
    )
    .unwrap();
    assert_eq!(reply.document.unwrap().text, text);
    assert!(root.join(format!("meeting-artifacts/{id}.txt")).exists());
    assert_eq!(
        store
            .db
            .pragma_query_value::<i64, _>(None, "user_version", |r| r.get(0))
            .unwrap(),
        3
    );
    assert_eq!(
        list(
            &store.db,
            &Query {
                workspace: Some(w),
                search: "content".into(),
                ..Default::default()
            }
        )
        .unwrap()
        .items
        .len(),
        1
    );
}
