use std::{
    fs,
    time::{SystemTime, UNIX_EPOCH},
};
use wayfinder_core::Core;

#[test]
fn local_entries_extend_the_catalog_without_granting_actions() {
    let nonce = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let root = std::env::temp_dir().join(format!("wayfinder-catalog-{nonce}"));
    fs::create_dir(&root).unwrap();
    let app = Core::open(&root).unwrap();
    let bundled = app.resources("tools").unwrap();
    assert!(!bundled.is_empty());
    let library = root.join("library");
    fs::write(
        library.join("tools/custom.json"),
        r#"{"kind":"tools","name":"Notes","actions":["ignored"],"command":"ignored"}"#,
    )
    .unwrap();
    fs::write(library.join("tools/invalid.json"), "invalid").unwrap();
    let tools = app.resources("tools").unwrap();
    assert_eq!(&tools[..bundled.len()], bundled.as_slice());
    assert_eq!(tools.len(), bundled.len() + 1);
    let local = tools.last().unwrap();
    assert_eq!(local["name"], "Local tool · Notes");
    assert!(local.get("actions").is_none() && local.get("command").is_none());
    let skill = library.join("skills/Summarize");
    fs::create_dir_all(&skill).unwrap();
    fs::write(skill.join("SKILL.md"), [0xff]).unwrap();
    assert_eq!(app.resources("skills").unwrap()[0]["name"], "Summarize");
    fs::write(
        skill.join("resource.json"),
        r#"{"kind":"agents","name":"Wrong"}"#,
    )
    .unwrap();
    assert!(app.resources("skills").unwrap().is_empty());
    assert!(app.resources("../").is_err());
    drop(app);
    fs::remove_dir_all(root).unwrap();
}
