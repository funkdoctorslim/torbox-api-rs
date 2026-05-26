use crate::client::TorBoxClient;
use crate::error::{TorBoxError, Result};
use crate::models::ApiResponse;

/// Namespace for General operations.
pub struct General<'a> {
    client: &'a TorBoxClient,
}

impl<'a> General<'a> {
    pub(crate) fn new(client: &'a TorBoxClient) -> Self {
        Self { client }
    }

    /// Get Stats
    #[tracing::instrument(skip(self))]
    pub async fn get_stats(&self) -> Result<serde_json::Value> {
        let url = self.client.base_url().join("stats")?;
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

    /// Get Changelogs RSS Feed
    #[tracing::instrument(skip(self))]
    pub async fn get_changelogs_rss_feed(&self) -> Result<serde_json::Value> {
        let url = self.client.base_url().join("changelogs/rss")?;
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

    /// Get Changelogs JSON
    #[tracing::instrument(skip(self))]
    pub async fn get_changelogs_json(&self) -> Result<serde_json::Value> {
        let url = self.client.base_url().join("changelogs/json")?;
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

    /// Get Speedtest Files
    #[tracing::instrument(skip(self))]
    pub async fn get_speedtest_files(&self) -> Result<serde_json::Value> {
        let url = self.client.base_url().join("speedtest")?;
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
