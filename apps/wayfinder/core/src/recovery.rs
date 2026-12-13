use super::*;
use rusqlite::Connection;
use sha2::{Digest, Sha256};
use std::collections::BTreeMap;
use std::fs;

type Check<T> = std::result::Result<T, Box<dyn std::error::Error>>;
type Manifest = BTreeMap<String, String>;

fn plain(p: &Path) -> Check<()> {
    let meta = fs::symlink_metadata(p)?;
    #[cfg(windows)]
    {
        use std::os::windows::fs::MetadataExt;
        if meta.file_attributes() & 0x400 != 0 {
            return Err("Linked paths cannot be backed up.".into());
        }
    }
    if meta.is_symlink() {
        return Err("Linked paths cannot be backed up.".into());
    }
    Ok(())
}
fn hash(p: &Path) -> Check<String> {
    let mut h = Sha256::new();
    std::io::copy(&mut fs::File::open(p)?, &mut h)?;
    Ok(format!("{:x}", h.finalize()))
}
fn check_db(p: &Path) -> Check<()> {
    let db = Connection::open_with_flags(p, rusqlite::OpenFlags::SQLITE_OPEN_READ_ONLY)?;
    let result: String = db.query_row("PRAGMA integrity_check", [], |r| r.get(0))?;
    if result != "ok" {
        return Err("Database integrity check failed.".into());
    }
    Ok(())
}
fn collect(root: &Path, from: &Path, to: &Path, manifest: &mut Manifest, live: bool) -> Check<()> {
    plain(from)?;
    let relative = from.strip_prefix(root)?;
    let dest = to.join(relative);
    if from.is_dir() {
        fs::create_dir(&dest)?;
        for entry in fs::read_dir(from)? {
            let path = entry?.path();
            if live
                && path.file_name().and_then(|n| n.to_str()).is_some_and(|s| {
                    ["-wal", "-shm", "-journal"]
                        .iter()
                        .any(|suf| s.ends_with(suf))
                })
            {
                continue;
            }
            collect(root, &path, to, manifest, live)?;
        }
    } else {
        if !from.is_file() {
            return Err("Invalid profile entry.".into());
        }
        let database = from.extension().is_some_and(|s| s == "sqlite3");
        if live && database {
            let conn =
                Connection::open_with_flags(from, rusqlite::OpenFlags::SQLITE_OPEN_READ_ONLY)?;
            conn.execute("VACUUM INTO ?1", [dest.to_str().ok_or("Invalid path")?])?;
        } else {
            fs::copy(from, &dest)?;
            if hash(from)? != hash(&dest)? {
                return Err("Profile copy verification failed.".into());
            }
        }
        if database {
            check_db(&dest)?
        }
        manifest.insert(
            relative.to_str().ok_or("Invalid path")?.replace('\\', "/"),
            hash(&dest)?,
        );
    }
    Ok(())
}
fn snapshot(source: &Path, destination: &Path, live: bool) -> Check<Manifest> {
    plain(source)?;
    fs::create_dir(destination)?;
    let mut manifest = Manifest::new();
    for name in [
        "workspaces.sqlite3",
        "library",
        "memory",
        "meeting-artifacts",
    ] {
        let path = source.join(name);
        if name == "workspaces.sqlite3" || path.try_exists()? {
            collect(source, &path, destination, &mut manifest, live)?;
        }
    }
    Ok(manifest)
}

impl Core {
    pub fn profile_copy(&self, action: &str, id: &str) -> Result<Value> {
        let work = || -> Check<Value> {
            let base = self.root.join("profile-snapshots");
            fs::create_dir_all(&base)?;
            plain(&base)?;
            if matches!(action, "copies" | "reopen") {
                let parent = self.root.join("recovered-profiles");
                fs::create_dir_all(&parent)?;
                plain(&parent)?;
                let mut ready = Vec::new();
                for entry in fs::read_dir(&parent)? {
                    let entry = entry?;
                    let name = entry.file_name().to_string_lossy().into_owned();
                    if name.len() != 27
                        || !name.split_once('-').is_some_and(|(a, b)| {
                            a.len() == 13
                                && b.len() == 13
                                && a.parse::<u64>().is_ok()
                                && b.parse::<u64>().is_ok()
                        })
                    {
                        continue;
                    }
                    plain(&entry.path())?;
                    let db = entry.path().join("workspaces.sqlite3");
                    plain(&db)?;
                    if action == "reopen" && name == id {
                        return Ok(json!(entry.path()));
                    }
                    ready.push(name)
                }
                if action == "reopen" {
                    return Err("Recovered profile unavailable.".into());
                }
                ready.sort();
                ready.reverse();
                return Ok(json!(ready));
            }
            if action == "list" {
                let mut ids = Vec::new();
                for entry in fs::read_dir(&base)? {
                    let entry = entry?;
                    let name = entry.file_name().to_string_lossy().into_owned();
                    if name.parse::<u64>().is_ok() && entry.path().join("manifest.json").is_file() {
                        ids.push(name)
                    }
                }
                ids.sort();
                ids.reverse();
                return Ok(json!(ids));
            }
            let _guard = self.store()?;
            if action == "save" {
                let name = now().to_string();
                let stage = base.join(format!("pending-{name}"));
                let manifest = snapshot(&self.root, &stage, true)?;
                fs::write(stage.join("manifest.json"), serde_json::to_vec(&manifest)?)?;
                fs::rename(stage, base.join(&name))?;
                return Ok(json!(name));
            }
            if action != "recover" || id.len() != 13 || !id.bytes().all(|b| b.is_ascii_digit()) {
                return Err("Select a snapshot.".into());
            }
            let source = base.join(id);
            plain(&source)?;
            plain(&source.join("manifest.json"))?;
            let expected: Manifest =
                serde_json::from_slice(&fs::read(source.join("manifest.json"))?)?;
            let parent = self.root.join("recovered-profiles");
            fs::create_dir_all(&parent)?;
            plain(&parent)?;
            let name = format!("{}-{}", id, now());
            let stage = parent.join(format!("pending-{name}"));
            if snapshot(&source, &stage, false)? != expected {
                return Err("The backup is incomplete or changed.".into());
            }
            let db = Connection::open(stage.join("workspaces.sqlite3"))?;
            db.execute_batch("BEGIN;DELETE FROM scheduled_local_v1;DELETE FROM desktop_connection;
                DELETE FROM desktop_preferences WHERE key LIKE 'hostedProviders:%' OR key LIKE 'nvidiaAllowed:%' OR key LIKE 'publicPages:%' OR key LIKE 'localSchedules:%';COMMIT;")?;
            drop(db);
            let ready = parent.join(name);
            fs::rename(stage, &ready)?;
            Ok(json!(ready))
        };
        work().map_err(|e| e.to_string())
    }
    pub fn check_scope(&self, w: &str) -> Result<()> {
        selected_workspace(&*self.store()?, w)
    }
    pub fn web_access(&self, w: &str) -> Result<()> {
        let store = self.store()?;
        selected_workspace(&store, w)?;
        provider_policy::require(&store.db, w, "publicPages")
    }
    pub fn profile_root(&self) -> &Path {
        &self.root
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn recovery_is_independent_and_rejects_tampering() {
        let root = std::env::temp_dir().join(format!("wfrestore-{}-{}", std::process::id(), now()));
        let app = Core::open(&root).unwrap();
        let w = app.create_workspace("Recovery".into()).unwrap();
        app.preferences(&format!("publicPages:{w}"), json!(true))
            .unwrap();
        let id = app.profile_copy("save", "").unwrap();
        let id = id.as_str().unwrap();
        let restored = app.profile_copy("recover", id).unwrap();
        let copies = app.profile_copy("copies", "").unwrap();
        assert_eq!(
            app.profile_copy("reopen", copies[0].as_str().unwrap())
                .unwrap(),
            restored
        );
        let copy = Core::open(Path::new(restored.as_str().unwrap())).unwrap();
        copy.check_scope(&w).unwrap();
        assert!(copy.web_access(&w).is_err());
        app.web_access(&w).unwrap();
        fs::write(
            root.join("profile-snapshots")
                .join(id)
                .join("manifest.json"),
            "{}",
        )
        .unwrap();
        assert!(app.profile_copy("recover", id).is_err());
        assert!(app.profile_copy("recover", "..").is_err());
    }
}
