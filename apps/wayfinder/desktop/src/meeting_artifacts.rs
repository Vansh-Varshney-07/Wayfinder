use std::{
    fs::{self, File, OpenOptions},
    io::{Read, Write},
    path::{Path, PathBuf},
};

use rusqlite::{Connection, OptionalExtension, params};

const MAX_BYTES: u64 = 1_048_576;
const MAX_PREVIEW_BYTES: usize = 65_536;

type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;

#[derive(Debug)]
pub struct ArtifactError(pub &'static str);

impl std::fmt::Display for ArtifactError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str(self.0)
    }
}

impl std::error::Error for ArtifactError {}

#[allow(
    dead_code,
    reason = "Retained for the legacy desktop checkpoint and its tests"
)]
pub struct Artifact {
    pub id: String,
    pub name: String,
}

#[allow(
    dead_code,
    reason = "Retained for the legacy desktop checkpoint and its tests"
)]
pub struct Preview {
    pub artifact: Artifact,
    pub text: String,
    pub shortened: bool,
}

fn managed_path(root: &Path, id: &str) -> Result<PathBuf> {
    if id.len() != 32
        || !id
            .bytes()
            .all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte))
    {
        return Err(ArtifactError("This artifact identifier is invalid.").into());
    }
    Ok(root.join("meeting-artifacts").join(format!("{id}.txt")))
}

fn read_text(path: &Path) -> Result<String> {
    let mut bytes = Vec::new();
    let file = File::open(path)?;
    if !file.metadata()?.is_file() {
        return Err(ArtifactError("Select a regular text file.").into());
    }
    file.take(MAX_BYTES + 1).read_to_end(&mut bytes)?;
    if bytes.len() as u64 > MAX_BYTES {
        return Err(ArtifactError("Choose a text file that is 1 MB or smaller.").into());
    }
    let text = String::from_utf8(bytes)
        .map_err(|_| ArtifactError("Choose a UTF-8 transcript or meeting notes file."))?;
    if text.trim().is_empty()
        || text
            .chars()
            .any(|c| c.is_control() && !matches!(c, '\n' | '\r' | '\t'))
    {
        return Err(ArtifactError("The file must contain readable plain text.").into());
    }
    Ok(text)
}

pub fn active_workspace(db: &Connection, expected: &str) -> Result<()> {
    let active: Option<String> = db.query_row(
        "SELECT workspace_id FROM home_selection WHERE singleton = 1",
        [],
        |row| row.get(0),
    )?;
    if active.as_deref() != Some(expected) {
        return Err(ArtifactError("The workspace changed. Return to it and try again.").into());
    }
    Ok(())
}

pub fn list(db: &Connection, workspace: &str) -> rusqlite::Result<Vec<Artifact>> {
    db.prepare(
        "SELECT id, name FROM meeting_artifact WHERE workspace_id = ?1
         ORDER BY created_at_ms DESC, rowid DESC",
    )?
    .query_map([workspace], |row| {
        Ok(Artifact {
            id: row.get(0)?,
            name: row.get(1)?,
        })
    })?
    .collect()
}

pub fn publish(
    db: &Connection,
    root: &Path,
    workspace: &str,
    source: &Path,
    now: i64,
) -> Result<()> {
    active_workspace(db, workspace)?;
    let name = source
        .file_name()
        .and_then(|value| value.to_str())
        .filter(|name| name.chars().count() <= 120 && !name.chars().any(char::is_control))
        .ok_or(ArtifactError(
            "Use a valid text filename up to 120 characters.",
        ))?;
    if !source
        .extension()
        .and_then(|value| value.to_str())
        .is_some_and(|ext| ext.eq_ignore_ascii_case("txt"))
    {
        return Err(ArtifactError("Choose a .txt transcript or meeting notes file.").into());
    }
    let text = read_text(source)?;
    let id: String = db.query_row("SELECT lower(hex(randomblob(16)))", [], |row| row.get(0))?;
    let path = managed_path(root, &id)?;
    fs::create_dir_all(root.join("meeting-artifacts"))?;
    let mut file = OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&path)?;
    let written: Result<()> = (|| {
        file.write_all(text.as_bytes())?;
        file.sync_all()?;
        if read_text(&path)? != text {
            return Err(ArtifactError("Could not verify the copied text.").into());
        }
        db.execute(
            "INSERT INTO meeting_artifact (workspace_id, id, name, byte_count, created_at_ms)
             VALUES (?1, ?2, ?3, ?4, ?5)",
            params![workspace, id, name, i64::try_from(text.len())?, now],
        )?;
        Ok(())
    })();
    drop(file);
    if let Err(error) = written {
        let _ = fs::remove_file(&path);
        return Err(error);
    }
    Ok(())
}

pub fn preview(db: &Connection, root: &Path, workspace: &str, id: String) -> Result<Preview> {
    active_workspace(db, workspace)?;
    let record: Option<(String, i64)> = db
        .query_row(
            "SELECT name, byte_count FROM meeting_artifact WHERE workspace_id = ?1 AND id = ?2",
            params![workspace, id],
            |row| Ok((row.get(0)?, row.get(1)?)),
        )
        .optional()?;
    let (name, size) = record.ok_or(ArtifactError(
        "This artifact is unavailable in this workspace.",
    ))?;
    let text = read_text(&managed_path(root, &id)?)
        .map_err(|_| ArtifactError("The saved artifact could not be opened."))?;
    if i64::try_from(text.len())? != size {
        return Err(ArtifactError("The saved artifact has changed on disk.").into());
    }
    let end = text.floor_char_boundary(MAX_PREVIEW_BYTES.min(text.len()));
    Ok(Preview {
        artifact: Artifact { id, name },
        shortened: end < text.len(),
        text: text[..end].to_owned(),
    })
}

pub fn discard_unpublished(db: &Connection, root: &Path) -> Result<()> {
    let files = match fs::read_dir(root.join("meeting-artifacts")) {
        Ok(files) => files,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(()),
        Err(error) => return Err(error.into()),
    };
    for entry in files {
        let entry = entry?;
        let path = entry.path();
        let Some(id) = path.file_stem().and_then(|name| name.to_str()) else {
            continue;
        };
        if !entry.file_type()?.is_file() || managed_path(root, id).ok().as_ref() != Some(&path) {
            continue;
        }
        let published: bool = db.query_row(
            "SELECT EXISTS(SELECT 1 FROM meeting_artifact WHERE id = ?1)",
            [id],
            |row| row.get(0),
        )?;
        if !published {
            fs::remove_file(path)?;
        }
    }
    Ok(())
}
