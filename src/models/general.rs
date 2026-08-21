use serde::{Deserialize, Serialize};

/// Global system statistics.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Stats {
    #[serde(default)]
    pub active_torrents: Option<u64>,
    #[serde(default)]
    pub active_webdownloads: Option<u64>,
    #[serde(default)]
    pub active_usenetdownloads: Option<u64>,
    #[serde(default)]
    pub total_users: Option<u64>,
}

/// 30-day stats summary.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ThirtyDayStats {
    #[serde(default)]
    pub total_downloaded: Option<u64>,
    #[serde(default)]
    pub total_uploaded: Option<u64>,
    #[serde(default)]
    pub active_days: Option<u64>,
}

/// Intercom Hash response.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct IntercomHash {
    pub hash: String,
}

/// Speedtest file information.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SpeedtestFile {
    pub name: String,
    pub url: String,
    pub size: u64,
}

/// Changelog item.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ChangelogItem {
    pub title: String,
    pub date: String,
    pub content: String,
}
