use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// A user notification item from TorBox.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Notification {
    pub id: Option<serde_json::Value>,
    pub title: Option<String>,
    pub message: Option<String>,
    #[serde(default)]
    pub read: Option<bool>,
    pub created_at: Option<String>,
    #[serde(flatten)]
    pub extra: BTreeMap<String, serde_json::Value>,
}
