use reqwest::multipart;
use serde::Serialize;

use crate::error::{Result, TorBoxError};
use crate::http::HttpClient;
use crate::models::id::{FileId, UsenetId};
use crate::models::usenet::{
    CreateUsenetRequest, CreateUsenetResponse, EditUsenetRequest, ListUsenetOptions,
    RequestDownloadBatchOptions, RequestDownloadLink, RequestUsenetDownloadOptions,
    UsenetAccountInfo, UsenetAction, UsenetConnectionInfo, UsenetControlTarget, UsenetDownload,
    UsenetResetPasswordResponse, UsenetSource,
};

/// Namespace for Usenet operations.
pub struct Usenet<'a> {
    pub(crate) http: &'a HttpClient,
}

impl<'a> Usenet<'a> {
    pub(crate) fn new(http: &'a HttpClient) -> Self {
        Self { http }
    }

    /// Retrieve a list of usenet downloads in the account (`GET /v1/api/usenet/mylist`).
    #[tracing::instrument(skip(self))]
    pub async fn list(&self, opts: ListUsenetOptions) -> Result<Vec<UsenetDownload>> {
        let mut url = self.http.url("usenet/mylist")?;
        if let Some(bypass) = opts.bypass_cache {
            url.query_pairs_mut()
                .append_pair("bypass_cache", &bypass.to_string());
        }
        if let Some(offset) = opts.offset {
            url.query_pairs_mut()
                .append_pair("offset", &offset.to_string());
        }
        if let Some(limit) = opts.limit {
            url.query_pairs_mut()
                .append_pair("limit", &limit.to_string());
        }
        opts.filters.append_to(&mut url);

        let req = self.http.get_url(url);
        self.http.execute_json(req).await
    }

    /// Retrieve a specific usenet download by its ID (`GET /v1/api/usenet/mylist?id=...`).
    ///
    /// Decodes the documented single-object response strictly.
    #[tracing::instrument(skip(self))]
    pub async fn get(&self, id: UsenetId, bypass_cache: bool) -> Result<UsenetDownload> {
        let mut url = self.http.url("usenet/mylist")?;
        url.query_pairs_mut()
            .append_pair("id", &id.get().to_string())
            .append_pair("bypass_cache", &bypass_cache.to_string());

        let req = self.http.get_url(url);
        self.http.execute_json(req).await
    }

    /// Create a new usenet download synchronously (`POST /v1/api/usenet/createusenetdownload`).
    #[tracing::instrument(skip(self, req))]
    pub async fn create(&self, req: CreateUsenetRequest) -> Result<CreateUsenetResponse> {
        let form = build_usenet_form(req);
        let http_req = self
            .http
            .post("usenet/createusenetdownload")?
            .multipart(form);
        self.http.execute_json(http_req).await
    }

    /// Create a new usenet download asynchronously (`POST /v1/api/usenet/asynccreateusenetdownload`).
    ///
    /// Background processing returns immediately with success and no payload data.
    #[tracing::instrument(skip(self, req))]
    pub async fn async_create(&self, req: CreateUsenetRequest) -> Result<()> {
        let form = build_usenet_form(req);
        let http_req = self
            .http
            .post("usenet/asynccreateusenetdownload")?
            .multipart(form);
        self.http.execute_empty(http_req).await
    }

    /// Control an active usenet download or all usenet downloads (`POST /v1/api/usenet/controlusenetdownload`).
    #[tracing::instrument(skip(self))]
    pub async fn control(&self, target: UsenetControlTarget, action: UsenetAction) -> Result<()> {
        #[derive(Serialize)]
        struct ControlReq {
            #[serde(skip_serializing_if = "Option::is_none")]
            usenet_id: Option<u64>,
            operation: UsenetAction,
            #[serde(skip_serializing_if = "Option::is_none")]
            all: Option<bool>,
        }

        let (usenet_id, all) = match target {
            UsenetControlTarget::Id(id) => (Some(id.get()), None),
            UsenetControlTarget::All => (None, Some(true)),
        };

        let req = self
            .http
            .post("usenet/controlusenetdownload")?
            .json(&ControlReq {
                usenet_id,
                operation: action,
                all,
            });
        self.http.execute_empty(req).await
    }

    /// Request a download link for a usenet item (`GET /v1/api/usenet/requestdl`).
    #[tracing::instrument(skip(self))]
    pub async fn request_download(
        &self,
        usenet_id: UsenetId,
        opts: RequestUsenetDownloadOptions<'_>,
    ) -> Result<String> {
        let token = self.http.api_key().ok_or_else(|| {
            TorBoxError::Config("API key is required to request download links".to_string())
        })?;

        let mut url = self.http.url("usenet/requestdl")?;
        {
            let mut pairs = url.query_pairs_mut();
            pairs.append_pair("token", token.as_str());
            pairs.append_pair("usenet_id", &usenet_id.get().to_string());

            if let Some(file_id) = opts.file_id {
                pairs.append_pair("file_id", &file_id.get().to_string());
            }
            if let Some(zip_link) = opts.zip_link {
                pairs.append_pair("zip_link", &zip_link.to_string());
            }
            if let Some(user_ip) = opts.user_ip {
                pairs.append_pair("user_ip", user_ip);
            }
            if let Some(redirect) = opts.redirect {
                pairs.append_pair("redirect", &redirect.to_string());
            }
            if let Some(append_name) = opts.append_name {
                pairs.append_pair("append_name", &append_name.to_string());
            }
        }

        let req = self.http.get_url(url);
        self.http.execute_download_link(req).await
    }

    /// Request download links for several files in one call
    /// (`POST /v1/api/usenet/requestdl/batch`).
    #[tracing::instrument(skip(self, file_ids))]
    pub async fn request_download_batch(
        &self,
        usenet_id: UsenetId,
        file_ids: &[FileId],
        opts: RequestDownloadBatchOptions<'_>,
    ) -> Result<Vec<RequestDownloadLink>> {
        let token = self.http.api_key().ok_or_else(|| {
            TorBoxError::Config("API key is required to request download links".to_string())
        })?;

        let mut url = self.http.url("usenet/requestdl/batch")?;
        {
            let mut pairs = url.query_pairs_mut();
            pairs.append_pair("token", token.as_str());
            pairs.append_pair("usenet_id", &usenet_id.get().to_string());

            if let Some(user_ip) = opts.user_ip {
                pairs.append_pair("user_ip", user_ip);
            }
            if let Some(append_name) = opts.append_name {
                pairs.append_pair("append_name", &append_name.to_string());
            }
        }

        #[derive(Serialize)]
        struct RequestDownloadBatch<'a> {
            file_ids: &'a [u64],
        }

        let ids: Vec<u64> = file_ids.iter().map(|file_id| file_id.get()).collect();
        let req = self
            .http
            .post_url(url)
            .json(&RequestDownloadBatch { file_ids: &ids });
        self.http.execute_json(req).await
    }

    /// Check cached availability of usenet items in batch (`POST /v1/api/usenet/checkcached`).
    #[tracing::instrument(skip(self, hashes))]
    pub async fn check_cached(
        &self,
        hashes: &[impl AsRef<str>],
        list_files: bool,
    ) -> Result<serde_json::Value> {
        #[derive(Serialize)]
        struct CheckCachedReq<'a> {
            hashes: Vec<&'a str>,
        }

        let hash_refs: Vec<&str> = hashes.iter().map(|h| h.as_ref()).collect();
        let mut url = self.http.url("usenet/checkcached")?;
        url.query_pairs_mut()
            .append_pair("format", "object")
            .append_pair("list_files", &list_files.to_string());

        let req = self
            .http
            .post_url(url)
            .json(&CheckCachedReq { hashes: hash_refs });
        self.http.execute_json(req).await
    }

    /// Edit metadata and tags for an existing cached usenet download (`PUT /v1/api/usenet/editusenetdownload`).
    #[tracing::instrument(skip(self))]
    pub async fn edit(&self, req: EditUsenetRequest) -> Result<()> {
        let http_req = self.http.put("usenet/editusenetdownload")?.json(&req);
        self.http.execute_empty(http_req).await
    }

    /// Retrieve news server / provider connection info (`GET /v1/api/usenet/provider/connection`).
    #[tracing::instrument(skip(self))]
    pub async fn provider_connection(&self) -> Result<UsenetConnectionInfo> {
        let req = self.http.get("usenet/provider/connection")?;
        self.http.execute_json(req).await
    }

    /// Retrieve news server / provider account info (`GET /v1/api/usenet/provider/account`).
    #[tracing::instrument(skip(self))]
    pub async fn provider_account(&self) -> Result<UsenetAccountInfo> {
        let req = self.http.get("usenet/provider/account")?;
        self.http.execute_json(req).await
    }

    /// Reset news server / provider account password (`POST /v1/api/usenet/provider/account/resetpw`).
    #[tracing::instrument(skip(self))]
    pub async fn provider_reset_password(&self) -> Result<UsenetResetPasswordResponse> {
        let req = self.http.post("usenet/provider/account/resetpw")?;
        self.http.execute_json(req).await
    }
}

fn build_usenet_form(req: CreateUsenetRequest) -> multipart::Form {
    let mut form = multipart::Form::new();

    match req.source {
        UsenetSource::Link(link) => {
            form = form.text("link", link);
        }
        UsenetSource::File { name, bytes } => {
            let part = multipart::Part::bytes(bytes).file_name(name);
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
        form = form.text("post_processing", post_processing.as_i64().to_string());
    }
    if let Some(as_queued) = req.as_queued {
        form = form.text("as_queued", as_queued.to_string());
    }
    if let Some(add_only_if_cached) = req.add_only_if_cached {
        form = form.text("add_only_if_cached", add_only_if_cached.to_string());
    }

    form
}
