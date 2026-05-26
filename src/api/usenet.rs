use crate::client::TorBoxClient;
use crate::error::{TorBoxError, Result};
use crate::models::ApiResponse;
use crate::models::api_types::*;

/// Namespace for Usenet operations.
pub struct Usenet<'a> {
    client: &'a TorBoxClient,
}

impl<'a> Usenet<'a> {
    pub(crate) fn new(client: &'a TorBoxClient) -> Self {
        Self { client }
    }

    /// Create Usenet Download
    #[tracing::instrument(skip(self))]
    pub async fn create_usenet_download(&self, payload: CreateUsenetPayload) -> Result<serde_json::Value> {
        let url = self.client.base_url().join("usenet/createusenetdownload")?;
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

    /// Control Usenet Download
    #[tracing::instrument(skip(self))]
    pub async fn control_usenet_download(&self, payload: Controlusenetdownload) -> Result<serde_json::Value> {
        let url = self.client.base_url().join("usenet/controlusenetdownload")?;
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

    /// Request Download Link
    #[tracing::instrument(skip(self))]
    pub async fn request_download_link(&self) -> Result<serde_json::Value> {
        let url = self.client.base_url().join("usenet/requestdl")?;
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

    /// Get Usenet List
    #[tracing::instrument(skip(self))]
    pub async fn get_usenet_list(&self) -> Result<Vec<serde_json::Value>> {
        let url = self.client.base_url().join("usenet/mylist")?;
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

    /// Get Usenet Cached Availability
    #[tracing::instrument(skip(self))]
    pub async fn get_usenet_cached_availability(&self) -> Result<serde_json::Value> {
        let url = self.client.base_url().join("usenet/checkcached")?;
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

    /// Get Usenet Cached Availability Batch
    #[tracing::instrument(skip(self))]
    pub async fn get_usenet_cached_availability_batch(&self, payload: Option<serde_json::Value>) -> Result<serde_json::Value> {
        let url = self.client.base_url().join("usenet/checkcached")?;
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

    /// Edit Usenet Item
    #[tracing::instrument(skip(self))]
    pub async fn edit_usenet_item(&self, payload: Editusenetdownload) -> Result<serde_json::Value> {
        let url = self.client.base_url().join("usenet/editusenetdownload")?;
        let mut req = self.client.reqwest_client().put(url);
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
