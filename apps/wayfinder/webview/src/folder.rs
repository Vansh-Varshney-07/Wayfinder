use super::*;
use crate::lifecycle::confirm;
use std::path::PathBuf;
use std::sync::Mutex;

#[derive(Default)]
pub struct Grant(Mutex<Option<(String, PathBuf)>>);

#[tauri::command]
pub fn choose_folder(
    window: tauri::WebviewWindow,
    state: State<'_, App>,
    grant: State<'_, Grant>,
    workspace: String,
    forget: bool,
) -> CommandResult<String> {
    use std::os::windows::ffi::OsStringExt;
    use windows_sys::Win32::UI::Shell::*;
    let app = core(&state)?;
    app.check_scope(&workspace)?;
    *grant.0.lock().map_err(|_| "Folder busy.")? = None;
    if forget {
        return Ok(String::new());
    }
    let title:Vec<u16>="Choose a folder for this session. Wayfinder may read its contents. Changes require review.\0".encode_utf16().collect();
    let info = BROWSEINFOW {
        hwndOwner: window.hwnd().map_err(|e| e.to_string())?.0,
        lpszTitle: title.as_ptr(),
        ulFlags: BIF_RETURNONLYFSDIRS | BIF_NEWDIALOGSTYLE,
        ..Default::default()
    };
    let mut path = [0u16; 260];
    unsafe {
        let item = SHBrowseForFolderW(&info);
        if item.is_null() {
            return Ok(String::new());
        }
        let ok = SHGetPathFromIDListW(item, path.as_mut_ptr());
        windows_sys::Win32::System::Com::CoTaskMemFree(item.cast());
        if ok == 0 {
            return Err("Choose a local filesystem folder.".into());
        }
    }
    let n = path.iter().position(|c| *c == 0).ok_or("Path too long.")?;
    let path = PathBuf::from(std::ffi::OsString::from_wide(&path[..n]))
        .canonicalize()
        .map_err(|e| e.to_string())?;
    if path.to_string_lossy().starts_with(r"\\?\UNC\") {
        return Err("Use a local folder.".into());
    }
    app.check_scope(&workspace)?;
    let display = path.display().to_string();
    *grant.0.lock().map_err(|_| "Folder busy.")? = Some((workspace, path));
    Ok(display)
}

#[tauri::command]
pub async fn file_plan(
    window: tauri::WebviewWindow,
    state: State<'_, App>,
    grant: State<'_, Grant>,
    workspace: String,
    folder: String,
    steps: Vec<Value>,
) -> CommandResult<Value> {
    let (owner, root) = grant
        .0
        .lock()
        .map_err(|_| "Folder unavailable.")?
        .clone()
        .ok_or("Choose a folder first.")?;
    if owner != workspace || folder != root.display().to_string() {
        return Err("Folder selection changed.".into());
    }
    let work=core(&state)?.prepare_worker(move|app|app.file_plan(&workspace,&root,&steps,|summary|confirm(&window,&format!("Run these actions inside {folder}?\n\n{summary}\nEarlier actions remain if a later step fails. Edited and trashed originals go to .wayfinder-history."))))?;
    tauri::async_runtime::spawn_blocking(work)
        .await
        .map_err(|_| "File worker stopped.")?
}

#[tauri::command]
pub async fn local_decision(
    state: State<'_, App>,
    grant: State<'_, Grant>,
    workspace: String,
    folder: String,
    model: String,
    goal: String,
    observations: Vec<Value>,
) -> CommandResult<Value> {
    let (owner, root) = grant
        .0
        .lock()
        .map_err(|_| "Folder unavailable.")?
        .clone()
        .ok_or("Choose a folder first.")?;
    if workspace != owner || folder != root.display().to_string() {
        return Err("Folder selection changed.".into());
    }
    let work = core(&state)?
        .prepare_worker(move |app| app.local_decision(&workspace, &model, &goal, &observations))?;
    tauri::async_runtime::spawn_blocking(work)
        .await
        .map_err(|_| "Local agent stopped.")?
}
