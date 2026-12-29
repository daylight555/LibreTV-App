use std::fs;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::error::CoreError;
use crate::source::{SourceBundle, SourceConfig, SOURCE_SCHEMA_VERSION};

const SOURCES_FILE: &str = "sources.json";
const HISTORY_FILE: &str = "history.json";
const FAVORITES_FILE: &str = "favorites.json";
const MAX_HISTORY_ITEMS: usize = 200;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct WatchHistoryItem {
    pub source_id: String,
    pub vod_id: String,
    pub title: String,
    #[serde(default)]
    pub cover: Option<String>,
    #[serde(default)]
    pub episode_index: usize,
    #[serde(default)]
    pub episode_name: Option<String>,
    #[serde(default)]
    pub position_secs: f64,
    #[serde(default)]
    pub duration_secs: f64,
    pub updated_at: u64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FavoriteItem {
    pub source_id: String,
    pub vod_id: String,
    pub title: String,
    #[serde(default)]
    pub cover: Option<String>,
    pub added_at: u64,
}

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

    fn write_atomic(&self, filename: &str, payload: &str) -> Result<(), CoreError> {
        let path = self.root_dir.join(filename);
        let tmp_path = self.root_dir.join(format!("{filename}.tmp"));
        fs::write(&tmp_path, payload)?;
        fs::rename(tmp_path, path)?;
        Ok(())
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
        let bundle = SourceBundle {
            schema_version: SOURCE_SCHEMA_VERSION,
            name: Some("LibreTV-App Plus Sources".into()),
            sources: sources.to_vec(),
        };
        let payload = serde_json::to_string_pretty(&bundle)?;
        self.write_atomic(SOURCES_FILE, &payload)
    }

    pub fn load_history(&self) -> Result<Vec<WatchHistoryItem>, CoreError> {
        let path = self.root_dir.join(HISTORY_FILE);
        if !path.exists() {
            return Ok(Vec::new());
        }
        let raw = fs::read_to_string(path)?;
        Ok(serde_json::from_str(&raw)?)
    }

    pub fn upsert_history(
        &self,
        item: WatchHistoryItem,
    ) -> Result<Vec<WatchHistoryItem>, CoreError> {
        let mut list = self.load_history()?;
        list.retain(|x| !(x.source_id == item.source_id && x.vod_id == item.vod_id));
        list.insert(0, item);
        list.sort_by_key(|a| std::cmp::Reverse(a.updated_at));
        if list.len() > MAX_HISTORY_ITEMS {
            list.truncate(MAX_HISTORY_ITEMS);
        }
        let payload = serde_json::to_string_pretty(&list)?;
        self.write_atomic(HISTORY_FILE, &payload)?;
        Ok(list)
    }

    pub fn remove_history(
        &self,
        source_id: &str,
        vod_id: &str,
    ) -> Result<Vec<WatchHistoryItem>, CoreError> {
        let mut list = self.load_history()?;
        list.retain(|x| !(x.source_id == source_id && x.vod_id == vod_id));
        let payload = serde_json::to_string_pretty(&list)?;
        self.write_atomic(HISTORY_FILE, &payload)?;
        Ok(list)
    }

    pub fn clear_history(&self) -> Result<(), CoreError> {
        self.write_atomic(HISTORY_FILE, "[]")
    }

    pub fn load_favorites(&self) -> Result<Vec<FavoriteItem>, CoreError> {
        let path = self.root_dir.join(FAVORITES_FILE);
        if !path.exists() {
            return Ok(Vec::new());
        }
        let raw = fs::read_to_string(path)?;
        Ok(serde_json::from_str(&raw)?)
    }

    /// Toggles favorite status; returns `(is_favorited_now, updated_list)`.
    pub fn toggle_favorite(
        &self,
        item: FavoriteItem,
    ) -> Result<(bool, Vec<FavoriteItem>), CoreError> {
        let mut list = self.load_favorites()?;
        let existed = list
            .iter()
            .any(|x| x.source_id == item.source_id && x.vod_id == item.vod_id);
        if existed {
            list.retain(|x| !(x.source_id == item.source_id && x.vod_id == item.vod_id));
        } else {
            list.insert(0, item);
        }
        let payload = serde_json::to_string_pretty(&list)?;
        self.write_atomic(FAVORITES_FILE, &payload)?;
        Ok((!existed, list))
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

    #[test]
    fn history_upsert_dedup_and_clear() {
        let dir = std::env::temp_dir().join(format!("libretv_history_test_{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        let store = AppDataStore::new(&dir).unwrap();

        let item1 = WatchHistoryItem {
            source_id: "s1".into(),
            vod_id: "100".into(),
            title: "Movie A".into(),
            cover: None,
            episode_index: 0,
            episode_name: Some("第1集".into()),
            position_secs: 45.0,
            duration_secs: 1200.0,
            updated_at: 1000,
        };
        store.upsert_history(item1.clone()).unwrap();

        let mut item1_updated = item1;
        item1_updated.position_secs = 300.0;
        item1_updated.updated_at = 2000;
        let list = store.upsert_history(item1_updated).unwrap();
        assert_eq!(list.len(), 1);
        assert_eq!(list[0].position_secs, 300.0);

        store.clear_history().unwrap();
        assert!(store.load_history().unwrap().is_empty());
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn favorite_toggle_roundtrip() {
        let dir = std::env::temp_dir().join(format!("libretv_fav_test_{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        let store = AppDataStore::new(&dir).unwrap();

        let fav = FavoriteItem {
            source_id: "s1".into(),
            vod_id: "42".into(),
            title: "Show X".into(),
            cover: Some("https://example.com/x.jpg".into()),
            added_at: 12345,
        };
        let (added, list) = store.toggle_favorite(fav.clone()).unwrap();
        assert!(added);
        assert_eq!(list.len(), 1);

        let (added2, list2) = store.toggle_favorite(fav).unwrap();
        assert!(!added2);
        assert!(list2.is_empty());

        let _ = fs::remove_dir_all(&dir);
    }
}
