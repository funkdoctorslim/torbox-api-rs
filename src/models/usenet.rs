use serde::{Deserialize, Serialize};

/// The state of a Usenet download.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum UsenetDownloadState {
    Waiting,
    Downloading,
    Downloaded,
    Completed,
    Paused,
    Error,
    Checking,
    Stalled,
    #[serde(untagged)]
    Other(String),
}

/// A Usenet download item returned by the API.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UsenetDownload {
    pub id: u64,
    #[serde(default)]
    pub auth_id: Option<String>,
    #[serde(default)]
    pub hash: Option<String>,
    #[serde(default)]
    pub name: String,
    #[serde(default)]
    pub size: i64,
    #[serde(default)]
    pub download_state: Option<UsenetDownloadState>,
    #[serde(default)]
    pub download_speed: i64,
    #[serde(default)]
    pub progress: f64,
    #[serde(default)]
    pub created_at: Option<String>,
    #[serde(default)]
    pub updated_at: Option<String>,
    #[serde(default)]
    pub eta: Option<i64>,
    #[serde(default)]
    pub cached: Option<bool>,
    #[serde(default)]
    pub alternative_hashes: Option<Vec<String>>,
    #[serde(default)]
    pub tags: Option<Vec<String>>,
}

/// The response returned when creating a Usenet download.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CreateUsenetResponse {
    #[serde(alias = "id")]
    pub usenet_id: u64,
    pub hash: Option<String>,
    pub auth_id: Option<String>,
}

/// Usenet Provider / News Server Connection Information.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UsenetConnectionInfo {
    pub host: String,
    pub port: u16,
    pub ssl: bool,
    pub connections: u32,
}

/// Usenet Provider / News Server Account Details.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UsenetAccountInfo {
    pub host: String,
    pub port: u16,
    pub ssl: bool,
    pub connections: u32,
    pub username: String,
    #[serde(default)]
    pub created_at: Option<String>,
    #[serde(default)]
    pub updated_at: Option<String>,
}

/// Usenet Provider / Reset Password Response.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UsenetResetPasswordResponse {
    pub host: String,
    pub port: u16,
    pub ssl: bool,
    pub connections: u32,
    pub username: String,
    pub password: String,
}
