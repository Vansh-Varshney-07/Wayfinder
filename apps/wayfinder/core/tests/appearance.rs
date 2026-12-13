use serde_json::json;
use wayfinder_core::Core;

#[test]
fn appearance_round_trips_every_palette_across_reopens() {
    let dir = std::env::temp_dir().join(format!(
        "wayfinder-appearance-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    std::fs::create_dir(&dir).unwrap();
    let snapshot = Core::open(&dir).unwrap().snapshot().unwrap();
    let mut choices = vec![
        ("base-light", true),
        ("moonlight", true),
        ("base-dark", false),
        ("amethyst", false),
    ];
    for entry in snapshot["themePresets"].as_array().unwrap() {
        choices.push((
            entry["id"].as_str().unwrap(),
            entry["light"].as_bool().unwrap(),
        ));
    }
    let mut setting = json!({"light":"base-light","dark":"base-dark","mode":"system"});
    for (id, light) in choices {
        let slot = if light { "light" } else { "dark" };
        setting[slot] = json!(id);
        for mode in [slot, "system"] {
            setting["mode"] = json!(mode);
            Core::open(&dir)
                .unwrap()
                .preferences("appearance", setting.clone())
                .unwrap();
            let saved = Core::open(&dir).unwrap().snapshot().unwrap();
            assert_eq!(saved["preferences"]["appearance"], setting);
        }
    }
    std::fs::remove_dir_all(dir).unwrap();
}
