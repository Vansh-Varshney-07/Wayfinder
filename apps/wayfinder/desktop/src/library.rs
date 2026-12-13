//! Workspace-scoped document metadata and immutable managed-file revisions.
//! Both desktop shells call this module through the existing database owner.
use std::{
    fs::{self, OpenOptions},
    io::{Read, Write},
    path::{Component, Path, PathBuf},
};

use rusqlite::{Connection, OptionalExtension, TransactionBehavior, params};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

#[cfg(test)]
#[path = "library_tests.rs"]
mod tests;

pub type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;
#[path = "copy_tasks.rs"]
mod copy_tasks;
pub(crate) use copy_tasks::initialize as initialize_copy_tasks;

pub const MAX_BYTES: usize = 1_048_576;
const PAGE_SIZE: usize = 100;

/// The exclusive root owner may reclaim unreferenced generated revisions.
/// Legacy imports, links, unknown names and user-selected export files are untouched.
pub fn discard_unpublished(db: &Connection, root: &Path) -> Result<()> {
    let base = managed_path(root, "library")?;
    if !base.exists() {
        return Ok(());
    }
    let mut inspected = 0;
    for workspace in fs::read_dir(base)? {
        let workspace = workspace?;
        if !id_valid(&workspace.file_name().to_string_lossy())
            || reject_link(&workspace.metadata()?).is_err()
            || !workspace.file_type()?.is_dir()
        {
            continue;
        }
        for item in fs::read_dir(workspace.path())? {
            let item = item?;
            if !id_valid(&item.file_name().to_string_lossy())
                || reject_link(&item.metadata()?).is_err()
                || !item.file_type()?.is_dir()
            {
                continue;
            }
            for file in fs::read_dir(item.path())? {
                inspected += 1;
                if inspected > 512 {
                    return Ok(());
                }
                let file = file?;
                let path = file.path();
                let metadata = fs::symlink_metadata(&path)?;
                if !metadata.is_file() || reject_link(&metadata).is_err() {
                    continue;
                }
                let stem = path
                    .file_stem()
                    .and_then(|s| s.to_str())
                    .unwrap_or_default();
                if !id_valid(stem)
                    || !matches!(
                        path.extension().and_then(|s| s.to_str()),
                        Some("txt" | "md")
                    )
                {
                    continue;
                }
                let relative = path
                    .strip_prefix(root)?
                    .to_string_lossy()
                    .replace('\\', "/");
                if !db.query_row(
                    "SELECT EXISTS(SELECT 1 FROM library_version WHERE relative_path=?)",
                    [&relative],
                    |r| r.get::<_, bool>(0),
                )? {
                    fs::remove_file(managed_path(root, &relative)?)?;
                }
            }
        }
    }
    Ok(())
}

pub fn adopt_legacy(db: &Connection) -> Result<()> {
    db.execute_batch("INSERT OR IGNORE INTO library_item(workspace_id,id,name,format,origin,source_name,created_at_ms,updated_at_ms,current_version)
        SELECT workspace_id,id,name,'txt','imported',name,created_at_ms,created_at_ms,id FROM meeting_artifact;
        INSERT OR IGNORE INTO library_version(workspace_id,item_id,id,sequence,name,relative_path,byte_count,created_at_ms,reason,edit_group)
        SELECT workspace_id,id,id,1,name,'meeting-artifacts/'||id||'.txt',byte_count,created_at_ms,'Imported meeting text',id FROM meeting_artifact;
        INSERT INTO library_search(workspace_id,item_id,name,body)
        SELECT m.workspace_id,m.id,m.name,'' FROM meeting_artifact m WHERE NOT EXISTS(SELECT 1 FROM library_search s WHERE s.workspace_id=m.workspace_id AND s.item_id=m.id);")?;
    Ok(())
}

#[derive(Clone, Debug, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct Query {
    pub workspace: Option<String>,
    pub search: String,
    pub view: String,
    pub collection: Option<String>,
    pub format: Option<String>,
    pub sort: String,
    pub offset: usize,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Item {
    pub id: String,
    pub workspace: String,
    pub workspace_name: String,
    pub name: String,
    pub format: String,
    pub origin: String,
    pub source_name: Option<String>,
    pub source_task: Option<String>,
    pub created: i64,
    pub updated: i64,
    pub opened: Option<i64>,
    pub favorite: bool,
    pub trashed: Option<i64>,
    pub revision: i64,
    pub version: String,
    pub bytes: i64,
    pub excerpt: String,
    pub collections: Vec<String>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Collection {
    pub id: String,
    pub workspace: String,
    pub name: String,
    pub parent: Option<String>,
    pub count: i64,
}

#[derive(Clone, Debug, Serialize, Deserialize, Default)]
pub struct Listing {
    pub items: Vec<Item>,
    pub collections: Vec<Collection>,
    pub total: usize,
    pub indexing_pending: usize,
    pub more: bool,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Document {
    pub item: Item,
    pub text: String,
    pub warning: Option<String>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Version {
    pub id: String,
    pub name: String,
    pub sequence: i64,
    pub created: i64,
    pub reason: String,
    pub bytes: i64,
    pub current: bool,
}

#[derive(Clone, Debug, Serialize, Deserialize, Default)]
pub struct Reply {
    pub backup: Vec<BackupDocument>,
    pub draft: Option<Draft>,
    pub listing: Option<Listing>,
    pub document: Option<Document>,
    pub versions: Vec<Version>,
    pub id: Option<String>,
    pub message: Option<String>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BackupDocument {
    #[serde(default)]
    pub favorite: bool,
    #[serde(default)]
    pub paths: Vec<Vec<String>>,
    pub name: String,
    pub format: String,
    pub text: String,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Draft {
    pub revision: i64,
    pub name: String,
    pub text: String,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(tag = "action", rename_all = "snake_case")]
pub enum Command {
    List {
        query: Query,
    },
    Open {
        workspace: String,
        id: String,
    },
    DiscardDraft {
        workspace: String,
        id: String,
    },
    RecoverCopy {
        source_workspace: String,
        id: String,
        destination: String,
        name: String,
        text: String,
    },
    ReviewCopy {
        workspace: String,
        task: String,
    },
    DecideCopy {
        workspace: String,
        task: String,
        fingerprint: String,
        approve: bool,
    },
    CreateDraftCopy {
        request_id: String,
        defer: bool,
        workspace: String,
        name: String,
        text: String,
    },
    Create {
        workspace: String,
        name: String,
        format: String,
        collection: Option<String>,
    },
    Save {
        workspace: String,
        id: String,
        revision: i64,
        name: String,
        text: String,
        session: String,
    },
    Favorite {
        workspace: String,
        id: String,
        favorite: bool,
    },
    Membership {
        workspace: String,
        id: String,
        collection: String,
        included: bool,
    },
    Organize {
        workspace: String,
        collection: String,
        documents: Vec<(String, i64)>,
    },
    StageLibrary {
        workspace: String,
    },
    StageBackup {
        workspace: String,
        documents: Vec<(String, i64)>,
    },
    RestoreBackup {
        workspace: String,
        documents: Vec<BackupDocument>,
        archive: String,
    },
    Collection {
        workspace: String,
        id: Option<String>,
        name: String,
        parent: Option<String>,
    },
    RemoveCollection {
        workspace: String,
        id: String,
    },
    Trash {
        workspace: String,
        ids: Vec<String>,
    },
    Restore {
        workspace: String,
        ids: Vec<String>,
    },
    History {
        workspace: String,
        id: String,
    },
    RestoreVersion {
        workspace: String,
        id: String,
        version: String,
        revision: i64,
    },
    Transfer {
        workspace: String,
        id: String,
        destination: String,
        moving: bool,
        revision: i64,
    },
    Index {
        workspace: String,
    },
}

pub fn validate_name(value: &str, limit: usize) -> Result<String> {
    let value = value.trim();
    if value.is_empty() || value.chars().count() > limit || value.chars().any(char::is_control) {
        return Err(format!("Enter a name between 1 and {limit} characters.").into());
    }
    Ok(value.to_owned())
}

pub fn validate_text(text: &str) -> Result<()> {
    if text.len() > MAX_BYTES
        || text
            .chars()
            .any(|c| c.is_control() && !matches!(c, '\n' | '\r' | '\t'))
    {
        return Err("Use readable UTF-8 text of 1 MB or less.".into());
    }
    Ok(())
}

pub fn known_workspace(db: &Connection, workspace: &str) -> Result<()> {
    if !db.query_row(
        "SELECT EXISTS(SELECT 1 FROM workspace WHERE id=?)",
        [workspace],
        |r| r.get::<_, bool>(0),
    )? {
        return Err("This workspace is unavailable.".into());
    }
    Ok(())
}

pub fn writable_workspace(db: &Connection, workspace: &str) -> Result<()> {
    let available = db.query_row("SELECT EXISTS(SELECT 1 FROM workspace w JOIN home_selection h ON h.workspace_id=w.id WHERE w.id=? AND w.state='active')", [workspace], |r| r.get::<_, bool>(0))?;
    if !available {
        return Err(
            "Activate this workspace before making changes. Your draft has been kept.".into(),
        );
    }
    Ok(())
}

fn new_id(db: &Connection) -> rusqlite::Result<String> {
    db.query_row("SELECT lower(hex(randomblob(16)))", [], |r| r.get(0))
}

fn id_valid(id: &str) -> bool {
    id.len() == 32
        && id
            .bytes()
            .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
}

fn reject_link(metadata: &fs::Metadata) -> Result<()> {
    if metadata.file_type().is_symlink() {
        return Err("Linked storage paths require review.".into());
    }
    #[cfg(windows)]
    {
        use std::os::windows::fs::MetadataExt;
        if metadata.file_attributes() & 0x400 != 0 {
            return Err("Reparse-point storage paths require review.".into());
        }
    }
    Ok(())
}

fn managed_path(root: &Path, relative: &str) -> Result<PathBuf> {
    let relative = Path::new(relative);
    if relative.is_absolute()
        || relative
            .components()
            .any(|c| !matches!(c, Component::Normal(_)))
    {
        return Err("Invalid managed document path.".into());
    }
    let mut path = root.to_owned();
    reject_link(&fs::symlink_metadata(&path)?)?;
    for component in relative.components() {
        path.push(component);
        match fs::symlink_metadata(&path) {
            Ok(metadata) => reject_link(&metadata)?,
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
            Err(error) => return Err(error.into()),
        }
    }
    Ok(path)
}

fn read_text(path: &Path) -> Result<String> {
    reject_link(&fs::symlink_metadata(path)?)?;
    let mut options = OpenOptions::new();
    options.read(true);
    #[cfg(windows)]
    {
        use std::os::windows::fs::OpenOptionsExt;
        options.custom_flags(0x0020_0000); // FILE_FLAG_OPEN_REPARSE_POINT
    }
    let file = options.open(path)?;
    reject_link(&file.metadata()?)?;
    if !file.metadata()?.is_file() {
        return Err("Select a regular text file.".into());
    }
    let mut bytes = Vec::new();
    file.take((MAX_BYTES + 1) as u64).read_to_end(&mut bytes)?;
    let text = String::from_utf8(bytes).map_err(|_| "Use a UTF-8 text or Markdown file.")?;
    validate_text(&text)?;
    Ok(text)
}

fn digest(text: &str) -> String {
    format!("{:x}", Sha256::digest(text.as_bytes()))
}

fn item(db: &Connection, workspace: &str, id: &str) -> Result<Item> {
    let mut row = db.query_row(
        "SELECT i.id,i.workspace_id,w.name,i.name,i.format,i.origin,i.source_name,i.source_task,i.created_at_ms,i.updated_at_ms,i.opened_at_ms,i.favorite,i.trashed_at_ms,i.revision,i.current_version,v.byte_count,coalesce(substr(s.body,1,300),'')
         FROM library_item i JOIN workspace w ON w.id=i.workspace_id JOIN library_version v ON v.workspace_id=i.workspace_id AND v.item_id=i.id AND v.id=i.current_version
         LEFT JOIN library_search s ON s.workspace_id=i.workspace_id AND s.item_id=i.id WHERE i.workspace_id=? AND i.id=?",
        params![workspace,id], |r| Ok(Item {id:r.get(0)?,workspace:r.get(1)?,workspace_name:r.get(2)?,name:r.get(3)?,format:r.get(4)?,origin:r.get(5)?,source_name:r.get(6)?,source_task:r.get(7)?,created:r.get(8)?,updated:r.get(9)?,opened:r.get(10)?,favorite:r.get(11)?,trashed:r.get(12)?,revision:r.get(13)?,version:r.get(14)?,bytes:r.get(15)?,excerpt:r.get(16)?,collections:vec![]})
    ).optional()?.ok_or("This document is unavailable in this workspace.")?;
    let mut query = db.prepare("SELECT collection_id FROM library_membership WHERE workspace_id=? AND item_id=? ORDER BY collection_id")?;
    row.collections = query
        .query_map(params![workspace, id], |r| r.get(0))?
        .collect::<rusqlite::Result<_>>()?;
    Ok(row)
}

fn version_text(
    db: &Connection,
    root: &Path,
    workspace: &str,
    id: &str,
    version: &str,
) -> Result<String> {
    let (relative, size, hash): (String,i64,Option<String>) = db.query_row("SELECT relative_path,byte_count,sha256 FROM library_version WHERE workspace_id=? AND item_id=? AND id=?",params![workspace,id,version],|r|Ok((r.get(0)?,r.get(1)?,r.get(2)?))).optional()?.ok_or("This document version is unavailable.")?;
    let text = read_text(&managed_path(root, &relative)?)?;
    if size != text.len() as i64 || hash.as_deref().is_some_and(|h| h != digest(&text)) {
        return Err("The saved file changed outside Wayfinder. Keep your draft and save a copy before reviewing the external change.".into());
    }
    if hash.is_none() {
        db.execute("UPDATE library_version SET sha256=? WHERE workspace_id=? AND item_id=? AND id=? AND sha256 IS NULL",params![digest(&text),workspace,id,version])?;
    }
    Ok(text)
}

fn index_text(db: &Connection, workspace: &str, id: &str, name: &str, text: &str) -> Result<()> {
    db.execute(
        "DELETE FROM library_search WHERE workspace_id=? AND item_id=?",
        params![workspace, id],
    )?;
    db.execute(
        "INSERT INTO library_search(workspace_id,item_id,name,body) VALUES (?,?,?,?)",
        params![workspace, id, name, text],
    )?;
    db.execute(
        "UPDATE library_item SET indexed_revision=revision WHERE workspace_id=? AND id=?",
        params![workspace, id],
    )?;
    Ok(())
}

pub(crate) fn document(
    db: &Connection,
    root: &Path,
    workspace: &str,
    id: &str,
) -> Result<Document> {
    known_workspace(db, workspace)?;
    let row = item(db, workspace, id)?;
    let text = version_text(db, root, workspace, id, &row.version)?;
    Ok(Document {
        item: row,
        text,
        warning: None,
    })
}

fn collection_exists(db: &Connection, workspace: &str, id: &str) -> Result<()> {
    if !db.query_row(
        "SELECT EXISTS(SELECT 1 FROM library_collection WHERE workspace_id=? AND id=?)",
        params![workspace, id],
        |r| r.get::<_, bool>(0),
    )? {
        return Err("This collection is unavailable in this workspace.".into());
    }
    Ok(())
}

pub fn list(db: &Connection, query: &Query) -> Result<Listing> {
    if let Some(workspace) = &query.workspace {
        known_workspace(db, workspace)?;
    }
    if query.search.chars().count() > 200 || query.offset > 1_000_000 {
        return Err("Search is too long.".into());
    }
    if query.collection.is_some() && query.workspace.is_none() {
        return Err("Choose a workspace to browse its collections.".into());
    }
    if let (Some(workspace), Some(collection)) = (&query.workspace, &query.collection) {
        collection_exists(db, workspace, collection)?;
    }
    let words = query
        .search
        .split_whitespace()
        .take(20)
        .map(|word| format!("\"{}\"*", word.replace('"', "\"\"")))
        .collect::<Vec<_>>()
        .join(" AND ");
    let sql = "SELECT i.workspace_id,i.id FROM library_item i JOIN workspace w ON w.id=i.workspace_id
        WHERE (?1 IS NULL OR i.workspace_id=?1) AND (w.state='active' OR ?1 IS NOT NULL)
        AND ((?2='trash' AND i.trashed_at_ms IS NOT NULL) OR (?2<>'trash' AND i.trashed_at_ms IS NULL))
        AND (?2<>'favorites' OR i.favorite=1) AND (?2<>'recent' OR i.opened_at_ms IS NOT NULL)
        AND (?3 IS NULL OR EXISTS(SELECT 1 FROM library_membership m WHERE m.workspace_id=i.workspace_id AND m.item_id=i.id AND m.collection_id=?3))
        AND (?4 IS NULL OR i.format=?4)
        AND (?5='' OR instr(lower(i.name),lower(?5))>0 OR EXISTS(SELECT 1 FROM library_search s WHERE s.workspace_id=i.workspace_id AND s.item_id=i.id AND s.rowid IN (SELECT rowid FROM library_search WHERE library_search MATCH ?6)))
        ORDER BY CASE WHEN ?7='name' THEN lower(i.name) END ASC, CASE WHEN ?7='created' THEN i.created_at_ms END DESC,
        CASE WHEN ?2='recent' THEN i.opened_at_ms END DESC,i.updated_at_ms DESC,i.id LIMIT ?8 OFFSET ?9";
    // MATCH with an empty expression is invalid even when the outer OR is true.
    let search_expression = if words.is_empty() { "\"\"" } else { &words };
    let mut statement = db.prepare(sql)?;
    let identities = statement
        .query_map(
            params![
                query.workspace,
                query.view,
                query.collection,
                query.format,
                query.search.trim(),
                search_expression,
                query.sort,
                (PAGE_SIZE + 1) as i64,
                query.offset as i64
            ],
            |r| Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?)),
        )?
        .collect::<rusqlite::Result<Vec<_>>>()?;
    let more = identities.len() > PAGE_SIZE;
    let items = identities
        .into_iter()
        .take(PAGE_SIZE)
        .map(|(workspace, id)| item(db, &workspace, &id))
        .collect::<Result<Vec<_>>>()?;
    let mut statement = db.prepare("SELECT c.id,c.workspace_id,c.name,c.parent_id,(SELECT count(*) FROM library_membership m JOIN library_item i ON i.workspace_id=m.workspace_id AND i.id=m.item_id WHERE m.workspace_id=c.workspace_id AND m.collection_id=c.id AND i.trashed_at_ms IS NULL) FROM library_collection c JOIN workspace w ON w.id=c.workspace_id WHERE (?1 IS NULL OR c.workspace_id=?1) AND (w.state='active' OR ?1 IS NOT NULL) ORDER BY c.name_key,c.id")?;
    let collections = statement
        .query_map([&query.workspace], |r| {
            Ok(Collection {
                id: r.get(0)?,
                workspace: r.get(1)?,
                name: r.get(2)?,
                parent: r.get(3)?,
                count: r.get(4)?,
            })
        })?
        .collect::<rusqlite::Result<_>>()?;
    let (total,indexing_pending): (i64,i64) = db.query_row("SELECT count(*),coalesce(sum(indexed_revision<>revision),0) FROM library_item i JOIN workspace w ON w.id=i.workspace_id WHERE (?1 IS NULL OR i.workspace_id=?1) AND (w.state='active' OR ?1 IS NOT NULL) AND i.trashed_at_ms IS NULL",[&query.workspace],|r|Ok((r.get(0)?,r.get(1)?)))?;
    Ok(Listing {
        items,
        collections,
        total: usize::try_from(total)?,
        indexing_pending: usize::try_from(indexing_pending)?,
        more,
    })
}

fn activity(db: &Connection, workspace: &str, kind: &str, summary: &str, now: i64) -> Result<()> {
    db.execute("INSERT INTO activity_event(workspace_id,id,kind,redacted_summary,recorded_at_ms) VALUES (?,lower(hex(randomblob(16))),?,?,?)",params![workspace,kind,summary,now])?;
    Ok(())
}

#[allow(clippy::too_many_arguments)] // Publication requires the verified identity, content and checkpoint context together.
fn publish_version(
    db: &Connection,
    root: &Path,
    row: &Item,
    name: &str,
    text: &str,
    group: &str,
    reason: &str,
    now: i64,
) -> Result<()> {
    validate_text(text)?;
    let version = new_id(db)?;
    let relative = format!(
        "library/{}/{}/{}.{}",
        row.workspace, row.id, version, row.format
    );
    if !id_valid(&row.workspace) || !id_valid(&row.id) {
        return Err("Invalid document identity.".into());
    }
    let destination = managed_path(root, &relative)?;
    let parent = destination
        .parent()
        .ok_or("Document storage is unavailable.")?;
    fs::create_dir_all(parent)?;
    managed_path(root, &relative)?;
    let mut file = OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&destination)?;
    file.write_all(text.as_bytes())?;
    file.sync_all()?;
    drop(file);
    if read_text(&destination)? != text {
        return Err("Could not verify the saved document.".into());
    }
    let sequence: i64 = db.query_row("SELECT coalesce(max(sequence),0)+1 FROM library_version WHERE workspace_id=? AND item_id=?",params![row.workspace,row.id],|r|r.get(0))?;
    db.execute(
        "INSERT INTO library_version VALUES (?,?,?,?,?,?,?,?,?,?,?)",
        params![
            row.workspace,
            row.id,
            version,
            sequence,
            name,
            relative,
            text.len() as i64,
            digest(text),
            now,
            reason,
            group
        ],
    )?;
    db.execute("UPDATE library_item SET name=?,updated_at_ms=?,current_version=?,revision=revision+1 WHERE workspace_id=? AND id=?",params![name,now,version,row.workspace,row.id])?;
    index_text(db, &row.workspace, &row.id, name, text)?;
    db.execute(
        "DELETE FROM library_version WHERE workspace_id=? AND item_id=? AND edit_group=? AND id<>?",
        params![row.workspace, row.id, group, version],
    )?;
    Ok(())
}

#[allow(clippy::too_many_arguments)] // One transactional intake boundary for created, imported and transferred documents.
fn insert_document(
    db: &Connection,
    root: &Path,
    workspace: &str,
    name: &str,
    format: &str,
    text: &str,
    origin: &str,
    source_name: Option<&str>,
    now: i64,
) -> Result<String> {
    if !matches!(format, "txt" | "md") {
        return Err("Choose plain text or Markdown.".into());
    }
    let name = validate_name(name, 120)?;
    let id = new_id(db)?;
    db.execute("INSERT INTO library_item(workspace_id,id,name,format,origin,source_name,created_at_ms,updated_at_ms,current_version) VALUES (?,?,?,?,?,?,?,?,?)",params![workspace,id,name,format,origin,source_name,now,now,id])?;
    // The initial metadata row and its first verified file publish in one transaction.
    let row = Item {
        id: id.clone(),
        workspace: workspace.into(),
        workspace_name: String::new(),
        name: name.clone(),
        format: format.into(),
        origin: origin.into(),
        source_name: source_name.map(str::to_owned),
        source_task: None,
        created: now,
        updated: now,
        opened: None,
        favorite: false,
        trashed: None,
        revision: 0,
        version: String::new(),
        bytes: 0,
        excerpt: String::new(),
        collections: vec![],
    };
    db.execute(
        "UPDATE library_item SET revision=0+1 WHERE workspace_id=? AND id=?",
        params![workspace, id],
    )?;
    publish_version(
        db,
        root,
        &row,
        &name,
        text,
        &id,
        if origin == "imported" {
            "Imported"
        } else {
            "Created"
        },
        now,
    )?;
    Ok(id)
}

fn mutable_item(db: &Connection, workspace: &str, id: &str) -> Result<Item> {
    writable_workspace(db, workspace)?;
    let row = item(db, workspace, id)?;
    if row.trashed.is_some() {
        return Err("Restore this document before editing it.".into());
    }
    Ok(row)
}

fn expected_revision(row: &Item, revision: i64) -> Result<()> {
    if row.revision != revision {
        return Err("A newer revision is available. Your draft has been kept. Reload to review it or save a copy.".into());
    }
    Ok(())
}

fn check_dependencies(db: &Connection, row: &Item) -> Result<()> {
    if let Some(task) = &row.source_task
        && db.query_row("SELECT EXISTS(SELECT 1 FROM task WHERE workspace_id=? AND id=? AND state IN ('queued','running','paused','needs_attention'))",params![row.workspace,task],|r|r.get::<_,bool>(0))? {
            return Err("An active task uses this document. Finish or safely stop the task first.".into());
    }
    Ok(())
}

fn history(db: &Connection, workspace: &str, id: &str) -> Result<Vec<Version>> {
    let current = item(db, workspace, id)?.version;
    let mut query = db.prepare("SELECT id,name,sequence,created_at_ms,reason,byte_count FROM (SELECT *,row_number() OVER (PARTITION BY edit_group ORDER BY sequence DESC) AS position FROM library_version WHERE workspace_id=? AND item_id=?) WHERE position=1 ORDER BY sequence DESC LIMIT 100")?;
    Ok(query
        .query_map(params![workspace, id], |r| {
            let id: String = r.get(0)?;
            Ok(Version {
                current: id == current,
                id,
                name: r.get(1)?,
                sequence: r.get(2)?,
                created: r.get(3)?,
                reason: r.get(4)?,
                bytes: r.get(5)?,
            })
        })?
        .collect::<rusqlite::Result<_>>()?)
}

fn stage_documents(
    db: &Connection,
    root: &Path,
    workspace: &str,
    documents: Vec<(String, i64)>,
    reply: &mut Reply,
) -> Result<()> {
    if documents.is_empty() || documents.len() > 100 {
        return Err(
            "Back up 1–100 documents at a time. For larger libraries select a group.".into(),
        );
    }
    let mut size = 0;
    for (id, revision) in documents {
        let doc = document(db, root, workspace, &id)?;
        expected_revision(&doc.item, revision)?;
        if doc.warning.is_some() || doc.item.trashed.is_some() {
            return Err("Review the selected documents before backing up.".into());
        }
        size += doc.text.len();
        if size > 4 * MAX_BYTES {
            return Err("Choose up to 4 MiB of text per backup.".into());
        }
        let mut paths = Vec::new();
        if doc.item.collections.len() > 100 {
            return Err("Too many collection memberships.".into());
        }
        for collection in doc.item.collections {
            let mut next = Some(collection);
            let mut path = Vec::new();
            while let Some(current) = next {
                if path.len() >= 33 {
                    return Err("Collection hierarchy too deep.".into());
                }
                let (name, parent): (String, Option<String>) = db.query_row(
                    "SELECT name,parent_id FROM library_collection WHERE workspace_id=? AND id=?",
                    params![workspace, current],
                    |r| Ok((r.get(0)?, r.get(1)?)),
                )?;
                path.push(name);
                next = parent;
            }
            path.reverse();
            paths.push(path);
        }
        reply.backup.push(BackupDocument {
            favorite: doc.item.favorite,
            paths,
            name: doc.item.name,
            format: doc.item.format,
            text: doc.text,
        });
    }
    Ok(())
}

pub fn execute(db: &mut Connection, root: &Path, command: Command, now: i64) -> Result<Reply> {
    if let Command::List { query } = &command {
        return Ok(Reply {
            listing: Some(list(db, query)?),
            ..Reply::default()
        });
    }
    // Commit the recovery copy before any revision or filesystem check can fail.
    // A draft never changes the published document or permits a workspace write.
    if let Command::Save {
        workspace,
        id,
        revision,
        name,
        text,
        ..
    } = &command
    {
        item(db, workspace, id)?;
        validate_text(text)?;
        if name.chars().count() > 120 {
            return Err("Use a title of up to 120 characters.".into());
        }
        db.execute("INSERT INTO library_draft VALUES (?,?,?,?,?,?) ON CONFLICT(workspace_id,item_id) DO UPDATE SET revision=excluded.revision,name=excluded.name,body=excluded.body,updated_at_ms=excluded.updated_at_ms",params![workspace,id,revision,name,text,now])?;
    }
    let tx = db.transaction_with_behavior(TransactionBehavior::Immediate)?;
    let mut reply = Reply::default();
    match command {
        Command::List { .. } => unreachable!(),
        Command::RecoverCopy {
            source_workspace,
            id,
            destination,
            name,
            text,
        } => {
            let source = item(&tx, &source_workspace, &id)?;
            writable_workspace(&tx, &destination)?;
            let name = validate_name(&name, 120)?;
            let id = insert_document(
                &tx,
                root,
                &destination,
                &name,
                &source.format,
                &text,
                "copied",
                Some(&source.name),
                now,
            )?;
            activity(
                &tx,
                &destination,
                "library_recovered",
                "Saved a recovery draft as a new document",
                now,
            )?;
            reply.document = Some(document(&tx, root, &destination, &id)?);
        }
        Command::DiscardDraft { workspace, id } => {
            item(&tx, &workspace, &id)?;
            tx.execute(
                "DELETE FROM library_draft WHERE workspace_id=? AND item_id=?",
                params![workspace, id],
            )?;
        }
        Command::Open { workspace, id } => {
            reply.draft=tx.query_row("SELECT revision,name,body FROM library_draft WHERE workspace_id=? AND item_id=?",params![workspace,id],|r|Ok(Draft{revision:r.get(0)?,name:r.get(1)?,text:r.get(2)?})).optional()?;
            let doc = match document(&tx, root, &workspace, &id) {
                Ok(doc)=>doc,
                Err(_) if reply.draft.is_some()=>Document{item:item(&tx,&workspace,&id)?,text:String::new(),warning:Some("The saved document cannot be verified. Your recovery draft is available. Save a new copy to keep both versions.".into())},
                Err(error)=>return Err(error),
            };
            tx.execute(
                "UPDATE library_item SET opened_at_ms=? WHERE workspace_id=? AND id=?",
                params![now, workspace, id],
            )?;
            if doc.warning.is_none() {
                index_text(&tx, &workspace, &id, &doc.item.name, &doc.text)?;
            }
            reply.document = Some(doc);
        }
        Command::CreateDraftCopy {
            workspace,
            request_id,
            defer,
            name,
            text,
        } => {
            reply =
                copy_tasks::prepare(&tx, root, &workspace, &request_id, &name, &text, defer, now)?;
        }
        Command::ReviewCopy { workspace, task } => {
            reply = copy_tasks::review(&tx, &workspace, &task)?;
        }
        Command::DecideCopy {
            workspace,
            task,
            fingerprint,
            approve,
        } => {
            reply = copy_tasks::decide(&tx, root, &workspace, &task, &fingerprint, approve, now)?;
        }
        Command::Create {
            workspace,
            name,
            format,
            collection,
        } => {
            writable_workspace(&tx, &workspace)?;
            if let Some(collection) = &collection {
                collection_exists(&tx, &workspace, collection)?;
            }
            let id = insert_document(
                &tx, root, &workspace, &name, &format, "", "created", None, now,
            )?;
            if let Some(collection) = collection {
                tx.execute(
                    "INSERT INTO library_membership VALUES (?,?,?)",
                    params![workspace, id, collection],
                )?;
            }
            activity(
                &tx,
                &workspace,
                "library_created",
                "Created a Library document",
                now,
            )?;
            reply.document = Some(document(&tx, root, &workspace, &id)?);
            tx.execute(
                "DELETE FROM library_draft WHERE workspace_id=? AND item_id=?",
                params![workspace, id],
            )?;
        }
        Command::Save {
            workspace,
            id,
            revision,
            name,
            text,
            session,
        } => {
            let row = mutable_item(&tx, &workspace, &id)?;
            expected_revision(&row, revision)?;
            let name = validate_name(&name, 120)?;
            validate_text(&text)?;
            if session.is_empty()
                || session.len() > 80
                || !session
                    .bytes()
                    .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_'))
            {
                return Err("Invalid editing session.".into());
            }
            let previous = version_text(&tx, root, &workspace, &id, &row.version)?;
            if previous != text || row.name != name {
                let group = format!("{session}-{}", now / 60_000);
                publish_version(&tx, root, &row, &name, &text, &group, "Edited", now)?;
            }
            reply.document = Some(document(&tx, root, &workspace, &id)?);
            tx.execute(
                "DELETE FROM library_draft WHERE workspace_id=? AND item_id=?",
                params![workspace, id],
            )?;
        }
        Command::Favorite {
            workspace,
            id,
            favorite,
        } => {
            mutable_item(&tx, &workspace, &id)?;
            tx.execute(
                "UPDATE library_item SET favorite=? WHERE workspace_id=? AND id=?",
                params![favorite, workspace, id],
            )?;
            reply.document = Some(document(&tx, root, &workspace, &id)?);
        }
        Command::StageLibrary { workspace } => {
            writable_workspace(&tx, &workspace)?;
            let mut query=tx.prepare("SELECT id,revision FROM library_item WHERE workspace_id=? AND trashed_at_ms IS NULL ORDER BY name,id LIMIT 101")?;
            let documents = query
                .query_map([&workspace], |r| Ok((r.get(0)?, r.get(1)?)))?
                .collect::<rusqlite::Result<Vec<_>>>()?;
            stage_documents(&tx, root, &workspace, documents, &mut reply)?;
        }
        Command::StageBackup {
            workspace,
            documents,
        } => {
            writable_workspace(&tx, &workspace)?;
            stage_documents(&tx, root, &workspace, documents, &mut reply)?;
        }
        Command::RestoreBackup {
            workspace,
            documents,
            archive,
        } => {
            writable_workspace(&tx, &workspace)?;
            if !id_valid(&archive)
                || documents.is_empty()
                || documents.len() > 100
                || documents.iter().map(|d| d.text.len()).sum::<usize>() > 4 * MAX_BYTES
            {
                return Err("Invalid Library backup.".into());
            }
            tx.execute_batch(
                "CREATE TABLE IF NOT EXISTS library_restore_v1(
                workspace TEXT NOT NULL REFERENCES workspace(id) ON DELETE CASCADE,
                archive TEXT NOT NULL, PRIMARY KEY(workspace,archive)) STRICT;",
            )?;
            if tx.execute(
                "INSERT OR IGNORE INTO library_restore_v1 VALUES (?,?)",
                params![workspace, archive],
            )? == 0
            {
                return Err("This backup was already restored in this workspace.".into());
            }
            for doc in &documents {
                validate_text(&doc.text)?;
                let id = insert_document(
                    &tx,
                    root,
                    &workspace,
                    &doc.name,
                    &doc.format,
                    &doc.text,
                    "created",
                    None,
                    now,
                )?;
                if doc.favorite {
                    tx.execute(
                        "UPDATE library_item SET favorite=1 WHERE workspace_id=? AND id=?",
                        params![workspace, id],
                    )?;
                }
                if doc.paths.len() > 100 {
                    return Err("Too many collection memberships.".into());
                }
                for path in &doc.paths {
                    if path.is_empty() || path.len() > 33 {
                        return Err("Invalid collection path.".into());
                    }
                    let mut parent: Option<String> = None;
                    for part in path {
                        let name = validate_name(part, 64)?;
                        let key = name.to_lowercase();
                        let existing:Option<String>=tx.query_row("SELECT id FROM library_collection WHERE workspace_id=? AND parent_id IS ? AND name_key=?",params![workspace,parent,key],|r|r.get(0)).optional()?;
                        parent = Some(match existing {
                            Some(found) => found,
                            None => {
                                let child = new_id(&tx)?;
                                tx.execute(
                                    "INSERT INTO library_collection VALUES(?,?,?,?,?)",
                                    params![workspace, child, name, key, parent],
                                )?;
                                child
                            }
                        });
                    }
                    tx.execute(
                        "INSERT INTO library_membership VALUES(?,?,?)",
                        params![workspace, id, parent],
                    )?;
                }
                let restored = document(&tx, root, &workspace, &id)?;
                if restored.warning.is_some() || restored.text != doc.text {
                    return Err("Restore verification failed.".into());
                }
            }
            let message = format!(
                "Restored and verified {} Library documents as new copies.",
                documents.len()
            );
            activity(&tx, &workspace, "library_restored", &message, now)?;
            reply.message = Some(message);
        }
        Command::Organize {
            workspace,
            collection,
            documents,
        } => {
            writable_workspace(&tx, &workspace)?;
            collection_exists(&tx, &workspace, &collection)?;
            if documents.is_empty() || documents.len() > 100 {
                return Err("Select between 1 and 100 documents.".into());
            }
            let mut added = 0;
            for (id, revision) in &documents {
                let row = mutable_item(&tx, &workspace, id)?;
                expected_revision(&row, *revision)?;
                added += tx.execute(
                    "INSERT INTO library_membership VALUES (?,?,?) ON CONFLICT DO NOTHING",
                    params![workspace, id, collection],
                )?;
            }
            let summary = format!(
                "Added {added} of {} selected documents to the collection. {} already included.",
                documents.len(),
                documents.len() - added
            );
            if added > 0 {
                activity(&tx, &workspace, "library_organized", &summary, now)?;
            }
            reply.message = Some(summary);
        }
        Command::Membership {
            workspace,
            id,
            collection,
            included,
        } => {
            mutable_item(&tx, &workspace, &id)?;
            collection_exists(&tx, &workspace, &collection)?;
            if included {
                tx.execute(
                    "INSERT OR IGNORE INTO library_membership VALUES (?,?,?)",
                    params![workspace, id, collection],
                )?;
            } else {
                tx.execute("DELETE FROM library_membership WHERE workspace_id=? AND item_id=? AND collection_id=?",params![workspace,id,collection])?;
            }
            reply.document = Some(document(&tx, root, &workspace, &id)?);
        }
        Command::Collection {
            workspace,
            id,
            name,
            parent,
        } => {
            writable_workspace(&tx, &workspace)?;
            let name = validate_name(&name, 64)?;
            if let Some(parent) = &parent {
                collection_exists(&tx, &workspace, parent)?;
            }
            let id = match id {
                Some(id) => {
                    collection_exists(&tx, &workspace, &id)?;
                    id
                }
                None => new_id(&tx)?,
            };
            if let Some(parent) = &parent {
                let mut next = Some(parent.clone());
                let mut depth = 0;
                while let Some(current) = next {
                    if current == id || depth >= 32 {
                        return Err("A collection cannot be placed inside itself or nested more than 32 levels.".into());
                    }
                    next = tx.query_row(
                        "SELECT parent_id FROM library_collection WHERE workspace_id=? AND id=?",
                        params![workspace, current],
                        |r| r.get(0),
                    )?;
                    depth += 1;
                }
            }
            tx.execute("INSERT INTO library_collection VALUES (?,?,?,?,?) ON CONFLICT(workspace_id,id) DO UPDATE SET name=excluded.name,name_key=excluded.name_key,parent_id=excluded.parent_id",params![workspace,id,name,name.to_lowercase(),parent])?;
            reply.id = Some(id);
        }
        Command::RemoveCollection { workspace, id } => {
            writable_workspace(&tx, &workspace)?;
            collection_exists(&tx, &workspace, &id)?;
            tx.execute(
                "DELETE FROM library_collection WHERE workspace_id=? AND id=?",
                params![workspace, id],
            )?;
        }
        Command::Trash { workspace, ids } => {
            writable_workspace(&tx, &workspace)?;
            if ids.is_empty() || ids.len() > 100 {
                return Err("Select between 1 and 100 documents.".into());
            }
            for id in &ids {
                let row = mutable_item(&tx, &workspace, id)?;
                check_dependencies(&tx, &row)?;
            }
            for id in &ids {
                tx.execute(
                    "UPDATE library_item SET trashed_at_ms=? WHERE workspace_id=? AND id=?",
                    params![now, workspace, id],
                )?;
            }
            activity(
                &tx,
                &workspace,
                "library_trashed",
                "Moved Library documents to Trash",
                now,
            )?;
        }
        Command::Restore { workspace, ids } => {
            writable_workspace(&tx, &workspace)?;
            if ids.is_empty() || ids.len() > 100 {
                return Err("Select between 1 and 100 documents.".into());
            }
            for id in &ids {
                item(&tx, &workspace, id)?;
            }
            for id in &ids {
                tx.execute(
                    "UPDATE library_item SET trashed_at_ms=NULL WHERE workspace_id=? AND id=?",
                    params![workspace, id],
                )?;
            }
            activity(
                &tx,
                &workspace,
                "library_restored",
                "Restored Library documents",
                now,
            )?;
        }
        Command::History { workspace, id } => {
            known_workspace(&tx, &workspace)?;
            reply.versions = history(&tx, &workspace, &id)?;
        }
        Command::RestoreVersion {
            workspace,
            id,
            version,
            revision,
        } => {
            let row = mutable_item(&tx, &workspace, &id)?;
            expected_revision(&row, revision)?;
            version_text(&tx, root, &workspace, &id, &row.version)?;
            let text = version_text(&tx, root, &workspace, &id, &version)?;
            let name: String = tx.query_row(
                "SELECT name FROM library_version WHERE workspace_id=? AND item_id=? AND id=?",
                params![workspace, id, version],
                |r| r.get(0),
            )?;
            publish_version(
                &tx,
                root,
                &row,
                &name,
                &text,
                &new_id(&tx)?,
                "Restored version",
                now,
            )?;
            activity(
                &tx,
                &workspace,
                "library_version_restored",
                "Restored a Library version as a new revision",
                now,
            )?;
            reply.document = Some(document(&tx, root, &workspace, &id)?);
        }
        Command::Transfer {
            workspace,
            id,
            destination,
            moving,
            revision,
        } => {
            let row = mutable_item(&tx, &workspace, &id)?;
            expected_revision(&row, revision)?;
            if workspace == destination {
                return Err("Choose a different destination workspace.".into());
            }
            let state: String = tx
                .query_row(
                    "SELECT state FROM workspace WHERE id=?",
                    [&destination],
                    |r| r.get(0),
                )
                .optional()?
                .ok_or("The destination workspace is unavailable.")?;
            if state != "active" {
                return Err("Restore the destination workspace first.".into());
            }
            check_dependencies(&tx, &row)?;
            let text = version_text(&tx, root, &workspace, &id, &row.version)?;
            let new = insert_document(
                &tx,
                root,
                &destination,
                &row.name,
                &row.format,
                &text,
                "copied",
                Some(&row.name),
                now,
            )?;
            if moving {
                tx.execute(
                    "UPDATE library_item SET trashed_at_ms=? WHERE workspace_id=? AND id=?",
                    params![now, workspace, id],
                )?;
            }
            activity(
                &tx,
                &workspace,
                "library_transferred",
                if moving {
                    "Moved a document to another workspace; original retained in Trash"
                } else {
                    "Copied a document to another workspace"
                },
                now,
            )?;
            activity(
                &tx,
                &destination,
                "library_received",
                "Received a Library document",
                now,
            )?;
            reply.id = Some(new);
        }
        Command::Index { workspace } => {
            writable_workspace(&tx, &workspace)?;
            let mut statement=tx.prepare("SELECT id FROM library_item WHERE workspace_id=? AND indexed_revision<>revision AND trashed_at_ms IS NULL LIMIT 25")?;
            let ids = statement
                .query_map([&workspace], |r| r.get::<_, String>(0))?
                .collect::<rusqlite::Result<Vec<_>>>()?;
            drop(statement);
            for id in ids {
                let doc = document(&tx, root, &workspace, &id)?;
                index_text(&tx, &workspace, &id, &doc.item.name, &doc.text)?;
            }
        }
    }
    tx.commit()?;
    let _ = discard_unpublished(db, root);
    Ok(reply)
}

pub fn import(
    db: &mut Connection,
    root: &Path,
    workspace: &str,
    source: &Path,
    now: i64,
) -> Result<Reply> {
    writable_workspace(db, workspace)?;
    let format = source
        .extension()
        .and_then(|s| s.to_str())
        .unwrap_or_default()
        .to_lowercase();
    let format = if format == "markdown" { "md" } else { &format };
    if !matches!(format, "txt" | "md") {
        return Err("Choose a .txt, .md or .markdown file.".into());
    }
    let name = source
        .file_name()
        .and_then(|s| s.to_str())
        .ok_or("Use a valid UTF-8 filename.")?;
    let text = read_text(source)?;
    let tx = db.transaction_with_behavior(TransactionBehavior::Immediate)?;
    writable_workspace(&tx, workspace)?;
    let id = insert_document(
        &tx,
        root,
        workspace,
        name,
        format,
        &text,
        "imported",
        Some(name),
        now,
    )?;
    activity(
        &tx,
        workspace,
        "library_imported",
        "Imported a text document into Library",
        now,
    )?;
    let doc = document(&tx, root, workspace, &id)?;
    tx.commit()?;
    Ok(Reply {
        document: Some(doc),
        ..Reply::default()
    })
}

pub fn export(
    db: &Connection,
    root: &Path,
    workspace: &str,
    id: &str,
    revision: i64,
    destination: &Path,
) -> Result<()> {
    let doc = document(db, root, workspace, id)?;
    expected_revision(&doc.item, revision)?;
    if doc.warning.is_some() {
        return Err("Resolve the Library warning before exporting.".into());
    }
    write_export(destination, doc.text.as_bytes())
}

pub fn write_export(destination: &Path, bytes: &[u8]) -> Result<()> {
    // The native picker grants one destination. Existing files always survive.
    let mut options = OpenOptions::new();
    options.read(true).write(true).create_new(true);
    #[cfg(windows)]
    {
        use std::os::windows::fs::OpenOptionsExt;
        options.share_mode(0);
    }
    let mut file = options
        .open(destination)
        .map_err(|_| "Choose an unused filename. Existing files have been kept.")?;
    let result = (|| -> Result<()> {
        file.write_all(bytes)?;
        file.sync_all()?;
        use std::io::Seek;
        file.rewind()?;
        let mut saved = Vec::with_capacity(bytes.len());
        (&mut file)
            .take(bytes.len() as u64 + 1)
            .read_to_end(&mut saved)?;
        if saved != bytes {
            return Err("Could not verify the exported copy.".into());
        }
        Ok(())
    })();
    drop(file);
    if result.is_err() {
        let _ = fs::remove_file(destination);
    }
    result
}
