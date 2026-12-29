use std::fs;
use std::path::{Path, PathBuf};

use crate::error::CoreError;
use crate::source::{SourceBundle, SourceConfig, SOURCE_SCHEMA_VERSION};

const SOURCES_FILE: &str = "sources.json";

#[derive(Debug, Clone)]
pub struct AppDataStore {
    root_dir: PathBuf,
}

impl AppDataStore {
    pub fn new(root_dir: impl Into<PathBuf>) -> Result<Self, CoreError> {
        let root_dir = root_dir.into();
        fs::create_dir_all(&root_dir)?;
        Ok(Self { root_dir })
    }

    pub fn root_dir(&self) -> &Path {
        &self.root_dir
    }

    pub fn load_sources(&self) -> Result<Vec<SourceConfig>, CoreError> {
        let path = self.root_dir.join(SOURCES_FILE);
        if !path.exists() {
            return Ok(Vec::new());
        }
        let raw = fs::read_to_string(path)?;
        if let Ok(bundle) = serde_json::from_str::<SourceBundle>(&raw) {
            Ok(bundle.sources)
        } else {
            Ok(serde_json::from_str(&raw)?)
        }
    }

    pub fn save_sources(&self, sources: &[SourceConfig]) -> Result<(), CoreError> {
        let path = self.root_dir.join(SOURCES_FILE);
        let tmp_path = self.root_dir.join(format!("{SOURCES_FILE}.tmp"));
        let bundle = SourceBundle {
            schema_version: SOURCE_SCHEMA_VERSION,
            name: Some("LibreTV Sources".into()),
            sources: sources.to_vec(),
        };
        let payload = serde_json::to_string_pretty(&bundle)?;
        fs::write(&tmp_path, payload)?;
        fs::rename(tmp_path, path)?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::source::SourceApiType;
    use std::collections::HashMap;

    #[test]
    fn save_and_load_sources() {
        let dir = std::env::temp_dir().join(format!("libretv_store_test_{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);

        let store = AppDataStore::new(&dir).unwrap();
        assert!(store.load_sources().unwrap().is_empty());

        let src = SourceConfig {
            id: "s1".into(),
            name: "Source 1".into(),
            api_url: "https://example.org".into(),
            detail_url: None,
            api_type: SourceApiType::Json,
            enabled: true,
            group: None,
            search_path: None,
            detail_path: None,
            headers: HashMap::new(),
            timeout_secs: None,
        };
        store.save_sources(std::slice::from_ref(&src)).unwrap();
        let loaded = store.load_sources().unwrap();
        assert_eq!(loaded, vec![src]);

        let _ = fs::remove_dir_all(&dir);
    }
}
