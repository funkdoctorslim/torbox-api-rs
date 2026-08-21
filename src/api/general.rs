use crate::client::TorBoxClient;
use crate::error::{TorBoxError, Result};
use crate::models::{ApiResponse, general::*};

/// Namespace for General operations.
pub struct General<'a> {
    client: &'a TorBoxClient,
}

impl<'a> General<'a> {
    pub(crate) fn new(client: &'a TorBoxClient) -> Self {
        Self { client }
    }

    /// Get current global stats.
    #[tracing::instrument(skip(self))]
    pub async fn get_stats(&self) -> Result<Stats> {
        let url = self.client.base_url().join("stats")?;
        let response = self.client.reqwest_client().get(url).send().await?;
        let status = response.status();
        let body: ApiResponse<Stats> = response.json().await?;
        if !body.success {
            return Err(TorBoxError::Api {
                status: status.as_u16(),
                message: body.error_message(),
            });
        }
        body.data.ok_or_else(|| TorBoxError::Api {
            status: status.as_u16(),
            message: "Missing stats payload".to_string(),
        })
    }

    /// Get 30-day system stats.
    #[tracing::instrument(skip(self))]
    pub async fn get_30day_stats(&self) -> Result<ThirtyDayStats> {
        let url = self.client.base_url().join("stats/30days")?;
        let response = self.client.reqwest_client().get(url).send().await?;
        let status = response.status();
        let body: ApiResponse<ThirtyDayStats> = response.json().await?;
        if !body.success {
            return Err(TorBoxError::Api {
                status: status.as_u16(),
                message: body.error_message(),
            });
        }
        body.data.ok_or_else(|| TorBoxError::Api {
            status: status.as_u16(),
            message: "Missing 30-day stats payload".to_string(),
        })
    }

    /// Get Intercom Hash.
    #[tracing::instrument(skip(self))]
    pub async fn get_intercom_hash(&self) -> Result<IntercomHash> {
        let url = self.client.base_url().join("intercom/hash")?;
        let response = self.client.reqwest_client().get(url).send().await?;
        let status = response.status();
        let body: ApiResponse<IntercomHash> = response.json().await?;
        if !body.success {
            return Err(TorBoxError::Api {
                status: status.as_u16(),
                message: body.error_message(),
            });
        }
        body.data.ok_or_else(|| TorBoxError::Api {
            status: status.as_u16(),
            message: "Missing intercom hash payload".to_string(),
        })
    }

    /// Get speedtest file URLs.
    #[tracing::instrument(skip(self))]
    pub async fn get_speedtest_files(&self) -> Result<Vec<SpeedtestFile>> {
        let url = self.client.base_url().join("speedtest")?;
        let response = self.client.reqwest_client().get(url).send().await?;
        let status = response.status();
        let body: ApiResponse<Vec<SpeedtestFile>> = response.json().await?;
        if !body.success {
            return Err(TorBoxError::Api {
                status: status.as_u16(),
                message: body.error_message(),
            });
        }
        Ok(body.data.unwrap_or_default())
    }

    /// Get JSON changelog.
    #[tracing::instrument(skip(self))]
    pub async fn get_json_changelog(&self) -> Result<Vec<ChangelogItem>> {
        let url = self.client.base_url().join("changelogs/json")?;
        let response = self.client.reqwest_client().get(url).send().await?;
        let status = response.status();
        let body: ApiResponse<Vec<ChangelogItem>> = response.json().await?;
        if !body.success {
            return Err(TorBoxError::Api {
                status: status.as_u16(),
                message: body.error_message(),
            });
        }
        Ok(body.data.unwrap_or_default())
    }

    /// Get RSS changelog.
    #[tracing::instrument(skip(self))]
    pub async fn get_rss_changelog(&self) -> Result<String> {
        let url = self.client.base_url().join("changelogs/rss")?;
        let response = self.client.reqwest_client().get(url).send().await?;
        let status = response.status();
        if !status.is_success() {
            return Err(TorBoxError::Api {
                status: status.as_u16(),
                message: format!("HTTP error {}", status),
            });
        }
        let text = response.text().await?;
        Ok(text)
    }
}
