pub mod error;
pub mod provider;
pub mod proxy;
pub mod source;
pub mod storage;

pub use error::{CoreError, ErrorPayload};
pub use provider::{SearchResult, SourceProbeResult};
pub use proxy::{strip_m3u8_ads, HttpRequestOptions, HttpResponse, ImageProxyResult, ProxyClient};
pub use source::{
    SourceApiType, SourceBundle, SourceConfig, SourceRegistry, SOURCE_SCHEMA_VERSION,
};
pub use storage::{AppDataStore, FavoriteItem, WatchHistoryItem};
