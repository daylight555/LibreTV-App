use serde::{Deserialize, Serialize};
use thiserror::Error;

#[derive(Debug, Error)]
pub enum CoreError {
    #[error("HTTP client error: {0}")]
    HttpClient(String),
    #[error("Request timed out: {0}")]
    Timeout(String),
    #[error("HTTP status {status}: {body}")]
    HttpStatus { status: u16, body: String },
    #[error("Invalid configuration: {0}")]
    InvalidConfig(String),
    #[error("Source not found: {0}")]
    SourceNotFound(String),
    #[error("Serialization error: {0}")]
    Serialization(#[from] serde_json::Error),
    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ErrorPayload {
    pub error: String,
    pub details: Option<String>,
}

impl From<CoreError> for ErrorPayload {
    fn from(err: CoreError) -> Self {
        match err {
            CoreError::HttpStatus { status, body } => Self {
                error: format!("API request failed with status: {status}"),
                details: Some(body),
            },
            other => Self {
                error: other.to_string(),
                details: None,
            },
        }
    }
}
