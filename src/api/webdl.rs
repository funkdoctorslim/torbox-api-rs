use serde::Serialize;

use crate::error::{Result, TorBoxError};
use crate::http::HttpClient;
use crate::models::id::{FileId, WebDownloadId};
use crate::models::webdl::{
    CreateWebDownloadRequest, CreateWebDownloadResponse, EditWebDownloadRequest, HosterInfo,
    ListWebDownloadsOptions, RequestDownloadBatchOptions, RequestDownloadLink,
    RequestWebDownloadOptions, WebDownload, WebDownloadAction, WebDownloadControlTarget,
};

/// Namespace for Web Downloads (Debrid) operations.
pub struct WebDl<'a> {
    pub(crate) http: &'a HttpClient,
}

impl<'a> WebDl<'a> {
    pub(crate) fn new(http: &'a HttpClient) -> Self {
        Self { http }
    }

    /// Retrieve a list of web downloads in the account (`GET /v1/api/webdl/mylist`).
    #[tracing::instrument(skip(self))]
    pub async fn list(&self, opts: ListWebDownloadsOptions) -> Result<Vec<WebDownload>> {
        let mut url = self.http.url("webdl/mylist")?;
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

    /// Retrieve a specific web download by its ID (`GET /v1/api/webdl/mylist?id=...`).
    ///
    /// Decodes the documented single-object response strictly.
    #[tracing::instrument(skip(self))]
    pub async fn get(&self, id: WebDownloadId, bypass_cache: bool) -> Result<WebDownload> {
        let mut url = self.http.url("webdl/mylist")?;
        url.query_pairs_mut()
            .append_pair("id", &id.get().to_string())
            .append_pair("bypass_cache", &bypass_cache.to_string());

        let req = self.http.get_url(url);
        self.http.execute_json(req).await
    }

    /// Create a new web download synchronously (`POST /v1/api/webdl/createwebdownload`).
    ///
    /// Encoded as `application/x-www-form-urlencoded` per TorBox API contract.
    #[tracing::instrument(skip(self, req))]
    pub async fn create(&self, req: CreateWebDownloadRequest) -> Result<CreateWebDownloadResponse> {
        let form = build_webdl_form(&req);
        let http_req = self.http.post("webdl/createwebdownload")?.form(&form);
        self.http.execute_json(http_req).await
    }

    /// Create a new web download asynchronously (`POST /v1/api/webdl/asynccreatewebdownload`).
    ///
    /// Background processing returns immediately with success and no payload data.
    #[tracing::instrument(skip(self, req))]
    pub async fn async_create(&self, req: CreateWebDownloadRequest) -> Result<()> {
        let form = build_webdl_form(&req);
        let http_req = self.http.post("webdl/asynccreatewebdownload")?.form(&form);
        self.http.execute_empty(http_req).await
    }

    /// Control an active web download or all web downloads (`POST /v1/api/webdl/controlwebdownload`).
    #[tracing::instrument(skip(self))]
    pub async fn control(
        &self,
        target: WebDownloadControlTarget,
        action: WebDownloadAction,
    ) -> Result<()> {
        #[derive(Serialize)]
        struct ControlReq {
            #[serde(skip_serializing_if = "Option::is_none")]
            webdl_id: Option<u64>,
            operation: WebDownloadAction,
            #[serde(skip_serializing_if = "Option::is_none")]
            all: Option<bool>,
        }

        let (webdl_id, all) = match target {
            WebDownloadControlTarget::Id(id) => (Some(id.get()), None),
            WebDownloadControlTarget::All => (None, Some(true)),
        };

        let req = self
            .http
            .post("webdl/controlwebdownload")?
            .json(&ControlReq {
                webdl_id,
                operation: action,
                all,
            });
        self.http.execute_empty(req).await
    }

    /// Request a download link for a web download (`GET /v1/api/webdl/requestdl`).
    #[tracing::instrument(skip(self))]
    pub async fn request_download(
        &self,
        web_id: WebDownloadId,
        opts: RequestWebDownloadOptions<'_>,
    ) -> Result<String> {
        let token = self.http.api_key().ok_or_else(|| {
            TorBoxError::Config("API key is required to request download links".to_string())
        })?;

        let mut url = self.http.url("webdl/requestdl")?;
        {
            let mut pairs = url.query_pairs_mut();
            pairs.append_pair("token", token.as_str());
            pairs.append_pair("web_id", &web_id.get().to_string());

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
    /// (`POST /v1/api/webdl/requestdl/batch`).
    #[tracing::instrument(skip(self, file_ids))]
    pub async fn request_download_batch(
        &self,
        web_id: WebDownloadId,
        file_ids: &[FileId],
        opts: RequestDownloadBatchOptions<'_>,
    ) -> Result<Vec<RequestDownloadLink>> {
        let token = self.http.api_key().ok_or_else(|| {
            TorBoxError::Config("API key is required to request download links".to_string())
        })?;

        let mut url = self.http.url("webdl/requestdl/batch")?;
        {
            let mut pairs = url.query_pairs_mut();
            pairs.append_pair("token", token.as_str());
            pairs.append_pair("web_id", &web_id.get().to_string());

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

    /// Check cached availability of web download links/hashes in batch (`POST /v1/api/webdl/checkcached`).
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
        let mut url = self.http.url("webdl/checkcached")?;
        url.query_pairs_mut()
            .append_pair("format", "object")
            .append_pair("list_files", &list_files.to_string());

        let req = self
            .http
            .post_url(url)
            .json(&CheckCachedReq { hashes: hash_refs });
        self.http.execute_json(req).await
    }

    /// Retrieve the list of supported debrid hosters (`GET /v1/api/webdl/hosters`).
    #[tracing::instrument(skip(self))]
    pub async fn hosters(&self) -> Result<Vec<HosterInfo>> {
        let req = self.http.get("webdl/hosters")?;
        self.http.execute_json(req).await
    }

    /// Edit metadata and tags for an existing cached web download (`PUT /v1/api/webdl/editwebdownload`).
    #[tracing::instrument(skip(self))]
    pub async fn edit(&self, req: EditWebDownloadRequest) -> Result<()> {
        let http_req = self.http.put("webdl/editwebdownload")?.json(&req);
        self.http.execute_empty(http_req).await
    }
}

fn build_webdl_form(req: &CreateWebDownloadRequest) -> Vec<(&'static str, String)> {
    let mut form = vec![("link", req.link.clone())];

    if let Some(name) = &req.name {
        form.push(("name", name.clone()));
    }
    if let Some(password) = &req.password {
        form.push(("password", password.clone()));
    }
    if let Some(as_queued) = req.as_queued {
        form.push(("as_queued", as_queued.to_string()));
    }
    if let Some(add_only) = req.add_only_if_cached {
        form.push(("add_only_if_cached", add_only.to_string()));
    }

    form
}
