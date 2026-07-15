use anyhow::{Context, bail};
use rusqlite::Connection;
use serde_json::{Value, json};
use std::fs;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone)]
pub struct ResourceProvisioner {
    root: PathBuf,
}

impl ResourceProvisioner {
    pub fn new(root: impl Into<PathBuf>) -> Self {
        Self { root: root.into() }
    }

    pub fn provision(
        &self,
        instance_id: &str,
        kind: &str,
        config_json: &str,
    ) -> anyhow::Result<String> {
        fs::create_dir_all(&self.root)?;
        let config: Value = serde_json::from_str(config_json)?;
        match kind {
            "SQLite" => {
                let path = self.root.join(format!("{instance_id}.sqlite"));
                Connection::open(&path).context("provision SQLite resource")?;
                Ok(json!({"kind": "SQLite", "path": path}).to_string())
            }
            "Filesystem" => {
                let path = self.root.join(instance_id);
                fs::create_dir(&path).context("provision filesystem resource")?;
                Ok(json!({"kind": "Filesystem", "path": path}).to_string())
            }
            "CDN" => Ok(json!({
                "kind": "CDN",
                "endpoint": config.get("base_url").and_then(Value::as_str).unwrap_or_default()
            })
            .to_string()),
            other => bail!("no resource adapter installed for provider kind {other}"),
        }
    }

    pub fn destroy(&self, handle_json: &str) -> anyhow::Result<()> {
        let handle: Value = serde_json::from_str(handle_json)?;
        let kind = handle
            .get("kind")
            .and_then(Value::as_str)
            .unwrap_or_default();
        let Some(path) = handle.get("path").and_then(Value::as_str) else {
            return Ok(());
        };
        let path = Path::new(path);
        match (kind, path.exists()) {
            ("SQLite", true) => fs::remove_file(path)?,
            ("Filesystem", true) => fs::remove_dir_all(path)?,
            _ => {}
        }
        Ok(())
    }
}
