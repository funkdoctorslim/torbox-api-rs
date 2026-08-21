use crate::error::{Result, TorBoxError};
use crate::http::HttpClient;
use crate::models::stream::{CreateStreamOptions, GetStreamDataOptions, StreamInfo};

/// Namespace for Media Streaming operations.
pub struct Stream<'a> {
    pub(crate) http: &'a HttpClient,
}

impl<'a> Stream<'a> {
    pub(crate) fn new(http: &'a HttpClient) -> Self {
        Self { http }
    }

    /// Create or prepare a media stream link for an item (`GET /v1/api/stream/createstream`).
    #[tracing::instrument(skip(self))]
    pub async fn create_stream(
        &self,
        id: u64,
        opts: CreateStreamOptions<'_>,
    ) -> Result<serde_json::Value> {
        let mut url = self.http.url("stream/createstream")?;
        {
            let mut pairs = url.query_pairs_mut();
            pairs.append_pair("id", &id.to_string());
            if let Some(file_id) = opts.file_id {
                pairs.append_pair("file_id", &file_id.get().to_string());
            }
            if let Some(stream_type) = opts.stream_type {
                pairs.append_pair("type", stream_type);
            }
            if let Some(sub) = opts.chosen_subtitle_index {
                pairs.append_pair("chosen_subtitle_index", &sub.to_string());
            }
            if let Some(audio) = opts.chosen_audio_index {
                pairs.append_pair("chosen_audio_index", &audio.to_string());
            }
            if let Some(res) = opts.chosen_resolution_index {
                pairs.append_pair("chosen_resolution_index", &res.to_string());
            }
            if let Some(scrobble) = opts.scrobbling_enabled {
                pairs.append_pair("scrobbling_enabled", &scrobble.to_string());
            }
        }

        let req = self.http.get_url(url);
        self.http.execute_json(req).await
    }

    /// Retrieve detailed streaming and track metadata (`GET /v1/api/stream/getstreamdata`).
    ///
    /// Per TorBox API specification, this is a GET request parameterized with tokens and indices.
    #[tracing::instrument(skip(self, presigned_token))]
    pub async fn get_stream_data(
        &self,
        presigned_token: &str,
        opts: GetStreamDataOptions,
    ) -> Result<StreamInfo> {
        let token = self.http.api_key().ok_or_else(|| {
            TorBoxError::Config("API key is required to query stream data".to_string())
        })?;

        let mut url = self.http.url("stream/getstreamdata")?;
        {
            let mut pairs = url.query_pairs_mut();
            pairs.append_pair("token", token.as_str());
            pairs.append_pair("presigned_token", presigned_token);
            if let Some(sub) = opts.chosen_subtitle_index {
                pairs.append_pair("chosen_subtitle_index", &sub.to_string());
            }
            if let Some(audio) = opts.chosen_audio_index {
                pairs.append_pair("chosen_audio_index", &audio.to_string());
            }
            if let Some(res) = opts.chosen_resolution_index {
                pairs.append_pair("chosen_resolution_index", &res.to_string());
            }
        }

        let req = self.http.get_url(url);
        self.http.execute_json(req).await
    }
}
