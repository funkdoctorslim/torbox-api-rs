use serde::{Deserialize, Serialize};

/// An RSS feed added to TorBox.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RssFeed {
    pub id: u64,
    pub name: String,
    pub url: String,
    #[serde(default)]
    pub active: bool,
    #[serde(default)]
    pub last_scanned: Option<String>,
    #[serde(default)]
    pub created_at: Option<String>,
}

/// An item in an RSS feed.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RssFeedItem {
    pub id: u64,
    pub title: String,
    pub link: String,
    #[serde(default)]
    pub pub_date: Option<String>,
}
