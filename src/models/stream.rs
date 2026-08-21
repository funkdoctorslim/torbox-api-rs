use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

use crate::models::id::FileId;

/// Media stream source type.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum StreamType {
    Torrent,
    Usenet,
    #[serde(rename = "webdownload")]
    WebDownload,
}

impl StreamType {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Torrent => "torrent",
            Self::Usenet => "usenet",
            Self::WebDownload => "webdownload",
        }
    }
}

/// Options for initializing a stream.
#[derive(Debug, Clone, Default)]
pub struct CreateStreamOptions {
    pub file_id: Option<FileId>,
    pub stream_type: Option<StreamType>,
    pub chosen_subtitle_index: Option<i64>,
    pub chosen_audio_index: Option<i64>,
    pub chosen_resolution_index: Option<i64>,
    pub scrobbling_enabled: Option<bool>,
}

impl CreateStreamOptions {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn file_id(mut self, file_id: impl Into<FileId>) -> Self {
        self.file_id = Some(file_id.into());
        self
    }

    pub fn stream_type(mut self, stream_type: StreamType) -> Self {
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

/// Details of an initialized media stream (`GET /v1/api/stream/createstream`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct StreamDetails {
    pub id: Option<u64>,
    pub file_id: Option<FileId>,
    pub auth_id: Option<String>,
    pub name: Option<String>,
    pub short_name: Option<String>,
    pub s3_path: Option<String>,
    pub size: Option<i64>,
    pub mimetype: Option<String>,
    pub hash: Option<String>,
    #[serde(rename = "type")]
    pub stream_type: Option<String>,
    pub region: Option<String>,
    pub domain: Option<String>,
    pub hls_url: Option<String>,
    pub presigned_token: Option<String>,
    pub is_transcoding: Option<bool>,
    pub needs_transcoding: Option<bool>,
    #[serde(flatten)]
    pub extra: BTreeMap<String, serde_json::Value>,
}

/// Metadata and streaming URL details (`GET /v1/api/stream/getstreamdata`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct StreamInfo {
    pub stream_url: Option<String>,
    pub presigned_token: Option<String>,
    pub mime_type: Option<String>,
    pub duration: Option<f64>,
    #[serde(flatten)]
    pub extra: BTreeMap<String, serde_json::Value>,
}
