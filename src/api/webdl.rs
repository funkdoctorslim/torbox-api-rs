use crate::client::TorBoxClient;
use crate::error::{TorBoxError, Result};
use crate::models::{ApiResponse, webdl::WebDownload};
use reqwest::multipart;
use serde::Serialize;
use typed_builder::TypedBuilder;

/// Actions that can be performed on a web download.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum WebDlAction {
    Pause,
    Resume,
    Delete,
    Reannounce,
}

/// The target of a control action.
#[derive(Debug, Clone)]
pub enum WebDlControlTarget {
    Id(u64),
    All,
}

/// Request builder for creating a web download.
#[derive(TypedBuilder, Debug)]
pub struct CreateWebDlRequest {
    /// The link to the file.
    pub link: String,

    /// Optional password if the file requires it.
    #[builder(default, setter(into, strip_option))]
    pub password: Option<String>,

    /// Optional name for the download.
    #[builder(default, setter(into, strip_option))]
    pub name: Option<String>,

    /// Instantly queue this download (bypassed on free plan).
    #[builder(default, setter(strip_option))]
    pub as_queued: Option<bool>,

    /// Only add if cached.
    #[builder(default, setter(strip_option))]
    pub add_only_if_cached: Option<bool>,
}

/// Namespace for Web Downloads operations.
pub struct WebDl<'a> {
    client: &'a TorBoxClient,
}

impl<'a> WebDl<'a> {
    pub(crate) fn new(client: &'a TorBoxClient) -> Self {
        Self { client }
    }

    /// Retrieve all of your web downloads.
    #[tracing::instrument(skip(self))]
    pub async fn list(&self, bypass_cache: Option<bool>) -> Result<Vec<WebDownload>> {
        let mut url = self.client.base_url().join("webdl/mylist")?;
        
        if let Some(bypass) = bypass_cache {
            url.query_pairs_mut().append_pair("bypass_cache", &bypass.to_string());
        }

        let response = self.client.reqwest_client()
            .get(url)
            .send()
            .await?;
            
        let status = response.status();
        let body: ApiResponse<Vec<WebDownload>> = response.json().await?;

        if !body.success {
            return Err(TorBoxError::Api {
                status: status.as_u16(),
                message: body.error_message(),
            });
        }

        Ok(body.data.unwrap_or_default())
    }

    /// Create a new web download.
    #[tracing::instrument(skip(self))]
    pub async fn create(&self, req: CreateWebDlRequest) -> Result<crate::models::webdl::CreateWebDlResponse> {
        let url = self.client.base_url().join("webdl/createwebdownload")?;
        
        let mut form = multipart::Form::new().text("link", req.link);
        
        if let Some(password) = req.password {
            form = form.text("password", password);
        }
        
        if let Some(name) = req.name {
            form = form.text("name", name);
        }

        if let Some(as_queued) = req.as_queued {
            form = form.text("as_queued", as_queued.to_string());
        }

        if let Some(add_only_if_cached) = req.add_only_if_cached {
            form = form.text("add_only_if_cached", add_only_if_cached.to_string());
        }

        let response = self.client.reqwest_client()
            .post(url)
            .multipart(form)
            .send()
            .await?;

        let status = response.status();
        let body: ApiResponse<crate::models::webdl::CreateWebDlResponse> = response.json().await?;

        if !body.success {
            return Err(TorBoxError::Api {
                status: status.as_u16(),
                message: body.error_message(),
            });
        }

        body.data.ok_or_else(|| TorBoxError::Api {
            status: status.as_u16(),
            message: "API reported success but returned no web download data".to_string(),
        })
    }

    /// Control the state of a web download.
    #[tracing::instrument(skip(self))]
    pub async fn control(&self, target: WebDlControlTarget, action: WebDlAction) -> Result<()> {
        let url = self.client.base_url().join("webdl/controlwebdownload")?;
        
        #[derive(Serialize)]
        struct ControlReq {
            #[serde(skip_serializing_if = "Option::is_none")]
            webdl_id: Option<u64>,
            #[serde(rename = "operation")]
            action: WebDlAction,
            #[serde(skip_serializing_if = "Option::is_none")]
            all: Option<bool>,
        }

        let (webdl_id, all) = match target {
            WebDlControlTarget::Id(id) => (Some(id), None),
            WebDlControlTarget::All => (None, Some(true)),
        };

        let response = self.client.reqwest_client()
            .post(url)
            .json(&ControlReq { webdl_id, action, all })
            .send()
            .await?;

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

    /// Async create a new web download.
    #[tracing::instrument(skip(self))]
    pub async fn async_create(&self, req: CreateWebDlRequest) -> Result<crate::models::webdl::CreateWebDlResponse> {
        let url = self.client.base_url().join("webdl/asynccreatewebdownload")?;
        
        let mut form = multipart::Form::new().text("link", req.link);
        
        if let Some(password) = req.password {
            form = form.text("password", password);
        }
        
        if let Some(name) = req.name {
            form = form.text("name", name);
        }

        if let Some(as_queued) = req.as_queued {
            form = form.text("as_queued", as_queued.to_string());
        }

        if let Some(add_only_if_cached) = req.add_only_if_cached {
            form = form.text("add_only_if_cached", add_only_if_cached.to_string());
        }

        let response = self.client.reqwest_client()
            .post(url)
            .multipart(form)
            .send()
            .await?;

        let status = response.status();
        let body: ApiResponse<crate::models::webdl::CreateWebDlResponse> = response.json().await?;

        if !body.success {
            return Err(TorBoxError::Api {
                status: status.as_u16(),
                message: body.error_message(),
            });
        }

        body.data.ok_or_else(|| TorBoxError::Api {
            status: status.as_u16(),
            message: "API reported success but returned no web download data".to_string(),
        })
    }

    /// Request a download link for a web download file.
    #[tracing::instrument(skip(self))]
    pub async fn request_dl(
        &self,
        web_id: u64,
        file_ids: Vec<u64>,
        zip_link: Option<bool>,
        user_ip: Option<&str>,
        redirect: Option<bool>,
        append_name: Option<bool>,
    ) -> Result<String> {
        let mut url = self.client.base_url().join("webdl/requestdl")?;
        url.query_pairs_mut().append_pair("token", self.client.token());
        url.query_pairs_mut().append_pair("web_id", &web_id.to_string());
        
        for fid in file_ids {
            url.query_pairs_mut().append_pair("file_id", &fid.to_string());
        }
        if let Some(zip) = zip_link {
            url.query_pairs_mut().append_pair("zip_link", &zip.to_string());
        }
        if let Some(ip) = user_ip {
            url.query_pairs_mut().append_pair("user_ip", ip);
        }
        if let Some(r) = redirect {
            url.query_pairs_mut().append_pair("redirect", &r.to_string());
        }
        if let Some(a) = append_name {
            url.query_pairs_mut().append_pair("append_name", &a.to_string());
        }

        let response = self.client.reqwest_client()
            .get(url)
            .send()
            .await?;

        let status = response.status();

        if status.is_redirection() {
            if let Some(loc) = response.headers().get(reqwest::header::LOCATION) {
                if let Ok(loc_str) = loc.to_str() {
                    return Ok(loc_str.to_string());
                }
            }
            return Err(TorBoxError::Api {
                status: status.as_u16(),
                message: "Redirected without a valid Location header".to_string(),
            });
        }

        let body: ApiResponse<serde_json::Value> = response.json().await?;

        if !body.success {
            return Err(TorBoxError::Api {
                status: status.as_u16(),
                message: body.error_message(),
            });
        }

        if let Some(data) = body.data {
            if let Some(s) = data.as_str() {
                return Ok(s.to_string());
            } else {
                return Ok(data.to_string());
            }
        }

        Err(TorBoxError::Api {
            status: status.as_u16(),
            message: "No data in response".to_string(),
        })
    }

    /// Check cached availability of web downloads by hash.
    #[tracing::instrument(skip(self))]
    pub async fn check_cached(
        &self,
        hashes: Vec<String>,
        format: &str,
        list_files: bool,
    ) -> Result<serde_json::Value> {
        let mut url = self.client.base_url().join("webdl/checkcached")?;
        url.query_pairs_mut()
            .append_pair("format", format)
            .append_pair("list_files", &list_files.to_string());

        #[derive(Serialize)]
        struct CheckReq {
            hashes: Vec<String>,
        }

        let response = self.client.reqwest_client()
            .post(url)
            .json(&CheckReq { hashes })
            .send()
            .await?;

        let status = response.status();
        let body: ApiResponse<serde_json::Value> = response.json().await?;

        if !body.success {
            return Err(TorBoxError::Api {
                status: status.as_u16(),
                message: body.error_message(),
            });
        }

        Ok(body.data.unwrap_or_default())
    }

    /// Get a list of supported hosters.
    #[tracing::instrument(skip(self))]
    pub async fn hosters(&self) -> Result<serde_json::Value> {
        let url = self.client.base_url().join("webdl/hosters")?;
        
        let response = self.client.reqwest_client()
            .get(url)
            .send()
            .await?;
            
        let status = response.status();
        let body: ApiResponse<serde_json::Value> = response.json().await?;

        if !body.success {
            return Err(TorBoxError::Api {
                status: status.as_u16(),
                message: body.error_message(),
            });
        }

        Ok(body.data.unwrap_or_default())
    }

    /// Edit a web download.
    #[tracing::instrument(skip(self))]
    pub async fn edit(&self, webdl_id: u64, name: Option<&str>, tags: Option<Vec<String>>, alternative_hashes: Option<Vec<String>>) -> Result<()> {
        let url = self.client.base_url().join("webdl/editwebdownload")?;
        
        #[derive(Serialize)]
        struct EditReq<'a> {
            webdl_id: u64,
            #[serde(skip_serializing_if = "Option::is_none")]
            name: Option<&'a str>,
            #[serde(skip_serializing_if = "Option::is_none")]
            tags: Option<Vec<String>>,
            #[serde(skip_serializing_if = "Option::is_none")]
            alternative_hashes: Option<Vec<String>>,
        }

        let response = self.client.reqwest_client()
            .put(url)
            .json(&EditReq { webdl_id, name, tags, alternative_hashes })
            .send()
            .await?;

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
