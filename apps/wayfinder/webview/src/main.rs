#![cfg_attr(target_os = "windows", windows_subsystem = "windows")]

use std::sync::Arc;
use serde_json::Value;
use tauri::{Manager, State};
use wayfinder_core::{ChatRequest, Core, ProviderRequest, ShortcutEdit, ShortcutState};

type App = Result<Arc<Core>, String>;
type CommandResult<T> = Result<T, String>;

fn core(state: &State<'_, App>) -> CommandResult<Arc<Core>> {
    state.inner().as_ref().map(Arc::clone).map_err(Clone::clone)
}

#[tauri::command]
fn snapshot(state: State<'_, App>) -> CommandResult<Value> { core(&state)?.snapshot() }
#[tauri::command]
fn create_workspace(state: State<'_, App>, name: String) -> CommandResult<()> { core(&state)?.create_workspace(name) }
#[tauri::command]
fn activate_workspace(state: State<'_, App>, id: String) -> CommandResult<()> { core(&state)?.activate_workspace(id) }
#[tauri::command]
fn create_project(state: State<'_, App>, workspace: String, name: String) -> CommandResult<String> { core(&state)?.create_project(&workspace,&name) }
#[tauri::command]
fn create_chat(state: State<'_, App>, workspace: String, project: Option<String>) -> CommandResult<String> { core(&state)?.create_chat(&workspace,project.as_deref()) }
#[tauri::command]
fn messages(state: State<'_, App>, workspace: String, id: String) -> CommandResult<Vec<Value>> { core(&state)?.messages(&workspace,&id) }
#[tauri::command]
fn update_chat(state: State<'_, App>, workspace: String, id: String, key: String, value: Value) -> CommandResult<()> { core(&state)?.update_chat(&workspace,&id,&key,value) }
#[tauri::command]
fn preference(state: State<'_, App>, key: String, value: Value) -> CommandResult<()> { core(&state)?.preferences(&key,value) }
#[tauri::command]
fn update_shortcut(state: State<'_, App>, revision: u32, edit: ShortcutEdit) -> CommandResult<ShortcutState> {
    core(&state)?.update_shortcut(revision, edit)
}
#[tauri::command]
fn task_history(state: State<'_, App>, workspace: String, task: String) -> CommandResult<Vec<Value>> { core(&state)?.task_history(&workspace,&task) }
#[tauri::command]
fn stop(state: State<'_, App>, workspace: String, id: String) -> CommandResult<()> { core(&state)?.stop(&workspace,&id) }
#[tauri::command]
fn artifact(state: State<'_, App>, workspace: String, id: String) -> CommandResult<Value> { core(&state)?.artifact(workspace,id) }
#[tauri::command]
fn import_artifact(window: tauri::WebviewWindow, state: State<'_, App>, workspace: String) -> CommandResult<bool> {
    #[cfg(windows)]
    {
        use std::{ffi::OsString, os::windows::ffi::OsStringExt};
        use windows_sys::Win32::UI::Controls::Dialogs::{GetOpenFileNameW, OPENFILENAMEW, OFN_FILEMUSTEXIST, OFN_NOCHANGEDIR, OFN_PATHMUSTEXIST};
        let mut name = vec![0u16; 32768];
        let filter: Vec<u16> = "Text files\0*.txt\0\0".encode_utf16().collect();
        let mut options = OPENFILENAMEW {
            lStructSize: std::mem::size_of::<OPENFILENAMEW>() as u32,
            hwndOwner: window.hwnd().map_err(|_| "The Wayfinder window is unavailable.")?.0,
            lpstrFilter: filter.as_ptr(), lpstrFile: name.as_mut_ptr(), nMaxFile: name.len() as u32,
            Flags: OFN_FILEMUSTEXIST | OFN_NOCHANGEDIR | OFN_PATHMUSTEXIST,
            ..Default::default()
        };
        // The paths are selected through the owner window and stay in Rust.
        if unsafe { GetOpenFileNameW(&mut options) } == 0 { return Ok(false); }
        let end = name.iter().position(|unit| *unit == 0).ok_or("Invalid selected path.")?;
        core(&state)?.import_artifact(workspace,OsString::from_wide(&name[..end]).into())?;
        Ok(true)
    }
    #[cfg(not(windows))]
    { let _ = (window,state,workspace); Err("Artifact import is available on Windows.".into()) }
}
#[tauri::command]
fn resources(state: State<'_, App>, kind: String) -> CommandResult<Vec<Value>> { core(&state)?.resources(&kind) }
#[tauri::command]
async fn send(state: State<'_, App>, request: ChatRequest) -> CommandResult<()> {
    let core=core(&state)?;
    tauri::async_runtime::spawn_blocking(move||core.send(request)).await.map_err(|_| "The chat worker stopped unexpectedly.")?
}
#[tauri::command]
async fn provider(state: State<'_, App>, request: ProviderRequest) -> CommandResult<Value> {
    let core=core(&state)?;
    tauri::async_runtime::spawn_blocking(move||core.provider(request)).await.map_err(|_| "The provider worker stopped unexpectedly.")?
}

fn main() -> tauri::Result<()> {
    tauri::Builder::default()
        .setup(|app| {
            let root = std::env::var_os("WAYFINDER_DESKTOP_DATA").map(std::path::PathBuf::from)
                .filter(|path| path.is_absolute()).map_or_else(|| app.path().app_local_data_dir(), Ok);
            let state: App = root.map_err(|_| "Local app data is unavailable.".into())
                .and_then(|path| Core::open(&path).map(Arc::new));
            app.manage(state);
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![snapshot,create_workspace,activate_workspace,create_project,create_chat,messages,update_chat,preference,update_shortcut,task_history,stop,artifact,import_artifact,resources,send,provider])
        .run(tauri::generate_context!())
}
