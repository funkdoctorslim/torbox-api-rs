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
    // Add other states as encountered
    #[serde(untagged)]
    Other(String),
}

/// A web download returned by the API.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WebDownload {
    pub id: u64,
    pub hash: String,
    pub name: String,
    pub size: u64,
    pub download_state: WebDownloadState,
    pub download_speed: u64,
    pub progress: f64,
    pub created_at: Option<String>,
    pub updated_at: Option<String>,
    // Add more fields if necessary, like files, etc.
}

/// The response returned when a new web download is created/added.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CreateWebDlResponse {
    #[serde(alias = "id")]
    pub webdownload_id: u64,
    pub hash: String,
    pub auth_id: Option<String>,
}

