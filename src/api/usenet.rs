use crate::client::TorBoxClient;
use crate::error::{TorBoxError, Result};
use crate::models::{ApiResponse, usenet::*};
use reqwest::multipart;
use serde::Serialize;
use typed_builder::TypedBuilder;

/// Actions that can be performed on a Usenet download.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum UsenetAction {
    Pause,
    Resume,
    Delete,
}

/// The target of a Usenet control action.
#[derive(Debug, Clone)]
pub enum UsenetControlTarget {
    Id(u64),
    All,
}

/// The source for creating a new Usenet download.
#[derive(Debug, Clone)]
pub enum UsenetSource {
    /// An accessible link to an NZB file.
    Link(String),
    /// A raw `.nzb` file. (Filename, File Content)
    File { name: String, content: Vec<u8> },
}

/// Request builder for creating a Usenet download.
#[derive(TypedBuilder, Debug)]
pub struct CreateUsenetRequest {
    /// The source of the NZB (Link or File).
    pub source: UsenetSource,

    /// Optional name for the Usenet download.
    #[builder(default, setter(into, strip_option))]
    pub name: Option<String>,

    /// Password to send to Usenet client for RAR extraction.
    #[builder(default, setter(into, strip_option))]
    pub password: Option<String>,

    /// Post processing option (default is -1).
    #[builder(default, setter(strip_option))]
    pub post_processing: Option<i32>,

    /// Instantly queue this download.
    #[builder(default, setter(strip_option))]
    pub as_queued: Option<bool>,

    /// Only add if cached.
    #[builder(default, setter(strip_option))]
    pub add_only_if_cached: Option<bool>,
}

/// Request options for editing a Usenet download.
#[derive(TypedBuilder, Debug)]
pub struct EditUsenetRequest {
    pub usenet_download_id: u64,
    #[builder(default, setter(into, strip_option))]
    pub name: Option<String>,
    #[builder(default, setter(strip_option))]
    pub tags: Option<Vec<String>>,
    #[builder(default, setter(strip_option))]
    pub alternative_hashes: Option<Vec<String>>,
}

/// Options for requesting a Usenet download link.
#[derive(TypedBuilder, Debug, Default)]
pub struct RequestUsenetDlOptions<'a> {
    #[builder(default)]
    pub file_ids: Vec<u64>,

    #[builder(default, setter(strip_option))]
    pub zip_link: Option<bool>,

    #[builder(default, setter(strip_option))]
    pub user_ip: Option<&'a str>,

    #[builder(default, setter(strip_option))]
    pub redirect: Option<bool>,

    #[builder(default, setter(strip_option))]
    pub append_name: Option<bool>,
}

/// Namespace for Usenet operations.
pub struct Usenet<'a> {
    client: &'a TorBoxClient,
}

impl<'a> Usenet<'a> {
    pub(crate) fn new(client: &'a TorBoxClient) -> Self {
        Self { client }
    }

    /// Retrieve all of your Usenet downloads.
    #[tracing::instrument(skip(self))]
    pub async fn list(&self, bypass_cache: Option<bool>) -> Result<Vec<UsenetDownload>> {
        let mut url = self.client.base_url().join("usenet/mylist")?;
        
        if let Some(bypass) = bypass_cache {
            url.query_pairs_mut().append_pair("bypass_cache", &bypass.to_string());
        }

        let response = self.client.reqwest_client()
            .get(url)
            .send()
            .await?;

        let status = response.status();
        let body: ApiResponse<Vec<UsenetDownload>> = response.json().await?;

        if !body.success {
            return Err(TorBoxError::Api {
                status: status.as_u16(),
                message: body.error_message(),
            });
        }

        Ok(body.data.unwrap_or_default())
    }

    /// Create a new Usenet download.
    #[tracing::instrument(skip(self, req))]
    pub async fn create(&self, req: CreateUsenetRequest) -> Result<CreateUsenetResponse> {
        let url = self.client.base_url().join("usenet/createusenetdownload")?;
        let form = self.build_create_form(req);

        let response = self.client.reqwest_client()
            .post(url)
            .multipart(form)
            .send()
            .await?;

        let status = response.status();
        let body: ApiResponse<CreateUsenetResponse> = response.json().await?;

        if !body.success {
            return Err(TorBoxError::Api {
                status: status.as_u16(),
                message: body.error_message(),
            });
        }

        body.data.ok_or_else(|| TorBoxError::Api {
            status: status.as_u16(),
            message: "API reported success but returned no Usenet data".to_string(),
        })
    }

    /// Async create a new Usenet download.
    #[tracing::instrument(skip(self, req))]
    pub async fn async_create(&self, req: CreateUsenetRequest) -> Result<CreateUsenetResponse> {
        let url = self.client.base_url().join("usenet/asynccreateusenetdownload")?;
        let form = self.build_create_form(req);

        let response = self.client.reqwest_client()
            .post(url)
            .multipart(form)
            .send()
            .await?;

        let status = response.status();
        let body: ApiResponse<CreateUsenetResponse> = response.json().await?;

        if !body.success {
            return Err(TorBoxError::Api {
                status: status.as_u16(),
                message: body.error_message(),
            });
        }

        body.data.ok_or_else(|| TorBoxError::Api {
            status: status.as_u16(),
            message: "API reported success but returned no Usenet data".to_string(),
        })
    }

    fn build_create_form(&self, req: CreateUsenetRequest) -> multipart::Form {
        let mut form = multipart::Form::new();
        match req.source {
            UsenetSource::Link(link) => {
                form = form.text("link", link);
            }
            UsenetSource::File { name, content } => {
                let part = multipart::Part::bytes(content).file_name(name);
                form = form.part("file", part);
            }
        }
        if let Some(name) = req.name {
            form = form.text("name", name);
        }
        if let Some(password) = req.password {
            form = form.text("password", password);
        }
        if let Some(post_processing) = req.post_processing {
            form = form.text("post_processing", post_processing.to_string());
        }
        if let Some(as_queued) = req.as_queued {
            form = form.text("as_queued", as_queued.to_string());
        }
        if let Some(add_only_if_cached) = req.add_only_if_cached {
            form = form.text("add_only_if_cached", add_only_if_cached.to_string());
        }
        form
    }

    /// Control the state of a Usenet download.
    #[tracing::instrument(skip(self))]
    pub async fn control(&self, target: UsenetControlTarget, action: UsenetAction) -> Result<()> {
        let url = self.client.base_url().join("usenet/controlusenetdownload")?;

        #[derive(Serialize)]
        struct ControlReq {
            #[serde(skip_serializing_if = "Option::is_none")]
            usenet_id: Option<u64>,
            #[serde(rename = "operation")]
            action: UsenetAction,
            #[serde(skip_serializing_if = "Option::is_none")]
            all: Option<bool>,
        }

        let (usenet_id, all) = match target {
            UsenetControlTarget::Id(id) => (Some(id), None),
            UsenetControlTarget::All => (None, Some(true)),
        };

        let response = self.client.reqwest_client()
            .post(url)
            .json(&ControlReq { usenet_id, action, all })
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

    /// Request a download link for a Usenet item.
    #[tracing::instrument(skip(self))]
    pub async fn request_dl(&self, usenet_id: u64, opts: RequestUsenetDlOptions<'_>) -> Result<String> {
        let mut url = self.client.base_url().join("usenet/requestdl")?;

        url.query_pairs_mut().append_pair("token", self.client.token());
        url.query_pairs_mut().append_pair("usenet_id", &usenet_id.to_string());

        if !opts.file_ids.is_empty() {
            let fids = opts.file_ids.iter().map(|id| id.to_string()).collect::<Vec<_>>().join(",");
            url.query_pairs_mut().append_pair("file_id", &fids);
        }
        if let Some(zip) = opts.zip_link {
            url.query_pairs_mut().append_pair("zip_link", &zip.to_string());
        }
        if let Some(user_ip) = opts.user_ip {
            url.query_pairs_mut().append_pair("user_ip", user_ip);
        }
        if let Some(redirect) = opts.redirect {
            url.query_pairs_mut().append_pair("redirect", &redirect.to_string());
        }
        if let Some(append_name) = opts.append_name {
            url.query_pairs_mut().append_pair("append_name", &append_name.to_string());
        }

        let response = self.client.reqwest_client()
            .get(url)
            .send()
            .await?;

        let status = response.status();
        let body: ApiResponse<String> = response.json().await?;

        if !body.success {
            return Err(TorBoxError::Api {
                status: status.as_u16(),
                message: body.error_message(),
            });
        }

        body.data.ok_or_else(|| TorBoxError::Api {
            status: status.as_u16(),
            message: "API reported success but returned no download link".to_string(),
        })
    }

    /// Edit a Usenet download item.
    #[tracing::instrument(skip(self, req))]
    pub async fn edit(&self, req: EditUsenetRequest) -> Result<()> {
        let url = self.client.base_url().join("usenet/editusenetdownload")?;

        #[derive(Serialize)]
        struct EditReq {
            usenet_download_id: u64,
            #[serde(skip_serializing_if = "Option::is_none")]
            name: Option<String>,
            #[serde(skip_serializing_if = "Option::is_none")]
            tags: Option<Vec<String>>,
            #[serde(skip_serializing_if = "Option::is_none")]
            alternative_hashes: Option<Vec<String>>,
        }

        let edit_req = EditReq {
            usenet_download_id: req.usenet_download_id,
            name: req.name,
            tags: req.tags,
            alternative_hashes: req.alternative_hashes,
        };

        let response = self.client.reqwest_client()
            .put(url)
            .json(&edit_req)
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

    /// Get News Server Connection Information.
    #[tracing::instrument(skip(self))]
    pub async fn get_news_server_connection(&self) -> Result<UsenetConnectionInfo> {
        let url = self.client.base_url().join("usenet/provider/connection")?;
        let response = self.client.reqwest_client()
            .get(url)
            .send()
            .await?;

        let status = response.status();
        let body: ApiResponse<UsenetConnectionInfo> = response.json().await?;

        if !body.success {
            return Err(TorBoxError::Api {
                status: status.as_u16(),
                message: body.error_message(),
            });
        }

        body.data.ok_or_else(|| TorBoxError::Api {
            status: status.as_u16(),
            message: "API reported success but returned no connection information".to_string(),
        })
    }

    /// Get News Server Account details.
    #[tracing::instrument(skip(self))]
    pub async fn get_news_server_account(&self) -> Result<UsenetAccountInfo> {
        let url = self.client.base_url().join("usenet/provider/account")?;
        let response = self.client.reqwest_client()
            .get(url)
            .send()
            .await?;

        let status = response.status();
        let body: ApiResponse<UsenetAccountInfo> = response.json().await?;

        if !body.success {
            return Err(TorBoxError::Api {
                status: status.as_u16(),
                message: body.error_message(),
            });
        }

        body.data.ok_or_else(|| TorBoxError::Api {
            status: status.as_u16(),
            message: "API reported success but returned no account details".to_string(),
        })
    }

    /// Reset News Server Account Password.
    #[tracing::instrument(skip(self))]
    pub async fn reset_news_server_password(&self) -> Result<UsenetResetPasswordResponse> {
        let url = self.client.base_url().join("usenet/provider/account/resetpw")?;
        let response = self.client.reqwest_client()
            .post(url)
            .send()
            .await?;

        let status = response.status();
        let body: ApiResponse<UsenetResetPasswordResponse> = response.json().await?;

        if !body.success {
            return Err(TorBoxError::Api {
                status: status.as_u16(),
                message: body.error_message(),
            });
        }

        body.data.ok_or_else(|| TorBoxError::Api {
            status: status.as_u16(),
            message: "API reported success but returned no password reset response".to_string(),
        })
    }
}
