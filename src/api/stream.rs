use crate::client::TorBoxClient;
use crate::error::{TorBoxError, Result};
use crate::models::{ApiResponse, stream::*};

/// Namespace for Stream operations.
pub struct Stream<'a> {
    client: &'a TorBoxClient,
}

impl<'a> Stream<'a> {
    pub(crate) fn new(client: &'a TorBoxClient) -> Self {
        Self { client }
    }

    /// Create Stream URL.
    #[tracing::instrument(skip(self))]
    pub async fn create_stream(&self, id: u64, file_id: u64, stream_type: Option<&str>) -> Result<String> {
        let mut url = self.client.base_url().join("stream/createstream")?;
        url.query_pairs_mut().append_pair("id", &id.to_string());
        url.query_pairs_mut().append_pair("file_id", &file_id.to_string());
        if let Some(st) = stream_type {
            url.query_pairs_mut().append_pair("type", st);
        }
        let response = self.client.reqwest_client().get(url).send().await?;
        let status = response.status();
        let body: ApiResponse<String> = response.json().await?;
        if !body.success {
            return Err(TorBoxError::Api {
                status: status.as_u16(),
                message: body.error_message(),
            });
        }
        body.data.ok_or_else(|| TorBoxError::Api {
            status: status.as_u16(),
            message: "Missing stream URL response".to_string(),
        })
    }

    /// Get Stream Data.
    #[tracing::instrument(skip(self))]
    pub async fn get_stream_data(&self, id: u64, file_id: u64, stream_type: Option<&str>) -> Result<StreamData> {
        let mut url = self.client.base_url().join("stream/getstreamdata")?;
        url.query_pairs_mut().append_pair("id", &id.to_string());
        url.query_pairs_mut().append_pair("file_id", &file_id.to_string());
        if let Some(st) = stream_type {
            url.query_pairs_mut().append_pair("type", st);
        }
        let response = self.client.reqwest_client().get(url).send().await?;
        let status = response.status();
        let body: ApiResponse<StreamData> = response.json().await?;
        if !body.success {
            return Err(TorBoxError::Api {
                status: status.as_u16(),
                message: body.error_message(),
            });
        }
        body.data.ok_or_else(|| TorBoxError::Api {
            status: status.as_u16(),
            message: "Missing stream data response".to_string(),
        })
    }
}
