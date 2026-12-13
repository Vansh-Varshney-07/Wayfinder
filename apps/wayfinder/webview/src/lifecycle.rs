use super::*;
use std::os::windows::process::CommandExt;
use std::path::PathBuf;
use std::process::Command;

pub fn confirm(window: &tauri::WebviewWindow, message: &str) -> bool {
    use windows_sys::Win32::UI::WindowsAndMessaging::*;
    if window.label() != "main" || message.contains('\0') {
        return false;
    }
    let Ok(handle) = window.hwnd() else {
        return false;
    };
    let prompt: Vec<u16> = message.encode_utf16().chain([0]).collect();
    let caption: Vec<u16> = "Wayfinder · Review action\0".encode_utf16().collect();
    unsafe {
        MessageBoxW(
            handle.0,
            prompt.as_ptr(),
            caption.as_ptr(),
            MB_YESNO | MB_DEFBUTTON2 | MB_ICONQUESTION,
        ) == IDYES
    }
}

#[tauri::command]
pub async fn profile(
    window: tauri::WebviewWindow,
    state: State<'_, App>,
    action: String,
    id: String,
) -> CommandResult<Value> {
    if !matches!(action.as_str(), "list" | "copies")
        && !confirm(
            &window,
            match action.as_str() {
                "save" => {
                    "Save all workspace records, chats, files, versions, and memory to an unencrypted local snapshot in your application folder? Anyone with access to that folder may read it."
                }
                "reopen" => "Open the selected recovered profile in a separate window?",
                "recover" => {
                    "Verify this snapshot and open a separate recovered profile? Original files stay in place. Connections and scheduled permissions must be approved again."
                }
                _ => return Err("Unknown action.".into()),
            },
        )
    {
        return Err("Cancelled.".into());
    }
    let app = core(&state)?;
    tauri::async_runtime::spawn_blocking(move || {
        let result = app.profile_copy(&action, &id)?;
        if matches!(action.as_str(), "recover" | "reopen") {
            let path = PathBuf::from(result.as_str().ok_or("Missing profile")?);
            Command::new(std::env::current_exe().map_err(|e| e.to_string())?)
                .env("WAYFINDER_DESKTOP_DATA", &path)
                .env("WEBVIEW2_USER_DATA_FOLDER", path.join("browser"))
                .env("WAYFINDER_RECOVERED", "1")
                .spawn()
                .map_err(|e| e.to_string())?;
        }
        Ok(result)
    })
    .await
    .map_err(|_| "Profile worker stopped.")?
}

#[tauri::command]
pub async fn windows_timer(
    window: tauri::WebviewWindow,
    state: State<'_, App>,
    action: String,
) -> CommandResult<bool> {
    let app = core(&state)?;
    if std::env::var_os("WAYFINDER_DESKTOP_DATA").is_some()
        || app.profile_root()
            != window
                .path()
                .app_local_data_dir()
                .map_err(|e| e.to_string())?
    {
        return Err("Windows scheduling is only available for the primary profile.".into());
    }
    let path = std::env::current_exe().map_err(|e| e.to_string())?;
    let name = format!(
        "Wayfinder Development - {}",
        std::env::var("USERNAME").map_err(|_| "Unknown user")?
    );
    if action != "status"
        && !confirm(
            &window,
            match action.as_str() {
                "enable" => {
                    "Register a Windows task for your signed-in account? It checks Wayfinder every minute even with the window closed. Only previously approved local runs can execute. Disable here before moving this build."
                }
                "disable" => "Remove the Wayfinder Development task from Windows Task Scheduler?",
                _ => return Err("Unknown timer action.".into()),
            },
        )
    {
        return Err("Cancelled.".into());
    }
    tauri::async_runtime::spawn_blocking(move || {
        let exe =
            PathBuf::from(std::env::var_os("SystemRoot").ok_or("Windows folder unavailable.")?)
                .join("System32/schtasks.exe");
        let run = |args: &[&str]| {
            Command::new(&exe)
                .creation_flags(0x08000000)
                .args(args)
                .output()
                .map_err(|e| e.to_string())
        };
        let query = || run(&["/Query", "/TN", &name, "/XML"]);
        let existing = query()?;
        let exists = existing.status.success();
        let line = format!("\"{}\" --check-due", path.display());
        if action == "enable" && !exists {
            let result = run(&[
                "/Create", "/SC", "MINUTE", "/MO", "1", "/TN", &name, "/TR", &line, "/IT", "/RL",
                "LIMITED",
            ])?;
            if !result.status.success() {
                return Err(format!(
                    "Windows could not register the task. {}",
                    String::from_utf8_lossy(&result.stderr)
                ));
            }
        }
        if action == "disable" && exists {
            let xml = String::from_utf8_lossy(&existing.stdout).replace('\0', "");
            if !xml.contains("--check-due") || !xml.contains("Wayfinder.exe") {
                return Err("A different task uses this name.".into());
            }
            if !run(&["/Delete", "/TN", &name, "/F"])?.status.success() {
                return Err("Could not remove task.".into());
            }
        }
        Ok(query()?.status.success())
    })
    .await
    .map_err(|_| "Windows scheduler unavailable.")?
}

pub fn tick() -> Result<(), &'static str> {
    let root = match std::env::var_os("WAYFINDER_DESKTOP_DATA") {
        Some(profile) => PathBuf::from(profile),
        None => {
            PathBuf::from(std::env::var_os("LOCALAPPDATA").ok_or("Local app data unavailable.")?)
                .join("local.wayfinder.desktop")
        }
    };
    // Never create a replacement database or silently switch profiles on a timer tick.
    if !root.is_absolute() || !root.join("workspaces.sqlite3").is_file() {
        return Err("Scheduled workspace is unavailable.");
    }
    let app = Core::open(&root).map_err(|_| "Could not open scheduled workspace.")?;
    app.run_due_once()
        .map_err(|_| "Scheduled check failed. Review Activity.")?;
    Ok(())
}
