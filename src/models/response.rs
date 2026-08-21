use serde::{Deserialize, Serialize};

/// The standard TorBox API response envelope.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ApiResponse<T> {
    /// Whether the API request was considered successful.
    pub success: bool,
    /// An optional error code if the request failed (e.g. `"BAD_TOKEN"`).
    pub error: Option<String>,
    /// Human-readable detail or status message.
    pub detail: Option<String>,
    /// The response payload, if present.
    pub data: Option<T>,
}

impl<T> ApiResponse<T> {
    /// Returns the detail or error as a unified string, if available.
    pub fn error_message(&self) -> String {
        match (&self.error, &self.detail) {
            (Some(err), Some(detail)) => format!("{err}: {detail}"),
            (Some(err), None) => err.clone(),
            (None, Some(detail)) => detail.clone(),
            (None, None) => "Unknown TorBox API error".to_string(),
        }
    }
}
