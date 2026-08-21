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
pub mod vendors;
pub mod api_types;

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
    /// Extracts a user-friendly error or detail message from the response.
    pub fn error_message(&self) -> String {
        self.error.as_ref()
            .map(|v| if let Some(s) = v.as_str() { s.to_string() } else { v.to_string() })
            .or_else(|| self.detail.as_ref().map(|v| if let Some(s) = v.as_str() { s.to_string() } else { v.to_string() }))
            .unwrap_or_else(|| "Unknown API Error".to_string())
    }
}
