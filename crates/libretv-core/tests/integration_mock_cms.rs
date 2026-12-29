use libretv_core::{provider, ProxyClient, SourceRegistry};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpListener;

async fn spawn_mock_cms_server() -> String {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    let base_url = format!("http://{addr}");
    let base_clone = base_url.clone();

    tokio::spawn(async move {
        loop {
            let Ok((mut socket, _)) = listener.accept().await else {
                break;
            };
            let base = base_clone.clone();
            tokio::spawn(async move {
                let mut buf = [0u8; 4096];
                let n = socket.read(&mut buf).await.unwrap_or(0);
                let req = String::from_utf8_lossy(&buf[..n]);
                let first_line = req.lines().next().unwrap_or("");
                let path = first_line.split_whitespace().nth(1).unwrap_or("/");

                let (status, content_type, body): (&str, &str, Vec<u8>) = if path
                    == "/subscription.json"
                {
                    let json = format!(
                        r#"{{"schema_version":1,"name":"Mock Sub","sources":[{{"id":"mock1","name":"Mock CMS","api_url":"{base}"}}]}}"#
                    );
                    ("200 OK", "application/json", json.into_bytes())
                } else if path.starts_with("/api.php/provide/vod/?ac=videolist") {
                    let json = r#"{"code":1,"list":[{"vod_id":42,"vod_name":"Rust Adventure"}]}"#;
                    ("200 OK", "application/json", json.as_bytes().to_vec())
                } else if path.starts_with("/api.php/provide/vod/?ac=detail") {
                    let json = r#"{"code":1,"list":[{"vod_id":42,"vod_name":"Rust Adventure","vod_play_url":"第1集$https://example.com/1.m3u8"}]}"#;
                    ("200 OK", "application/json", json.as_bytes().to_vec())
                } else if path == "/poster.png" {
                    let png_bytes: Vec<u8> = vec![0x89, 0x50, 0x4E, 0x47, 0x0D, 0x0A, 0x1A, 0x0A];
                    ("200 OK", "image/png", png_bytes)
                } else {
                    ("404 Not Found", "text/plain", b"not found".to_vec())
                };

                let header = format!(
                    "HTTP/1.1 {status}\r\nContent-Type: {content_type}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
                    body.len()
                );
                let _ = socket.write_all(header.as_bytes()).await;
                let _ = socket.write_all(&body).await;
            });
        }
    });

    base_url
}

#[tokio::test]
async fn end_to_end_empty_shell_flow() {
    let base = spawn_mock_cms_server().await;
    let proxy = ProxyClient::new().unwrap();

    // 1. Fetch remote subscription
    let bundle = provider::fetch_subscription(&proxy, &format!("{base}/subscription.json"))
        .await
        .expect("subscription fetch should succeed");
    assert_eq!(bundle.sources.len(), 1);

    // 2. Load into empty-shell SourceRegistry
    let mut registry = SourceRegistry::new();
    for src in bundle.sources {
        registry.upsert(src).unwrap();
    }
    let enabled = registry.enabled_sources();
    assert_eq!(enabled.len(), 1);

    // 3. Probe latency
    let probes = provider::probe_sources(&proxy, enabled.clone()).await;
    assert_eq!(probes.len(), 1);
    assert!(probes[0].ok);
    assert_eq!(probes[0].status, Some(200));

    // 4. Concurrent aggregate search
    let search_results = provider::aggregate_search(&proxy, enabled.clone(), "Rust".into()).await;
    assert_eq!(search_results.len(), 1);
    assert!(search_results[0].ok);
    assert!(search_results[0]
        .raw_body
        .as_deref()
        .unwrap()
        .contains("Rust Adventure"));

    // 5. Fetch video detail
    let detail = provider::fetch_detail(&proxy, &enabled[0], "42")
        .await
        .expect("detail fetch should succeed");
    assert!(detail.contains("https://example.com/1.m3u8"));

    // 6. Proxy image as Base64 Data URL
    let img = proxy
        .fetch_image_data_url(
            &format!("{base}/poster.png"),
            Some("https://movie.douban.com/"),
        )
        .await
        .expect("image proxy should succeed");
    assert_eq!(img.content_type, "image/png");
    assert!(img.data_url.starts_with("data:image/png;base64,"));
    assert_eq!(img.bytes, 8);
}
