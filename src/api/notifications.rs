use crate::client::TorBoxClient;
use crate::error::{TorBoxError, Result};
use crate::models::{ApiResponse, notifications::*};

/// Namespace for Notifications operations.
pub struct Notifications<'a> {
    client: &'a TorBoxClient,
}

impl<'a> Notifications<'a> {
    pub(crate) fn new(client: &'a TorBoxClient) -> Self {
        Self { client }
    }

    /// Get current notifications.
    #[tracing::instrument(skip(self))]
    pub async fn get_notifications(&self) -> Result<Vec<NotificationItem>> {
        let url = self.client.base_url().join("notifications/mynotifications")?;
        let response = self.client.reqwest_client().get(url).send().await?;
        let status = response.status();
        let body: ApiResponse<Vec<NotificationItem>> = response.json().await?;
        if !body.success {
            return Err(TorBoxError::Api {
                status: status.as_u16(),
                message: body.error_message(),
            });
        }
        Ok(body.data.unwrap_or_default())
    }

    /// Get RSS notifications.
    #[tracing::instrument(skip(self))]
    pub async fn get_rss_notifications(&self) -> Result<Vec<NotificationRssItem>> {
        let url = self.client.base_url().join("notifications/rss")?;
        let response = self.client.reqwest_client().get(url).send().await?;
        let status = response.status();
        let body: ApiResponse<Vec<NotificationRssItem>> = response.json().await?;
        if !body.success {
            return Err(TorBoxError::Api {
                status: status.as_u16(),
                message: body.error_message(),
            });
        }
        Ok(body.data.unwrap_or_default())
    }

    /// Clear all notifications.
    #[tracing::instrument(skip(self))]
    pub async fn clear_all_notifications(&self) -> Result<()> {
        let url = self.client.base_url().join("notifications/clear")?;
        let response = self.client.reqwest_client().post(url).send().await?;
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

    /// Clear a specific notification by ID.
    #[tracing::instrument(skip(self))]
    pub async fn clear_notification(&self, notification_id: u64) -> Result<()> {
        let path = format!("notifications/clear/{}", notification_id);
        let url = self.client.base_url().join(&path)?;
        let response = self.client.reqwest_client().post(url).send().await?;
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

    /// Trigger a test notification.
    #[tracing::instrument(skip(self))]
    pub async fn test_notification(&self) -> Result<()> {
        let url = self.client.base_url().join("notifications/test")?;
        let response = self.client.reqwest_client().post(url).send().await?;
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
