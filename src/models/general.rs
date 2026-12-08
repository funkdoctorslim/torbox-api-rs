use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

use crate::models::serde_helpers::flex_opt_u64;

/// Global platform statistics (`GET /v1/api/stats`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Stats {
    #[serde(default, deserialize_with = "flex_opt_u64")]
    pub total_users: Option<u64>,
    #[serde(default, deserialize_with = "flex_opt_u64")]
    pub total_servers: Option<u64>,
    #[serde(default, deserialize_with = "flex_opt_u64")]
    pub active_torrents: Option<u64>,
    #[serde(default, deserialize_with = "flex_opt_u64")]
    pub active_webdownloads: Option<u64>,
    #[serde(default, deserialize_with = "flex_opt_u64")]
    pub active_usenetdownloads: Option<u64>,
    #[serde(default, deserialize_with = "flex_opt_u64")]
    pub total_downloaded: Option<u64>,
    #[serde(default, deserialize_with = "flex_opt_u64")]
    pub total_uploaded: Option<u64>,
    #[serde(flatten)]
    pub extra: BTreeMap<String, serde_json::Value>,
}

/// 30-day platform statistics summary (`GET /v1/api/stats/30days`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ThirtyDayStats {
    #[serde(default, deserialize_with = "flex_opt_u64")]
    pub total_downloaded: Option<u64>,
    #[serde(default, deserialize_with = "flex_opt_u64")]
    pub total_uploaded: Option<u64>,
    #[serde(default, deserialize_with = "flex_opt_u64")]
    pub total_torrents: Option<u64>,
    #[serde(flatten)]
    pub extra: BTreeMap<String, serde_json::Value>,
}

/// A changelog entry identifier.
///
/// The API returns an integer today; older responses used a string.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum ChangelogId {
    Int(i64),
    Str(String),
}

impl std::fmt::Display for ChangelogId {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Int(value) => write!(f, "{value}"),
            Self::Str(value) => f.write_str(value),
        }
    }
}

/// Changelog entry from JSON changelog feed (`GET /v1/api/changelogs/json`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ChangelogEntry {
    pub id: Option<ChangelogId>,
    pub name: Option<String>,
    pub html: Option<String>,
    pub markdown: Option<String>,
    pub link: Option<String>,
    pub created_at: Option<String>,
    #[serde(flatten)]
    pub extra: BTreeMap<String, serde_json::Value>,
}

/// Options for paging the JSON and RSS changelog feeds.
#[derive(Debug, Clone, Default)]
pub struct ChangelogOptions {
    pub offset: Option<u64>,
    pub limit: Option<u64>,
}

impl ChangelogOptions {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn offset(mut self, offset: u64) -> Self {
        self.offset = Some(offset);
        self
    }

    pub fn limit(mut self, limit: u64) -> Self {
        self.limit = Some(limit);
        self
    }

    /// Appends the configured paging parameters to `url`.
    pub fn append_to(&self, url: &mut url::Url) {
        if self.offset.is_none() && self.limit.is_none() {
            return;
        }
        let mut pairs = url.query_pairs_mut();
        if let Some(offset) = self.offset {
            pairs.append_pair("offset", &offset.to_string());
        }
        if let Some(limit) = self.limit {
            pairs.append_pair("limit", &limit.to_string());
        }
    }
}

/// Geographical coordinates for speed test servers.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SpeedtestCoordinates {
    pub lat: Option<f64>,
    pub lng: Option<f64>,
}

/// Speedtest file information (`GET /v1/api/speedtest`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SpeedtestFile {
    pub region: Option<String>,
    pub name: Option<String>,
    pub domain: Option<String>,
    pub path: Option<String>,
    pub url: Option<String>,
    pub closest: Option<bool>,
    pub coordinates: Option<SpeedtestCoordinates>,
    #[serde(flatten)]
    pub extra: BTreeMap<String, serde_json::Value>,
}

/// Options for querying speedtest endpoints.
#[derive(Debug, Clone, Default)]
pub struct SpeedtestOptions<'a> {
    pub user_ip: Option<&'a str>,
    pub region: Option<&'a str>,
    pub test_length: Option<&'a str>,
}

impl<'a> SpeedtestOptions<'a> {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn user_ip(mut self, ip: &'a str) -> Self {
        self.user_ip = Some(ip);
        self
    }

    pub fn region(mut self, region: &'a str) -> Self {
        self.region = Some(region);
        self
    }

    pub fn test_length(mut self, length: &'a str) -> Self {
        self.test_length = Some(length);
        self
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn changelog_id_accepts_int_and_string() {
        let entry: ChangelogEntry = serde_json::from_str(r#"{"id":119}"#).unwrap();
        assert_eq!(entry.id.unwrap().to_string(), "119");

        let entry: ChangelogEntry = serde_json::from_str(r#"{"id":"v9.4"}"#).unwrap();
        assert_eq!(entry.id.unwrap().to_string(), "v9.4");
    }
}
