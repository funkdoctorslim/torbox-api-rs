use serde::{Deserialize, Serialize};

/// Represents a queued download item.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct QueuedDownload {
    pub id: u64,
    pub name: String,
    #[serde(rename = "type")]
    pub download_type: String,
    #[serde(default)]
    pub created_at: Option<String>,
}
