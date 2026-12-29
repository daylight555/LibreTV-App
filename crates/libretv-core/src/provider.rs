use std::collections::HashMap;
use std::time::Instant;

use serde::{Deserialize, Serialize};
use tokio::task::JoinSet;

use crate::error::CoreError;
use crate::proxy::{HttpRequestOptions, ProxyClient};
use crate::source::{SourceBundle, SourceConfig};

pub const DEFAULT_SEARCH_PATH: &str = "/api.php/provide/vod/?ac=videolist&wd=";
pub const DEFAULT_DETAIL_PATH: &str = "/api.php/provide/vod/?ac=detail&ids=";

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SearchResult {
    pub source_id: String,
    pub source_name: String,
    pub ok: bool,
    pub raw_body: Option<String>,
    pub error: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SourceProbeResult {
    pub source_id: String,
    pub source_name: String,
    pub ok: bool,
    pub latency_ms: u64,
    pub status: Option<u16>,
    pub error: Option<String>,
}

pub fn build_search_url(source: &SourceConfig, query: &str) -> String {
    let base = source.api_url.trim_end_matches('/');
    let encoded_query = urlencoding::encode(query);
    if let Some(custom_path) = source.search_path.as_deref() {
        return format!("{base}{custom_path}{encoded_query}");
    }
    if base.contains("/provide/vod") {
        let sep = if base.contains('?') { '&' } else { '?' };
        format!("{base}{sep}ac=videolist&wd={encoded_query}")
    } else {
        format!("{base}{DEFAULT_SEARCH_PATH}{encoded_query}")
    }
}

pub fn build_detail_url(source: &SourceConfig, vod_id: &str) -> String {
    let base = source
        .detail_url
        .as_deref()
        .unwrap_or(&source.api_url)
        .trim_end_matches('/');
    let encoded_id = urlencoding::encode(vod_id);
    if let Some(custom_path) = source.detail_path.as_deref() {
        return format!("{base}{custom_path}{encoded_id}");
    }
    if base.contains("/provide/vod") {
        let sep = if base.contains('?') { '&' } else { '?' };
        format!("{base}{sep}ac=detail&ids={encoded_id}")
    } else {
        format!("{base}{DEFAULT_DETAIL_PATH}{encoded_id}")
    }
}

pub async fn search_single(
    proxy: &ProxyClient,
    source: &SourceConfig,
    query: &str,
) -> Result<String, CoreError> {
    let url = build_search_url(source, query);

    let mut headers = HashMap::new();
    headers.insert(
        "User-Agent".into(),
        "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/131.0.0.0 Safari/537.36".into(),
    );
    headers.insert("Accept".into(), "application/json".into());
    for (k, v) in &source.headers {
        headers.insert(k.clone(), v.clone());
    }

    let resp = proxy
        .send(HttpRequestOptions {
            url,
            method: Some("GET".into()),
            headers: Some(headers),
            body: None,
            timeout_secs: source.timeout_secs.or(Some(20)),
            response_as_text: Some(true),
        })
        .await?;

    if (200..300).contains(&resp.status) {
        Ok(resp.body)
    } else {
        Err(CoreError::HttpStatus {
            status: resp.status,
            body: resp.body,
        })
    }
}

pub async fn fetch_detail(
    proxy: &ProxyClient,
    source: &SourceConfig,
    vod_id: &str,
) -> Result<String, CoreError> {
    let url = build_detail_url(source, vod_id);

    let mut headers = HashMap::new();
    headers.insert(
        "User-Agent".into(),
        "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/131.0.0.0 Safari/537.36".into(),
    );
    headers.insert("Accept".into(), "application/json".into());
    for (k, v) in &source.headers {
        headers.insert(k.clone(), v.clone());
    }

    let resp = proxy
        .send(HttpRequestOptions {
            url,
            method: Some("GET".into()),
            headers: Some(headers),
            body: None,
            timeout_secs: source.timeout_secs.or(Some(20)),
            response_as_text: Some(true),
        })
        .await?;

    if (200..300).contains(&resp.status) {
        Ok(resp.body)
    } else {
        Err(CoreError::HttpStatus {
            status: resp.status,
            body: resp.body,
        })
    }
}

pub async fn probe_single(proxy: &ProxyClient, source: &SourceConfig) -> SourceProbeResult {
    let url = build_search_url(source, "test");
    let start = Instant::now();
    let timeout = source.timeout_secs.unwrap_or(8).min(10);

    match proxy
        .send(HttpRequestOptions {
            url,
            method: Some("GET".into()),
            headers: if source.headers.is_empty() {
                None
            } else {
                Some(source.headers.clone())
            },
            body: None,
            timeout_secs: Some(timeout),
            response_as_text: Some(true),
        })
        .await
    {
        Ok(resp) => {
            let latency_ms = start.elapsed().as_millis() as u64;
            let ok = (200..300).contains(&resp.status);
            SourceProbeResult {
                source_id: source.id.clone(),
                source_name: source.name.clone(),
                ok,
                latency_ms,
                status: Some(resp.status),
                error: if ok {
                    None
                } else {
                    Some(format!("HTTP {}", resp.status))
                },
            }
        }
        Err(e) => SourceProbeResult {
            source_id: source.id.clone(),
            source_name: source.name.clone(),
            ok: false,
            latency_ms: start.elapsed().as_millis() as u64,
            status: None,
            error: Some(e.to_string()),
        },
    }
}

pub async fn probe_sources(
    proxy: &ProxyClient,
    sources: Vec<SourceConfig>,
) -> Vec<SourceProbeResult> {
    let mut set = JoinSet::new();
    for source in sources {
        let proxy = proxy.clone();
        set.spawn(async move { probe_single(&proxy, &source).await });
    }

    let mut results = Vec::new();
    while let Some(joined) = set.join_next().await {
        if let Ok(item) = joined {
            results.push(item);
        }
    }
    results.sort_by(|a, b| {
        b.ok.cmp(&a.ok)
            .then_with(|| a.latency_ms.cmp(&b.latency_ms))
    });
    results
}

pub async fn aggregate_search(
    proxy: &ProxyClient,
    sources: Vec<SourceConfig>,
    query: String,
) -> Vec<SearchResult> {
    let mut set = JoinSet::new();

    for source in sources {
        let proxy = proxy.clone();
        let q = query.clone();
        set.spawn(async move {
            match search_single(&proxy, &source, &q).await {
                Ok(body) => SearchResult {
                    source_id: source.id,
                    source_name: source.name,
                    ok: true,
                    raw_body: Some(body),
                    error: None,
                },
                Err(e) => SearchResult {
                    source_id: source.id,
                    source_name: source.name,
                    ok: false,
                    raw_body: None,
                    error: Some(e.to_string()),
                },
            }
        });
    }

    let mut results = Vec::new();
    while let Some(joined) = set.join_next().await {
        if let Ok(item) = joined {
            results.push(item);
        }
    }
    results
}

pub async fn fetch_subscription(
    proxy: &ProxyClient,
    subscription_url: &str,
) -> Result<SourceBundle, CoreError> {
    let resp = proxy
        .send(HttpRequestOptions {
            url: subscription_url.to_string(),
            method: Some("GET".into()),
            headers: None,
            body: None,
            timeout_secs: Some(15),
            response_as_text: Some(true),
        })
        .await?;

    if !(200..300).contains(&resp.status) {
        return Err(CoreError::HttpStatus {
            status: resp.status,
            body: resp.body,
        });
    }

    if let Ok(bundle) = serde_json::from_str::<SourceBundle>(&resp.body) {
        Ok(bundle)
    } else {
        let sources: Vec<SourceConfig> = serde_json::from_str(&resp.body)?;
        Ok(SourceBundle {
            schema_version: crate::source::SOURCE_SCHEMA_VERSION,
            name: None,
            sources,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::source::SourceApiType;

    #[test]
    fn builds_encoded_search_url() {
        let src = SourceConfig {
            id: "test".into(),
            name: "Test".into(),
            api_url: "https://cms.example.com/".into(),
            detail_url: None,
            api_type: SourceApiType::Json,
            enabled: true,
            group: None,
            search_path: None,
            detail_path: None,
            headers: HashMap::new(),
            timeout_secs: None,
        };
        let url = build_search_url(&src, "三体 2023");
        assert_eq!(
            url,
            "https://cms.example.com/api.php/provide/vod/?ac=videolist&wd=%E4%B8%89%E4%BD%93%202023"
        );
    }

    #[test]
    fn builds_search_url_without_duplicating_provide_vod_path() {
        let src = SourceConfig {
            id: "js".into(),
            name: "JS".into(),
            api_url: "https://jszyapi.com/api.php/provide/vod".into(),
            detail_url: None,
            api_type: SourceApiType::Json,
            enabled: true,
            group: None,
            search_path: None,
            detail_path: None,
            headers: HashMap::new(),
            timeout_secs: None,
        };
        assert_eq!(
            build_search_url(&src, "test"),
            "https://jszyapi.com/api.php/provide/vod?ac=videolist&wd=test"
        );
        assert_eq!(
            build_detail_url(&src, "42"),
            "https://jszyapi.com/api.php/provide/vod?ac=detail&ids=42"
        );
    }
}
