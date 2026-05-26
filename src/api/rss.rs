use crate::client::TorBoxClient;
use crate::error::{TorBoxError, Result};
use crate::models::ApiResponse;
use crate::models::api_types::*;

/// Namespace for RSS Feeds operations.
pub struct Rss<'a> {
    client: &'a TorBoxClient,
}

impl<'a> Rss<'a> {
    pub(crate) fn new(client: &'a TorBoxClient) -> Self {
        Self { client }
    }

    /// Add RSS Feed
    #[tracing::instrument(skip(self))]
    pub async fn add_rss_feed(&self, payload: Addrss) -> Result<serde_json::Value> {
        let url = self.client.base_url().join("rss/addrss")?;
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

    /// Control RSS Feed
    #[tracing::instrument(skip(self))]
    pub async fn control_rss_feed(&self, payload: Controlrss) -> Result<serde_json::Value> {
        let url = self.client.base_url().join("rss/controlrss")?;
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

    /// Edit RSS Feed
    #[tracing::instrument(skip(self))]
    pub async fn edit_rss_feed(&self, payload: Modifyrss) -> Result<serde_json::Value> {
        let url = self.client.base_url().join("rss/modifyrss")?;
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

    /// Get User RSS Feeds
    #[tracing::instrument(skip(self))]
    pub async fn get_user_rss_feeds(&self) -> Result<serde_json::Value> {
        let url = self.client.base_url().join("rss/getfeeds")?;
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

    /// Get RSS Feed Items
    #[tracing::instrument(skip(self))]
    pub async fn get_rss_feed_items(&self) -> Result<serde_json::Value> {
        let url = self.client.base_url().join("rss/getfeeditems")?;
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
