use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

use crate::models::id::TagId;
use crate::models::serde_helpers::{flex_f64, flex_i64};

/// A tag attached to downloads in a TorBox account.
///
/// `GET /v1/api/tags/mytags` returns a map of tag name to this structure.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Tag {
    pub id: TagId,
    pub display_name: Option<String>,
    #[serde(default)]
    pub torrent_ids: Vec<u64>,
    #[serde(default)]
    pub usenet_ids: Vec<u64>,
    #[serde(default)]
    pub web_ids: Vec<u64>,
    #[serde(default, deserialize_with = "flex_f64")]
    pub num_downloads: f64,
    #[serde(default, deserialize_with = "flex_i64")]
    pub total_size: i64,
    #[serde(flatten)]
    pub extra: BTreeMap<String, serde_json::Value>,
}

/// Request to rename a tag (`PUT /v1/api/tags/edittag`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct EditTagRequest {
    pub id: TagId,
    pub new_name: String,
}

impl EditTagRequest {
    pub fn new(id: impl Into<TagId>, new_name: impl Into<String>) -> Self {
        Self {
            id: id.into(),
            new_name: new_name.into(),
        }
    }
}

/// Response returned after renaming a tag.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct EditTagResponse {
    pub id: TagId,
    pub name: Option<String>,
    pub display_name: Option<String>,
    #[serde(flatten)]
    pub extra: BTreeMap<String, serde_json::Value>,
}

/// Operations accepted by `POST /v1/api/tags/controltag`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum TagOperation {
    /// Delete the tag and remove it from every download using it.
    Delete,
}

/// Request to control a tag (`POST /v1/api/tags/controltag`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ControlTagRequest {
    pub id: TagId,
    pub operation: TagOperation,
}

impl ControlTagRequest {
    pub fn new(id: impl Into<TagId>, operation: TagOperation) -> Self {
        Self {
            id: id.into(),
            operation,
        }
    }

    pub fn delete(id: impl Into<TagId>) -> Self {
        Self::new(id, TagOperation::Delete)
    }
}
