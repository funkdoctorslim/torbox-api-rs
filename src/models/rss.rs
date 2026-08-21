use serde::{Deserialize, Deserializer, Serialize, Serializer};
use std::collections::BTreeMap;
use std::fmt;

use crate::models::id::RssFeedId;

/// Type of content supplied by an RSS feed.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum RssType {
    Torrent,
    Usenet,
    #[serde(rename = "webdl")]
    WebDl,
}

/// Torrent seeding policy for items spawned by an RSS feed.
///
/// TorBox accepts exactly `1` (auto), `2` (always seed), or `3` (never seed).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RssTorrentSeeding {
    Auto,
    Always,
    Never,
}

impl RssTorrentSeeding {
    pub const fn as_i64(self) -> i64 {
        match self {
            Self::Auto => 1,
            Self::Always => 2,
            Self::Never => 3,
        }
    }
}

impl Serialize for RssTorrentSeeding {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        serializer.serialize_i64(self.as_i64())
    }
}

impl<'de> Deserialize<'de> for RssTorrentSeeding {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        match i64::deserialize(deserializer)? {
            1 => Ok(Self::Auto),
            2 => Ok(Self::Always),
            3 => Ok(Self::Never),
            value => Err(serde::de::Error::custom(format!(
                "invalid RSS torrent seeding value {value}; expected 1, 2, or 3"
            ))),
        }
    }
}

/// Actions supported by `POST /v1/api/rss/controlrss`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum RssControlAction {
    Update,
    Delete,
    Resume,
    Pause,
}

/// An RSS feed registered with TorBox.
#[derive(Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RssFeed {
    pub id: RssFeedId,
    pub auth_id: Option<String>,
    pub name: String,
    pub url: String,
    #[serde(rename = "type", alias = "rss_type", default)]
    pub rss_type: Option<String>,
    pub source: Option<String>,
    pub source_name: Option<String>,
    pub do_regex: Option<String>,
    pub dont_regex: Option<String>,
    pub scan_interval: Option<i64>,
    pub dont_older_than: Option<i64>,
    pub pass_check: Option<bool>,
    pub torrent_seeding: Option<RssTorrentSeeding>,
    #[serde(default)]
    pub active: bool,
    pub status: Option<String>,
    pub status_message: Option<String>,
    pub state: Option<String>,
    #[serde(alias = "last_scanned")]
    pub last_checked: Option<String>,
    pub created_at: Option<String>,
    pub updated_at: Option<String>,
    #[serde(flatten)]
    pub extra: BTreeMap<String, serde_json::Value>,
}

impl fmt::Debug for RssFeed {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("RssFeed")
            .field("id", &self.id)
            .field("auth_id", &self.auth_id)
            .field("name", &self.name)
            .field("url", &"[REDACTED]")
            .field("rss_type", &self.rss_type)
            .field("source", &self.source.as_ref().map(|_| "[REDACTED]"))
            .field("source_name", &self.source_name)
            .field("scan_interval", &self.scan_interval)
            .field("dont_older_than", &self.dont_older_than)
            .field("torrent_seeding", &self.torrent_seeding)
            .field("active", &self.active)
            .field("status", &self.status)
            .field("status_message", &self.status_message)
            .field("state", &self.state)
            .field("last_checked", &self.last_checked)
            .finish_non_exhaustive()
    }
}

/// An item scraped from an RSS feed (`GET /v1/api/rss/getfeeditems`).
#[derive(Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RssFeedItem {
    pub id: Option<u64>,
    pub created_at: Option<String>,
    pub rss_name: Option<String>,
    pub rss_url: Option<String>,
    pub ignored: Option<bool>,
    pub downloaded: Option<bool>,
    pub link: Option<String>,
    pub name: Option<String>,
    pub status: Option<String>,
    pub status_message: Option<String>,
    pub seed_torrents: Option<i64>,
    #[serde(rename = "type", default)]
    pub item_type: Option<String>,
    #[serde(flatten)]
    pub extra: BTreeMap<String, serde_json::Value>,
}

impl fmt::Debug for RssFeedItem {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("RssFeedItem")
            .field("id", &self.id)
            .field("created_at", &self.created_at)
            .field("rss_name", &self.rss_name)
            .field("rss_url", &self.rss_url.as_ref().map(|_| "[REDACTED]"))
            .field("ignored", &self.ignored)
            .field("downloaded", &self.downloaded)
            .field("link", &self.link.as_ref().map(|_| "[REDACTED]"))
            .field("name", &self.name)
            .field("status", &self.status)
            .field("status_message", &self.status_message)
            .field("seed_torrents", &self.seed_torrents)
            .field("item_type", &self.item_type)
            .finish_non_exhaustive()
    }
}

/// Request to add a new RSS feed.
#[derive(Clone, Serialize, Deserialize)]
pub struct AddRssRequest {
    pub url: String,
    pub name: String,
    pub rss_type: RssType,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub do_regex: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub dont_regex: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub scan_interval: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub dont_older_than: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pass_check: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub torrent_seeding: Option<RssTorrentSeeding>,
}

impl fmt::Debug for AddRssRequest {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("AddRssRequest")
            .field("url", &"[REDACTED]")
            .field("name", &self.name)
            .field("rss_type", &self.rss_type)
            .field("do_regex", &self.do_regex)
            .field("dont_regex", &self.dont_regex)
            .field("scan_interval", &self.scan_interval)
            .field("dont_older_than", &self.dont_older_than)
            .field("pass_check", &self.pass_check)
            .field("torrent_seeding", &self.torrent_seeding)
            .finish()
    }
}

impl AddRssRequest {
    pub fn new(url: impl Into<String>, name: impl Into<String>, rss_type: RssType) -> Self {
        Self {
            url: url.into(),
            name: name.into(),
            rss_type,
            do_regex: None,
            dont_regex: None,
            scan_interval: None,
            dont_older_than: None,
            pass_check: None,
            torrent_seeding: None,
        }
    }

    pub fn do_regex(mut self, regex: impl Into<String>) -> Self {
        self.do_regex = Some(regex.into());
        self
    }

    pub fn dont_regex(mut self, regex: impl Into<String>) -> Self {
        self.dont_regex = Some(regex.into());
        self
    }

    pub fn scan_interval(mut self, interval_minutes: i64) -> Self {
        self.scan_interval = Some(interval_minutes);
        self
    }

    pub fn dont_older_than(mut self, days: i64) -> Self {
        self.dont_older_than = Some(days);
        self
    }

    pub fn pass_check(mut self, pass: bool) -> Self {
        self.pass_check = Some(pass);
        self
    }

    pub fn torrent_seeding(mut self, policy: RssTorrentSeeding) -> Self {
        self.torrent_seeding = Some(policy);
        self
    }
}

/// Request to modify an existing RSS feed.
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct ModifyRssRequest {
    pub rss_feed_id: RssFeedId,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub rss_type: Option<RssType>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub do_regex: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub dont_regex: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub scan_interval: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub dont_older_than: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub torrent_seeding: Option<RssTorrentSeeding>,
}

impl ModifyRssRequest {
    pub fn new(rss_feed_id: impl Into<RssFeedId>) -> Self {
        Self {
            rss_feed_id: rss_feed_id.into(),
            name: None,
            rss_type: None,
            do_regex: None,
            dont_regex: None,
            scan_interval: None,
            dont_older_than: None,
            torrent_seeding: None,
        }
    }

    pub fn name(mut self, name: impl Into<String>) -> Self {
        self.name = Some(name.into());
        self
    }

    pub fn rss_type(mut self, rss_type: RssType) -> Self {
        self.rss_type = Some(rss_type);
        self
    }

    pub fn do_regex(mut self, regex: impl Into<String>) -> Self {
        self.do_regex = Some(regex.into());
        self
    }

    pub fn dont_regex(mut self, regex: impl Into<String>) -> Self {
        self.dont_regex = Some(regex.into());
        self
    }

    pub fn scan_interval(mut self, interval_minutes: i64) -> Self {
        self.scan_interval = Some(interval_minutes);
        self
    }

    pub fn dont_older_than(mut self, days: i64) -> Self {
        self.dont_older_than = Some(days);
        self
    }

    pub fn torrent_seeding(mut self, policy: RssTorrentSeeding) -> Self {
        self.torrent_seeding = Some(policy);
        self
    }
}
