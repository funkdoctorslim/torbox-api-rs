use serde::{Deserialize, Serialize};

/// The state of a web download.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum WebDownloadState {
    Waiting,
    Downloading,
    Downloaded,
    Completed,
    Paused,
    Error,
    #[serde(untagged)]
    Other(String),
}

impl Default for WebDownloadState {
    fn default() -> Self {
        WebDownloadState::Other("unknown".to_string())
    }
}

/// A web download returned by the API.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WebDownload {
    pub id: u64,
    #[serde(default)]
    pub hash: Option<String>,
    #[serde(default)]
    pub name: String,
    #[serde(default)]
    pub size: i64,
    #[serde(default)]
    pub download_state: WebDownloadState,
    #[serde(default)]
    pub download_speed: i64,
    #[serde(default)]
    pub progress: f64,
    pub created_at: Option<String>,
    pub updated_at: Option<String>,
}

/// The response returned when a new web download is created/added.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CreateWebDlResponse {
    #[serde(alias = "id")]
    pub webdownload_id: u64,
    pub hash: Option<String>,
    pub auth_id: Option<String>,
}
