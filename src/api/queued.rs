use crate::client::TorBoxClient;
use crate::error::{TorBoxError, Result};
use crate::models::{ApiResponse, queued::*};
use serde::Serialize;

/// Namespace for Queued operations.
pub struct Queued<'a> {
    client: &'a TorBoxClient,
}

impl<'a> Queued<'a> {
    pub(crate) fn new(client: &'a TorBoxClient) -> Self {
        Self { client }
    }

    /// Get all Queued downloads.
    #[tracing::instrument(skip(self))]
    pub async fn get_queued(&self) -> Result<Vec<QueuedDownload>> {
        let url = self.client.base_url().join("queued/getqueued")?;
        let response = self.client.reqwest_client().get(url).send().await?;
        let status = response.status();
        let body: ApiResponse<Vec<QueuedDownload>> = response.json().await?;
        if !body.success {
            return Err(TorBoxError::Api {
                status: status.as_u16(),
                message: body.error_message(),
            });
        }
        Ok(body.data.unwrap_or_default())
    }

    /// Control Queued downloads.
    #[tracing::instrument(skip(self))]
    pub async fn control_queued(&self, queued_id: u64, operation: &str) -> Result<()> {
        let url = self.client.base_url().join("queued/controlqueued")?;
        #[derive(Serialize)]
        struct ControlReq<'a> {
            queued_id: u64,
            operation: &'a str,
        }
        let response = self.client.reqwest_client().post(url).json(&ControlReq { queued_id, operation }).send().await?;
        let status = response.status();
        let body: ApiResponse<serde_json::Value> = response.json().await?;
        if !body.success {
            return Err(TorBoxError::Api {
                status: status.as_u16(),
                message: body.error_message(),
            });
        }
        Ok(())
    }
}
