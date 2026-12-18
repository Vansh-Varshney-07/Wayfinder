use super::*;
use crate::lifecycle::confirm;
use tauri::Url;

fn site(input: &str) -> CommandResult<Url> {
    let url = Url::parse(input).map_err(|_| "Enter a complete HTTPS address.")?;
    let host = url.domain().ok_or("Use a public domain.")?;
    if input.len() > 1500
        || url.scheme() != "https"
        || url.port().is_some()
        || !url.username().is_empty()
        || url.password().is_some()
        || !host.contains('.')
        || ["localhost", "local", "internal", "home", "lan"].contains(
            &host
                .trim_end_matches('.')
                .rsplit('.')
                .next()
                .unwrap_or_default(),
        )
    {
        return Err("Use a public HTTPS address without credentials or a custom port.".into());
    }
    Ok(url)
}

#[tauri::command]
pub async fn browser_action(
    window: tauri::WebviewWindow,
    state: State<'_, App>,
    workspace: String,
    action: String,
    address: String,
    target: String,
    value: String,
) -> CommandResult<String> {
    let core = core(&state)?;
    let label = format!("browse-{workspace}");
    let existing = window.app_handle().get_webview_window(&label);
    if action == "close" {
        if let Some(page) = existing {
            page.destroy().map_err(|e| e.to_string())?
        }
        return Ok("Closed.".into());
    }
    core.web_access(&workspace)?;
    if action == "open" {
        let url = site(address.trim())?;
        if existing.is_some() {
            return Err("Close the current session before opening a new one.".into());
        }
        if !confirm(
            &window,
            &format!(
                "Open an interactive private window at {url}?\nThe site can run scripts and load third-party resources. Navigation stays on this origin. Only enter sensitive details directly in the site."
            ),
        ) {
            return Err("Cancelled.".into());
        }
        core.web_access(&workspace)?;
        let scope = url.origin();
        let directory = core
            .profile_root()
            .join("interactive-browser")
            .join(&workspace);
        let app = window.app_handle();
        let owner = Arc::downgrade(&core);
        tauri::WebviewWindowBuilder::new(app, label, tauri::WebviewUrl::External(url.clone()))
            .title(format!("Wayfinder · {}", scope.ascii_serialization()))
            .data_directory(directory)
            .incognito(true)
            .disable_drag_drop_handler()
            .on_navigation(move |next| {
                next.origin() == scope
                    && site(next.as_str()).is_ok()
                    && owner
                        .upgrade()
                        .is_some_and(|c| c.web_access(&workspace).is_ok())
            })
            .on_new_window(|_, _| tauri::webview::NewWindowResponse::Deny)
            .on_download(|_, _| false)
            .build()
            .map_err(|e| e.to_string())?;
        return Ok("Session opened. Use the website directly or send a browser action.".into());
    }
    let page = existing.ok_or("Open a session first.")?;
    let url = page.url().map_err(|e| e.to_string())?;
    site(url.as_str())?;
    if action != "show" && !address.trim().is_empty() && site(address.trim())?.origin()!=url.origin(){
        return Err("This action belongs to another site. Check the session address.".into());
    }
    if action == "show" {
        page.set_focus().map_err(|e| e.to_string())?;
        return Ok(url.origin().ascii_serialization());
    }
    if !matches!(
        action.as_str(),
        "find" | "fill" | "click" | "back" | "reload"
    ) || target.len() > 200
        || value.len() > 1000
        || (matches!(action.as_str(), "find" | "fill" | "click") && target.trim().is_empty())
        || target.chars().chain(value.chars()).any(char::is_control)
    {
        return Err("Choose an action and a short visible label.".into());
    }
    if !confirm(
        &window,
        &format!(
            "On {}\n\nAction: {}\nTarget: {}\n{}\n\nThis may change the page, send data or submit a form. Continue?",
            url.origin().ascii_serialization(),
            action,
            target,
            if action == "fill" { value.as_str() } else { "" }
        ),
    ) {
        return Err("Cancelled.".into());
    }
    core.web_access(&workspace)?;
    if page.url().map_err(|e| e.to_string())? != url {
        return Err("Page changed. Review again.".into());
    }
    let request = serde_json::json!([url.as_str(), action, target, value]);
    page.eval(format!(
        "(()=>{{const [url,action,target,value]={request};\n{}\n}})()",
        include_str!("browser_action.js")
    ))
    .map_err(|e| e.to_string())?;
    page.set_focus().map_err(|e| e.to_string())?;
    Ok("Action sent. Check the browser window for the result.".into())
}

#[cfg(test)]
mod tests {
    #[test]
    fn site_boundaries() {
        for addr in [
            "http://example.com",
            "file:///C:/",
            "https://127.0.0.1",
            "https://x.localhost",
            "https://user@example.com",
            "https://example.com:8443",
        ] {
            assert!(super::site(addr).is_err())
        }
        assert!(super::site("https://example.com/path").is_ok());
    }
}
