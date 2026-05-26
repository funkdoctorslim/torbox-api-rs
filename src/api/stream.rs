use crate::client::TorBoxClient;
use crate::error::{TorBoxError, Result};
use crate::models::ApiResponse;

/// Namespace for Stream operations.
pub struct Stream<'a> {
    client: &'a TorBoxClient,
}

impl<'a> Stream<'a> {
    pub(crate) fn new(client: &'a TorBoxClient) -> Self {
        Self { client }
    }

    /// Create Stream
    #[tracing::instrument(skip(self))]
    pub async fn create_stream(&self) -> Result<serde_json::Value> {
        let url = self.client.base_url().join("stream/createstream")?;
        let response = self.client.reqwest_client().get(url).send().await?;
        let status = response.status();
        let body: ApiResponse<serde_json::Value> = response.json().await?;
        if !body.success {
            return Err(TorBoxError::Api {
                status: status.as_u16(),
                message: body.error_message(),
            });
        }
        body.data.ok_or_else(|| TorBoxError::Api {
            status: status.as_u16(),
            message: "Missing data payload".to_string()
        })
    }

    /// Get Stream Data
    #[tracing::instrument(skip(self))]
    pub async fn get_stream_data(&self) -> Result<serde_json::Value> {
        let url = self.client.base_url().join("stream/getstreamdata")?;
        let response = self.client.reqwest_client().get(url).send().await?;
        let status = response.status();
        let body: ApiResponse<serde_json::Value> = response.json().await?;
        if !body.success {
            return Err(TorBoxError::Api {
                status: status.as_u16(),
                message: body.error_message(),
            });
        }
        body.data.ok_or_else(|| TorBoxError::Api {
            status: status.as_u16(),
            message: "Missing data payload".to_string()
        })
    }
}
