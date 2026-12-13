use super::*;

impl Core {
    pub fn public_pages(
        &self,
        workspace: &str,
        urls: &[String],
        confirm: impl FnOnce() -> bool,
    ) -> Result<Vec<Value>> {
        if urls.is_empty() || urls.len() > 8 || urls.iter().map(String::len).sum::<usize>() > 1600 {
            return Err("Choose up to eight short addresses.".into());
        }
        for url in urls {
            if url.len() > 1024
                || !url.starts_with("https://")
                || !url
                    .bytes()
                    .all(|b| b.is_ascii_alphanumeric() || b":/._~-".contains(&b))
            {
                return Err(
                    "Use a direct HTTPS page without queries, fragments or credentials.".into(),
                );
            }
        }
        {
            let store = self.store()?;
            selected_workspace(&store, workspace)?;
            provider_policy::require(&store.db, workspace, "publicPages")?;
        }
        if !confirm() {
            return Err("Page request cancelled.".into());
        }
        let mut results = Vec::new();
        for url in urls {
            {
                let store = self.store()?;
                selected_workspace(&store, workspace)?;
                provider_policy::require(&store.db, workspace, "publicPages")?;
            }
            let result = provider_worker::run_adapter(
                json!({"operation":"public_page","url":url}),
                &AtomicBool::new(false),
            );
            {
                let store = self.store()?;
                selected_workspace(&store, workspace)?;
                provider_policy::require(&store.db, workspace, "publicPages")?;
            }
            results.push(result.unwrap_or_else(|reason| json!({"error":reason})));
        }
        Ok(results)
    }
}
