use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::fmt;
use std::str::FromStr;

use crate::models::filters::DownloadFilters;
use crate::models::id::{FileId, QueuedId, UsenetId};
use crate::models::serde_helpers::{flex_f64, flex_i64, null_to_default};
use crate::models::torrents::TorrentFile;
pub use crate::models::torrents::{RequestDownloadBatchOptions, RequestDownloadLink};

/// The state of a Usenet download.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub enum UsenetDownloadState {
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
    #[serde(rename = "checking")]
    Checking,
    #[serde(rename = "stalled (no seeds)")]
    Stalled,
    #[serde(untagged)]
    Other(String),
}

impl Default for UsenetDownloadState {
    fn default() -> Self {
        UsenetDownloadState::Other("unknown".to_string())
    }
}

impl fmt::Display for UsenetDownloadState {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            UsenetDownloadState::Waiting => write!(f, "waiting"),
            UsenetDownloadState::Downloading => write!(f, "downloading"),
            UsenetDownloadState::Downloaded => write!(f, "downloaded"),
            UsenetDownloadState::Completed => write!(f, "completed"),
            UsenetDownloadState::Paused => write!(f, "paused"),
            UsenetDownloadState::Error => write!(f, "error"),
            UsenetDownloadState::Checking => write!(f, "checking"),
            UsenetDownloadState::Stalled => write!(f, "stalled"),
            UsenetDownloadState::Other(s) => write!(f, "{s}"),
        }
    }
}

impl FromStr for UsenetDownloadState {
    type Err = std::convert::Infallible;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Ok(match s {
            "waiting" => UsenetDownloadState::Waiting,
            "downloading" => UsenetDownloadState::Downloading,
            "downloaded" => UsenetDownloadState::Downloaded,
            "completed" => UsenetDownloadState::Completed,
            "paused" => UsenetDownloadState::Paused,
            "error" => UsenetDownloadState::Error,
            "checking" => UsenetDownloadState::Checking,
            "stalled (no seeds)" => UsenetDownloadState::Stalled,
            other => UsenetDownloadState::Other(other.to_string()),
        })
    }
}

/// A Usenet download item in a TorBox account (`GET /v1/api/usenet/mylist`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct UsenetDownload {
    pub id: UsenetId,
    pub auth_id: Option<String>,
    pub hash: Option<String>,
    #[serde(default, deserialize_with = "null_to_default")]
    pub name: String,
    #[serde(default, deserialize_with = "flex_i64")]
    pub size: i64,
    #[serde(default, deserialize_with = "null_to_default")]
    pub active: bool,
    #[serde(default)]
    pub download_state: UsenetDownloadState,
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
    pub download_id: Option<String>,
    pub server: Option<f64>,
    pub cached_at: Option<String>,
    #[serde(flatten)]
    pub extra: BTreeMap<String, serde_json::Value>,
}

/// The response payload when a Usenet download is created.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CreateUsenetResponse {
    #[serde(alias = "id")]
    pub usenet_id: Option<UsenetId>,
    pub queued_id: Option<QueuedId>,
    pub hash: Option<String>,
    pub name: Option<String>,
    pub auth_id: Option<String>,
    #[serde(flatten)]
    pub extra: BTreeMap<String, serde_json::Value>,
}

/// Source for adding a Usenet download (URL/Link or raw `.nzb` file bytes).
#[derive(Clone)]
pub enum UsenetSource {
    /// A link to an NZB file or usenet item.
    Link(String),
    /// Raw `.nzb` file bytes and filename.
    File { name: String, bytes: Vec<u8> },
}

impl fmt::Debug for UsenetSource {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            UsenetSource::Link(_) => write!(f, "Link([REDACTED])"),
            UsenetSource::File { name, bytes } => {
                write!(f, "File {{ name: {:?}, bytes_len: {} }}", name, bytes.len())
            }
        }
    }
}

/// Post-processing behavior for Usenet downloads.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum UsenetPostProcessing {
    /// `-1` = Default. Runs repairs and extractions, deletes source files leaving wanted downloaded files.
    #[serde(rename = "-1")]
    Default,
    /// `0` = None. No post-processing; downloads all files including PAR2 without repair or extraction.
    #[serde(rename = "0")]
    None,
    /// `1` = Repair. Download files and perform PAR2 verification/repair.
    #[serde(rename = "1")]
    Repair,
    /// `2` = Repair and unpack. Perform PAR2 verification and unpack; includes RAR and ZIP files in output.
    #[serde(rename = "2")]
    RepairAndUnpack,
    /// `3` = Repair, unpack, and delete. Perform PAR2 verification, unpack files, and delete source archives.
    #[serde(rename = "3")]
    RepairUnpackAndDelete,
}

impl UsenetPostProcessing {
    pub const fn as_i64(self) -> i64 {
        match self {
            Self::Default => -1,
            Self::None => 0,
            Self::Repair => 1,
            Self::RepairAndUnpack => 2,
            Self::RepairUnpackAndDelete => 3,
        }
    }
}

/// Request parameters for creating a Usenet download.
#[derive(Clone)]
pub struct CreateUsenetRequest {
    pub source: UsenetSource,
    pub name: Option<String>,
    pub password: Option<String>,
    pub post_processing: Option<UsenetPostProcessing>,
    pub as_queued: Option<bool>,
    pub add_only_if_cached: Option<bool>,
}

impl fmt::Debug for CreateUsenetRequest {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("CreateUsenetRequest")
            .field("source", &self.source)
            .field("name", &self.name)
            .field("password", &self.password.as_ref().map(|_| "[REDACTED]"))
            .field("post_processing", &self.post_processing)
            .field("as_queued", &self.as_queued)
            .field("add_only_if_cached", &self.add_only_if_cached)
            .finish()
    }
}

impl CreateUsenetRequest {
    /// Create a new Usenet request from a link.
    pub fn link(link: impl Into<String>) -> Self {
        Self {
            source: UsenetSource::Link(link.into()),
            name: None,
            password: None,
            post_processing: None,
            as_queued: None,
            add_only_if_cached: None,
        }
    }

    /// Create a new Usenet request from an NZB file.
    pub fn file(name: impl Into<String>, bytes: impl Into<Vec<u8>>) -> Self {
        Self {
            source: UsenetSource::File {
                name: name.into(),
                bytes: bytes.into(),
            },
            name: None,
            password: None,
            post_processing: None,
            as_queued: None,
            add_only_if_cached: None,
        }
    }

    pub fn name(mut self, name: impl Into<String>) -> Self {
        self.name = Some(name.into());
        self
    }

    pub fn password(mut self, password: impl Into<String>) -> Self {
        self.password = Some(password.into());
        self
    }

    pub fn post_processing(mut self, post_processing: UsenetPostProcessing) -> Self {
        self.post_processing = Some(post_processing);
        self
    }

    pub fn as_queued(mut self, as_queued: bool) -> Self {
        self.as_queued = Some(as_queued);
        self
    }

    pub fn add_only_if_cached(mut self, add_only: bool) -> Self {
        self.add_only_if_cached = Some(add_only);
        self
    }
}

/// Control action for Usenet downloads.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum UsenetAction {
    Pause,
    Resume,
    Delete,
}

/// Target of a Usenet control operation.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UsenetControlTarget {
    Id(UsenetId),
    All,
}

/// Options for listing Usenet downloads.
#[derive(Debug, Clone, Default)]
pub struct ListUsenetOptions {
    pub bypass_cache: Option<bool>,
    pub offset: Option<u64>,
    pub limit: Option<u64>,
    pub filters: DownloadFilters,
}

impl ListUsenetOptions {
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

/// Options for requesting a Usenet download link.
#[derive(Debug, Clone, Default)]
pub struct RequestUsenetDownloadOptions<'a> {
    pub file_id: Option<FileId>,
    pub zip_link: Option<bool>,
    pub user_ip: Option<&'a str>,
    pub redirect: Option<bool>,
    pub append_name: Option<bool>,
}

impl<'a> RequestUsenetDownloadOptions<'a> {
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

/// Request to edit an existing cached Usenet download.
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct EditUsenetRequest {
    pub usenet_download_id: UsenetId,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tags: Option<Vec<String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub alternative_hashes: Option<Vec<String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub airlocked: Option<bool>,
}

impl EditUsenetRequest {
    pub fn new(usenet_download_id: impl Into<UsenetId>) -> Self {
        Self {
            usenet_download_id: usenet_download_id.into(),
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

/// Usenet Provider / News Server Connection Information (`GET /v1/api/usenet/provider/connection`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct UsenetConnectionInfo {
    pub host: Option<String>,
    pub port: Option<u16>,
    pub ssl: Option<bool>,
    pub connections: Option<u32>,
    #[serde(flatten)]
    pub extra: BTreeMap<String, serde_json::Value>,
}

/// Usenet Provider / News Server Account Details (`GET /v1/api/usenet/provider/account`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct UsenetAccountInfo {
    pub host: Option<String>,
    pub port: Option<u16>,
    pub ssl: Option<bool>,
    pub connections: Option<u32>,
    pub username: Option<String>,
    pub created_at: Option<String>,
    pub updated_at: Option<String>,
    #[serde(flatten)]
    pub extra: BTreeMap<String, serde_json::Value>,
}

/// Usenet Provider / Reset Password Response (`POST /v1/api/usenet/provider/account/resetpw`).
#[derive(Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct UsenetResetPasswordResponse {
    pub host: Option<String>,
    pub port: Option<u16>,
    pub ssl: Option<bool>,
    pub connections: Option<u32>,
    pub username: Option<String>,
    pub password: Option<String>,
    #[serde(flatten)]
    pub extra: BTreeMap<String, serde_json::Value>,
}

impl fmt::Debug for UsenetResetPasswordResponse {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("UsenetResetPasswordResponse")
            .field("host", &self.host)
            .field("port", &self.port)
            .field("ssl", &self.ssl)
            .field("connections", &self.connections)
            .field("username", &self.username)
            .field("password", &self.password.as_ref().map(|_| "[REDACTED]"))
            .finish()
    }
}
