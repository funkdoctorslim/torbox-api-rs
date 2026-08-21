use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::fmt;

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
#[derive(Clone, PartialEq, Serialize, Deserialize)]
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
    pub open_subtitles_hash: Option<String>,
    #[serde(rename = "type")]
    pub stream_type: Option<String>,
    pub region: Option<String>,
    pub domain: Option<String>,
    pub user_token: Option<String>,
    pub webdav_url: Option<String>,
    pub intro_information: Option<serde_json::Value>,
    pub scrobbling_enabled: Option<bool>,
    pub hls_url: Option<String>,
    pub presigned_token: Option<String>,
    pub subtitle_index: Option<i64>,
    pub audio_index: Option<i64>,
    pub resolution_index: Option<i64>,
    pub is_transcoding: Option<bool>,
    pub needs_transcoding: Option<bool>,
    pub metadata: Option<serde_json::Value>,
    pub search_metadata: Option<serde_json::Value>,
    #[serde(flatten)]
    pub extra: BTreeMap<String, serde_json::Value>,
}

impl fmt::Debug for StreamDetails {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("StreamDetails")
            .field("id", &self.id)
            .field("file_id", &self.file_id)
            .field("auth_id", &self.auth_id)
            .field("name", &self.name)
            .field("short_name", &self.short_name)
            .field("size", &self.size)
            .field("mimetype", &self.mimetype)
            .field("hash", &self.hash)
            .field("stream_type", &self.stream_type)
            .field("region", &self.region)
            .field("domain", &self.domain.as_ref().map(|_| "[REDACTED]"))
            .field(
                "user_token",
                &self.user_token.as_ref().map(|_| "[REDACTED]"),
            )
            .field(
                "webdav_url",
                &self.webdav_url.as_ref().map(|_| "[REDACTED]"),
            )
            .field("hls_url", &self.hls_url.as_ref().map(|_| "[REDACTED]"))
            .field(
                "presigned_token",
                &self.presigned_token.as_ref().map(|_| "[REDACTED]"),
            )
            .field("subtitle_index", &self.subtitle_index)
            .field("audio_index", &self.audio_index)
            .field("resolution_index", &self.resolution_index)
            .field("is_transcoding", &self.is_transcoding)
            .field("needs_transcoding", &self.needs_transcoding)
            .finish_non_exhaustive()
    }
}

/// Metadata and streaming URL details (`GET /v1/api/stream/getstreamdata`).
#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct StreamInfo {
    pub hls_url: Option<String>,
    pub domain: Option<String>,
    pub presigned_token: Option<String>,
    pub subtitle_index: Option<i64>,
    pub audio_index: Option<i64>,
    pub resolution_index: Option<i64>,
    pub file_token: Option<String>,
    pub token: Option<String>,
    pub is_transcoding: Option<bool>,
    pub needs_transcoding: Option<bool>,
    pub metadata: Option<serde_json::Value>,
    pub search_metadata: Option<serde_json::Value>,
    #[serde(flatten)]
    pub extra: BTreeMap<String, serde_json::Value>,
}

impl fmt::Debug for StreamInfo {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("StreamInfo")
            .field("hls_url", &self.hls_url.as_ref().map(|_| "[REDACTED]"))
            .field("domain", &self.domain.as_ref().map(|_| "[REDACTED]"))
            .field(
                "presigned_token",
                &self.presigned_token.as_ref().map(|_| "[REDACTED]"),
            )
            .field("subtitle_index", &self.subtitle_index)
            .field("audio_index", &self.audio_index)
            .field("resolution_index", &self.resolution_index)
            .field(
                "file_token",
                &self.file_token.as_ref().map(|_| "[REDACTED]"),
            )
            .field("token", &self.token.as_ref().map(|_| "[REDACTED]"))
            .field("is_transcoding", &self.is_transcoding)
            .field("needs_transcoding", &self.needs_transcoding)
            .finish_non_exhaustive()
    }
}
