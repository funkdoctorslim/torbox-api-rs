use crate::client::TorBoxClient;
use crate::error::{TorBoxError, Result};
use crate::models::ApiResponse;
use crate::models::api_types::*;

/// Namespace for Queued operations.
pub struct Queued<'a> {
    client: &'a TorBoxClient,
}

impl<'a> Queued<'a> {
    pub(crate) fn new(client: &'a TorBoxClient) -> Self {
        Self { client }
    }

    /// Get Queued Downloads
    #[tracing::instrument(skip(self))]
    pub async fn get_queued_downloads(&self) -> Result<Vec<serde_json::Value>> {
        let url = self.client.base_url().join("queued/getqueued")?;
        let response = self.client.reqwest_client().get(url).send().await?;
        let status = response.status();
        let body: ApiResponse<Vec<serde_json::Value>> = response.json().await?;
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

    /// Control Queued Downloads
    #[tracing::instrument(skip(self))]
    pub async fn control_queued_downloads(&self, payload: Controlqueueddownload) -> Result<serde_json::Value> {
        let url = self.client.base_url().join("queued/controlqueued")?;
        let mut req = self.client.reqwest_client().post(url);
        req = req.json(&payload);
        let response = req.send().await?;
        let status = response.status();
        let body: ApiResponse<serde_json::Value> = response.json().await?;
        if !body.success {
            return Err(TorBoxError::Api {
                status: status.as_u16(),
                message: body.error_message(),
            });
        }
        Ok(body.data.unwrap_or_else(|| {
            panic!("Missing data payload but request succeeded")
        }))
    }
}
