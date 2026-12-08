use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::fmt;
use std::str::FromStr;

use crate::models::downloads::TorrentListFilters;
use crate::models::filters::{DownloadFilters, NumberFilter, ProgressFilter};
use crate::models::id::{FileId, QueuedId, TorrentId};
use crate::models::serde_helpers::{flex_f64, flex_i64, flex_opt_i64, null_to_default};

/// Seeding policy options for created torrents.
///
/// * `1` (`Auto`) - Automatic / default seeding behavior based on user settings.
/// * `2` (`Seed`) - Seed the torrent.
/// * `3` (`DoNotSeed`) - Do not seed the torrent.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum SeedPolicy {
    /// 1 = Automatic / default seeding policy.
    #[serde(rename = "1")]
    Auto,
    /// 2 = Seed the torrent.
    #[serde(rename = "2")]
    Seed,
    /// 3 = Do not seed the torrent.
    #[serde(rename = "3")]
    DoNotSeed,
}

impl SeedPolicy {
    pub const fn as_i64(self) -> i64 {
        match self {
            Self::Auto => 1,
            Self::Seed => 2,
            Self::DoNotSeed => 3,
        }
    }
}

/// Represents the download/seeding state of a torrent.
#[derive(Debug, Deserialize, Serialize, Clone, PartialEq, Eq)]
pub enum DownloadState {
    #[serde(rename = "downloading")]
    Downloading,
    #[serde(rename = "uploading")]
    Uploading,
    #[serde(rename = "stalled (no seeds)")]
    Stalled,
    #[serde(rename = "paused")]
    Paused,
    #[serde(rename = "completed")]
    Completed,
    #[serde(rename = "cached")]
    Cached,
    #[serde(rename = "metaDL")]
    MetaDL,
    #[serde(rename = "checkingResumeData")]
    CheckingResumeData,
    #[serde(untagged)]
    Other(String),
}

impl Default for DownloadState {
    fn default() -> Self {
        DownloadState::Other("unknown".to_string())
    }
}

impl fmt::Display for DownloadState {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            DownloadState::Downloading => write!(f, "downloading"),
            DownloadState::Uploading => write!(f, "uploading"),
            DownloadState::Stalled => write!(f, "stalled (no seeds)"),
            DownloadState::Paused => write!(f, "paused"),
            DownloadState::Completed => write!(f, "completed"),
            DownloadState::Cached => write!(f, "cached"),
            DownloadState::MetaDL => write!(f, "metaDL"),
            DownloadState::CheckingResumeData => write!(f, "checkingResumeData"),
            DownloadState::Other(s) => write!(f, "{}", s),
        }
    }
}

impl FromStr for DownloadState {
    type Err = std::convert::Infallible;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Ok(match s {
            "downloading" => DownloadState::Downloading,
            "uploading" => DownloadState::Uploading,
            "stalled (no seeds)" => DownloadState::Stalled,
            "paused" => DownloadState::Paused,
            "completed" => DownloadState::Completed,
            "cached" => DownloadState::Cached,
            "metaDL" => DownloadState::MetaDL,
            "checkingResumeData" => DownloadState::CheckingResumeData,
            other => DownloadState::Other(other.to_string()),
        })
    }
}

/// Represents a single file within a torrent.
#[derive(Debug, Deserialize, Serialize, Clone, PartialEq, Eq)]
pub struct TorrentFile {
    pub id: FileId,
    pub md5: Option<String>,
    pub hash: Option<String>,
    pub name: String,
    #[serde(default)]
    pub size: i64,
    #[serde(default)]
    pub zipped: bool,
    pub s3_path: Option<String>,
    #[serde(default)]
    pub infected: bool,
    #[serde(default)]
    pub mimetype: Option<String>,
    #[serde(default)]
    pub short_name: Option<String>,
    pub absolute_path: Option<String>,
    pub opensubtitles_hash: Option<String>,
    #[serde(flatten)]
    pub extra: BTreeMap<String, serde_json::Value>,
}

/// Represents a torrent in a TorBox account (`GET /v1/api/torrents/mylist`).
#[derive(Debug, Deserialize, Serialize, Clone, PartialEq)]
pub struct Torrent {
    pub id: TorrentId,
    pub auth_id: Option<String>,
    #[serde(default, deserialize_with = "flex_opt_i64")]
    pub server: Option<i64>,
    pub hash: Option<String>,
    #[serde(default, deserialize_with = "null_to_default")]
    pub name: String,
    pub magnet: Option<String>,
    #[serde(default, deserialize_with = "flex_i64")]
    pub size: i64,
    #[serde(default, deserialize_with = "null_to_default")]
    pub active: bool,
    pub created_at: Option<String>,
    pub updated_at: Option<String>,
    #[serde(default)]
    pub download_state: DownloadState,
    #[serde(default, deserialize_with = "flex_i64")]
    pub seeds: i64,
    #[serde(default, deserialize_with = "flex_i64")]
    pub peers: i64,
    #[serde(default, deserialize_with = "flex_f64")]
    pub ratio: f64,
    #[serde(default, deserialize_with = "flex_f64")]
    pub progress: f64,
    #[serde(default, deserialize_with = "flex_i64")]
    pub download_speed: i64,
    #[serde(default, deserialize_with = "flex_i64")]
    pub upload_speed: i64,
    #[serde(default, deserialize_with = "flex_i64")]
    pub eta: i64,
    #[serde(default, deserialize_with = "null_to_default")]
    pub torrent_file: bool,
    pub expires_at: Option<String>,
    #[serde(default, deserialize_with = "null_to_default")]
    pub download_present: bool,
    #[serde(default, deserialize_with = "null_to_default")]
    pub files: Vec<TorrentFile>,
    pub download_path: Option<String>,
    #[serde(default, deserialize_with = "flex_f64")]
    pub availability: f64,
    #[serde(default, deserialize_with = "null_to_default")]
    pub download_finished: bool,
    pub tracker: Option<String>,
    #[serde(default, deserialize_with = "flex_i64")]
    pub total_uploaded: i64,
    #[serde(default, deserialize_with = "flex_i64")]
    pub total_downloaded: i64,
    #[serde(default, deserialize_with = "null_to_default")]
    pub cached: bool,
    pub owner: Option<String>,
    #[serde(default)]
    pub seed_torrent: Option<bool>,
    #[serde(default, deserialize_with = "null_to_default")]
    pub allow_zipped: bool,
    #[serde(default, deserialize_with = "null_to_default")]
    pub long_term_seeding: bool,
    pub tracker_message: Option<String>,
    pub cached_at: Option<String>,
    #[serde(default, deserialize_with = "null_to_default")]
    pub private: bool,
    #[serde(default, deserialize_with = "null_to_default")]
    pub airlocked: bool,
    #[serde(default)]
    pub alternative_hashes: Option<Vec<String>>,
    #[serde(default)]
    pub tags: Option<Vec<String>>,
    #[serde(flatten)]
    pub extra: BTreeMap<String, serde_json::Value>,
}

/// The response payload when a torrent is created synchronously.
#[derive(Debug, Deserialize, Serialize, Clone, PartialEq, Eq)]
pub struct CreateTorrentResponse {
    #[serde(alias = "id")]
    pub torrent_id: Option<TorrentId>,
    pub queued_id: Option<QueuedId>,
    pub hash: Option<String>,
    pub name: Option<String>,
    pub auth_id: Option<String>,
    #[serde(flatten)]
    pub extra: BTreeMap<String, serde_json::Value>,
}

/// Source for adding a torrent (Magnet URI or raw file bytes).
#[derive(Clone)]
pub enum TorrentSource {
    /// A magnet link.
    Magnet(String),
    /// Raw `.torrent` file content and filename.
    File { name: String, bytes: Vec<u8> },
}

impl fmt::Debug for TorrentSource {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            TorrentSource::Magnet(_) => write!(f, "Magnet([REDACTED])"),
            TorrentSource::File { name, bytes } => {
                write!(f, "File {{ name: {:?}, bytes_len: {} }}", name, bytes.len())
            }
        }
    }
}

/// Request parameters for creating a new torrent download.
#[derive(Debug, Clone)]
pub struct CreateTorrentRequest {
    pub source: TorrentSource,
    pub seed: Option<SeedPolicy>,
    pub allow_zip: Option<bool>,
    pub name: Option<String>,
    pub as_queued: Option<bool>,
    pub add_only_if_cached: Option<bool>,
}

impl CreateTorrentRequest {
    /// Create a new request from a magnet link.
    pub fn magnet(magnet: impl Into<String>) -> Self {
        Self {
            source: TorrentSource::Magnet(magnet.into()),
            seed: None,
            allow_zip: None,
            name: None,
            as_queued: None,
            add_only_if_cached: None,
        }
    }

    /// Create a new request from a torrent file.
    pub fn file(name: impl Into<String>, bytes: impl Into<Vec<u8>>) -> Self {
        Self {
            source: TorrentSource::File {
                name: name.into(),
                bytes: bytes.into(),
            },
            seed: None,
            allow_zip: None,
            name: None,
            as_queued: None,
            add_only_if_cached: None,
        }
    }

    /// Set seeding policy.
    pub fn seed(mut self, seed: SeedPolicy) -> Self {
        self.seed = Some(seed);
        self
    }

    /// Configure whether zipped downloads are permitted.
    pub fn allow_zip(mut self, allow_zip: bool) -> Self {
        self.allow_zip = Some(allow_zip);
        self
    }

    /// Set an optional custom name.
    pub fn name(mut self, name: impl Into<String>) -> Self {
        self.name = Some(name.into());
        self
    }

    /// Add this torrent as queued.
    pub fn as_queued(mut self, as_queued: bool) -> Self {
        self.as_queued = Some(as_queued);
        self
    }

    /// Only add the torrent if it is already cached on TorBox.
    pub fn add_only_if_cached(mut self, add_only: bool) -> Self {
        self.add_only_if_cached = Some(add_only);
        self
    }
}

/// Control actions documented by `POST /v1/api/torrents/controltorrent`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TorrentAction {
    Resume,
    Delete,
    Reannounce,
    StopSeeding,
}

/// Target of a control operation (single torrent or all torrents).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TorrentControlTarget {
    Id(TorrentId),
    All,
}

/// Options for requesting a download link.
#[derive(Debug, Clone, Default)]
pub struct RequestDownloadOptions<'a> {
    pub file_id: Option<FileId>,
    pub zip_link: Option<bool>,
    pub user_ip: Option<&'a str>,
    pub redirect: Option<bool>,
    pub append_name: Option<bool>,
}

impl<'a> RequestDownloadOptions<'a> {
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

/// A single download-link result returned by the batch request-download endpoints.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RequestDownloadLink {
    #[serde(default)]
    pub file_id: Option<FileId>,
    #[serde(default)]
    pub success: bool,
    #[serde(default)]
    pub url: Option<String>,
    #[serde(default)]
    pub error: Option<serde_json::Value>,
}

/// Options for requesting multiple download links at once.
///
/// The batch endpoints do not support ZIP links; request a ZIP through the
/// single-link endpoint instead.
#[derive(Debug, Clone, Default)]
pub struct RequestDownloadBatchOptions<'a> {
    pub user_ip: Option<&'a str>,
    pub append_name: Option<bool>,
}

impl<'a> RequestDownloadBatchOptions<'a> {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn user_ip(mut self, user_ip: &'a str) -> Self {
        self.user_ip = Some(user_ip);
        self
    }

    pub fn append_name(mut self, append_name: bool) -> Self {
        self.append_name = Some(append_name);
        self
    }
}

/// Options for listing torrents.
#[derive(Debug, Clone, Default)]
pub struct ListTorrentsOptions {
    pub bypass_cache: Option<bool>,
    pub offset: Option<u64>,
    pub limit: Option<u64>,
    pub filters: DownloadFilters,
    pub torrent_filters: TorrentListFilters,
}

impl ListTorrentsOptions {
    pub fn new() -> Self {
        Self::default()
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

    /// Apply the shared download filters (tags, state, progress, speed, ETA, size, files).
    pub fn filters(mut self, filters: DownloadFilters) -> Self {
        self.filters = filters;
        self
    }

    /// Apply the torrent-only filters.
    pub fn torrent_filters(mut self, filters: TorrentListFilters) -> Self {
        self.torrent_filters = filters;
        self
    }

    pub fn private(mut self, value: bool) -> Self {
        self.torrent_filters = self.torrent_filters.private(value);
        self
    }

    pub fn seed(mut self, value: bool) -> Self {
        self.torrent_filters = self.torrent_filters.seed(value);
        self
    }

    pub fn has_magnet(mut self, value: bool) -> Self {
        self.torrent_filters = self.torrent_filters.has_magnet(value);
        self
    }

    pub fn seeds(mut self, filter: NumberFilter) -> Self {
        self.torrent_filters = self.torrent_filters.seeds(filter);
        self
    }

    pub fn peers(mut self, filter: NumberFilter) -> Self {
        self.torrent_filters = self.torrent_filters.peers(filter);
        self
    }

    pub fn upload_speed(mut self, filter: NumberFilter) -> Self {
        self.torrent_filters = self.torrent_filters.upload_speed(filter);
        self
    }

    pub fn ratio(mut self, filter: ProgressFilter) -> Self {
        self.torrent_filters = self.torrent_filters.ratio(filter);
        self
    }
}

/// Request to edit a cached torrent.
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct EditTorrentRequest {
    pub torrent_id: TorrentId,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tags: Option<Vec<String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub alternative_hashes: Option<Vec<String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub airlocked: Option<bool>,
}

impl EditTorrentRequest {
    pub fn new(torrent_id: impl Into<TorrentId>) -> Self {
        Self {
            torrent_id: torrent_id.into(),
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

/// Torrent inspection metadata and peer details (`GET /v1/api/torrents/torrentinfo`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct TorrentInfo {
    pub name: Option<String>,
    pub hash: Option<String>,
    pub size: Option<i64>,
    pub trackers: Option<Vec<String>>,
    pub seeds: Option<i64>,
    pub peers: Option<i64>,
    pub files: Option<Vec<TorrentInfoFile>>,
    #[serde(flatten)]
    pub extra: BTreeMap<String, serde_json::Value>,
}

/// Where a torrent inspection request gets its torrent metadata from.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TorrentInfoSource {
    /// A torrent info hash.
    Hash(String),
    /// A magnet URI.
    Magnet(String),
    /// Raw `.torrent` file bytes.
    File { name: String, bytes: Vec<u8> },
}

/// Options for `POST /v1/api/torrents/torrentinfo`.
///
/// Use exactly one of [`hash`](Self::hash), [`magnet`](Self::magnet) or
/// [`file`](Self::file).
#[derive(Debug, Clone, Default)]
pub struct TorrentInfoRequest {
    pub source: Option<TorrentInfoSource>,
    pub timeout: Option<u64>,
    pub use_cache_lookup: Option<bool>,
    pub peers_only: Option<bool>,
}

impl TorrentInfoRequest {
    /// Inspect a torrent by info hash.
    pub fn hash(hash: impl Into<String>) -> Self {
        Self {
            source: Some(TorrentInfoSource::Hash(hash.into())),
            ..Self::default()
        }
    }

    /// Inspect a torrent from a magnet URI.
    pub fn magnet(magnet: impl Into<String>) -> Self {
        Self {
            source: Some(TorrentInfoSource::Magnet(magnet.into())),
            ..Self::default()
        }
    }

    /// Inspect a torrent from raw `.torrent` file bytes.
    pub fn file(name: impl Into<String>, bytes: impl Into<Vec<u8>>) -> Self {
        Self {
            source: Some(TorrentInfoSource::File {
                name: name.into(),
                bytes: bytes.into(),
            }),
            ..Self::default()
        }
    }

    /// Set the metadata lookup timeout in seconds.
    pub fn timeout(mut self, timeout: u64) -> Self {
        self.timeout = Some(timeout);
        self
    }

    /// Reuse a recently cached metadata lookup.
    pub fn use_cache_lookup(mut self, use_cache_lookup: bool) -> Self {
        self.use_cache_lookup = Some(use_cache_lookup);
        self
    }

    /// Return only seed and peer counts.
    pub fn peers_only(mut self, peers_only: bool) -> Self {
        self.peers_only = Some(peers_only);
        self
    }
}

/// A file item in [`TorrentInfo`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TorrentInfoFile {
    pub name: String,
    #[serde(default)]
    pub size: i64,
    #[serde(flatten)]
    pub extra: BTreeMap<String, serde_json::Value>,
}
