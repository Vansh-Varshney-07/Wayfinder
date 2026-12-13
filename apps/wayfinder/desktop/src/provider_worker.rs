use serde_json::Value;
use std::{
    io::{Read, Write},
    path::Path,
    process::{Command, Stdio},
    sync::atomic::{AtomicBool, Ordering},
    thread,
    time::{Duration, Instant},
};
pub fn run_adapter(request: Value, cancellation: &AtomicBool) -> Result<Value, String> {
    let (script_name, timeout) = match request["operation"].as_str() {
        Some("public_page") => ("public_page.py", 20),
        Some("office_text" | "word_copy") => ("office_text.py", 15),
        Some("gmail_connect") => ("provider_chat.py", 205),
        _ => ("provider_chat.py", 65),
    };
    let (python, script) = if option_env!("WAYFINDER_PORTABLE") == Some("1") {
        let executable =
            std::env::current_exe().map_err(|_| "Cannot locate the installed runtime.")?;
        let runtime = executable
            .parent()
            .ok_or("Missing application directory.")?
            .join("runtime");
        (
            runtime.join("python.exe"),
            runtime.join("workers").join(script_name),
        )
    } else {
        let python = option_env!("WAYFINDER_PROVIDER_PYTHON")
            .ok_or("Build Wayfinder with Python available to use model providers.")?;
        (
            Path::new(python).to_owned(),
            Path::new(env!("CARGO_MANIFEST_DIR"))
                .join("../Googleagent")
                .join(script_name),
        )
    };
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
