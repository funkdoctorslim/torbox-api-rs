use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

use crate::models::id::QueuedId;
use crate::models::serde_helpers::null_to_default;

/// Queued item category type.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum QueuedItemType {
    Torrent,
    Usenet,
    #[serde(rename = "webdl")]
    WebDownload,
}

impl QueuedItemType {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Torrent => "torrent",
            Self::Usenet => "usenet",
            Self::WebDownload => "webdl",
        }
    }
}

/// Represents a download waiting in the TorBox queue.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct QueuedItem {
    pub id: QueuedId,
    pub auth_id: Option<String>,
    pub hash: Option<String>,
    #[serde(default, deserialize_with = "null_to_default")]
    pub name: String,
    #[serde(rename = "type", default)]
    pub item_type: Option<String>,
    pub created_at: Option<String>,
    pub updated_at: Option<String>,
    #[serde(flatten)]
    pub extra: BTreeMap<String, serde_json::Value>,
}

/// Action to perform on queued items.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum QueuedAction {
    Start,
    Delete,
}

/// Target of a queued control operation.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum QueuedControlTarget {
    Id(QueuedId),
    All,
}

/// Options for listing queued items.
#[derive(Debug, Clone, Default)]
pub struct ListQueuedOptions {
    pub id: Option<QueuedId>,
    pub item_type: Option<QueuedItemType>,
    pub bypass_cache: Option<bool>,
    pub offset: Option<u64>,
    pub limit: Option<u64>,
}

impl ListQueuedOptions {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn id(mut self, id: impl Into<QueuedId>) -> Self {
        self.id = Some(id.into());
        self
    }

    pub fn item_type(mut self, item_type: QueuedItemType) -> Self {
        self.item_type = Some(item_type);
        self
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
}
