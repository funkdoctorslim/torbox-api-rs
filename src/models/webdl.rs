use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::fmt;
use std::str::FromStr;

use crate::models::filters::DownloadFilters;
use crate::models::id::{FileId, QueuedId, WebDownloadId};
use crate::models::serde_helpers::{
    flex_f64, flex_i64, flex_opt_f64, flex_opt_i64, flex_opt_u64, null_to_default,
};
use crate::models::torrents::TorrentFile;
pub use crate::models::torrents::{RequestDownloadBatchOptions, RequestDownloadLink};

/// The state of a web download.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub enum WebDownloadState {
    #[serde(rename = "waiting")]
    Waiting,
    #[serde(rename = "downloading")]
    Downloading,
    #[serde(rename = "downloaded")]
    Downloaded,
    #[serde(rename = "completed")]
    Completed,
    #[serde(rename = "paused")]
    Paused,
    #[serde(rename = "error")]
    Error,
    #[serde(untagged)]
    Other(String),
}

impl Default for WebDownloadState {
    fn default() -> Self {
        WebDownloadState::Other("unknown".to_string())
    }
}

impl fmt::Display for WebDownloadState {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            WebDownloadState::Waiting => write!(f, "waiting"),
            WebDownloadState::Downloading => write!(f, "downloading"),
            WebDownloadState::Downloaded => write!(f, "downloaded"),
            WebDownloadState::Completed => write!(f, "completed"),
            WebDownloadState::Paused => write!(f, "paused"),
            WebDownloadState::Error => write!(f, "error"),
            WebDownloadState::Other(s) => write!(f, "{s}"),
        }
    }
}

impl FromStr for WebDownloadState {
    type Err = std::convert::Infallible;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Ok(match s {
            "waiting" => WebDownloadState::Waiting,
            "downloading" => WebDownloadState::Downloading,
            "downloaded" => WebDownloadState::Downloaded,
            "completed" => WebDownloadState::Completed,
            "paused" => WebDownloadState::Paused,
            "error" => WebDownloadState::Error,
            other => WebDownloadState::Other(other.to_string()),
        })
    }
}

/// A web download item in a TorBox account (`GET /v1/api/webdl/mylist`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct WebDownload {
    pub id: WebDownloadId,
    pub auth_id: Option<String>,
    pub hash: Option<String>,
    #[serde(default, deserialize_with = "null_to_default")]
    pub name: String,
    #[serde(default, deserialize_with = "flex_i64")]
    pub size: i64,
    #[serde(default, deserialize_with = "null_to_default")]
    pub active: bool,
    #[serde(default)]
    pub download_state: WebDownloadState,
    #[serde(default, deserialize_with = "flex_i64")]
    pub download_speed: i64,
    #[serde(default, deserialize_with = "flex_f64")]
    pub progress: f64,
    #[serde(default, deserialize_with = "flex_i64")]
    pub eta: i64,
    pub created_at: Option<String>,
    pub updated_at: Option<String>,
    pub expires_at: Option<String>,
    #[serde(default, deserialize_with = "null_to_default")]
    pub download_present: bool,
    #[serde(default, deserialize_with = "null_to_default")]
    pub files: Vec<TorrentFile>,
    #[serde(default, deserialize_with = "null_to_default")]
    pub download_finished: bool,
    #[serde(default, deserialize_with = "null_to_default")]
    pub cached: bool,
    #[serde(default)]
    pub tags: Option<Vec<String>>,
    #[serde(default)]
    pub alternative_hashes: Option<Vec<String>>,
    #[serde(default, deserialize_with = "null_to_default")]
    pub airlocked: bool,
    pub original_url: Option<String>,
    pub error: Option<String>,
    pub download_id: Option<i64>,
    pub server: Option<f64>,
    pub cached_at: Option<String>,
    #[serde(flatten)]
    pub extra: BTreeMap<String, serde_json::Value>,
}

/// The response returned when a web download is created.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CreateWebDownloadResponse {
    #[serde(alias = "id")]
    pub webdownload_id: Option<WebDownloadId>,
    pub queued_id: Option<QueuedId>,
    pub hash: Option<String>,
    pub name: Option<String>,
    pub auth_id: Option<String>,
    #[serde(default)]
    pub link_list: Vec<String>,
    #[serde(flatten)]
    pub extra: BTreeMap<String, serde_json::Value>,
}

/// Request parameters for creating a web download.
#[derive(Clone)]
pub struct CreateWebDownloadRequest {
    pub link: String,
    pub name: Option<String>,
    pub password: Option<String>,
    pub as_queued: Option<bool>,
    pub add_only_if_cached: Option<bool>,
}

impl fmt::Debug for CreateWebDownloadRequest {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("CreateWebDownloadRequest")
            .field("link", &"[REDACTED]")
            .field("name", &self.name)
            .field("password", &self.password.as_ref().map(|_| "[REDACTED]"))
            .field("as_queued", &self.as_queued)
            .field("add_only_if_cached", &self.add_only_if_cached)
            .finish()
    }
}

impl CreateWebDownloadRequest {
    /// Create a new web download request for a link.
    pub fn new(link: impl Into<String>) -> Self {
        Self {
            link: link.into(),
            name: None,
            password: None,
            as_queued: None,
            add_only_if_cached: None,
        }
    }

    /// Set an optional custom filename.
    pub fn name(mut self, name: impl Into<String>) -> Self {
        self.name = Some(name.into());
        self
    }

    /// Provide a password if the link requires authentication/decompression password.
    pub fn password(mut self, password: impl Into<String>) -> Self {
        self.password = Some(password.into());
        self
    }

    /// Queue this web download.
    pub fn as_queued(mut self, as_queued: bool) -> Self {
        self.as_queued = Some(as_queued);
        self
    }

    /// Only add if the file is already cached.
    pub fn add_only_if_cached(mut self, add_only: bool) -> Self {
        self.add_only_if_cached = Some(add_only);
        self
    }
}

/// Control action for web downloads.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum WebDownloadAction {
    Delete,
}

/// Target of a control operation (single download or all).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WebDownloadControlTarget {
    Id(WebDownloadId),
    All,
}

/// Options for listing web downloads.
#[derive(Debug, Clone, Default)]
pub struct ListWebDownloadsOptions {
    pub bypass_cache: Option<bool>,
    pub offset: Option<u64>,
    pub limit: Option<u64>,
    pub filters: DownloadFilters,
}

impl ListWebDownloadsOptions {
    pub fn new() -> Self {
        Self::default()
    }

    /// Apply the shared download filters (tags, state, progress, speed, ETA, size, files).
    pub fn filters(mut self, filters: DownloadFilters) -> Self {
        self.filters = filters;
        self
    }

    pub fn bypass_cache(mut self, bypass: bool) -> Self {
        self.bypass_cache = Some(bypass);
        self
    }

    pub fn offset(mut self, offset: u64) -> Self {
        self.offset = Some(offset);
        self
    }

    pub fn limit(mut self, limit: u64) -> Self {
        self.limit = Some(limit);
        self
    }
}

/// Options for requesting a web download link.
#[derive(Debug, Clone, Default)]
pub struct RequestWebDownloadOptions<'a> {
    pub file_id: Option<FileId>,
    pub zip_link: Option<bool>,
    pub user_ip: Option<&'a str>,
    pub redirect: Option<bool>,
    pub append_name: Option<bool>,
}

impl<'a> RequestWebDownloadOptions<'a> {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn file_id(mut self, file_id: impl Into<FileId>) -> Self {
        self.file_id = Some(file_id.into());
        self
    }

    pub fn zip_link(mut self, zip_link: bool) -> Self {
        self.zip_link = Some(zip_link);
        self
    }

    pub fn user_ip(mut self, user_ip: &'a str) -> Self {
        self.user_ip = Some(user_ip);
        self
    }

    pub fn redirect(mut self, redirect: bool) -> Self {
        self.redirect = Some(redirect);
        self
    }

    pub fn append_name(mut self, append_name: bool) -> Self {
        self.append_name = Some(append_name);
        self
    }
}

/// Request to edit an existing cached web download.
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct EditWebDownloadRequest {
    pub webdl_id: WebDownloadId,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tags: Option<Vec<String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub alternative_hashes: Option<Vec<String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub airlocked: Option<bool>,
}

impl EditWebDownloadRequest {
    pub fn new(webdl_id: impl Into<WebDownloadId>) -> Self {
        Self {
            webdl_id: webdl_id.into(),
            name: None,
            tags: None,
            alternative_hashes: None,
            airlocked: None,
        }
    }

    pub fn name(mut self, name: impl Into<String>) -> Self {
        self.name = Some(name.into());
        self
    }

    pub fn tags(mut self, tags: Vec<String>) -> Self {
        self.tags = Some(tags);
        self
    }

    pub fn alternative_hashes(mut self, hashes: Vec<String>) -> Self {
        self.alternative_hashes = Some(hashes);
        self
    }

    pub fn airlocked(mut self, airlocked: bool) -> Self {
        self.airlocked = Some(airlocked);
        self
    }
}

/// Information about a supported debrid hoster (`GET /v1/api/webdl/hosters`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct HosterInfo {
    #[serde(default, deserialize_with = "flex_opt_u64")]
    pub id: Option<u64>,
    pub name: Option<String>,
    pub domains: Option<Vec<String>>,
    pub url: Option<String>,
    pub icon: Option<String>,
    #[serde(default)]
    pub status: Option<bool>,
    #[serde(rename = "type")]
    pub item_type: Option<String>,
    /// Free-form hint shown to users (supported link forms, limitations, ...).
    pub note: Option<String>,
    /// Whether the hoster serves adult content.
    #[serde(default)]
    pub nsfw: Option<bool>,
    #[serde(default, deserialize_with = "flex_opt_i64")]
    pub daily_link_limit: Option<i64>,
    #[serde(default, deserialize_with = "flex_opt_f64")]
    pub daily_link_used: Option<f64>,
    #[serde(default, deserialize_with = "flex_opt_i64")]
    pub daily_bandwidth_limit: Option<i64>,
    #[serde(default, deserialize_with = "flex_opt_i64")]
    pub daily_bandwidth_used: Option<i64>,
    /// Maximum size of a single link in bytes, or zero/null when unlimited.
    #[serde(default, deserialize_with = "flex_opt_i64")]
    pub per_link_size_limit: Option<i64>,
    /// Regex that developers can use to match links for this hoster.
    pub regex: Option<String>,
    #[serde(flatten)]
    pub extra: BTreeMap<String, serde_json::Value>,
}
