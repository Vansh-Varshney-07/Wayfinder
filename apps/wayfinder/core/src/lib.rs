#[path = "../../resource_scan.rs"]
mod resource_scan;
#[path = "../../desktop/src/meeting_artifacts.rs"]
pub mod meeting_artifacts;
#[path = "../../desktop/src/workspace_store.rs"]
pub mod workspace_store;
#[path = "../../desktop/src/library.rs"]
pub mod library;
#[path = "../../desktop/src/approvals.rs"]
mod approvals;
#[path = "../../desktop/src/workspace_organisation.rs"]
pub mod workspace_organisation;
#[path = "../../desktop/src/provider_worker.rs"]
mod provider_worker;
#[path = "../../desktop/src/memory_gateway.rs"]
pub mod memory_gateway;
#[path = "../../theme_presets.rs"]
mod theme_presets;
mod shortcuts;
mod booking;
mod plans;
mod execution;
mod workflow;
mod scheduler;
mod recovery;
mod local_agent;
#[cfg(windows)] mod file_tools;
mod provider_policy;
mod public_page;
pub use workflow::WorkflowAction;
type Adapter = fn(Value, &AtomicBool) -> Result<Value>;
pub use shortcuts::{ShortcutEdit, ShortcutState};

use std::{collections::HashMap, path::{Path, PathBuf}, sync::{Arc, Mutex, MutexGuard, atomic::{AtomicBool, Ordering}}, time::{SystemTime, UNIX_EPOCH}};
use rusqlite::{OptionalExtension, params};
use serde::Deserialize;
use serde_json::{Value, json};
use workspace_store::{Request, Store, report};

type Result<T> = std::result::Result<T, String>;
const WORKSPACE_PREFERENCES: &[&str] = &["searchShortcuts", "activityViews", "nvidiaAllowed", "automaticMemory", "reviewPlans", "hostedProviders", "publicPages", "localSchedules"];
const PROVIDERS: &[(&str, &str, &str)] = &[
    ("ollama", "Ollama", "This computer · 127.0.0.1:11434"), ("nvidia", "NVIDIA", "integrate.api.nvidia.com"),
    ("openai", "OpenAI", "api.openai.com"), ("anthropic", "Anthropic", "api.anthropic.com"),
    ("google", "Google Gemini", "generativelanguage.googleapis.com"), ("llama", "Meta Llama (NVIDIA)", "integrate.api.nvidia.com"),
    ("zai", "Z.ai", "api.z.ai"), ("custom", "OpenAI-compatible", "Custom HTTPS endpoint"),
];

fn uses_nvidia(provider: &str) -> bool { matches!(provider, "nvidia" | "llama") }

fn workspace_flag(db: &rusqlite::Connection, workspace: &str, key: &str, default: bool) -> Result<bool> {
    db.query_row("SELECT value = 'true' FROM desktop_preferences WHERE key=?", [format!("{key}:{workspace}")], |row| row.get(0))
        .optional().map(|value| value.unwrap_or(default)).map_err(database_error)
}

#[derive(Default)]
struct ChatJob {
    scheduled: bool,
    workflow: bool,
    pause: AtomicBool,
    cancelled: AtomicBool,
    task: std::sync::OnceLock<String>,
}

struct Registration<'a> {
    core: &'a Core,
    key: String,
}

impl Drop for Registration<'_> {
    fn drop(&mut self) {
        if let Ok(mut jobs) = self.core.jobs.lock() {
            jobs.remove(&self.key);
        }
    }
}

pub struct Core {
    workers: Arc<execution::Capacity>,
    scheduler: std::sync::OnceLock<std::thread::Thread>,
    root: PathBuf,
    store: Mutex<Store>,
    jobs: Mutex<HashMap<String, Arc<ChatJob>>>,
}

#[derive(Deserialize)]
pub struct ChatRequest {
    #[serde(default)] pub team: bool,
    pub workspace: String,
    pub chat: String,
    pub provider: String,
    pub model: String,
    #[serde(default)] pub endpoint: String,
    #[serde(default)] pub allow_remote: bool,
    #[serde(default)] pub plan: bool,
    #[serde(default)] pub variant: String,
    pub text: String,
}

#[derive(Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ProviderOperation { Status, SaveKey, RemoveKey, GoogleStatus, GmailConnect, GmailCheck, DocsConnect, DocsCheck, CalendarConnect, CalendarCheck }

#[derive(Deserialize)]
pub struct ProviderRequest {
    pub workspace: String,
    pub operation: ProviderOperation,
    #[serde(default)] pub provider: String,
    #[serde(default)] pub endpoint: String,
    #[serde(default)] pub account: String,
    #[serde(default)] pub key: String,
}

fn database_error(error: rusqlite::Error) -> String { report(Box::new(error)) }
fn now() -> i64 { SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |elapsed| elapsed.as_millis() as i64) }
fn name(value: &str, limit: usize) -> Result<&str> {
    let value = value.trim();
    if value.is_empty() || value.chars().count() > limit || value.chars().any(char::is_control) {
        return Err(format!("Enter a name between 1 and {limit} characters."));
    }
    Ok(value)
}

impl Core {
    pub fn open(root: &Path) -> Result<Self> {
        let mut store = Store::open(root).map_err(report)?;
        store.db.execute_batch("BEGIN IMMEDIATE;
            CREATE TABLE IF NOT EXISTS booking_trial_v1 (
                workspace TEXT PRIMARY KEY, task TEXT NOT NULL, phase TEXT NOT NULL,
                FOREIGN KEY(workspace,task) REFERENCES task(workspace_id,id)
            ) STRICT;
            CREATE TABLE IF NOT EXISTS booking_choice_v1 (
                workspace TEXT NOT NULL, task TEXT NOT NULL, revision INTEGER NOT NULL,
                PRIMARY KEY(workspace,task),
                FOREIGN KEY(workspace,task) REFERENCES task(workspace_id,id)
            ) STRICT;
            CREATE TABLE IF NOT EXISTS booking_receipt_v1 (
                workspace TEXT NOT NULL, task TEXT NOT NULL, fingerprint TEXT NOT NULL,
                accepted_at_ms INTEGER NOT NULL, PRIMARY KEY(workspace,task),
                FOREIGN KEY(workspace,task) REFERENCES task(workspace_id,id)
            ) STRICT;
            CREATE TABLE IF NOT EXISTS desktop_project (
                workspace TEXT NOT NULL REFERENCES workspace(id) ON DELETE CASCADE,
                id TEXT NOT NULL, name TEXT NOT NULL, name_key TEXT NOT NULL,
                PRIMARY KEY(workspace,id), UNIQUE(workspace,name_key)
            ) STRICT;
            CREATE TABLE IF NOT EXISTS desktop_chat (
                workspace TEXT NOT NULL, id TEXT NOT NULL, project TEXT,
                model_json TEXT, pinned INTEGER NOT NULL DEFAULT 0, archived INTEGER NOT NULL DEFAULT 0,
                updated INTEGER NOT NULL, PRIMARY KEY(workspace,id),
                FOREIGN KEY (workspace,id) REFERENCES conversation(workspace_id,id),
                FOREIGN KEY (workspace,project) REFERENCES desktop_project(workspace,id)
            ) STRICT;
            CREATE TABLE IF NOT EXISTS desktop_message_route (
                workspace TEXT NOT NULL, id TEXT NOT NULL, sequence INTEGER NOT NULL, route TEXT NOT NULL,
                PRIMARY KEY(workspace,id,sequence),
                FOREIGN KEY(workspace,id,sequence) REFERENCES chat_message(workspace_id,conversation_id,sequence)
            ) STRICT;
            CREATE TABLE IF NOT EXISTS desktop_preferences (key TEXT PRIMARY KEY, value TEXT NOT NULL) STRICT;
            CREATE TABLE IF NOT EXISTS desktop_connection (
                workspace TEXT NOT NULL REFERENCES workspace(id) ON DELETE CASCADE,
                service TEXT NOT NULL, account TEXT NOT NULL, verified INTEGER NOT NULL,
                PRIMARY KEY(workspace,service,account)
            ) STRICT;
            COMMIT;").map_err(database_error)?;
        plans::recover(&mut store.db).map_err(database_error)?;
        workflow::initialize(&mut store.db)?;
        Ok(Self { scheduler:Default::default(), workers: Arc::new(execution::Capacity::configured()), root: root.into(), store: Mutex::new(store), jobs: Mutex::new(HashMap::new()) })
    }

    fn store(&self) -> Result<MutexGuard<'_, Store>> { self.store.lock().map_err(|_| "Workspace storage is unavailable.".into()) }

    pub fn snapshot(&self) -> Result<Value> {
        let store = self.store()?;
        let snapshot = store.snapshot().map_err(report)?;
        let active = snapshot.workspaces.iter().find(|item| item.selected).map(|item| item.id.as_str());
        let mut copies = HashMap::new();
        let mut schedules=HashMap::new();
        let mut trial_task = None;
        if let Some(w) = active {
            for row in rows(&store.db,"SELECT json_object('id',task,'due',due) FROM workflow_review_v1 WHERE workspace=?",w)? {
                if let Some(id)=row["id"].as_str(){schedules.insert(id.to_owned(),row["due"].clone());}
            }
            trial_task=store.db.query_row("SELECT task FROM booking_trial_v1 WHERE workspace=?",[w],|r|r.get::<_,String>(0)).optional().map_err(database_error)?;
            for row in rows(&store.db, "SELECT json_object('task', c.task, 'result', i.id) FROM library_copy_v1 c
                JOIN task t ON t.workspace_id=c.workspace AND t.id=c.task
                LEFT JOIN library_item i ON i.workspace_id=c.workspace AND i.id=c.result AND i.trashed_at_ms IS NULL
                WHERE c.workspace=? AND t.state IN ('needs_attention','completed')
                ORDER BY t.state DESC,coalesce(t.finished_at_ms,t.created_at_ms) DESC,t.id LIMIT 200",w)? {
                if let Some(id)=row["task"].as_str(){copies.insert(id.to_owned(),row["result"].clone());}
            }
        }
        let mut projects = Vec::new();
        let mut chats = Vec::new();
        let mut connections = Vec::new();
        if let Some(workspace) = active {
            projects = rows(&store.db,"SELECT json_object('id',id,'name',name) FROM desktop_project WHERE workspace=? ORDER BY name_key",workspace)?;
            chats = rows(&store.db,"SELECT json_object('id',d.id,'project',d.project,'title',c.title,'model',json(d.model_json),'pinned',d.pinned,'archived',d.archived,'at',d.updated) FROM desktop_chat d JOIN conversation c ON c.workspace_id=d.workspace AND c.id=d.id WHERE d.workspace=? ORDER BY d.pinned DESC,d.updated DESC,d.id",workspace)?;
            connections = rows(&store.db,"SELECT json_object('service',service,'account',account,'verified',verified) FROM desktop_connection WHERE workspace=? ORDER BY service,account",workspace)?;
        }
        let mut preferences = serde_json::Map::new();
        let mut statement = store.db.prepare("SELECT key,value FROM desktop_preferences").map_err(database_error)?;
        for row in statement.query_map([], |row| Ok((row.get::<_,String>(0)?,row.get::<_,String>(1)?))).map_err(database_error)? {
            let (key, value) = row.map_err(database_error)?;
            let visible_key = match key.split_once(':') {
                Some((kind, workspace)) if Some(workspace) == active && WORKSPACE_PREFERENCES.contains(&kind) => kind,
                Some(_) => continue,
                None => &key,
            };
            if let Ok(value) = serde_json::from_str(&value) { preferences.insert(visible_key.to_owned(),value); }
        }
        let events = |list: &[workspace_store::ActivityEvent]| list.iter().map(|row| json!({"id":row.id,"workspace":row.workspace,"kind":row.kind,"summary":row.summary,"when":row.when,"task":row.task_id})).collect::<Vec<_>>();
        let workspace_records = workspace_organisation::list(&store.db).map_err(report)?;
        let library_items = match active {
            Some(id) => library::list(&store.db, &library::Query {workspace:Some(id.into()),..Default::default()}).map_err(report)?.items,
            None => Vec::new(),
        };
        Ok(json!({"active":active,"workspaces":workspace_records,"projects":projects,"chats":chats,"connections":connections,"preferences":preferences,
         "tasks":snapshot.tasks.iter().map(|row| {
            let project = row.conversation.as_deref().and_then(|id| chats.iter().find(|c| c["id"].as_str()==Some(id))).and_then(|c| c["project"].as_str());
            let due=schedules.get(&row.id);
            let state=if due.is_some() && row.state=="queued"{"scheduled"}else{row.state.as_str()};
            json!({"due":due,"trial":trial_task.as_ref()==Some(&row.id),"copy":copies.contains_key(&row.id),"output":copies.get(&row.id),"id":row.id,"title":row.title,"state":state,"stage":row.stage,"recorded":row.recorded,"project":project,"conversation":row.conversation})
         }).collect::<Vec<_>>(),
         "events":events(&snapshot.workspace_activity),"globalEvents":events(&snapshot.global_activity),"library":library_items,
         "providers": PROVIDERS.iter().map(|(id,label,destination)|json!({"id":id,"name":label,"destination":destination})).collect::<Vec<_>>(),
         "themePresets":theme_presets::PRESETS.iter().map(|preset|json!({
             "id":preset.id,"name":preset.name,"light":preset.light,
             "canvas":format!("#{:06x}",preset.canvas),"surface":format!("#{:06x}",preset.surface),"accent":format!("#{:06x}",preset.accent)
         })).collect::<Vec<_>>() }))
    }

    pub fn create_workspace(&self, value: String) -> Result<String> {
        let snapshot = self.store()?.apply(Request::Create(value)).map_err(report)?;
        snapshot.workspaces.into_iter().find(|w| w.selected).map(|w| w.id).ok_or_else(|| "Created workspace is unavailable.".into())
    }
    pub fn activate_workspace(&self, id: String) -> Result<()> { self.store()?.apply(Request::Select(id)).map(drop).map_err(report) }

    pub fn workspace_command(&self, command: workspace_organisation::Command) -> Result<workspace_organisation::Reply> {
        let jobs = self.jobs.lock().map_err(|_| "Chat state is unavailable.")?;
        if let workspace_organisation::Command::Archive { id, .. } = &command {
            if jobs.keys().any(|key| key.starts_with(&format!("{id}:"))) {
                return Err("Stop this workspace's chat requests before archiving.".into());
            }
        }
        let mut store = self.store()?;
        workspace_organisation::execute(&mut store.db, command, now()).map_err(report)
    }

    pub fn library_command(&self, command: library::Command) -> Result<library::Reply> {
        library::execute(&mut self.store()?.db, &self.root, command, now()).map_err(report)
    }

    pub fn import_library(&self, workspace: &str, source: &Path) -> Result<library::Reply> {
        library::import(&mut self.store()?.db, &self.root, workspace, source, now()).map_err(report)
    }

    pub fn export_library(&self, workspace: &str, id: &str, revision: i64, destination: &Path) -> Result<()> {
        library::export(&self.store()?.db, &self.root, workspace, id, revision, destination).map_err(report)
    }
    pub fn preferences(&self, key: &str, value: Value) -> Result<()> {
        let encoded = value.to_string();
        if encoded.len() > 16000 {
            return Err("Invalid preference.".into());
        }
        let mut store = self.store()?;
        if let Some((kind, workspace)) = key.split_once(':') {
            let valid = match kind {
                "searchShortcuts" | "activityViews" => value.as_array().is_some_and(|items| items.len() <= 48),
                "nvidiaAllowed" | "automaticMemory" | "reviewPlans" | "hostedProviders" | "publicPages" | "localSchedules" =>
                    return provider_policy::update(&mut store,workspace,kind,&value),
                _ => false,
            };
            if !valid {
                return Err("Invalid workspace preference.".into());
            }
            selected_workspace(&store, workspace)?;
        } else if key == "appearance" {
            let valid_id = |key: &str, light: bool| {
                let builtins = if light { ["base-light", "moonlight"] } else { ["base-dark", "amethyst"] };
                value[key].as_str().is_some_and(|id| builtins.contains(&id) || theme_presets::PRESETS.iter().any(|preset|preset.id==id && preset.light==light))
            };
            if !matches!(value["mode"].as_str(),Some("system"|"light"|"dark")) || !valid_id("light",true) || !valid_id("dark",false) {
                return Err("Invalid appearance preference.".into());
            }
        } else if key == "layout" {
            if !value["sidebar"].is_boolean()
                || !matches!(value["inspector"].as_str(), Some("side" | "below"))
                || !matches!(value["quickChat"].as_str(), Some("compact" | "expanded"))
            {
                return Err("Invalid layout preference.".into());
            }
        } else if !["theme", "home", "defaultModel", "favorites", "recent", "hidden", "profile", "sidebar"].contains(&key) {
            return Err("Invalid preference.".into());
        }
        store.db.execute("INSERT INTO desktop_preferences VALUES (?,?) ON CONFLICT(key) DO UPDATE SET value=excluded.value",params![key,encoded]).map(drop).map_err(database_error)
    }
    pub fn task_history(&self, workspace: &str, task: &str) -> Result<Vec<Value>> {
        let store = self.store()?;
        selected_workspace(&store, workspace)?;
        let mut statement = store.db.prepare(
            "SELECT id, kind, redacted_summary, coalesce(strftime('%Y-%m-%d %H:%M:%S', recorded_at_ms / 1000, 'unixepoch', 'localtime'), 'Time unavailable')
             FROM activity_event WHERE workspace_id = ? AND task_id = ?
             ORDER BY recorded_at_ms DESC, id DESC LIMIT 100",
        ).map_err(database_error)?;
        statement.query_map(params![workspace, task], |row| Ok(json!({
            "id": row.get::<_, String>(0)?, "kind": row.get::<_, String>(1)?,
            "summary": row.get::<_, String>(2)?, "when": row.get::<_, String>(3)?
        }))).map_err(database_error)?.collect::<rusqlite::Result<_>>().map_err(database_error)
    }
    pub fn create_project(&self, workspace: &str, value: &str) -> Result<String> {
        let store = self.store()?;
        active_workspace(&store, workspace)?;
        let title = name(value, 48)?;
        store.db.query_row("INSERT INTO desktop_project VALUES (?,lower(hex(randomblob(16))),?,?) RETURNING id",params![workspace,title,title.to_lowercase()],|row|row.get(0)).map_err(database_error)
    }
    pub fn create_chat(&self, workspace: &str, project: Option<&str>) -> Result<String> {
        let mut store = self.store()?;
        active_workspace(&store, workspace)?;
        let tx = store.db.transaction().map_err(database_error)?;
        let at = now();
        let id:String = tx.query_row("INSERT INTO conversation VALUES (?,lower(hex(randomblob(16))),'New chat',?) RETURNING id",params![workspace,at],|r|r.get(0)).map_err(database_error)?;
        tx.execute("INSERT INTO desktop_chat(workspace,id,project,updated) VALUES (?,?,?,?)",params![workspace,id,project,at]).map_err(database_error)?;
        tx.commit().map_err(database_error)?;
        Ok(id)
    }
    pub fn messages(&self, workspace: &str, id: &str) -> Result<Vec<Value>> {
        let store = self.store()?;
        active_workspace(&store,workspace)?;
        let mut query = store.db.prepare("SELECT role,body,created_at_ms FROM (SELECT sequence,role,body,created_at_ms FROM chat_message WHERE workspace_id=? AND conversation_id=? ORDER BY sequence DESC LIMIT 100) ORDER BY sequence").map_err(database_error)?;
        query.query_map(params![workspace,id],|r| Ok(json!({"role":r.get::<_,String>(0)?,"text":r.get::<_,String>(1)?,"at":r.get::<_,i64>(2)?}))).map_err(database_error)?.collect::<rusqlite::Result<_>>().map_err(database_error)
    }
    pub fn update_chat(&self, workspace:&str, id:&str, key:&str, value: Value) -> Result<()> {
        let store = self.store()?;
        active_workspace(&store,workspace)?;
        match key {
            "title" => store.db.execute("UPDATE conversation SET title=? WHERE workspace_id=? AND id=?",params![name(value.as_str().unwrap_or_default(),80)?,workspace,id]),
            "pinned" => store.db.execute("UPDATE desktop_chat SET pinned=? WHERE workspace=? AND id=?",params![value.as_bool().unwrap_or(false),workspace,id]),
            "archived" => store.db.execute("UPDATE desktop_chat SET archived=? WHERE workspace=? AND id=?",params![value.as_bool().unwrap_or(false),workspace,id]),
            "model" if value.to_string().len() <= 2000 => store.db.execute("UPDATE desktop_chat SET model_json=? WHERE workspace=? AND id=?",params![value.to_string(),workspace,id]),
            _ => return Err("Unsupported chat change.".into()),
        }.map(drop).map_err(database_error)
    }
    pub fn send(&self, args: ChatRequest) -> Result<()> {
        if args.team {return Err("Review the team workflow in Activity first.".into());}
        let text = args.text.trim();
        if text.is_empty() || text.len() > 23_900 { return Err("Enter a message of up to 23,900 bytes.".into()); }
        let memory = memory_gateway::handles(text);
        let memory_question = memory_gateway::question(text);
        if memory_question.is_some_and(|query| query.is_empty() || query.chars().count() > 2_000) {
            return Err("Enter a question of up to 2,000 characters after /ask-memory.".into());
        }
        if !memory && (!PROVIDERS.iter().any(|(id,_,_)| *id == args.provider) || args.model.trim().is_empty() || args.model.len()>180) { return Err("Select an available model first.".into()); }
        if !memory && !uses_nvidia(&args.provider) && args.provider != "ollama" && !args.allow_remote { return Err("Allow this chat to send data to the selected provider first.".into()); }
        let running = Arc::new(ChatJob::default());
        let job = format!("{}:{}",args.workspace,args.chat);
        {
            let mut jobs = self.jobs.lock().map_err(|_| "Chat state is unavailable.")?;
            if jobs.contains_key(&job) { return Err("This chat already has a request in progress.".into()); }
            jobs.insert(job.clone(),running.clone());
        }
        let _registration = Registration {core:self,key:job};
        let result = self.send_job(&args, text, memory, memory_question, &running, provider_worker::run_adapter);
        if result.is_err() && let Some(id)=running.task.get() {
            let (status,stage)=if running.cancelled.load(Ordering::Relaxed) {
                ("cancelled","Stopped waiting for a response. No reply saved.")
            } else {("failed","No reply saved. Check the chat and provider before retrying.")};
            let recorded = self.store().and_then(|mut store| {
                let tx=store.db.transaction().map_err(database_error)?;
                plans::finish(&tx,&args.workspace,id,status,stage).map_err(database_error)?;
                tx.commit().map_err(database_error)
            });
            if recorded.is_err(){eprintln!("Could not close the task record. Startup recovery will check it.");}
        }
        result
    }
    fn send_job(&self,args:&ChatRequest,text:&str,memory:bool,memory_question:Option<&str>,job:&ChatJob,adapter:Adapter) -> Result<()> {
        let cancel = &job.cancelled;
        let route = json!([args.provider,args.model,args.endpoint,args.variant]).to_string();
        let nvidia = uses_nvidia(&args.provider);
        let (sequence, mut messages, memory_enabled) = {
            let mut store = self.store()?;
            active_workspace(&store,&args.workspace)?;
            if !memory && !job.workflow && workspace_flag(&store.db,&args.workspace,"reviewPlans",false)? {
                return Err("Review the plan in Activity before sending this request.".into());
            }
            if !memory { provider_policy::authorize(&store,args)?; }
            let memory_enabled = workspace_flag(&store.db, &args.workspace, "automaticMemory", true)?;
            if !memory_enabled && (memory_question.is_some() || (memory && !text.starts_with("/forget"))) {
                return Err("Iron Web is off for this workspace. Turn it on in Data.".into());
            }
            let exists = store.db.query_row("SELECT archived FROM desktop_chat WHERE workspace=? AND id=?",params![args.workspace,args.chat],|r|r.get::<_,bool>(0)).optional().map_err(database_error)?;
            if exists != Some(false) { return Err("Open a chat in the active workspace first.".into()); }
            let tx = store.db.transaction().map_err(database_error)?;
            let mut history = tx.prepare("SELECT m.role,m.body FROM chat_message m JOIN desktop_message_route r ON r.workspace=m.workspace_id AND r.id=m.conversation_id AND r.sequence=m.sequence
                WHERE r.workspace=?1 AND r.id=?2 AND (json_remove(r.route,'$[4]')=?3 OR (?4 AND json_extract(r.route,'$[0]') IN ('nvidia','llama')))
                AND (?5 OR coalesce(json_extract(r.route,'$[4]'),0)=0)
                ORDER BY m.sequence DESC LIMIT 12").map_err(database_error)?;
            let mut bytes = text.len();
            let mut messages = Vec::new();
            let saved = if args.team {
                workflow::team_history(&tx,&args.workspace,job.task.get().ok_or("Missing team task.")?)?
            } else if memory || memory_question.is_some() { Vec::new() } else {
                history.query_map(params![args.workspace,args.chat,route,nvidia,memory_enabled],|r|Ok((r.get::<_,String>(0)?,r.get::<_,String>(1)?)))
                    .map_err(database_error)?.collect::<rusqlite::Result<Vec<_>>>().map_err(database_error)?
            };
            for pair in saved.chunks_exact(2) {
                let [(answer_role,answer),(prompt_role,prompt)] = pair else { break };
                bytes += answer.len() + prompt.len();
                if answer_role != "assistant" || prompt_role != "user" || answer.len()>24000 || bytes > 63900 {
                    if args.team {return Err("The team output exceeds the context limit. Start a shorter task.".into());}
                    break;
                }
                messages.push(json!({"role":"assistant","content":answer}));
                messages.push(json!({"role":"user","content":prompt}));
            }
            drop(history);
            messages.reverse();
            let seq:i64=tx.query_row("SELECT coalesce(max(sequence),0)+1 FROM chat_message WHERE workspace_id=? AND conversation_id=?",params![args.workspace,args.chat],|r|r.get(0)).map_err(database_error)?;
            if !job.workflow {
                save_prompt(&tx,args,seq,text)?;
            }
            if !job.workflow && !memory && memory_question.is_none(){
                let id = plans::begin(&tx,&args.workspace,&args.chat,args.plan).map_err(database_error)?;
                job.task.set(id).map_err(|_| "This request already has a task.")?;
            }
            tx.commit().map_err(database_error)?;
            (seq,messages,memory_enabled)
        };
        let mut used_notes = false;
        let response = if memory {
            memory_gateway::run_at(&self.root,&args.workspace,text).map_err(|_| "Workspace memory is unavailable.".to_owned())
        } else {
            let question = memory_question.unwrap_or(text);
            let prompt = if args.plan { format!("Outline a plan and wait for review.\n\n{question}") } else { question.to_owned() };
            messages.push(json!({"role":"user","content":prompt}));
            let notes = if let Some(query) = memory_question {
                memory_gateway::model_context_at(&self.root,&args.workspace,query).map_err(|_| "Workspace memory is unavailable.")?
            } else if !args.team && memory_enabled && (nvidia || args.provider == "ollama") && question.len() <= 2_000 {
                memory_gateway::automatic_context(&self.root,&args.workspace,question).unwrap_or_default()
            } else { Vec::new() };
            used_notes = !notes.is_empty();
            if memory_question.is_some() && !used_notes { Ok("No matching memory in this workspace. Try a more specific question.".into()) }
            else {
                let allow_remote = {
                    let store = self.store()?;
                    active_workspace(&store,&args.workspace)?;
                    if memory_enabled && !workspace_flag(&store.db, &args.workspace, "automaticMemory", true)? {
                        return Err("Iron Web was turned off. Send again to continue without its context.".into());
                    }
                    if job.scheduled { provider_policy::require(&store.db,&args.workspace,"localSchedules")?; }
                    provider_policy::authorize(&store,args)?
                };
                let mut request = json!({"version":1,"operation":"chat","workspace_id":args.workspace,"provider":args.provider,"model":args.model,"endpoint":args.endpoint,"allow_remote":allow_remote,"mode":"chat","language":"English","variant":args.variant,"messages":messages});
                if used_notes { request["workspace_memory"] = json!(notes); }
                if cancel.load(Ordering::Relaxed) { return Err("Request stopped.".into()); }
                adapter(request,cancel)
                    .and_then(|reply|reply["text"].as_str().map(str::to_owned).ok_or("The provider returned no response.".into()))
            }
        }?;
        let mut store = self.store()?;
        if cancel.load(Ordering::Relaxed) { return Err("Request stopped.".into()); }
        if response.trim().is_empty() { return Err("The provider returned an empty response.".into()); }
        let tx = store.db.transaction().map_err(database_error)?;
        if job.workflow {
            save_prompt(&tx,args,sequence,text)?;
        }
        tx.execute("INSERT INTO chat_message VALUES (?,?,?,'assistant',?,?)",params![args.workspace,args.chat,sequence+1,response,now()]).map_err(database_error)?;
        if !args.team && !memory && memory_question.is_none() {
            let stored_route = json!([args.provider,args.model,args.endpoint,args.variant,used_notes]).to_string();
            for seq in [sequence,sequence+1] {
                tx.execute("INSERT INTO desktop_message_route VALUES (?,?,?,?)",params![args.workspace,args.chat,seq,stored_route]).map_err(database_error)?;
            }
        }
        tx.execute("UPDATE desktop_chat SET updated=? WHERE workspace=? AND id=?",params![now(),args.workspace,args.chat]).map_err(database_error)?;
        if job.workflow {
            workflow::checkpoint(&tx,&args.workspace,job.task.get().ok_or("Missing workflow.")?,sequence+1)?;
        } else if let Some(id)=job.task.get() {
            let stage = if args.plan {
                format!("Proposed plan saved in chat, message {}. No actions executed.",sequence+1)
            } else {
                format!("Reply saved in chat, message {}.",sequence+1)
            };
            plans::finish(&tx,&args.workspace,id,"completed",&stage).map_err(database_error)?;
        }
        tx.commit().map_err(database_error)?;
        if !args.team && memory_enabled && !memory && memory_question.is_none()
            && workspace_flag(&store.db, &args.workspace, "automaticMemory", true).unwrap_or(false)
            && memory_gateway::record_chat_fact(&self.root,&args.workspace,&args.chat,sequence,text).is_err() {
            eprintln!("Wayfinder could not store a workspace chat observation.");
        }
        Ok(())
    }
    pub fn stop(&self, workspace:&str,id:&str) -> Result<()> {
        let jobs = self.jobs.lock().map_err(|_| "Chat state is unavailable.")?;
        let store = self.store()?;
        active_workspace(&store,workspace)?;
        if let Some(job) = jobs.get(&format!("{workspace}:{id}")) {
            job.cancelled.store(true,Ordering::Relaxed);
        }
        Ok(())
    }
    pub fn stop_task(&self, workspace: &str, task: &str) -> Result<()> {
        let jobs = self.jobs.lock().map_err(|_| "Chat state is unavailable.")?;
        let store = self.store()?;
        active_workspace(&store, workspace)?;
        let chat: Option<String> = store.db.query_row(
            "SELECT conversation_id FROM task WHERE workspace_id=? AND id=?
             AND state='running' AND conversation_id IS NOT NULL",
            params![workspace, task], |row| row.get(0),
        ).optional().map_err(database_error)?;
        let job = chat.and_then(|id| jobs.get(&format!("{workspace}:{id}")))
            .filter(|job| job.task.get().is_some_and(|id| id == task))
            .ok_or("This response is no longer running. Refresh Activity.")?;
        job.cancelled.store(true, Ordering::Relaxed);
        Ok(())
    }
    pub fn office_text(&self, workspace:&str,format:&str,encoded:String)->Result<String> {
        selected_workspace(&*self.store()?,workspace)?;
        if !matches!(format,"docx"|"pptx"|"xlsx"|"csv"|"tsv"|"html"|"htm") || encoded.len()>1_333_336 {
            return Err("Choose a supported Office file up to 1 MB.".into());
        }
        let request=json!({"operation":"office_text","format":format,"encoded":encoded});
        let reply=provider_worker::run_adapter(request,&AtomicBool::new(false))?;
        selected_workspace(&*self.store()?,workspace)?;
        reply["text"].as_str().map(str::to_owned).ok_or("No readable Office text.".into())
    }
    pub fn export_word(&self, workspace:&str,id:&str,revision:i64,destination:&Path)->Result<()> {
        if !destination.extension().and_then(|s|s.to_str()).is_some_and(|s|s.eq_ignore_ascii_case("docx")){
            return Err("Choose a .docx filename.".into());
        }
        let read = |store:&Store| -> Result<String> {
            selected_workspace(store,workspace)?;
            let doc=library::document(&store.db,&self.root,workspace,id).map_err(report)?;
            if doc.item.revision!=revision || doc.warning.is_some() || doc.item.trashed.is_some(){
                return Err("Review the latest saved document before exporting.".into());
            }
            Ok(doc.text)
        };
        let text=read(&*self.store()?)?;
        if text.len()>90_000 {return Err("Word export supports up to 90,000 bytes.".into());}
        let mut reply=provider_worker::run_adapter(json!({"operation":"word_copy","text":text}),&AtomicBool::new(false))?;
        let bytes:Vec<u8>=serde_json::from_value(reply["bytes"].take()).map_err(|_|"Invalid Word output.")?;
        if !bytes.starts_with(b"PK\x03\x04"){return Err("Invalid Word package.".into());}
        let store=self.store()?;
        if read(&store)?!=text {return Err("Document changed during export.".into());}
        library::write_export(destination,&bytes).map_err(report)
    }
    pub fn provider(&self,args: ProviderRequest) -> Result<Value> {
        active_workspace(&*self.store()?, &args.workspace)?;
        let operation = match args.operation {
            ProviderOperation::Status => "status", ProviderOperation::SaveKey => "save_key", ProviderOperation::RemoveKey => "remove_key",
            ProviderOperation::GoogleStatus => "google_status",ProviderOperation::GmailConnect=>"gmail_connect",ProviderOperation::GmailCheck=>"gmail_check",
            ProviderOperation::DocsConnect=>"docs_connect",ProviderOperation::DocsCheck=>"docs_check",
            ProviderOperation::CalendarConnect=>"calendar_connect",ProviderOperation::CalendarCheck=>"calendar_check",
        };
        if args.key.len()>4096 || args.account.len()>254 || args.endpoint.len()>512 { return Err("The provider setup values are too long.".into()); }
        let reply = provider_worker::run_adapter(json!({"version":1,"operation":operation,"workspace_id":args.workspace,"provider":args.provider,"endpoint":args.endpoint,"account":args.account,"key":args.key}),&AtomicBool::new(false))?;
        let service = match operation {
            "gmail_connect" | "gmail_check" => Some(("Gmail","gmail_connected")),
            "docs_connect" | "docs_check" => Some(("Google Docs","docs_connected")),
            "calendar_connect" | "calendar_check" => Some(("Google Calendar","calendar_connected")),
            _ => None,
        };
        if let Some((name,flag)) = service {
            if reply[flag].as_bool()!=Some(true) {return Err("Google account verification failed.".into());}
            let store=self.store()?;
            active_workspace(&store, &args.workspace)?;
            store.db.execute("INSERT INTO desktop_connection VALUES (?,?,?,?) ON CONFLICT(workspace,service,account) DO UPDATE SET verified=excluded.verified",params![args.workspace,name,args.account.trim(),now()]).map_err(database_error)?;
            return Ok(json!({"service":name,"gmail_connected":name=="Gmail"}));
        }
        Ok(json!({"configured":reply["configured"],"google_configured":reply["google_configured"]}))
    }
    pub fn artifact(&self, workspace: String, id: String) -> Result<Value> {
        let preview=self.store()?.apply(Request::PreviewMeetingArtifact{workspace,id}).map_err(report)?.artifact_preview.ok_or("Artifact unavailable.")?;
        Ok(json!({"name":preview.artifact.name,"text":preview.text,"shortened":preview.shortened}))
    }
    pub fn import_artifact(&self, workspace: String, source: PathBuf) -> Result<()> {
        self.store()?.apply(Request::ImportMeetingArtifact { workspace, source }).map(drop).map_err(report)
    }
    pub fn resources(&self, kind:&str) -> Result<Vec<Value>> {
        use resource_scan::Kind;
        let category = match kind {
            "tools" => Kind::Tools,
            "skills" => Kind::Skills,
            "agents" => Kind::Agents,
            "automations" => Kind::Automations,
            _ => return Err("Unknown resource type.".into()),
        };
        let mut output = Vec::new();
        if category == Kind::Tools {
            let catalog: Value = serde_json::from_str(include_str!("../../Googleagent/tool_library.json"))
                .map_err(|_| "Unable to read tool catalog.")?;
            output = catalog["groups"].as_array().cloned().ok_or("Missing tool groups.")?;
        }
        let scan = resource_scan::scan_user_folder(Some(&self.root), category)
            .map_err(|_| "Could not open this resource library.")?;
        for entry in scan.entries {
            let name = if category == Kind::Tools {
                format!("Local tool · {}", entry.name)
            } else {
                entry.name
            };
            output.push(json!({"name":name,"description":entry.description,"source":"local"}));
        }
        Ok(output)
    }
}

fn save_prompt(tx:&rusqlite::Transaction<'_>,args:&ChatRequest,seq:i64,text:&str)->Result<()> {
    tx.execute("INSERT INTO chat_message VALUES (?,?,?,'user',?,?)",params![args.workspace,args.chat,seq,text,now()]).map_err(database_error)?;
    if seq == 1 {
        let title:String=text.lines().next().unwrap_or(text).chars().take(66).collect();
        tx.execute("UPDATE conversation SET title=? WHERE workspace_id=? AND id=?",params![title,args.workspace,args.chat]).map_err(database_error)?;
    }
    tx.execute("UPDATE desktop_chat SET updated=? WHERE workspace=? AND id=?",params![now(),args.workspace,args.chat]).map_err(database_error)?;
    Ok(())
}

fn active_workspace(store:&Store, id:&str) -> Result<()> { meeting_artifacts::active_workspace(&store.db,id).map_err(report) }

fn selected_workspace(store:&Store, workspace:&str) -> Result<()> {
    let selected = store.db.query_row("SELECT workspace_id FROM home_selection WHERE singleton=1", [],
        |row| row.get::<_, Option<String>>(0)).map_err(database_error)?;
    if selected.as_deref() != Some(workspace) {
        return Err("This workspace is no longer selected.".into());
    }
    active_workspace(store, workspace)
}
fn rows(db:&rusqlite::Connection, sql:&str, workspace:&str) -> Result<Vec<Value>> {
    let mut query=db.prepare(sql).map_err(database_error)?;
    let result=query.query_map([workspace],|r|r.get::<_,String>(0)).map_err(database_error)?.collect::<rusqlite::Result<Vec<_>>>().map_err(database_error)?;
    result.into_iter().map(|row|serde_json::from_str(&row).map_err(|_|"Workspace record is unavailable.".into())).collect()
}
