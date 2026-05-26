pub mod torrents;
pub mod webdl;
pub mod usenet;
pub mod general;
pub mod notifications;
pub mod user;
pub mod rss;
pub mod integrations;
pub mod queued;
pub mod stream;

use serde::{Deserialize, Serialize};

/// The standard API response wrapper for the TorBox API.
#[derive(Debug, Deserialize, Serialize, Clone)]
pub struct ApiResponse<T> {
    #[serde(default)]
    pub success: bool,
    pub error: Option<serde_json::Value>,
    pub detail: Option<serde_json::Value>,
    pub data: Option<T>,
}

impl<T> ApiResponse<T> {
    pub fn error_message(&self) -> String {
        self.error.as_ref()
            .map(|v| if v.is_string() { v.as_str().unwrap().to_string() } else { v.to_string() })
            .or_else(|| self.detail.as_ref().map(|v| if v.is_string() { v.as_str().unwrap().to_string() } else { v.to_string() }))
            .unwrap_or_else(|| "Unknown API Error".to_string())
    }
}
pub mod api_types;
