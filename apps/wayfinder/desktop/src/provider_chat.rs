use std::{
    collections::HashMap,
    io::{Read, Write},
    path::Path,
    process::{Command, Stdio},
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
        mpsc::{self, Receiver, TryRecvError},
    },
    thread,
    time::{Duration, Instant},
};

use eframe::egui::{self, RichText, TextEdit, Ui};
use serde_json::{Value, json};

use crate::{bold, icons::Icon, memory_gateway, ui_parts};

const NVIDIA_NEMOTRON: &str = "nvidia/nemotron-3.5-lightning-30b-a3b";

const PROVIDERS: [(&str, &str, &str); 8] = [
    ("ollama", "Ollama", "This device · 127.0.0.1:11434"),
    ("nvidia", "NVIDIA", "integrate.api.nvidia.com"),
    ("anthropic", "Anthropic", "api.anthropic.com"),
    ("openai", "OpenAI", "api.openai.com"),
    (
        "google",
        "Google Gemini",
        "generativelanguage.googleapis.com",
    ),
    ("llama", "Meta Llama (NVIDIA)", "integrate.api.nvidia.com"),
    ("zai", "Z.ai", "api.z.ai"),
    ("custom", "OpenAI-compatible", "Custom HTTPS endpoint"),
];

type Reply = Result<Value, String>;

struct Pending {
    result: Receiver<Reply>,
    cancellation: Arc<AtomicBool>,
    submission: Option<(String, String)>,
    gmail: bool,
    google_setup: bool,
}

impl Drop for Pending {
    fn drop(&mut self) {
        self.cancellation.store(true, Ordering::Relaxed);
    }
}

#[derive(Default)]
pub struct ProviderChat {
    workspace: Option<String>,
    selected: usize,
    model: String,
    endpoint: String,
    key: String,
    google_status: String,
    gmail_account: String,
    gmail_notice: String,
    allow_remote: bool,
    meeting: bool,
    language: String,
    pub prompt: String,
    transcripts: HashMap<String, Vec<(String, String)>>,
    task: Option<Pending>,
    notice: String,
    pub memory_result: String,
}

impl ProviderChat {
    pub fn set_workspace(&mut self, id: &str) {
        if self.workspace.as_deref() != Some(id) {
            *self = Self {
                workspace: Some(id.to_owned()),
                ..Self::default()
            };
        }
    }

    pub fn available(&self) -> bool {
        self.workspace.is_some()
    }

    pub fn clear_key_entry(&mut self) {
        self.key.clear();
    }

    fn route_key(&self) -> String {
        json!([
            PROVIDERS[self.selected].0,
            self.model.trim(),
            self.endpoint.trim(),
            self.meeting
        ])
        .to_string()
    }

    fn request(&self, operation: &str) -> Value {
        json!({
            "version": 1, "operation": operation, "workspace_id": self.workspace,
            "provider": PROVIDERS[self.selected].0, "endpoint": self.endpoint.trim()
        })
    }

    fn start(&mut self, ctx: &egui::Context, request: Value, submission: Option<(String, String)>) {
        let google_setup = request["operation"].as_str() == Some("google_status");
        let gmail = matches!(
            request["operation"].as_str(),
            Some("gmail_connect" | "gmail_check")
        );
        self.notice.clear();
        self.memory_result.clear();
        let (sender, result) = mpsc::sync_channel(1);
        let cancellation = Arc::new(AtomicBool::new(false));
        let flag = Arc::clone(&cancellation);
        let context = ctx.clone();
        thread::spawn(move || {
            let mut request = request;
            let reply = if request["operation"] == "memory" {
                memory_gateway::run(
                    request["workspace_id"].as_str().unwrap_or_default(),
                    request["command"].as_str().unwrap_or_default(),
                )
                .map(|message| json!({"memory_result": message}))
            } else if let Some(query) = request["local_memory_query"].take().as_str() {
                let workspace = request["workspace_id"].as_str().unwrap_or_default();
                memory_gateway::context(workspace, query).and_then(|memory| {
                    request["local_memory"] = json!(memory);
                    run_adapter(request, &flag)
                })
            } else {
                run_adapter(request, &flag)
            };
            let _ = sender.send(reply);
            context.request_repaint();
        });
        self.task = Some(Pending {
            result,
            cancellation,
            submission,
            gmail,
            google_setup,
        });
    }

    pub fn poll(&mut self) {
        let Some(task) = &self.task else { return };
        let reply = match task.result.try_recv() {
            Ok(reply) => reply,
            Err(TryRecvError::Empty) => return,
            Err(TryRecvError::Disconnected) => Err("The provider process disconnected.".into()),
        };
        let mut completed = self.task.take().expect("completed provider request");
        let submission = completed.submission.take();
        match reply {
            Err(error) if completed.gmail => self.gmail_notice = error,
            Err(error) if completed.google_setup => self.google_status = error,
            Err(error) => self.notice = error,
            Ok(value) => {
                if value.get("gmail_connected").and_then(Value::as_bool) == Some(true) {
                    self.gmail_notice =
                        "Gmail sending permission verified for this workspace.".into();
                }
                if let Some(ready) = value.get("google_configured").and_then(Value::as_bool) {
                    self.google_status = if ready { "Google Workspace OAuth client found in private Windows settings." }
                        else { "Add the Google Workspace desktop OAuth client to the private Wayfinder settings folder." }.into();
                }
                if let Some(ready) = value.get("configured").and_then(Value::as_bool) {
                    self.notice = if ready {
                        "API key available for this route.".into()
                    } else {
                        "No API key is saved for this route.".into()
                    };
                }
                if let Some((route, prompt)) = submission {
                    if let Some(response) = value.get("text").and_then(Value::as_str) {
                        let history = self.transcripts.entry(route).or_default();
                        history.push((prompt, response.to_owned()));
                        self.prompt.clear();
                    } else {
                        self.notice = "The provider did not return a response.".into();
                    }
                }
                if let Some(result) = value["memory_result"].as_str() {
                    self.memory_result = result.to_owned();
                }
            }
        }
    }

    pub fn show_google_setup(&mut self, ui: &mut Ui) {
        self.poll();
        ui_parts::panel(ui, |ui| {
            ui_parts::icon_heading(ui, Icon::Connections, "Google Workspace");
            ui_parts::supporting_text(
                ui,
                "Check whether Wayfinder has an OAuth client for Docs, Calendar and Gmail.",
            );
            ui.add_space(9.0);
            let check = ui.add_enabled(self.task.is_none(), ui_parts::action("Check Google setup"));
            ui_parts::focus_ring(ui, &check, 7);
            if check.clicked() {
                self.google_status = "Checking Google Workspace setup…".into();
                self.start(
                    ui.ctx(),
                    json!({"version": 1, "operation": "google_status"}),
                    None,
                );
            }
            if !self.google_status.is_empty() {
                ui_parts::status_line(ui, &self.google_status);
            }
        });
        ui.add_space(ui_parts::SECTION_GAP);
        ui_parts::panel(ui, |ui| {
            ui_parts::icon_heading(ui, Icon::Connections, "Gmail");
            ui_parts::supporting_text(
                ui,
                "Connect Gmail with permission to send reviewed follow-ups.",
            );
            ui.add_space(10.0);
            let pending = self.task.as_ref().is_some_and(|task| task.gmail);
            ui.add_enabled_ui(self.task.is_none(), |ui| {
                if field(ui, "Google account email", &mut self.gmail_account, false, 254) {
                    self.gmail_notice.clear();
                }
                ui.add_space(6.0);
                ui.horizontal_wrapped(|ui| {
                    for (label, operation) in [("Connect Gmail", "gmail_connect"), ("Check connection", "gmail_check")] {
                        let control = if operation == "gmail_connect" {
                            ui_parts::primary_action(ui, label)
                        } else {
                            ui_parts::action(label)
                        };
                        let button = ui.add_enabled(self.task.is_none() && !self.gmail_account.trim().is_empty(), control);
                        ui_parts::focus_ring(ui, &button, 7);
                        if button.clicked() {
                            self.gmail_notice = if operation == "gmail_connect" {
                                "Finish Google consent in your browser.".into()
                            } else {
                                "Checking the saved Gmail connection…".into()
                            };
                            self.start(ui.ctx(), json!({
                                "version": 1, "operation": operation, "workspace_id": self.workspace,
                                "account": self.gmail_account.trim()
                            }), None);
                        }
                    }
                });
            });
            if pending {
                let cancel = ui.add(ui_parts::action("Cancel Gmail setup"));
                ui_parts::focus_ring(ui, &cancel, 8);
                if cancel.clicked() {
                    self.task.take();
                    self.gmail_notice =
                        "Gmail setup stopped. Check the connection before reconnecting.".into();
                }
            }
            if !self.gmail_notice.is_empty() {
                ui_parts::status_line(ui, &self.gmail_notice);
            }
        });
    }

    pub fn picker(&mut self, ui: &mut Ui) -> bool {
        let previous = self.selected;
        let picker = ui
            .add_enabled_ui(self.available() && self.task.is_none(), |ui| {
                egui::ComboBox::from_id_salt("home provider")
                    .width(116.0)
                    .selected_text(self.provider_name())
                    .show_ui(ui, |ui| {
                        for (index, (_, label, _)) in PROVIDERS.iter().enumerate() {
                            ui.selectable_value(&mut self.selected, index, *label);
                        }
                    })
                    .response
            })
            .inner;
        let picker = picker.on_hover_text("Choose the model provider for this workspace");
        picker.widget_info(|| {
            egui::WidgetInfo::labeled(
                egui::WidgetType::ComboBox,
                picker.enabled(),
                "Model provider",
            )
        });
        ui_parts::focus_ring(ui, &picker, 8);
        if previous != self.selected {
            self.clear_key_entry();
            self.notice.clear();
        }
        previous != self.selected
    }

    pub fn configure(&mut self, ui: &mut Ui) {
        let (provider, _, _) = PROVIDERS[self.selected];
        ui.add_enabled_ui(self.task.is_none(), |ui| {
            ui_parts::section_heading(ui, "Model");
            field(ui, "Model ID", &mut self.model, false, 180);
            if provider == "nvidia" && self.model != NVIDIA_NEMOTRON {
                let preset = ui.add(ui_parts::action("Use Nemotron 3.5 Lightning"));
                ui_parts::focus_ring(ui, &preset, 8);
                if preset.clicked() {
                    self.model = NVIDIA_NEMOTRON.into();
                    self.notice.clear();
                }
            }
            if provider == "custom"
                && field(ui, "HTTPS chat endpoint", &mut self.endpoint, false, 300)
            {
                self.clear_key_entry();
                self.notice.clear();
            }
            ui.separator();
            let settings = egui::CollapsingHeader::new("API key").show(ui, |ui| {
                if provider == "ollama" {
                    ui_parts::supporting_text(ui, "Local Ollama uses no API key.");
                } else {
                    field(ui, "API key", &mut self.key, true, 2048);
                    ui.horizontal_wrapped(|ui| {
                        if ui
                            .add_enabled(
                                !self.key.trim().is_empty(),
                                ui_parts::primary_action(ui, "Save key"),
                            )
                            .clicked()
                        {
                            let mut request = self.request("save_key");
                            request["key"] = json!(std::mem::take(&mut self.key));
                            self.start(ui.ctx(), request, None);
                        }
                        let check = ui
                            .add_enabled(self.task.is_none(), ui_parts::action("Check saved key"));
                        ui_parts::focus_ring(ui, &check, 8);
                        if check.clicked() {
                            self.start(ui.ctx(), self.request("status"), None);
                        }
                        let remove =
                            ui.add_enabled(self.task.is_none(), ui_parts::action("Remove key"));
                        ui_parts::focus_ring(ui, &remove, 8);
                        if remove.clicked() {
                            self.key.clear();
                            self.start(ui.ctx(), self.request("remove_key"), None);
                        }
                    });
                }
            });
            ui_parts::focus_ring(ui, &settings.header_response, 6);

            ui.separator();
            ui_parts::section_heading(ui, "Output");
            ui.horizontal_wrapped(|ui| {
                ui_parts::tab(ui, &mut self.meeting, false, "Message");
                ui_parts::tab(ui, &mut self.meeting, true, "Meeting transcript");
            });
            if self.meeting {
                field(ui, "Output language", &mut self.language, false, 80);
                ui_parts::supporting_text(ui, "Meeting summaries and follow-ups appear as drafts.");
            }
        });
        if provider != "ollama" {
            ui.separator();
            let old = self.allow_remote;
            ui_parts::checkbox(
                ui,
                &mut self.allow_remote,
                "Allow remote models in this workspace",
            );
            if old && !self.allow_remote && self.waiting_for_reply() {
                self.stop();
            }
            ui_parts::supporting_text(
                ui,
                format!(
                    "Destination · {}. Provider charges may apply.",
                    self.destination()
                ),
            );
        }
        if !self.notice.is_empty() {
            ui_parts::supporting_text(ui, &self.notice);
        }
    }

    pub fn provider_name(&self) -> &'static str {
        PROVIDERS[self.selected].1
    }

    fn destination(&self) -> &str {
        let (provider, _, destination) = PROVIDERS[self.selected];
        if provider == "custom" && !self.endpoint.trim().is_empty() {
            self.endpoint.trim()
        } else {
            destination
        }
    }

    pub fn status(&self) -> &str {
        if self.waiting_for_reply() {
            "Waiting for a reply…"
        } else if self.task.is_some() {
            "Checking setup…"
        } else if !self.notice.is_empty() {
            &self.notice
        } else if self.available() && self.selected != 0 && self.allow_remote {
            self.destination()
        } else if self.available() {
            self.blocked_reason().unwrap_or("")
        } else {
            ""
        }
    }

    pub fn hint(&self) -> &'static str {
        if self.meeting {
            "Paste a meeting transcript…"
        } else {
            "Message Wayfinder…"
        }
    }

    pub fn waiting_for_reply(&self) -> bool {
        self.task
            .as_ref()
            .is_some_and(|task| task.submission.is_some())
    }

    pub fn busy(&self) -> bool {
        self.task.is_some()
    }

    pub fn pending_prompt(&self) -> Option<&str> {
        self.task
            .as_ref()?
            .submission
            .as_ref()
            .map(|(_, prompt)| prompt.as_str())
    }

    pub fn turns(&self) -> &[(String, String)] {
        self.transcripts
            .get(&self.route_key())
            .map_or(&[], Vec::as_slice)
    }

    pub fn stop(&mut self) {
        if self.waiting_for_reply() {
            self.task.take();
            self.notice = if self.selected == 0 {
                "Stopped waiting for Ollama."
            } else {
                "Stopped waiting. The provider may already have received the request."
            }
            .into();
        }
    }

    pub fn blocked_reason(&self) -> Option<&'static str> {
        if !self.available() {
            Some("Choose a workspace to chat.")
        } else if !self.meeting && memory_gateway::handles(&self.prompt) {
            None
        } else if self.model.trim().is_empty() {
            Some("Open Model settings and enter a model ID.")
        } else if self.selected != 0 && !self.allow_remote {
            Some("Allow remote models in Model settings before sending to this provider.")
        } else if PROVIDERS[self.selected].0 == "custom" && self.endpoint.trim().is_empty() {
            Some("Enter an HTTPS endpoint in Model settings.")
        } else {
            None
        }
    }

    pub fn send_hint(&self) -> &'static str {
        if !self.meeting && memory_gateway::handles(&self.prompt) {
            "Run Iron Web command on this device"
        } else {
            self.blocked_reason()
                .unwrap_or("Send to the selected provider")
        }
    }

    pub fn submit(&mut self, ctx: &egui::Context) -> bool {
        if self.busy() || self.blocked_reason().is_some() || self.prompt.trim().is_empty() {
            return false;
        }
        let route = self.route_key();
        let prompt = self.prompt.trim().to_owned();
        if !self.meeting && memory_gateway::handles(&prompt) {
            let mut request = self.request("memory");
            request["command"] = json!(prompt);
            self.prompt.clear();
            self.start(ctx, request, None);
            return true;
        }
        let mut messages = Vec::new();
        let mut chars = prompt.len();
        if !self.meeting {
            let mut history = Vec::new();
            if let Some(turns) = self.transcripts.get(&route) {
                for (user, response) in turns
                    .iter()
                    .rev()
                    .filter(|(user, _)| !user.starts_with("/ask-memory "))
                    .take(6)
                {
                    chars += user.len() + response.len();
                    if chars > 64_000 || response.chars().count() > 24_000 {
                        break;
                    }
                    history.push((user, response));
                }
            }
            for (user, response) in history.into_iter().rev() {
                messages.push(json!({"role": "user", "content": user}));
                messages.push(json!({"role": "assistant", "content": response}));
            }
        }
        let memory_query = if self.meeting {
            None
        } else {
            let (command, question) = prompt
                .split_once(char::is_whitespace)
                .unwrap_or((&prompt, ""));
            (command == "/ask-memory").then(|| question.trim())
        };
        if let Some(query) = memory_query
            && (self.selected != 0 || query.is_empty() || query.chars().count() > 2_000)
        {
            self.notice =
                "Use /ask-memory with Ollama and a question of up to 2,000 characters.".into();
            return false;
        }
        messages.push(json!({"role": "user", "content": memory_query.unwrap_or(&prompt)}));
        let mut request = self.request("chat");
        if let Some(query) = memory_query {
            request["local_memory_query"] = json!(query);
        }
        request["messages"] = json!(messages);
        request["model"] = json!(self.model.trim());
        request["allow_remote"] = json!(self.allow_remote);
        request["mode"] = json!(if self.meeting { "meeting" } else { "chat" });
        request["language"] = json!(if self.language.trim().is_empty() {
            "English"
        } else {
            self.language.trim()
        });
        self.start(ctx, request, Some((route, prompt)));
        true
    }
}

fn field(ui: &mut Ui, label: &str, value: &mut String, secret: bool, limit: usize) -> bool {
    let caption = ui.label(RichText::new(label).font(bold(13.0)));
    let input = ui
        .add(
            TextEdit::singleline(value)
                .password(secret)
                .desired_width(304.0_f32.min((ui.available_width() - 20.0).max(80.0)))
                .margin(egui::Margin::symmetric(10, 8))
                .char_limit(limit),
        )
        .labelled_by(caption.id);
    ui_parts::focus_ring(ui, &input, 7);
    input.changed()
}

fn run_adapter(request: Value, cancellation: &AtomicBool) -> Reply {
    let timeout = if request["operation"].as_str() == Some("gmail_connect") {
        205
    } else {
        65
    };
    let python = option_env!("WAYFINDER_PROVIDER_PYTHON")
        .ok_or("Build Wayfinder with Python available to use model providers.")?;
    let script = Path::new(env!("CARGO_MANIFEST_DIR")).join("../Googleagent/provider_chat.py");
    let mut command = Command::new(python);
    command
        .args(["-E", "-s", "-S", "-B"])
        .arg(script)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null());
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        command.creation_flags(0x08000000); // CREATE_NO_WINDOW
    }
    let mut child = command.spawn().map_err(|error| {
        format!(
            "Could not start the provider adapter. Windows error {}.",
            error.raw_os_error().unwrap_or_default()
        )
    })?;
    let mut output = child
        .stdout
        .take()
        .ok_or("Could not open the provider pipe.")?;
    let reader = thread::spawn(move || {
        let mut bytes = Vec::new();
        (&mut output)
            .take(512_001)
            .read_to_end(&mut bytes)
            .map(|_| bytes)
    });
    let mut input = child
        .stdin
        .take()
        .ok_or("Could not open the provider request pipe.")?;
    let writer = thread::spawn(move || {
        if let Ok(encoded) = serde_json::to_vec(&request) {
            let _ = input.write_all(&encoded);
        }
    });
    let deadline = Instant::now() + Duration::from_secs(timeout);
    let status = loop {
        if cancellation.load(Ordering::Relaxed) || Instant::now() >= deadline {
            let _ = child.kill();
            let _ = child.wait();
            return Err("Stopped waiting for the provider response.".into());
        }
        match child.try_wait() {
            Ok(Some(status)) => break status,
            Ok(None) => thread::sleep(Duration::from_millis(30)),
            Err(_) => {
                let _ = child.kill();
                let _ = child.wait();
                return Err("Could not check the provider process.".into());
            }
        }
    };
    let _ = writer.join();
    let bytes = reader
        .join()
        .ok()
        .and_then(Result::ok)
        .ok_or("Could not read the provider response.")?;
    if !status.success() || bytes.len() > 512_000 {
        return Err("The provider adapter stopped or returned an oversized response.".into());
    }
    let reply: Value = serde_json::from_slice(&bytes)
        .map_err(|_| "The provider returned an invalid desktop response.")?;
    if reply.get("version").and_then(Value::as_u64) != Some(1) {
        return Err("The provider adapter version is incompatible.".into());
    }
    if let Some(error) = reply.get("error").and_then(Value::as_str) {
        return Err(error.to_owned());
    }
    Ok(reply)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{
        io::{BufRead, BufReader},
        net::TcpListener,
    };

    #[test]
    fn route_history_is_scoped_to_provider_model_and_workspace() {
        let mut chat = ProviderChat::default();
        assert!(!chat.available());
        chat.set_workspace("first");
        chat.selected = 1;
        chat.model = "meta/test".into();
        let original = chat.route_key();
        chat.transcripts
            .insert(original.clone(), vec![("Question".into(), "Answer".into())]);
        chat.selected = 2;
        assert!(!chat.transcripts.contains_key(&chat.route_key()));
        chat.selected = 1;
        chat.meeting = true;
        assert!(!chat.transcripts.contains_key(&chat.route_key()));
        chat.meeting = false;
        chat.set_workspace("first");
        assert!(chat.transcripts.contains_key(&original));
        chat.allow_remote = true;
        chat.set_workspace("second");
        assert!(chat.transcripts.is_empty());
        assert!(!chat.allow_remote);
    }

    #[test]
    #[ignore = "requires the Python path recorded by the development build"]
    fn private_pipe_blocks_remote_chat_before_dispatch() {
        let request = json!({
            "version": 1, "operation": "chat", "workspace_id": "fixture",
            "provider": "nvidia", "allow_remote": false
        });
        let error = run_adapter(request, &AtomicBool::new(false)).unwrap_err();
        assert!(
            error.contains("Local Models Only"),
            "{error} (Python: {:?})",
            option_env!("WAYFINDER_PROVIDER_PYTHON")
        );
    }

    #[test]
    #[ignore = "requires the recorded Python executable and an available local Ollama port"]
    fn private_pipe_receives_a_model_reply() {
        let listener = TcpListener::bind("127.0.0.1:11434").expect("local test fixture port");
        listener.set_nonblocking(true).unwrap();
        let fixture = thread::spawn(move || {
            for (path, body) in [
                ("/api/show", r#"{"details":{"format":"gguf"}}"#),
                ("/api/chat", r#"{"message":{"content":"Local test reply"}}"#),
            ] {
                let deadline = Instant::now() + Duration::from_secs(6);
                let mut connection = loop {
                    match listener.accept() {
                        Ok((connection, _)) => break connection,
                        Err(error) if error.kind() == std::io::ErrorKind::WouldBlock => {
                            assert!(Instant::now() < deadline, "fixture received no request");
                            thread::sleep(Duration::from_millis(20));
                        }
                        Err(error) => panic!("fixture failed: {error}"),
                    }
                };
                connection.set_nonblocking(false).unwrap();
                connection
                    .set_read_timeout(Some(Duration::from_secs(3)))
                    .unwrap();
                let mut request = BufReader::new(&mut connection);
                let mut first = String::new();
                request.read_line(&mut first).unwrap();
                assert!(first.starts_with(&format!("POST {path} ")));
                let mut length = None;
                loop {
                    let mut line = String::new();
                    if request.read_line(&mut line).unwrap() == 0 || line == "\r\n" {
                        break;
                    }
                    if let Some((name, value)) = line.split_once(':')
                        && name.eq_ignore_ascii_case("content-length")
                    {
                        length = value.trim().parse::<usize>().ok();
                    }
                }
                let mut payload = vec![0; length.expect("JSON content length")];
                request.read_exact(&mut payload).unwrap();
                let input: Value = serde_json::from_slice(&payload).unwrap();
                assert_eq!(input["model"], "fixture");
                if path == "/api/chat" {
                    let messages = input["messages"].as_array().expect("chat messages");
                    assert_eq!(messages.first().expect("system message")["role"], "system");
                    let user = messages.last().expect("user message");
                    assert_eq!(user["role"], "user");
                    assert_eq!(user["content"], "Synthetic desktop test");
                }
                write!(connection, "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}", body.len()).unwrap();
            }
        });
        let ctx = egui::Context::default();
        let mut chat = ProviderChat::default();
        chat.set_workspace("fixture");
        chat.model = "fixture".into();
        chat.prompt = "Synthetic desktop test".into();
        assert!(chat.submit(&ctx));
        assert_eq!(chat.pending_prompt(), Some("Synthetic desktop test"));
        let deadline = Instant::now() + Duration::from_secs(8);
        while chat.waiting_for_reply() && Instant::now() < deadline {
            chat.poll();
            thread::sleep(Duration::from_millis(10));
        }
        assert_eq!(
            chat.turns(),
            &[("Synthetic desktop test".into(), "Local test reply".into())],
            "{}",
            chat.notice
        );
        assert!(chat.prompt.is_empty());
        fixture.join().unwrap();
    }
}
