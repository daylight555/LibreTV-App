use std::collections::HashMap;
use std::sync::RwLock;

use libretv_core::{
    provider, AppDataStore, ErrorPayload, FavoriteItem, HttpRequestOptions, HttpResponse,
    ImageProxyResult, ProxyClient, SearchResult, SourceApiType, SourceConfig, SourceProbeResult,
    SourceRegistry, WatchHistoryItem,
};
use tauri::{Manager, State};

struct AppState {
    proxy: ProxyClient,
    registry: RwLock<SourceRegistry>,
    store: AppDataStore,
}

#[tauri::command]
fn get_platform() -> &'static str {
    std::env::consts::OS
}

#[tauri::command]
async fn make_http_request(
    state: State<'_, AppState>,
    options: HttpRequestOptions,
) -> Result<HttpResponse, ErrorPayload> {
    state.proxy.send(options).await.map_err(ErrorPayload::from)
}

#[tauri::command]
async fn search_videos(
    state: State<'_, AppState>,
    query: String,
    source_id: String,
    custom_api_url: Option<String>,
) -> Result<String, ErrorPayload> {
    let source = if source_id == "custom" {
        let url = custom_api_url.ok_or_else(|| ErrorPayload {
            error: "Custom source selected but no API URL provided".into(),
            details: None,
        })?;
        SourceConfig {
            id: "custom".into(),
            name: "Custom".into(),
            api_url: url,
            detail_url: None,
            api_type: SourceApiType::Json,
            enabled: true,
            group: None,
            search_path: None,
            detail_path: None,
            headers: HashMap::new(),
            timeout_secs: Some(20),
        }
    } else {
        let guard = state.registry.read().map_err(|e| ErrorPayload {
            error: format!("Failed to read source registry: {e}"),
            details: None,
        })?;
        guard.get(&source_id).cloned().ok_or_else(|| ErrorPayload {
            error: format!(
                "Source '{source_id}' not configured. Please import or add a source first."
            ),
            details: None,
        })?
    };

    provider::search_single(&state.proxy, &source, &query)
        .await
        .map_err(ErrorPayload::from)
}

#[tauri::command]
async fn aggregate_search(
    state: State<'_, AppState>,
    query: String,
) -> Result<Vec<SearchResult>, ErrorPayload> {
    let sources = {
        let guard = state.registry.read().map_err(|e| ErrorPayload {
            error: format!("Failed to read source registry: {e}"),
            details: None,
        })?;
        guard.enabled_sources()
    };
    Ok(provider::aggregate_search(&state.proxy, sources, query).await)
}

#[tauri::command]
fn list_sources(state: State<'_, AppState>) -> Result<Vec<SourceConfig>, ErrorPayload> {
    let guard = state.registry.read().map_err(|e| ErrorPayload {
        error: format!("Failed to read source registry: {e}"),
        details: None,
    })?;
    Ok(guard.list().to_vec())
}

#[tauri::command]
fn save_sources(
    state: State<'_, AppState>,
    sources: Vec<SourceConfig>,
) -> Result<usize, ErrorPayload> {
    let mut guard = state.registry.write().map_err(|e| ErrorPayload {
        error: format!("Failed to write source registry: {e}"),
        details: None,
    })?;
    guard.replace_all(sources).map_err(ErrorPayload::from)?;
    state
        .store
        .save_sources(guard.list())
        .map_err(ErrorPayload::from)?;
    Ok(guard.list().len())
}

#[tauri::command]
fn import_sources_json(
    state: State<'_, AppState>,
    raw_json: String,
) -> Result<usize, ErrorPayload> {
    let mut guard = state.registry.write().map_err(|e| ErrorPayload {
        error: format!("Failed to write source registry: {e}"),
        details: None,
    })?;
    let count = guard.import_json(&raw_json).map_err(ErrorPayload::from)?;
    state
        .store
        .save_sources(guard.list())
        .map_err(ErrorPayload::from)?;
    Ok(count)
}

#[tauri::command]
fn export_sources_json(state: State<'_, AppState>) -> Result<String, ErrorPayload> {
    let guard = state.registry.read().map_err(|e| ErrorPayload {
        error: format!("Failed to read source registry: {e}"),
        details: None,
    })?;
    guard.export_json().map_err(ErrorPayload::from)
}

#[tauri::command]
async fn fetch_subscription(
    state: State<'_, AppState>,
    url: String,
) -> Result<usize, ErrorPayload> {
    let bundle = provider::fetch_subscription(&state.proxy, &url)
        .await
        .map_err(ErrorPayload::from)?;
    let mut guard = state.registry.write().map_err(|e| ErrorPayload {
        error: format!("Failed to write source registry: {e}"),
        details: None,
    })?;
    let mut count = 0;
    for src in bundle.sources {
        guard.upsert(src).map_err(ErrorPayload::from)?;
        count += 1;
    }
    state
        .store
        .save_sources(guard.list())
        .map_err(ErrorPayload::from)?;
    Ok(count)
}

#[tauri::command]
async fn probe_sources(state: State<'_, AppState>) -> Result<Vec<SourceProbeResult>, ErrorPayload> {
    let sources = {
        let guard = state.registry.read().map_err(|e| ErrorPayload {
            error: format!("Failed to read source registry: {e}"),
            details: None,
        })?;
        guard.list().to_vec()
    };
    Ok(provider::probe_sources(&state.proxy, sources).await)
}

#[tauri::command]
async fn get_video_detail(
    state: State<'_, AppState>,
    source_id: String,
    vod_id: String,
    custom_api_url: Option<String>,
) -> Result<String, ErrorPayload> {
    let source = if source_id == "custom" {
        let url = custom_api_url.ok_or_else(|| ErrorPayload {
            error: "Custom source selected but no API URL provided".into(),
            details: None,
        })?;
        SourceConfig {
            id: "custom".into(),
            name: "Custom".into(),
            api_url: url,
            detail_url: None,
            api_type: SourceApiType::Json,
            enabled: true,
            group: None,
            search_path: None,
            detail_path: None,
            headers: HashMap::new(),
            timeout_secs: Some(20),
        }
    } else {
        let guard = state.registry.read().map_err(|e| ErrorPayload {
            error: format!("Failed to read source registry: {e}"),
            details: None,
        })?;
        guard.get(&source_id).cloned().ok_or_else(|| ErrorPayload {
            error: format!("Source '{source_id}' not configured."),
            details: None,
        })?
    };

    provider::fetch_detail(&state.proxy, &source, &vod_id)
        .await
        .map_err(ErrorPayload::from)
}

#[tauri::command]
async fn proxy_image(
    state: State<'_, AppState>,
    url: String,
    referer: Option<String>,
) -> Result<ImageProxyResult, ErrorPayload> {
    state
        .proxy
        .fetch_image_data_url(&url, referer.as_deref())
        .await
        .map_err(ErrorPayload::from)
}

#[tauri::command]
fn list_history(state: State<'_, AppState>) -> Result<Vec<WatchHistoryItem>, ErrorPayload> {
    state.store.load_history().map_err(ErrorPayload::from)
}

#[tauri::command]
fn upsert_history(
    state: State<'_, AppState>,
    item: WatchHistoryItem,
) -> Result<Vec<WatchHistoryItem>, ErrorPayload> {
    state.store.upsert_history(item).map_err(ErrorPayload::from)
}

#[tauri::command]
fn remove_history(
    state: State<'_, AppState>,
    source_id: String,
    vod_id: String,
) -> Result<Vec<WatchHistoryItem>, ErrorPayload> {
    state
        .store
        .remove_history(&source_id, &vod_id)
        .map_err(ErrorPayload::from)
}

#[tauri::command]
fn clear_history(state: State<'_, AppState>) -> Result<(), ErrorPayload> {
    state.store.clear_history().map_err(ErrorPayload::from)
}

#[tauri::command]
fn list_favorites(state: State<'_, AppState>) -> Result<Vec<FavoriteItem>, ErrorPayload> {
    state.store.load_favorites().map_err(ErrorPayload::from)
}

#[tauri::command]
fn toggle_favorite(
    state: State<'_, AppState>,
    item: FavoriteItem,
) -> Result<(bool, Vec<FavoriteItem>), ErrorPayload> {
    state
        .store
        .toggle_favorite(item)
        .map_err(ErrorPayload::from)
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(
            tauri_plugin_log::Builder::default()
                .level(log::LevelFilter::Info)
                .build(),
        )
        .setup(|app| {
            let data_dir = app
                .path()
                .app_data_dir()
                .expect("failed to resolve app data dir");
            let store = AppDataStore::new(data_dir).expect("failed to initialize data store");
            let initial_sources = store.load_sources().unwrap_or_default();
            let proxy = ProxyClient::new().expect("failed to initialize HTTP proxy client");

            app.manage(AppState {
                proxy,
                registry: RwLock::new(SourceRegistry::from_sources(initial_sources)),
                store,
            });
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            get_platform,
            make_http_request,
            search_videos,
            aggregate_search,
            list_sources,
            save_sources,
            import_sources_json,
            export_sources_json,
            fetch_subscription,
            probe_sources,
            get_video_detail,
            proxy_image,
            list_history,
            upsert_history,
            remove_history,
            clear_history,
            list_favorites,
            toggle_favorite,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
