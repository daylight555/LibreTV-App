use std::collections::HashMap;

use serde::{Deserialize, Serialize};

use crate::error::CoreError;

pub const SOURCE_SCHEMA_VERSION: u32 = 1;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum SourceApiType {
    #[default]
    Json,
    Html,
}

fn default_enabled() -> bool {
    true
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SourceConfig {
    #[serde(default)]
    pub id: String,
    pub name: String,
    #[serde(alias = "url", alias = "api")]
    pub api_url: String,
    #[serde(default)]
    pub detail_url: Option<String>,
    #[serde(default)]
    pub api_type: SourceApiType,
    #[serde(default = "default_enabled")]
    pub enabled: bool,
    #[serde(default)]
    pub group: Option<String>,
    #[serde(default)]
    pub search_path: Option<String>,
    #[serde(default)]
    pub detail_path: Option<String>,
    #[serde(default)]
    pub headers: HashMap<String, String>,
    #[serde(default)]
    pub timeout_secs: Option<u64>,
}

impl SourceConfig {
    pub fn validate(&self) -> Result<(), CoreError> {
        if self.id.trim().is_empty() {
            return Err(CoreError::InvalidConfig("source id cannot be empty".into()));
        }
        if self.name.trim().is_empty() {
            return Err(CoreError::InvalidConfig(
                "source name cannot be empty".into(),
            ));
        }
        let url = self.api_url.trim();
        if !(url.starts_with("http://") || url.starts_with("https://")) {
            return Err(CoreError::InvalidConfig(format!(
                "source '{}' api_url must start with http:// or https://",
                self.id
            )));
        }
        Ok(())
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SourceBundle {
    #[serde(default = "default_schema_version")]
    pub schema_version: u32,
    #[serde(default)]
    pub name: Option<String>,
    #[serde(default)]
    pub sources: Vec<SourceConfig>,
}

fn default_schema_version() -> u32 {
    SOURCE_SCHEMA_VERSION
}

/// Empty-shell source registry. Ships with zero built-in media sources.
#[derive(Debug, Clone, Default)]
pub struct SourceRegistry {
    sources: Vec<SourceConfig>,
}

impl SourceRegistry {
    pub fn new() -> Self {
        Self {
            sources: Vec::new(),
        }
    }

    pub fn from_sources(sources: Vec<SourceConfig>) -> Self {
        Self { sources }
    }

    pub fn list(&self) -> &[SourceConfig] {
        &self.sources
    }

    pub fn enabled_sources(&self) -> Vec<SourceConfig> {
        self.sources.iter().filter(|s| s.enabled).cloned().collect()
    }

    pub fn get(&self, id: &str) -> Option<&SourceConfig> {
        self.sources.iter().find(|s| s.id == id)
    }

    pub fn upsert(&mut self, source: SourceConfig) -> Result<(), CoreError> {
        source.validate()?;
        if let Some(existing) = self.sources.iter_mut().find(|s| s.id == source.id) {
            *existing = source;
        } else {
            self.sources.push(source);
        }
        Ok(())
    }

    pub fn remove(&mut self, id: &str) -> bool {
        let before = self.sources.len();
        self.sources.retain(|s| s.id != id);
        self.sources.len() != before
    }

    pub fn replace_all(&mut self, sources: Vec<SourceConfig>) -> Result<(), CoreError> {
        for s in &sources {
            s.validate()?;
        }
        self.sources = sources;
        Ok(())
    }

    /// Imports either a `SourceBundle` JSON object or a plain JSON array of `SourceConfig`.
    pub fn import_json(&mut self, raw: &str) -> Result<usize, CoreError> {
        let parsed: Vec<SourceConfig> =
            if let Ok(bundle) = serde_json::from_str::<SourceBundle>(raw) {
                bundle.sources
            } else {
                serde_json::from_str::<Vec<SourceConfig>>(raw)?
            };

        let mut imported = 0;
        for (idx, mut src) in parsed.into_iter().enumerate() {
            if src.id.trim().is_empty() {
                src.id = format!("src_{}_{}", idx + 1, slugify_url(&src.api_url));
            }
            self.upsert(src)?;
            imported += 1;
        }
        Ok(imported)
    }

    pub fn export_json(&self) -> Result<String, CoreError> {
        let bundle = SourceBundle {
            schema_version: SOURCE_SCHEMA_VERSION,
            name: Some("LibreTV-App Plus Sources".into()),
            sources: self.sources.clone(),
        };
        Ok(serde_json::to_string_pretty(&bundle)?)
    }
}

fn slugify_url(url: &str) -> String {
    let cleaned: String = url
        .trim_start_matches("https://")
        .trim_start_matches("http://")
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() {
                c.to_ascii_lowercase()
            } else {
                '_'
            }
        })
        .take(24)
        .collect();
    cleaned.trim_matches('_').to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn empty_by_default() {
        let reg = SourceRegistry::new();
        assert!(reg.list().is_empty());
    }

    #[test]
    fn import_and_export_bundle_roundtrip() {
        let json = r#"{
            "schema_version": 1,
            "name": "Test Bundle",
            "sources": [
                { "id": "demo", "name": "Demo CMS", "api_url": "https://example.com" }
            ]
        }"#;

        let mut reg = SourceRegistry::new();
        let count = reg.import_json(json).expect("import should succeed");
        assert_eq!(count, 1);
        assert_eq!(reg.enabled_sources().len(), 1);
        assert_eq!(reg.get("demo").unwrap().name, "Demo CMS");

        let exported = reg.export_json().expect("export should succeed");
        let mut reg2 = SourceRegistry::new();
        assert_eq!(reg2.import_json(&exported).unwrap(), 1);
        assert_eq!(reg2.list(), reg.list());
    }

    #[test]
    fn rejects_invalid_url() {
        let mut reg = SourceRegistry::new();
        let bad = SourceConfig {
            id: "bad".into(),
            name: "Bad".into(),
            api_url: "ftp://example.com".into(),
            detail_url: None,
            api_type: SourceApiType::Json,
            enabled: true,
            group: None,
            search_path: None,
            detail_path: None,
            headers: HashMap::new(),
            timeout_secs: None,
        };
        assert!(reg.upsert(bad).is_err());
    }
}
