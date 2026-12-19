//! Session-scoped folder operations. Nothing here launches files or shell commands.
use super::*;
use sha2::{Digest, Sha256};
use std::fs;
use std::io::{Read, Write};
use std::os::windows::fs::MetadataExt;
use std::path::Component;

type Checked<T> = std::result::Result<T, Box<dyn std::error::Error>>;
const HISTORY: &str = ".wayfinder-history";
const LIMIT: u64 = 1024 * 1024;

fn checked(root: &Path, name: &str) -> Checked<PathBuf> {
    let mut path = root.to_owned();
    if name.is_empty()
        || name.len() > 500
        || name.contains(':')
        || name.chars().any(char::is_control)
    {
        return Err("Use a relative path.".into());
    }
    for component in Path::new(name).components() {
        let Component::Normal(part) = component else {
            return Err("Choose a path under this folder.".into());
        };
        let label = part.to_str().ok_or("Invalid path.")?;
        let stem = label.split('.').next().unwrap_or("").trim().to_uppercase();
        if label.ends_with([' ', '.'])
            || label.eq_ignore_ascii_case(HISTORY)
            || label.eq_ignore_ascii_case(".git")
            || matches!(
                stem.as_str(),
                "CON" | "PRN" | "AUX" | "NUL" | "CONIN$" | "CONOUT$"
            )
            || stem.starts_with("COM") && stem.len() == 4
            || stem.starts_with("LPT") && stem.len() == 4
        {
            return Err("Reserved filename.".into());
        }
        path.push(part);
        if let Ok(meta) = fs::symlink_metadata(&path) {
            if meta.file_attributes() & 0x400 != 0 || !path.canonicalize()?.starts_with(root) {
                return Err("Links are outside this grant.".into());
            }
        }
    }
    Ok(path)
}

fn destination(root: &Path, name: &str) -> Checked<PathBuf> {
    let path = checked(root, name)?;
    if path.try_exists()? {
        return Err("Destination already exists.".into());
    }
    Ok(path)
}

fn text_path(path: &Path) -> Checked<()> {
    let ext = path
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or("")
        .to_ascii_lowercase();
    if !matches!(
        ext.as_str(),
        "md" | "markdown" | "txt" | "csv" | "json" | "log" | "tsv"
    ) {
        return Err("Use a supported text file.".into());
    }
    Ok(())
}
fn read(path: &Path) -> Checked<String> {
    text_path(path)?;
    let mut s = String::new();
    fs::File::open(path)?
        .take(LIMIT + 1)
        .read_to_string(&mut s)?;
    if s.len() as u64 > LIMIT {
        return Err("Text exceeds 1 MiB.".into());
    }
    Ok(s)
}
fn save_old(root: &Path, path: &Path) -> Checked<PathBuf> {
    let history = root.join(HISTORY);
    if !history.try_exists()? {
        fs::create_dir(&history)?
    }
    if fs::symlink_metadata(&history)?.file_attributes() & 0x400 != 0 {
        return Err("Invalid recovery folder.".into());
    }
    let bucket = history.join(format!(
        "{}-{:x}",
        SystemTime::now().duration_since(UNIX_EPOCH)?.as_nanos(),
        std::process::id()
    ));
    fs::create_dir(&bucket)?;
    fs::write(
        bucket.join("original.txt"),
        path.strip_prefix(root)?.to_string_lossy().as_bytes(),
    )?;
    let old = bucket.join("content");
    fs::rename(path, &old)?;
    Ok(old)
}
fn copy_tree(root: &Path, source: &Path, target: &Path, depth: usize) -> Checked<()> {
    if depth > 64 {
        return Err("Directory nesting exceeds 64 levels.".into());
    }
    checked(
        root,
        source.strip_prefix(root)?.to_str().ok_or("Invalid name.")?,
    )?;
    if source.is_dir() {
        fs::create_dir(target)?;
        for child in fs::read_dir(source)? {
            let child = child?;
            copy_tree(
                root,
                &child.path(),
                &target.join(child.file_name()),
                depth + 1,
            )?;
        }
    } else {
        let mut input = fs::File::open(source)?;
        let mut output = fs::OpenOptions::new()
            .create_new(true)
            .write(true)
            .open(target)?;
        let size = input.metadata()?.len();
        if std::io::copy(&mut input, &mut output)? != size {
            return Err("Source changed during copy.".into());
        }
        output.flush()?;
        output.sync_all()?;
    }
    Ok(())
}

fn inspect_lines(path: &Path, op: &str, value: &str) -> Checked<String> {
    let start = if op == "lines" {
        value.trim().parse::<usize>().ok().filter(|n| *n > 0)
            .ok_or("Choose a starting line of 1 or higher.")?
    } else {
        if value.trim().is_empty() || value.len() > 256 || value.contains(['\r', '\n']) {
            return Err("Choose a single search phrase of 1–256 bytes.".into());
        }
        1
    };
    let content = read(path)?;
    let mut rows = Vec::new();
    for (index, line) in content.lines().enumerate().skip(start - 1) {
        let offset = if op == "find_text" {
            let Some(offset) = line.find(value) else { continue };
            offset
        } else {
            0
        };
        if rows.len() == 40 {
            rows.push(format!("[More results from line {}]", index + 1));
            break;
        }
        // Keep the matching phrase visible even inside a long, minified line.
        let left = line[..offset].char_indices().rev().nth(79).map_or(0, |(i, _)| i);
        let excerpt: String = line[left..].chars().take(400).collect();
        let prefix = if left > 0 { "…" } else { "" };
        let suffix = if left + excerpt.len() < line.len() { "…" } else { "" };
        rows.push(format!("{}: {prefix}{excerpt}{suffix}", index + 1));
    }
    if rows.is_empty() {
        return Ok(if op == "lines" { "No lines at this position." } else { "No exact matches." }.into());
    }
    Ok(rows.join("\n"))
}

fn run(root: &Path, step: &Value, last: &str) -> Checked<String> {
    let op = step["op"].as_str().ok_or("Missing tool name.")?;
    let name = step["path"].as_str().unwrap_or("");
    let value = step["value"].as_str().unwrap_or("");
    if op == "history" {
        let base = root.join(HISTORY);
        if !base.try_exists()? {
            return Ok("No previous copies.".into());
        }
        if fs::symlink_metadata(&base)?.file_attributes() & 0x400 != 0 {
            return Err("Invalid history.".into());
        }
        let mut lines = Vec::new();
        for entry in fs::read_dir(base)?.take(500) {
            let entry = entry?;
            if entry.metadata()?.file_attributes() & 0x400 != 0
                || !entry.path().join("content").exists()
            {
                continue;
            }
            let origin = entry.path().join("original.txt");
            if fs::symlink_metadata(&origin)?.file_attributes() & 0x400 != 0 {
                continue;
            }
            lines.push(format!(
                "{}  {}",
                entry.file_name().to_string_lossy(),
                read(&origin)?
            ));
        }
        return Ok(lines.join("\n"));
    }
    if op == "restore" {
        if name.is_empty() || !name.bytes().all(|b| b.is_ascii_hexdigit() || b == b'-') {
            return Err("Choose a recovery ID.".into());
        }
        let mut source = root.to_owned();
        for part in [HISTORY, name, "content"] {
            source.push(part);
            if fs::symlink_metadata(&source)?.file_attributes() & 0x400 != 0 {
                return Err("Invalid recovery path.".into());
            }
        }
        let target = destination(root, value)?;
        let original = source.with_file_name("original.txt");
        if fs::symlink_metadata(&original)?.file_attributes() & 0x400 != 0 {
            return Err("Invalid recovery record.".into());
        }
        let label = read(&original)?;
        if source.is_file() && Path::new(&label).extension() != target.extension() {
            return Err("Keep the original extension.".into());
        }
        fs::rename(source, target)?;
        return Ok(format!("Restored {value}"));
    }
    let path = if name.is_empty() && matches!(op, "list" | "search") {
        root.to_owned()
    } else {
        checked(root, name)?
    };
    match op {
        "list" | "search" => {
            let mut dirs = vec![path];
            let mut rows = Vec::new();
            let mut count = 0;
            while let Some(current) = dirs.pop() {
                for entry in fs::read_dir(current)? {
                    count += 1;
                    if count > 10000 || rows.len() >= 500 {
                        return Ok(format!("{}\nResults limited.", rows.join("\n")));
                    }
                    let entry = entry?;
                    let p = entry.path();
                    let rel = p.strip_prefix(root)?.to_string_lossy();
                    if checked(root, &rel).is_err() {
                        continue;
                    }
                    let meta = entry.metadata()?;
                    if op == "search" && meta.is_dir() {
                        dirs.push(p.clone())
                    }
                    if op == "list" || rel.to_lowercase().contains(&value.to_lowercase()) {
                        rows.push(if meta.is_dir() {
                            format!("{rel}/")
                        } else {
                            format!("{rel}  ({} bytes)", meta.len())
                        })
                    }
                }
            }
            rows.sort();
            Ok(rows.join("\n"))
        }
        "read" => read(&path),
        "find_text" | "lines" => inspect_lines(&path, op, value),
        "hash" => {
            let mut h = Sha256::new();
            std::io::copy(&mut fs::File::open(path)?, &mut h)?;
            Ok(format!("{:x}", h.finalize()))
        }
        "mkdir" => {
            fs::create_dir(path)?;
            Ok(format!("Created {name}"))
        }
        "write" | "edit" => {
            text_path(&path)?;
            let body = if value == "{{previous}}" { last } else { value };
            library::validate_text(body)?;
            let old = if op == "edit" {
                read(&path)?;
                Some(save_old(root, &path)?)
            } else {
                None
            };
            if let Err(e) = library::write_export(&path, body.as_bytes()) {
                if let Some(p) = old {
                    if !path.exists() {
                        fs::rename(p, &path)?
                    }
                }
                return Err(e);
            }
            Ok(format!("Saved {name}"))
        }
        "move" | "copy" => {
            let dest = destination(root, value)?;
            if path.is_file() && path.extension() != dest.extension() {
                return Err("Keep the same extension.".into());
            }
            if op == "move" {
                fs::rename(&path, &dest)?
            } else {
                if dest.starts_with(&path) {
                    return Err("Cannot copy a folder inside itself.".into());
                }
                copy_tree(root, &path, &dest, 0)?;
            }
            Ok(format!("{op}: {name} → {value}"))
        }
        "trash" => {
            let old = save_old(root, &path)?;
            Ok(format!(
                "Moved to recovery: {}",
                old.parent().unwrap().file_name().unwrap().to_string_lossy()
            ))
        }
        _ => Err("Unsupported file operation.".into()),
    }
}
impl Core {
    pub fn file_plan(
        &self,
        w: &str,
        root: &Path,
        steps: &[Value],
        approve: impl FnOnce(&str) -> bool,
    ) -> Result<Value> {
        self.check_scope(w)?;
        if steps.is_empty() || steps.len() > 20 {
            return Err("Choose 1–20 actions.".into());
        }
        let canonical = root.canonicalize().map_err(|e| e.to_string())?;
        let profile = self.root.canonicalize().map_err(|e| e.to_string())?;
        if canonical != root
            || !root.is_dir()
            || root.parent().is_none()
            || root.starts_with(&profile)
            || profile.starts_with(root)
        {
            return Err("Choose a separate working folder.".into());
        }
        let mut summary = String::new();
        for step in steps {
            let op = step["op"].as_str().ok_or("Missing operation.")?;
            let name = step["path"].as_str().unwrap_or("");
            let value = step["value"].as_str().unwrap_or("");
            if !matches!(
                op,
                "list"
                    | "read"
                    | "lines"
                    | "find_text"
                    | "search"
                    | "hash"
                    | "history"
                    | "move"
                    | "mkdir"
                    | "copy"
                    | "write"
                    | "edit"
                    | "trash"
                    | "restore"
            ) {
                return Err("Unknown tool.".into());
            }
            if !matches!(op, "list" | "read" | "lines" | "find_text" | "search" | "hash" | "history") {
                let detail = if matches!(op, "write" | "edit") && value != "{{previous}}" {
                    format!("{} bytes", value.len())
                } else {
                    value.to_string()
                };
                summary.push_str(&format!("{} {} {}\n", op, json!(name), json!(detail)));
            }
        }
        if !summary.is_empty() && (summary.len() > 1800 || !approve(&summary)) {
            return Err("Plan cancelled or too long for review.".into());
        }
        let mut outputs = vec![];
        let mut last = String::new();
        for (i, step) in steps.iter().enumerate() {
            self.check_scope(w)?;
            match run(root, step, &last) {
                Ok(text) => {
                    last = text;
                    outputs.push(json!({"step":i+1,"result":last.chars().take(32000).collect::<String>(),"truncated":last.chars().count()>32000}));
                }
                Err(e) => {
                    outputs.push(json!({"step":i+1,"error":e.to_string()}));
                    break;
                }
            }
        }
        Ok(json!(outputs))
    }
}
#[test]
fn scoped_batch_and_undo() {
    let tmp = std::env::temp_dir().join(format!("wf-batch-{}-{}", std::process::id(), now()));
    let core = Core::open(&tmp.join("profile")).unwrap();
    let w = core.create_workspace("Work".into()).unwrap();
    fs::create_dir(tmp.join("folder")).unwrap();
    let root = tmp.join("folder").canonicalize().unwrap();
    fs::write(root.join("notes.txt"), format!("{}{}Needle\r\nlast", "line\n".repeat(50), "字".repeat(500))).unwrap();
    let lookups = json!([
        {"op":"find_text","path":"notes.txt","value":"Needle"},
        {"op":"lines","path":"notes.txt","value":"52"}
    ]);
    let found = core.file_plan(&w, &root, lookups.as_array().unwrap(), |_| panic!("read-only")).unwrap();
    let hit = found[0]["result"].as_str().unwrap();
    assert!(hit.starts_with("51: …") && hit.ends_with("Needle"));
    assert_eq!(found[1]["result"], "52: last");
    assert!(inspect_lines(&root.join("notes.txt"), "lines", "0").is_err());
    assert!(inspect_lines(&root.join("notes.txt"), "find_text", "").is_err());
    let steps = json!([{"op":"write","path":"one.txt","value":"Hello"},{"op":"read","path":"one.txt"},{"op":"write","path":"two.md","value":"{{previous}}"},{"op":"edit","path":"one.txt","value":"Changed"}]);
    assert!(
        core.file_plan(&w, &root, steps.as_array().unwrap(), |_| false)
            .is_err()
    );
    assert!(!root.join("one.txt").exists());
    let result = core
        .file_plan(&w, &root, steps.as_array().unwrap(), |_| true)
        .unwrap();
    assert!(result[3]["result"].is_string(), "{result}");
    assert_eq!(read(&root.join("two.md")).unwrap(), "Hello");
    let id = run(&root, &json!({"op":"history"}), "")
        .unwrap()
        .split_whitespace()
        .next()
        .unwrap()
        .to_owned();
    run(
        &root,
        &json!({"op":"restore","path":id,"value":"recovered.txt"}),
        "",
    )
    .unwrap();
    assert_eq!(read(&root.join("recovered.txt")).unwrap(), "Hello");
    fs::create_dir(root.join("src")).unwrap();
    fs::write(root.join("src/data.bin"), [0, 1, 2]).unwrap();
    run(&root, &json!({"op":"copy","path":"src","value":"out"}), "").unwrap();
    assert!(
        run(
            &root,
            &json!({"op":"copy","path":"src","value":"src/bad"}),
            ""
        )
        .is_err()
    );
    let bin = run(&root, &json!({"op":"trash","path":"out"}), "").unwrap();
    run(
        &root,
        &json!({"op":"restore","path":bin.split_whitespace().last().unwrap(),"value":"back"}),
        "",
    )
    .unwrap();
    assert_eq!(fs::read(root.join("back/data.bin")).unwrap(), [0, 1, 2]);
    for name in [
        "../bad",
        "C:/bad",
        "foo.txt:zone",
        ".git/config",
        "CON",
        "/bad",
    ] {
        assert!(checked(&root, name).is_err())
    }
}
