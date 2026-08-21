use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

use crate::models::id::FileId;

/// Options for initializing a stream.
#[derive(Debug, Clone, Default)]
pub struct CreateStreamOptions<'a> {
    pub file_id: Option<FileId>,
    pub stream_type: Option<&'a str>,
    pub chosen_subtitle_index: Option<i64>,
    pub chosen_audio_index: Option<i64>,
    pub chosen_resolution_index: Option<i64>,
    pub scrobbling_enabled: Option<bool>,
}

impl<'a> CreateStreamOptions<'a> {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn file_id(mut self, file_id: impl Into<FileId>) -> Self {
        self.file_id = Some(file_id.into());
        self
    }

    pub fn stream_type(mut self, stream_type: &'a str) -> Self {
        self.stream_type = Some(stream_type);
        self
    }

    pub fn subtitle_index(mut self, index: i64) -> Self {
        self.chosen_subtitle_index = Some(index);
        self
    }

    pub fn audio_index(mut self, index: i64) -> Self {
        self.chosen_audio_index = Some(index);
        self
    }

    pub fn resolution_index(mut self, index: i64) -> Self {
        self.chosen_resolution_index = Some(index);
        self
    }

    pub fn scrobbling(mut self, enabled: bool) -> Self {
        self.scrobbling_enabled = Some(enabled);
        self
    }
}

/// Options for retrieving detailed stream metadata.
#[derive(Debug, Clone, Default)]
pub struct GetStreamDataOptions {
    pub chosen_subtitle_index: Option<i64>,
    pub chosen_audio_index: Option<i64>,
    pub chosen_resolution_index: Option<i64>,
}

impl GetStreamDataOptions {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn subtitle_index(mut self, index: i64) -> Self {
        self.chosen_subtitle_index = Some(index);
        self
    }

    pub fn audio_index(mut self, index: i64) -> Self {
        self.chosen_audio_index = Some(index);
        self
    }

    pub fn resolution_index(mut self, index: i64) -> Self {
        self.chosen_resolution_index = Some(index);
        self
    }
}

/// Metadata and streaming URL details.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct StreamInfo {
    pub stream_url: Option<String>,
    pub presigned_token: Option<String>,
    pub mime_type: Option<String>,
    pub duration: Option<f64>,
    #[serde(flatten)]
    pub extra: BTreeMap<String, serde_json::Value>,
}
