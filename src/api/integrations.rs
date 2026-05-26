use crate::client::TorBoxClient;
use crate::error::{TorBoxError, Result};
use crate::models::ApiResponse;

/// Namespace for Integrations operations.
pub struct Integrations<'a> {
    client: &'a TorBoxClient,
}

impl<'a> Integrations<'a> {
    pub(crate) fn new(client: &'a TorBoxClient) -> Self {
        Self { client }
    }

    /// Get All Jobs
    #[tracing::instrument(skip(self))]
    pub async fn get_all_jobs(&self) -> Result<serde_json::Value> {
        let url = self.client.base_url().join("integration/jobs")?;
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

    /// Get Specific Job
    #[tracing::instrument(skip(self))]
    pub async fn get_specific_job(&self) -> Result<serde_json::Value> {
        let url = self.client.base_url().join("integration/job/{{job_id}}")?;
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

    /// Get All Jobs By Hash
    #[tracing::instrument(skip(self))]
    pub async fn get_all_jobs_by_hash(&self) -> Result<serde_json::Value> {
        let url = self.client.base_url().join("integration/jobs/{{hash}}")?;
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

    /// Cancel Specific Job
    #[tracing::instrument(skip(self))]
    pub async fn cancel_specific_job(&self, payload: Option<serde_json::Value>) -> Result<serde_json::Value> {
        let url = self.client.base_url().join("integration/job/{{job_id}}")?;
        let mut req = self.client.reqwest_client().delete(url);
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
