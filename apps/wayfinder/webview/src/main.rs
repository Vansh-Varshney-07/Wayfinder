#![cfg_attr(target_os = "windows", windows_subsystem = "windows")]

mod browser;
mod folder;
mod lifecycle;
use std::sync::Arc;
use serde_json::Value;
use tauri::{Manager, State};
use wayfinder_core::{ChatRequest, Core, ProviderRequest, ShortcutEdit, ShortcutState};
use wayfinder_core::{library, workspace_organisation};

struct App {
    root: Option<std::path::PathBuf>,
    opened: std::sync::Mutex<Option<Arc<Core>>>,
}
type CommandResult<T> = Result<T, String>;

impl App {
    fn connect(&self) -> CommandResult<Arc<Core>> {
        let mut opened = self.opened.lock().map_err(|_| "Restart Wayfinder to reopen the workspace.")?;
        if let Some(core) = opened.as_ref() {
            return Ok(Arc::clone(core));
        }
        let root = self.root.as_deref().ok_or("Local app data is unavailable.")?;
        let core = Arc::new(Core::open(root)?);
        core.start_scheduler();
        *opened = Some(Arc::clone(&core));
        Ok(core)
    }
}

fn core(state: &State<'_, App>) -> CommandResult<Arc<Core>> {
    state.inner().connect()
}

#[test]
fn retry_opens_after_other_instance_releases_workspace() {
    let root = std::env::temp_dir().join(format!("wayfinder-retry-{}", std::process::id()));
    std::fs::create_dir(&root).unwrap();
    let owner = Core::open(&root).unwrap();
    owner.create_workspace("Preserved".into()).unwrap();
    let app = App { root: Some(root.clone()), opened: Default::default() };
    assert!(app.connect().err().unwrap().contains("another Wayfinder instance"));
    drop(owner);
    let connection = app.connect().unwrap();
    assert_eq!(connection.snapshot().unwrap()["workspaces"][0]["name"], "Preserved");
    assert!(Arc::ptr_eq(&connection, &app.connect().unwrap()));
    drop(connection);
    drop(app);
    for _ in 0..50 {
        if std::fs::remove_dir_all(&root).is_ok() { return; }
        std::thread::sleep(std::time::Duration::from_millis(20));
    }
    panic!("Temporary workspace remained busy");
}

#[tauri::command]
async fn public_pages(window:tauri::WebviewWindow,state:State<'_,App>,workspace:String,urls:Vec<String>)->CommandResult<Vec<Value>>{
    if window.label()!="main"{return Err("Open the main workspace.".into())}
    let worker=core(&state)?.prepare_worker(move |app|app.public_pages(&workspace,&urls,||{
        #[cfg(windows)] {
            use windows_sys::Win32::UI::WindowsAndMessaging::*;
            let Ok(handle)=window.hwnd() else{return false};
            let url=urls.join("\n");
            let prompt:Vec<u16>=format!("Load each listed page once? Each site receives your IP address and the requested path. No cookies or account details are sent.\n\n{url}\0").encode_utf16().collect();
            unsafe {MessageBoxW(handle.0,prompt.as_ptr(),"Wayfinder · Allow web access\0".encode_utf16().collect::<Vec<_>>().as_ptr(),MB_YESNO|MB_DEFBUTTON2|MB_ICONQUESTION)==IDYES}
        }
        #[cfg(not(windows))] {false}
    }))?;
    tauri::async_runtime::spawn_blocking(worker).await.map_err(|_|"Page request interrupted.")?
}
#[tauri::command]
async fn office_text(state:State<'_,App>,workspace:String,format:String,encoded:String)->CommandResult<String>{
    let worker=core(&state)?.prepare_worker(move |app|app.office_text(&workspace,&format,encoded))?;
    tauri::async_runtime::spawn_blocking(worker).await.map_err(|_|"Document preview was interrupted.")?
}
#[tauri::command]
fn snapshot(state: State<'_, App>) -> CommandResult<Value> { core(&state)?.snapshot() }
#[tauri::command]
fn create_workspace(state: State<'_, App>, name: String) -> CommandResult<String> { core(&state)?.create_workspace(name) }
#[tauri::command]
fn activate_workspace(state: State<'_, App>, id: String) -> CommandResult<()> { core(&state)?.activate_workspace(id) }
#[tauri::command]
async fn workspace_command(state: State<'_, App>, request: workspace_organisation::Command) -> CommandResult<workspace_organisation::Reply> {
    let core=core(&state)?;
    let worker = core.prepare_worker(move |core| core.workspace_command(request))?;
    tauri::async_runtime::spawn_blocking(worker).await.map_err(|_|"The workspace request was interrupted.")?
}
#[tauri::command]
async fn library_command(state: State<'_, App>, request: library::Command) -> CommandResult<library::Reply> {
    let core=core(&state)?;
    let worker = core.prepare_worker(move |core| core.library_command(request))?;
    tauri::async_runtime::spawn_blocking(worker).await.map_err(|_|"The Library request was interrupted. Your draft has been kept.")?
}

#[cfg(windows)]
fn document_picker(window: &tauri::WebviewWindow, save_name: Option<&str>) -> CommandResult<Option<std::path::PathBuf>> {
    use std::{ffi::OsString,os::windows::ffi::OsStringExt};
    use windows_sys::Win32::UI::Controls::Dialogs::{GetOpenFileNameW,GetSaveFileNameW,OPENFILENAMEW,OFN_FILEMUSTEXIST,OFN_NOCHANGEDIR,OFN_PATHMUSTEXIST};
    let mut path=vec![0u16;32768];
    if let Some(name)=save_name {
        let safe_name=name.replace(['/', '\\', ':', '*', '?', '"', '<', '>', '|'],"_");
        let encoded:Vec<u16>=safe_name.encode_utf16().take(200).collect();
        path[..encoded.len()].copy_from_slice(&encoded);
    }
    let filter:Vec<u16>=if save_name.is_some_and(|name|name.ends_with(".docx")){
        "Word document\0*.docx\0\0"
    }else if save_name.is_some_and(|name|name.ends_with(".wfbackup")){
        "Wayfinder backup\0*.wfbackup\0\0"
    }else{"Text and Markdown\0*.txt;*.md;*.markdown\0\0"}.encode_utf16().collect();
    let mut options=OPENFILENAMEW {
        lStructSize:std::mem::size_of::<OPENFILENAMEW>() as u32,
        hwndOwner:window.hwnd().map_err(|_|"The Wayfinder window is unavailable.")?.0,
        lpstrFilter:filter.as_ptr(),lpstrFile:path.as_mut_ptr(),nMaxFile:path.len() as u32,
        Flags:OFN_NOCHANGEDIR|OFN_PATHMUSTEXIST|if save_name.is_none(){OFN_FILEMUSTEXIST}else{0},
        ..Default::default()
    };
    // Only the native picker supplies filesystem paths to the document adapter.
    let accepted=unsafe {if save_name.is_some(){GetSaveFileNameW(&mut options)}else{GetOpenFileNameW(&mut options)}};
    if accepted==0 {return Ok(None);}
    let end=path.iter().position(|unit|*unit==0).ok_or("Invalid selected path.")?;
    Ok(Some(OsString::from_wide(&path[..end]).into()))
}

#[tauri::command]
fn export_report(window:tauri::WebviewWindow,text:String)->CommandResult<bool>{
    if window.label()!="main"||text.trim().is_empty(){return Err("Review a nonempty report first.".into());}
    library::validate_text(&text).map_err(|e|e.to_string())?;
    #[cfg(windows)] {
        let Some(path)=document_picker(&window,Some("Research.md"))? else{return Ok(false)};
        let ext=path.extension().and_then(|e|e.to_str()).unwrap_or("").to_ascii_lowercase();
        if !matches!(ext.as_str(),"txt"|"md"|"markdown"){return Err("Choose a Markdown or text file.".into());}
        library::write_export(&path,text.as_bytes()).map_err(|e|e.to_string())?;
        Ok(true)
    }
    #[cfg(not(windows))] {Err("Use Windows for export.".into())}
}

#[tauri::command]
fn save_backup(window:tauri::WebviewWindow,encoded:String)->CommandResult<bool>{
    #[cfg(windows)]
    {
        if !encoded.starts_with("WF1.") || encoded.len()>13_000_000 {return Err("Invalid backup size.".into());}
        let Some(path)=document_picker(&window,Some("Library.wfbackup"))? else{return Ok(false)};
        if path.extension().and_then(|ext|ext.to_str())!=Some("wfbackup"){return Err("Choose a .wfbackup file.".into());}
        library::write_export(&path,encoded.as_bytes()).map_err(|_|"Choose an unused filename and check the destination.")?;
        Ok(true)
    }
    #[cfg(not(windows))]
    {let _=(window,encoded);Err("Backup export is available on Windows.".into())}
}
#[tauri::command]
fn import_library(window: tauri::WebviewWindow,state: State<'_,App>,workspace:String) -> CommandResult<Option<library::Reply>> {
    #[cfg(windows)]
    {
        let Some(path)=document_picker(&window,None)? else{return Ok(None)};
        core(&state)?.import_library(&workspace,&path).map(Some)
    }
    #[cfg(not(windows))]
    {let _=(window,state,workspace);Err("Native document import is available on Windows.".into())}
}

#[tauri::command]
async fn export_library(window: tauri::WebviewWindow,state: State<'_,App>,workspace:String,id:String,revision:i64,word:Option<bool>) -> CommandResult<bool> {
    #[cfg(windows)]
    {
        let core=core(&state)?;
        let document=core.library_command(library::Command::Open{workspace:workspace.clone(),id:id.clone()})?.document.ok_or("The document is unavailable.")?;
        if document.item.revision!=revision{return Err("A newer document revision is available. Review it before exporting.".into());}
        let name=if word==Some(true){
            format!("{}.docx",document.item.name.trim_end_matches(".md").trim_end_matches(".txt"))
        }else if document.item.name.ends_with(&format!(".{}",document.item.format)){document.item.name}else{format!("{}.{}",document.item.name,document.item.format)};
        let Some(path)=document_picker(&window,Some(&name))? else{return Ok(false)};
        if word==Some(true){
            let worker=core.prepare_worker(move |app|app.export_word(&workspace,&id,revision,&path))?;
            tauri::async_runtime::spawn_blocking(worker).await.map_err(|_|"Word export interrupted.")??;
        }else{
            core.export_library(&workspace,&id,revision,&path)?;
        }
        Ok(true)
    }
    #[cfg(not(windows))]
    {let _=(window,state,workspace,id,revision,word);Err("Native document export is available on Windows.".into())}
}
#[tauri::command]
fn create_project(state: State<'_, App>, workspace: String, name: String) -> CommandResult<String> { core(&state)?.create_project(&workspace,&name) }
#[tauri::command]
fn create_chat(state: State<'_, App>, workspace: String, project: Option<String>) -> CommandResult<String> { core(&state)?.create_chat(&workspace,project.as_deref()) }
#[tauri::command]
fn messages(state: State<'_, App>, workspace: String, id: String) -> CommandResult<Vec<Value>> { core(&state)?.messages(&workspace,&id) }
#[tauri::command]
fn update_chat(state: State<'_, App>, workspace: String, id: String, key: String, value: Value) -> CommandResult<()> { core(&state)?.update_chat(&workspace,&id,&key,value) }
#[tauri::command]
fn preference(window:tauri::WebviewWindow,state: State<'_, App>, key: String, value: Value) -> CommandResult<()> {
    core(&state)?.preferences(&key,value.clone())?;
    if let Some(w)=key.strip_prefix("publicPages:"){
        if value==false {
            if let Some(view)=window.app_handle().get_webview_window(&format!("browse-{w}")){view.destroy().map_err(|e|e.to_string())?;}
        }
    }
    Ok(())
}
#[tauri::command]
fn update_shortcut(state: State<'_, App>, revision: u32, edit: ShortcutEdit) -> CommandResult<ShortcutState> {
    core(&state)?.update_shortcut(revision, edit)
}
#[tauri::command]
fn task_history(state: State<'_, App>, workspace: String, task: String) -> CommandResult<Vec<Value>> { core(&state)?.task_history(&workspace,&task) }
#[tauri::command]
fn stop(state: State<'_, App>, workspace: String, id: String) -> CommandResult<()> { core(&state)?.stop(&workspace,&id) }
#[tauri::command]
fn stop_task(state: State<'_, App>, workspace: String, task: String) -> CommandResult<()> {
    core(&state)?.stop_task(&workspace, &task)
}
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
// Select a built-in review path locally. Never dispatch generated instructions here.
#[tauri::command]
fn suggest_mode(goal: String) -> CommandResult<&'static str> {
    if goal.trim().is_empty() || goal.len()>23900 || goal.trim_start().starts_with('/') {
        return Err("Enter a plain-language goal first.".into());
    }
    let lower = goal.to_lowercase();
    let words: Vec<_> = lower.split(|c:char| !c.is_alphanumeric()).collect();
    let any = |terms:&[&str]| terms.iter().any(|s|words.contains(s));
    Ok(if any(&["file","files","folder","folders","directory","rename","mkdir","sha256"]) {
        "files"
    } else if any(&["website","webpage","browser","https","url"]) {
        "browser"
    } else if any(&["critique","proofread","review","revise"]) {
        "team"
    } else {
        "agent"
    })
}

#[test]
fn routing_selects_review_paths_only() {
    for (goal,mode) in [("Rename files","files"),("Review this draft","team"),
        ("Open https://example.org","browser"),("Plan a trip","agent")] {
        assert_eq!(suggest_mode(goal.into()).unwrap(),mode);
    }
    assert!(suggest_mode("/steps".into()).is_err());
}

#[tauri::command]
fn resources(state: State<'_, App>, kind: String) -> CommandResult<Vec<Value>> { core(&state)?.resources(&kind) }
#[tauri::command]
fn draft_workflow(state:State<'_,App>,request:ChatRequest,steps:Vec<String>)->CommandResult<String>{
    core(&state)?.draft_workflow(request,steps)
}
#[tauri::command]
fn review_workflow_copy(state:State<'_,App>,workspace:String,task:String)->CommandResult<library::Reply>{
    core(&state)?.review_workflow_copy(&workspace,&task)
}
#[tauri::command]
fn workflow(state:State<'_,App>,workspace:String,task:String)->CommandResult<Value>{
    core(&state)?.workflow(&workspace,&task)
}
#[tauri::command]
async fn control_workflow(state:State<'_,App>,request:wayfinder_core::WorkflowAction)->CommandResult<()>{
    let app=core(&state)?;
    if !request.starts_worker() { return app.control_workflow(request); }
    let worker=app.prepare_worker(move |core|core.control_workflow(request))?;
    tauri::async_runtime::spawn_blocking(worker).await.map_err(|_|"Workflow worker interrupted.")?
}
#[tauri::command]
async fn send(state: State<'_, App>, request: ChatRequest) -> CommandResult<()> {
    let core=core(&state)?;
    let worker = core.prepare_worker(move |core| core.send(request))?;
    tauri::async_runtime::spawn_blocking(worker).await.map_err(|_| "The chat worker stopped unexpectedly.")?
}
#[tauri::command]
async fn provider(state: State<'_, App>, request: ProviderRequest) -> CommandResult<Value> {
    let core=core(&state)?;
    let worker = core.prepare_worker(move |core| core.provider(request))?;
    tauri::async_runtime::spawn_blocking(worker).await.map_err(|_| "The provider worker stopped unexpectedly.")?
}

#[tauri::command]
async fn open_trial(window: tauri::WebviewWindow, state:State<'_,App>, workspace:String) -> CommandResult<()> {
    if window.label()!="main" || workspace.len()!=32 || !workspace.bytes().all(|b|b.is_ascii_hexdigit()){
        return Err("Choose an active workspace.".into());
    }
    core(&state)?.booking(&workspace,"status","")?;
    let label=format!("trial-{workspace}");
    let app=window.app_handle();
    if let Some(existing)=app.get_webview_window(&label){
        existing.unminimize().map_err(|_|"Could not restore the test window.")?;
        return existing.set_focus().map_err(|_|"Could not focus the test window.".into());
    }
    let profile=std::env::var_os("WAYFINDER_DESKTOP_DATA").map(std::path::PathBuf::from)
        .filter(|path|path.is_absolute()).map_or_else(||app.path().app_local_data_dir(),Ok)
        .map_err(|_|"No local browser directory.")?.join("test-profiles").join(&workspace);
    tauri::WebviewWindowBuilder::new(app,label,tauri::WebviewUrl::App("trial.html".into()))
        .title("Wayfinder · Local browser test").inner_size(620.0,570.0).min_inner_size(430.0,420.0)
        .data_directory(profile).incognito(true).disable_drag_drop_handler()
        .on_navigation(|url|url.as_str()=="http://tauri.localhost/trial.html")
        .on_new_window(|_,_|tauri::webview::NewWindowResponse::Deny)
        .build().map_err(|_|"Could not start the local test browser.")?;
    Ok(())
}

#[tauri::command]
fn trial_step(window:tauri::WebviewWindow,state:State<'_,App>,action:String,expected:String)->CommandResult<Value>{
    let workspace=window.label().strip_prefix("trial-").ok_or("Open Browser Sessions first.")?;
    core(&state)?.booking(workspace,&action,&expected)
}

fn trial_commands() -> impl Fn(tauri::ipc::Invoke<tauri::Wry>) -> bool + Send + Sync + 'static {
    tauri::generate_handler![trial_step]
}

#[tauri::command]
fn background(window:tauri::WebviewWindow)->CommandResult<()> {
    use tauri::menu::{Menu,MenuItem};
    use tauri::tray::TrayIconBuilder;
    if window.label()!="main" {return Err("Use the main window.".into())}
    let app=window.app_handle();
    if app.tray_by_id("wayfinder-background").is_none(){
        let show=MenuItem::with_id(app,"show-main","Open Wayfinder",true,None::<&str>).map_err(|e|e.to_string())?;
        let menu=Menu::with_items(app,&[&show]).map_err(|e|e.to_string())?;
        let icon=app.default_window_icon().ok_or("No tray icon available.")?.clone();
        TrayIconBuilder::with_id("wayfinder-background")
            .icon(icon).tooltip("Wayfinder · Background tasks").menu(&menu)
            .show_menu_on_left_click(true)
            .on_menu_event(|app,event|{
                if event.id().as_ref()=="show-main" {
                    if let Some(main)=app.get_webview_window("main"){
                        let _=main.show();
                        let _=main.unminimize();
                        let _=main.set_focus();
                    }
                }
            }).build(app).map_err(|e|e.to_string())?;
    }
    window.hide().map_err(|e|e.to_string())
}

fn main_commands() -> impl Fn(tauri::ipc::Invoke<tauri::Wry>) -> bool + Send + Sync + 'static {
    tauri::generate_handler![lifecycle::profile,lifecycle::windows_timer,folder::choose_folder,folder::file_plan,folder::local_decision,browser::browser_action,background,public_pages,export_report,open_trial,snapshot,create_workspace,activate_workspace,workspace_command,library_command,import_library,export_library,create_project,create_chat,messages,update_chat,preference,update_shortcut,task_history,stop,stop_task,artifact,import_artifact,suggest_mode,resources,send,provider,draft_workflow,workflow,control_workflow,review_workflow_copy,office_text,save_backup]
}

fn main() -> tauri::Result<()> {
    if std::env::args_os().nth(1).is_some_and(|arg| arg == "--check-due") {
        if let Err(message) = lifecycle::tick() {
            eprintln!("{message}");
            std::process::exit(1);
        }
        return Ok(());
    }
    let main_commands=main_commands();
    let trial_commands=trial_commands();
    tauri::Builder::default()
        .manage(folder::Grant::default())
        .setup(|app| {
            if std::env::var_os("WAYFINDER_RECOVERED").is_some(){if let Some(win)=app.get_webview_window("main"){let _=win.set_title("Wayfinder · Recovered profile");}}
            let root = std::env::var_os("WAYFINDER_DESKTOP_DATA").map(std::path::PathBuf::from)
                .filter(|path| path.is_absolute()).map_or_else(|| app.path().app_local_data_dir(), Ok);
            let state = App { root: root.ok(), opened: Default::default() };
            // Start background work immediately. A failed open remains retryable.
            let _ = state.connect();
            app.manage(state);
            Ok(())
        })
        .invoke_handler(move |request| {
            if request.message.webview().label()=="main" {
                main_commands(request)
            } else if request.message.webview().label().starts_with("trial-") {
                trial_commands(request)
            } else {false}
        })
        .run(tauri::generate_context!())
}
