use std::collections::HashMap;
use std::time::Duration;

use base64::Engine;
use reqwest::header::{HeaderMap, HeaderName, HeaderValue, CONTENT_TYPE, REFERER, USER_AGENT};
use serde::{Deserialize, Serialize};

use crate::error::CoreError;

const DEFAULT_USER_AGENT: &str = "LibreTV-App/2.0";
const DEFAULT_TIMEOUT_SECS: u64 = 20;
const MAX_IMAGE_BYTES: usize = 10 * 1024 * 1024; // 10 MiB

fn validate_http_url(url: &str) -> Result<(), CoreError> {
    let trimmed = url.trim();
    if trimmed.starts_with("http://") || trimmed.starts_with("https://") {
        Ok(())
    } else {
        Err(CoreError::InvalidConfig(format!(
            "unsupported URL scheme (only http/https allowed): {trimmed}"
        )))
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HttpRequestOptions {
    pub url: String,
    pub method: Option<String>,
    pub headers: Option<HashMap<String, String>>,
    pub body: Option<serde_json::Value>,
    pub timeout_secs: Option<u64>,
    pub response_as_text: Option<bool>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HttpResponse {
    pub status: u16,
    pub headers: HashMap<String, String>,
    pub body: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ImageProxyResult {
    pub data_url: String,
    pub content_type: String,
    pub bytes: usize,
}

#[derive(Clone)]
pub struct ProxyClient {
    client: reqwest::Client,
}

impl ProxyClient {
    pub fn new() -> Result<Self, CoreError> {
        let client = reqwest::Client::builder()
            .timeout(Duration::from_secs(DEFAULT_TIMEOUT_SECS))
            .build()
            .map_err(|e| CoreError::HttpClient(e.to_string()))?;
        Ok(Self { client })
    }

    pub async fn send(&self, options: HttpRequestOptions) -> Result<HttpResponse, CoreError> {
        validate_http_url(&options.url)?;
        let method_str = options.method.unwrap_or_else(|| "GET".into());
        let method = match method_str.to_uppercase().as_str() {
            "POST" => reqwest::Method::POST,
            "PUT" => reqwest::Method::PUT,
            "DELETE" => reqwest::Method::DELETE,
            "PATCH" => reqwest::Method::PATCH,
            "HEAD" => reqwest::Method::HEAD,
            _ => reqwest::Method::GET,
        };

        let mut req_headers = HeaderMap::new();
        req_headers.insert(USER_AGENT, HeaderValue::from_static(DEFAULT_USER_AGENT));

        if let Some(headers) = options.headers {
            for (key, value) in headers {
                if let (Ok(name), Ok(val)) = (
                    HeaderName::from_bytes(key.as_bytes()),
                    HeaderValue::from_str(&value),
                ) {
                    req_headers.insert(name, val);
                } else {
                    log::warn!("Skipping invalid header: {key}");
                }
            }
        }

        let mut builder = self
            .client
            .request(method.clone(), &options.url)
            .headers(req_headers.clone());

        if let Some(secs) = options.timeout_secs {
            builder = builder.timeout(Duration::from_secs(secs));
        }

        if let Some(body_value) = options.body {
            if matches!(
                method,
                reqwest::Method::POST | reqwest::Method::PUT | reqwest::Method::PATCH
            ) {
                let is_json = req_headers
                    .get(CONTENT_TYPE)
                    .and_then(|v| v.to_str().ok())
                    .is_some_and(|ct| ct.contains("application/json"));

                builder = if is_json {
                    builder.json(&body_value)
                } else if let Some(s) = body_value.as_str() {
                    builder.body(s.to_string())
                } else {
                    builder.body(body_value.to_string())
                };
            }
        }

        let response = builder.send().await.map_err(|e| {
            if e.is_timeout() {
                CoreError::Timeout(e.to_string())
            } else {
                CoreError::HttpClient(e.to_string())
            }
        })?;

        let status = response.status().as_u16();
        let mut resp_headers = HashMap::new();
        for (key, value) in response.headers() {
            if let Ok(val_str) = value.to_str() {
                resp_headers.insert(key.as_str().to_string(), val_str.to_string());
            }
        }

        let body = response
            .text()
            .await
            .map_err(|e| CoreError::HttpClient(format!("failed to read response body: {e}")))?;

        Ok(HttpResponse {
            status,
            headers: resp_headers,
            body,
        })
    }

    /// Fetches a remote image (bypassing hotlink/Referer restrictions such as Douban covers)
    /// and returns a Base64 Data URL ready for `<img src="...">`.
    pub async fn fetch_image_data_url(
        &self,
        url: &str,
        referer: Option<&str>,
    ) -> Result<ImageProxyResult, CoreError> {
        validate_http_url(url)?;
        let mut req_headers = HeaderMap::new();
        req_headers.insert(
            USER_AGENT,
            HeaderValue::from_static(
                "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/131.0.0.0 Safari/537.36",
            ),
        );

        let effective_referer = referer.or_else(|| {
            if url.contains("doubanio.com") || url.contains("douban.com") {
                Some("https://movie.douban.com/")
            } else {
                None
            }
        });
        if let Some(ref_val) = effective_referer {
            if let Ok(hv) = HeaderValue::from_str(ref_val) {
                req_headers.insert(REFERER, hv);
            }
        }

        let response = self
            .client
            .get(url)
            .headers(req_headers)
            .timeout(Duration::from_secs(15))
            .send()
            .await
            .map_err(|e| {
                if e.is_timeout() {
                    CoreError::Timeout(e.to_string())
                } else {
                    CoreError::HttpClient(e.to_string())
                }
            })?;

        let status = response.status().as_u16();
        if !(200..300).contains(&status) {
            return Err(CoreError::HttpStatus {
                status,
                body: format!("image fetch failed for {url}"),
            });
        }

        let header_ct = response
            .headers()
            .get(CONTENT_TYPE)
            .and_then(|v| v.to_str().ok())
            .map(|s| s.split(';').next().unwrap_or("").trim().to_string())
            .filter(|s| s.starts_with("image/"));

        let bytes = response
            .bytes()
            .await
            .map_err(|e| CoreError::HttpClient(format!("failed to read image bytes: {e}")))?;
        if bytes.len() > MAX_IMAGE_BYTES {
            return Err(CoreError::InvalidConfig(format!(
                "image exceeds max size limit ({} bytes > {} bytes)",
                bytes.len(),
                MAX_IMAGE_BYTES
            )));
        }

        let content_type = header_ct.unwrap_or_else(|| detect_image_mime(&bytes).to_string());
        let encoded = base64::engine::general_purpose::STANDARD.encode(&bytes);
        let data_url = format!("data:{content_type};base64,{encoded}");

        Ok(ImageProxyResult {
            data_url,
            content_type,
            bytes: bytes.len(),
        })
    }
}

fn detect_image_mime(bytes: &[u8]) -> &'static str {
    if bytes.starts_with(&[0x89, 0x50, 0x4E, 0x47]) {
        "image/png"
    } else if bytes.starts_with(&[0xFF, 0xD8, 0xFF]) {
        "image/jpeg"
    } else if bytes.starts_with(b"GIF8") {
        "image/gif"
    } else if bytes.len() >= 12 && &bytes[0..4] == b"RIFF" && &bytes[8..12] == b"WEBP" {
        "image/webp"
    } else {
        "image/jpeg"
    }
}

/// Removes `#EXT-X-DISCONTINUITY` ad-insertion markers while preserving standard HLS lines.
/// Phase 3 will extend this with heuristic duration/URI ad-block detection.
pub fn strip_m3u8_ads(playlist: &str) -> String {
    let mut out = Vec::new();
    for line in playlist.lines() {
        let trimmed = line.trim();
        if trimmed == "#EXT-X-DISCONTINUITY" {
            continue;
        }
        out.push(line);
    }
    out.join("\n")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn strip_discontinuity_marker() {
        let input = "#EXTM3U\n#EXTINF:6.0,\nseg1.ts\n#EXT-X-DISCONTINUITY\n#EXTINF:6.0,\nseg2.ts";
        let output = strip_m3u8_ads(input);
        assert!(!output.contains("#EXT-X-DISCONTINUITY"));
        assert!(output.contains("seg1.ts"));
        assert!(output.contains("seg2.ts"));
    }

    #[test]
    fn rejects_non_http_scheme() {
        assert!(validate_http_url("https://example.com").is_ok());
        assert!(validate_http_url("http://127.0.0.1:8080/a").is_ok());
        assert!(validate_http_url("file:///etc/passwd").is_err());
        assert!(validate_http_url("javascript:alert(1)").is_err());
    }
}
