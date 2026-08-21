use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

use crate::models::id::RssFeedId;

/// Type of content supplied by an RSS feed.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum RssType {
    Torrent,
    Usenet,
}

/// Actions for controlling an RSS feed.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum RssControlAction {
    Scan,
    Delete,
    Toggle,
}

/// An RSS feed registered with TorBox.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RssFeed {
    pub id: RssFeedId,
    pub auth_id: Option<String>,
    pub name: String,
    pub url: String,
    #[serde(default)]
    pub rss_type: Option<String>,
    pub do_regex: Option<String>,
    pub dont_regex: Option<String>,
    pub scan_interval: Option<i64>,
    pub dont_older_than: Option<i64>,
    pub pass_check: Option<bool>,
    pub torrent_seeding: Option<i64>,
    #[serde(default)]
    pub active: bool,
    pub last_scanned: Option<String>,
    pub created_at: Option<String>,
    pub updated_at: Option<String>,
    #[serde(flatten)]
    pub extra: BTreeMap<String, serde_json::Value>,
}

/// An item downloaded or discovered from an RSS feed.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RssFeedItem {
    pub id: Option<u64>,
    pub title: Option<String>,
    pub link: Option<String>,
    pub pub_date: Option<String>,
    pub description: Option<String>,
    #[serde(flatten)]
    pub extra: BTreeMap<String, serde_json::Value>,
}

/// Request to add a new RSS feed.
#[derive(Clone, Serialize, Deserialize)]
pub struct AddRssRequest {
    pub url: String,
    pub name: String,
    pub rss_type: String,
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
    pub torrent_seeding: Option<i64>,
}

impl std::fmt::Debug for AddRssRequest {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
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
        let type_str = match rss_type {
            RssType::Torrent => "torrent",
            RssType::Usenet => "usenet",
        };
        Self {
            url: url.into(),
            name: name.into(),
            rss_type: type_str.to_string(),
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

    pub fn dont_older_than(mut self, hours: i64) -> Self {
        self.dont_older_than = Some(hours);
        self
    }

    pub fn pass_check(mut self, pass: bool) -> Self {
        self.pass_check = Some(pass);
        self
    }

    pub fn torrent_seeding(mut self, seed_time: i64) -> Self {
        self.torrent_seeding = Some(seed_time);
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
    pub rss_type: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub do_regex: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub dont_regex: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub scan_interval: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub dont_older_than: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub torrent_seeding: Option<i64>,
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
        self.rss_type = Some(match rss_type {
            RssType::Torrent => "torrent".to_string(),
            RssType::Usenet => "usenet".to_string(),
        });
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

    pub fn dont_older_than(mut self, hours: i64) -> Self {
        self.dont_older_than = Some(hours);
        self
    }

    pub fn torrent_seeding(mut self, seed_time: i64) -> Self {
        self.torrent_seeding = Some(seed_time);
        self
    }
}
