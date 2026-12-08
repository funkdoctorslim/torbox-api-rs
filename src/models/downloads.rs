use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::fmt;

use crate::models::filters::{DownloadFilters, NumberFilter, ProgressFilter};
use crate::models::serde_helpers::{flex_opt_f64, flex_opt_i64, flex_u64};
use crate::models::torrents::TorrentFile;

/// The kind of a download returned by the unified downloads routes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum DownloadType {
    Torrent,
    Usenet,
    /// Web download (debrid). The API spells this `webdl`.
    #[serde(rename = "webdl")]
    Webdl,
}

impl DownloadType {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Torrent => "torrent",
            Self::Usenet => "usenet",
            Self::Webdl => "webdl",
        }
    }
}

impl fmt::Display for DownloadType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

/// An item from `GET /v1/api/downloads/mylist` or `GET /v1/api/downloads/search`.
///
/// The unified list combines torrents, Usenet downloads and web downloads.
/// Fields that only apply to some download types are `None` for the others.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct DownloadItem {
    pub download_type: DownloadType,
    #[serde(default, deserialize_with = "flex_u64")]
    pub id: u64,
    pub created_at: Option<String>,
    pub updated_at: Option<String>,
    #[serde(default)]
    pub name: String,
    pub hash: Option<String>,
    pub download_state: Option<String>,
    #[serde(default, deserialize_with = "flex_opt_f64")]
    pub download_speed: Option<f64>,
    #[serde(default, deserialize_with = "flex_opt_f64")]
    pub eta: Option<f64>,
    #[serde(default, deserialize_with = "flex_opt_f64")]
    pub progress: Option<f64>,
    #[serde(default, deserialize_with = "flex_opt_i64")]
    pub size: Option<i64>,
    pub active: Option<bool>,
    pub cached: Option<bool>,
    pub airlocked: Option<bool>,
    pub cached_at: Option<String>,
    #[serde(default)]
    pub tags: Vec<String>,
    pub magnet: Option<String>,
    #[serde(default, deserialize_with = "flex_opt_f64")]
    pub upload_speed: Option<f64>,
    #[serde(default, deserialize_with = "flex_opt_i64")]
    pub seeds: Option<i64>,
    #[serde(default, deserialize_with = "flex_opt_i64")]
    pub peers: Option<i64>,
    #[serde(default, deserialize_with = "flex_opt_f64")]
    pub ratio: Option<f64>,
    pub private: Option<bool>,
    pub seed_torrent: Option<bool>,
    pub original_url: Option<String>,
    pub download_present: Option<bool>,
    pub download_finished: Option<bool>,
    pub expires_at: Option<String>,
    /// Present only when the request set `files=true`.
    #[serde(default)]
    pub files: Option<Vec<TorrentFile>>,
    #[serde(flatten)]
    pub extra: BTreeMap<String, serde_json::Value>,
}

impl DownloadItem {
    /// Returns the resource reference used by the CLI (`t:`, `u:` or `w:`).
    pub fn resource_ref(&self) -> String {
        match self.download_type {
            DownloadType::Torrent => format!("t:{}", self.id),
            DownloadType::Usenet => format!("u:{}", self.id),
            DownloadType::Webdl => format!("w:{}", self.id),
        }
    }
}

/// Options for `GET /v1/api/downloads/mylist`.
#[derive(Debug, Clone, Default)]
pub struct ListDownloadsOptions {
    pub bypass_cache: Option<bool>,
    pub offset: Option<u64>,
    pub limit: Option<u64>,
    pub filters: DownloadFilters,
    pub types: Vec<DownloadType>,
    pub torrent_ids: Vec<u64>,
    pub usenet_ids: Vec<u64>,
    pub webdl_ids: Vec<u64>,
}

impl ListDownloadsOptions {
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

    pub fn filters(mut self, filters: DownloadFilters) -> Self {
        self.filters = filters;
        self
    }

    pub fn download_type(mut self, download_type: DownloadType) -> Self {
        self.types.push(download_type);
        self
    }

    pub fn torrent_id(mut self, id: u64) -> Self {
        self.torrent_ids.push(id);
        self
    }

    pub fn usenet_id(mut self, id: u64) -> Self {
        self.usenet_ids.push(id);
        self
    }

    pub fn webdl_id(mut self, id: u64) -> Self {
        self.webdl_ids.push(id);
        self
    }
}

/// Options for `GET /v1/api/downloads/search`.
#[derive(Debug, Clone)]
pub struct SearchDownloadsOptions {
    pub query: String,
    pub offset: Option<u64>,
    pub limit: Option<u64>,
    pub files: Option<bool>,
    pub types: Vec<DownloadType>,
    pub cached: Option<bool>,
    pub tags: Vec<String>,
}

impl SearchDownloadsOptions {
    pub fn new(query: impl Into<String>) -> Self {
        Self {
            query: query.into(),
            offset: None,
            limit: None,
            files: None,
            types: Vec::new(),
            cached: None,
            tags: Vec::new(),
        }
    }

    pub fn offset(mut self, offset: u64) -> Self {
        self.offset = Some(offset);
        self
    }

    pub fn limit(mut self, limit: u64) -> Self {
        self.limit = Some(limit);
        self
    }

    pub fn files(mut self, files: bool) -> Self {
        self.files = Some(files);
        self
    }

    pub fn download_type(mut self, download_type: DownloadType) -> Self {
        self.types.push(download_type);
        self
    }

    pub fn cached(mut self, cached: bool) -> Self {
        self.cached = Some(cached);
        self
    }

    pub fn tag(mut self, tag: impl Into<String>) -> Self {
        self.tags.push(tag.into());
        self
    }
}

/// Convenience builder shared by the type-specific list endpoints that accept
/// the same filter set as the unified downloads list.
#[derive(Debug, Clone, Default)]
pub struct TorrentListFilters {
    pub private: Option<bool>,
    pub seed: Option<bool>,
    pub has_magnet: Option<bool>,
    pub seeds: Vec<NumberFilter>,
    pub peers: Vec<NumberFilter>,
    pub upload_speed: Vec<NumberFilter>,
    pub ratio: Vec<ProgressFilter>,
}

impl TorrentListFilters {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn private(mut self, value: bool) -> Self {
        self.private = Some(value);
        self
    }

    pub fn seed(mut self, value: bool) -> Self {
        self.seed = Some(value);
        self
    }

    pub fn has_magnet(mut self, value: bool) -> Self {
        self.has_magnet = Some(value);
        self
    }

    pub fn seeds(mut self, filter: NumberFilter) -> Self {
        self.seeds.push(filter);
        self
    }

    pub fn peers(mut self, filter: NumberFilter) -> Self {
        self.peers.push(filter);
        self
    }

    pub fn upload_speed(mut self, filter: NumberFilter) -> Self {
        self.upload_speed.push(filter);
        self
    }

    pub fn ratio(mut self, filter: ProgressFilter) -> Self {
        self.ratio.push(filter);
        self
    }

    /// Appends the torrent-only filters to `url`.
    pub fn append_to(&self, url: &mut url::Url) {
        if self.private.is_none()
            && self.seed.is_none()
            && self.has_magnet.is_none()
            && self.seeds.is_empty()
            && self.peers.is_empty()
            && self.upload_speed.is_empty()
            && self.ratio.is_empty()
        {
            return;
        }
        let mut pairs = url.query_pairs_mut();
        for (name, value) in [
            ("private", self.private),
            ("seed", self.seed),
            ("has_magnet", self.has_magnet),
        ] {
            if let Some(value) = value {
                pairs.append_pair(name, if value { "true" } else { "false" });
            }
        }
        for (name, filters) in [
            ("seeds", &self.seeds),
            ("peers", &self.peers),
            ("upload_speed", &self.upload_speed),
        ] {
            for filter in filters {
                pairs.append_pair(name, &filter.to_string());
            }
        }
        for filter in &self.ratio {
            pairs.append_pair("ratio", &filter.to_string());
        }
    }
}
