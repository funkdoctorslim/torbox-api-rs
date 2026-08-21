use crate::error::Result;
use crate::http::HttpClient;
use crate::models::id::JobId;
use crate::models::integrations::{
    DiscordLinkedRolesRequest, ExportTo1FichierRequest, ExportToDropboxRequest,
    ExportToGofileRequest, ExportToGoogleDriveRequest, ExportToOneDriveRequest,
    ExportToPixeldrainRequest, IntegrationJob, OAuthRegisterRequest,
};

/// Namespace for Cloud Integrations and OAuth operations.
pub struct Integrations<'a> {
    pub(crate) http: &'a HttpClient,
}

impl<'a> Integrations<'a> {
    pub(crate) fn new(http: &'a HttpClient) -> Self {
        Self { http }
    }

    /// Retrieve all active and completed cloud integration jobs (`GET /v1/api/integration/jobs`).
    #[tracing::instrument(skip(self))]
    pub async fn list_jobs(&self) -> Result<Vec<IntegrationJob>> {
        let req = self.http.get("integration/jobs")?;
        self.http.execute_json(req).await
    }

    /// Retrieve details of a specific integration job (`GET /v1/api/integration/job/{job_id}`).
    #[tracing::instrument(skip(self))]
    pub async fn get_job(&self, job_id: JobId) -> Result<IntegrationJob> {
        let path = format!("integration/job/{}", job_id.get());
        let req = self.http.get(&path)?;
        self.http.execute_json(req).await
    }

    /// Retrieve integration jobs associated with a content hash (`GET /v1/api/integration/jobs/{hash}`).
    #[tracing::instrument(skip(self))]
    pub async fn get_jobs_by_hash(&self, hash: &str) -> Result<Vec<IntegrationJob>> {
        let path = format!("integration/jobs/{hash}");
        let req = self.http.get(&path)?;
        self.http.execute_json(req).await
    }

    /// Cancel a running integration job (`DELETE /v1/api/integration/job/{job_id}`).
    #[tracing::instrument(skip(self))]
    pub async fn cancel_job(&self, job_id: JobId) -> Result<()> {
        let path = format!("integration/job/{}", job_id.get());
        let req = self.http.delete(&path)?;
        self.http.execute_empty(req).await
    }

    /// Export a download to 1Fichier (`POST /v1/api/integration/1fichier`).
    #[tracing::instrument(skip(self, req))]
    pub async fn export_1fichier(&self, req: ExportTo1FichierRequest) -> Result<serde_json::Value> {
        let http_req = self.http.post("integration/1fichier")?.json(&req);
        self.http.execute_json(http_req).await
    }

    /// Export a download to Dropbox (`POST /v1/api/integration/dropbox`).
    #[tracing::instrument(skip(self, req))]
    pub async fn export_dropbox(&self, req: ExportToDropboxRequest) -> Result<serde_json::Value> {
        let http_req = self.http.post("integration/dropbox")?.json(&req);
        self.http.execute_json(http_req).await
    }

    /// Export a download to Gofile (`POST /v1/api/integration/gofile`).
    #[tracing::instrument(skip(self, req))]
    pub async fn export_gofile(&self, req: ExportToGofileRequest) -> Result<serde_json::Value> {
        let http_req = self.http.post("integration/gofile")?.json(&req);
        self.http.execute_json(http_req).await
    }

    /// Export a download to Google Drive (`POST /v1/api/integration/googledrive`).
    #[tracing::instrument(skip(self, req))]
    pub async fn export_google_drive(
        &self,
        req: ExportToGoogleDriveRequest,
    ) -> Result<serde_json::Value> {
        let http_req = self.http.post("integration/googledrive")?.json(&req);
        self.http.execute_json(http_req).await
    }

    /// Export a download to Microsoft OneDrive (`POST /v1/api/integration/onedrive`).
    #[tracing::instrument(skip(self, req))]
    pub async fn export_onedrive(&self, req: ExportToOneDriveRequest) -> Result<serde_json::Value> {
        let http_req = self.http.post("integration/onedrive")?.json(&req);
        self.http.execute_json(http_req).await
    }

    /// Export a download to Pixeldrain (`POST /v1/api/integration/pixeldrain`).
    #[tracing::instrument(skip(self, req))]
    pub async fn export_pixeldrain(
        &self,
        req: ExportToPixeldrainRequest,
    ) -> Result<serde_json::Value> {
        let http_req = self.http.post("integration/pixeldrain")?.json(&req);
        self.http.execute_json(http_req).await
    }

    /// Retrieve the authenticated OAuth identity info (`GET /v1/api/integration/oauth/me`).
    #[tracing::instrument(skip(self))]
    pub async fn oauth_me(&self) -> Result<serde_json::Value> {
        let req = self.http.get("integration/oauth/me")?;
        self.http.execute_json(req).await
    }

    /// Register OAuth credentials for a cloud provider (`POST /v1/api/integration/oauth/{provider}/register`).
    #[tracing::instrument(skip(self, req))]
    pub async fn oauth_register(&self, provider: &str, req: OAuthRegisterRequest) -> Result<()> {
        let path = format!("integration/oauth/{provider}/register");
        let http_req = self.http.post(&path)?.json(&req);
        self.http.execute_empty(http_req).await
    }

    /// Unregister / disconnect a cloud OAuth provider (`DELETE /v1/api/integration/oauth/{provider}/unregister`).
    #[tracing::instrument(skip(self))]
    pub async fn oauth_unregister(&self, provider: &str) -> Result<()> {
        let path = format!("integration/oauth/{provider}/unregister");
        let http_req = self.http.delete(&path)?;
        self.http.execute_empty(http_req).await
    }

    /// Synchronize Discord Linked Roles status (`POST /v1/api/integration/oauth/discord/linked_roles`).
    #[tracing::instrument(skip(self, req))]
    pub async fn discord_linked_roles(&self, req: DiscordLinkedRolesRequest) -> Result<()> {
        let http_req = self
            .http
            .post("integration/oauth/discord/linked_roles")?
            .json(&req);
        self.http.execute_empty(http_req).await
    }
}
