use serde::{Deserialize, Serialize};

/// A user notification item.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NotificationItem {
    pub id: u64,
    pub title: String,
    pub message: String,
    #[serde(default)]
    pub read: bool,
    #[serde(default)]
    pub created_at: Option<String>,
}

/// An RSS notification item.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NotificationRssItem {
    pub id: u64,
    pub title: String,
    pub link: String,
    #[serde(default)]
    pub created_at: Option<String>,
}
