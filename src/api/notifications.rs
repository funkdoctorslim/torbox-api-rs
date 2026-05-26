use crate::client::TorBoxClient;
use crate::error::{TorBoxError, Result};
use crate::models::ApiResponse;

/// Namespace for Notifications operations.
pub struct Notifications<'a> {
    client: &'a TorBoxClient,
}

impl<'a> Notifications<'a> {
    pub(crate) fn new(client: &'a TorBoxClient) -> Self {
        Self { client }
    }

    /// Get RSS Notification Feed
    #[tracing::instrument(skip(self))]
    pub async fn get_rss_notification_feed(&self) -> Result<serde_json::Value> {
        let url = self.client.base_url().join("notifications/rss")?;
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

    /// Get Notification Feed
    #[tracing::instrument(skip(self))]
    pub async fn get_notification_feed(&self) -> Result<serde_json::Value> {
        let url = self.client.base_url().join("notifications/mynotifications")?;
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

    /// Clear All Notifications
    #[tracing::instrument(skip(self))]
    pub async fn clear_all_notifications(&self, payload: Option<serde_json::Value>) -> Result<serde_json::Value> {
        let url = self.client.base_url().join("notifications/clear")?;
        let mut req = self.client.reqwest_client().post(url);
        if let Some(p) = payload { req = req.json(&p); }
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

    /// Clear Single Notification
    #[tracing::instrument(skip(self))]
    pub async fn clear_single_notification(&self, payload: Option<serde_json::Value>) -> Result<serde_json::Value> {
        let url = self.client.base_url().join("notifications/clear/{{notification_id}}")?;
        let mut req = self.client.reqwest_client().post(url);
        if let Some(p) = payload { req = req.json(&p); }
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

    /// Send Test Notification
    #[tracing::instrument(skip(self))]
    pub async fn send_test_notification(&self, payload: Option<serde_json::Value>) -> Result<serde_json::Value> {
        let url = self.client.base_url().join("notifications/test")?;
        let mut req = self.client.reqwest_client().post(url);
        if let Some(p) = payload { req = req.json(&p); }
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
