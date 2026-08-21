use serde::{Deserialize, Serialize};

/// Global platform statistics.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Stats {
    #[serde(default)]
    pub active_torrents: Option<u64>,
    #[serde(default)]
    pub active_webdownloads: Option<u64>,
    #[serde(default)]
    pub active_usenetdownloads: Option<u64>,
    #[serde(default)]
    pub total_users: Option<u64>,
    #[serde(default)]
    pub total_downloaded: Option<u64>,
    #[serde(default)]
    pub total_uploaded: Option<u64>,
    #[serde(flatten)]
    pub extra: std::collections::BTreeMap<String, serde_json::Value>,
}

/// 30-day platform statistics summary.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ThirtyDayStats {
    #[serde(default)]
    pub total_downloaded: Option<u64>,
    #[serde(default)]
    pub total_uploaded: Option<u64>,
    #[serde(default)]
    pub total_torrents: Option<u64>,
    #[serde(flatten)]
    pub extra: std::collections::BTreeMap<String, serde_json::Value>,
}

/// Changelog entry.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ChangelogEntry {
    pub version: Option<String>,
    pub date: Option<String>,
    pub title: Option<String>,
    pub description: Option<String>,
    #[serde(flatten)]
    pub extra: std::collections::BTreeMap<String, serde_json::Value>,
}

/// Speedtest file information.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SpeedtestFile {
    pub name: Option<String>,
    pub url: Option<String>,
    pub size: Option<u64>,
    pub region: Option<String>,
    #[serde(flatten)]
    pub extra: std::collections::BTreeMap<String, serde_json::Value>,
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
