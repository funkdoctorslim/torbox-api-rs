use crate::client::TorBoxClient;
use crate::error::{TorBoxError, Result};
use crate::models::{ApiResponse, integrations::*};

/// Namespace for Integrations operations.
pub struct Integrations<'a> {
    client: &'a TorBoxClient,
}

impl<'a> Integrations<'a> {
    pub(crate) fn new(client: &'a TorBoxClient) -> Self {
        Self { client }
    }

    /// Get all integration jobs.
    #[tracing::instrument(skip(self))]
    pub async fn get_all_jobs(&self) -> Result<Vec<JobStatus>> {
        let url = self.client.base_url().join("integration/jobs")?;
        let response = self.client.reqwest_client().get(url).send().await?;
        let status = response.status();
        let body: ApiResponse<Vec<JobStatus>> = response.json().await?;
        if !body.success {
            return Err(TorBoxError::Api {
                status: status.as_u16(),
                message: body.error_message(),
            });
        }
        Ok(body.data.unwrap_or_default())
    }

    /// Get status for a specific job by job_id.
    #[tracing::instrument(skip(self))]
    pub async fn get_specific_job(&self, job_id: u64) -> Result<JobStatus> {
        let path = format!("integration/job/{}", job_id);
        let url = self.client.base_url().join(&path)?;
        let response = self.client.reqwest_client().get(url).send().await?;
        let status = response.status();
        let body: ApiResponse<JobStatus> = response.json().await?;
        if !body.success {
            return Err(TorBoxError::Api {
                status: status.as_u16(),
                message: body.error_message(),
            });
        }
        body.data.ok_or_else(|| TorBoxError::Api {
            status: status.as_u16(),
            message: "Missing job status payload".to_string(),
        })
    }

    /// Get all jobs by download hash.
    #[tracing::instrument(skip(self))]
    pub async fn get_all_jobs_by_hash(&self, hash: &str) -> Result<Vec<JobStatus>> {
        let path = format!("integration/jobs/{}", hash);
        let url = self.client.base_url().join(&path)?;
        let response = self.client.reqwest_client().get(url).send().await?;
        let status = response.status();
        let body: ApiResponse<Vec<JobStatus>> = response.json().await?;
        if !body.success {
            return Err(TorBoxError::Api {
                status: status.as_u16(),
                message: body.error_message(),
            });
        }
        Ok(body.data.unwrap_or_default())
    }

    /// Cancel a specific job by job_id.
    #[tracing::instrument(skip(self))]
    pub async fn cancel_specific_job(&self, job_id: u64) -> Result<()> {
        let path = format!("integration/job/{}", job_id);
        let url = self.client.base_url().join(&path)?;
        let response = self.client.reqwest_client().delete(url).send().await?;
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

    /// Export download to Google Drive.
    #[tracing::instrument(skip(self, req))]
    pub async fn export_to_googledrive(&self, req: CloudExportRequest) -> Result<CloudExportResponse> {
        self.post_cloud_export("integration/googledrive", req).await
    }

    /// Export download to Dropbox.
    #[tracing::instrument(skip(self, req))]
    pub async fn export_to_dropbox(&self, req: CloudExportRequest) -> Result<CloudExportResponse> {
        self.post_cloud_export("integration/dropbox", req).await
    }

    /// Export download to OneDrive.
    #[tracing::instrument(skip(self, req))]
    pub async fn export_to_onedrive(&self, req: CloudExportRequest) -> Result<CloudExportResponse> {
        self.post_cloud_export("integration/onedrive", req).await
    }

    /// Export download to Gofile.
    #[tracing::instrument(skip(self, req))]
    pub async fn export_to_gofile(&self, req: CloudExportRequest) -> Result<CloudExportResponse> {
        self.post_cloud_export("integration/gofile", req).await
    }

    /// Export download to 1Fichier.
    #[tracing::instrument(skip(self, req))]
    pub async fn export_to_1fichier(&self, req: CloudExportRequest) -> Result<CloudExportResponse> {
        self.post_cloud_export("integration/1fichier", req).await
    }

    /// Export download to Pixeldrain.
    #[tracing::instrument(skip(self, req))]
    pub async fn export_to_pixeldrain(&self, req: CloudExportRequest) -> Result<CloudExportResponse> {
        self.post_cloud_export("integration/pixeldrain", req).await
    }

    async fn post_cloud_export(&self, endpoint: &str, req: CloudExportRequest) -> Result<CloudExportResponse> {
        let url = self.client.base_url().join(endpoint)?;
        let response = self.client.reqwest_client().post(url).json(&req).send().await?;
        let status = response.status();
        let body: ApiResponse<CloudExportResponse> = response.json().await?;
        if !body.success {
            return Err(TorBoxError::Api {
                status: status.as_u16(),
                message: body.error_message(),
            });
        }
        body.data.ok_or_else(|| TorBoxError::Api {
            status: status.as_u16(),
            message: "Missing export response data".to_string(),
        })
    }

    /// Get current OAuth integrations.
    #[tracing::instrument(skip(self))]
    pub async fn get_oauth_integrations(&self) -> Result<Vec<OAuthIntegration>> {
        let url = self.client.base_url().join("integration/oauth/me")?;
        let response = self.client.reqwest_client().get(url).send().await?;
        let status = response.status();
        let body: ApiResponse<Vec<OAuthIntegration>> = response.json().await?;
        if !body.success {
            return Err(TorBoxError::Api {
                status: status.as_u16(),
                message: body.error_message(),
            });
        }
        Ok(body.data.unwrap_or_default())
    }

    /// Unregister an OAuth provider integration.
    #[tracing::instrument(skip(self, provider))]
    pub async fn unregister_oauth(&self, provider: &str) -> Result<()> {
        let path = format!("integration/oauth/{}/unregister", provider);
        let url = self.client.base_url().join(&path)?;
        let response = self.client.reqwest_client().delete(url).send().await?;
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

    /// Get linked Discord roles.
    #[tracing::instrument(skip(self))]
    pub async fn get_linked_discord_roles(&self) -> Result<serde_json::Value> {
        let url = self.client.base_url().join("integration/oauth/discord/linked_roles")?;
        let response = self.client.reqwest_client().post(url).send().await?;
        let status = response.status();
        let body: ApiResponse<serde_json::Value> = response.json().await?;
        if !body.success {
            return Err(TorBoxError::Api {
                status: status.as_u16(),
                message: body.error_message(),
            });
        }
        Ok(body.data.unwrap_or(serde_json::Value::Null))
    }
}
