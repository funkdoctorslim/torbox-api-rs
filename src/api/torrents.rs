use reqwest::multipart;
use serde::Serialize;

use crate::error::{Result, TorBoxError};
use crate::http::HttpClient;
use crate::models::id::{FileId, TorrentId};
use crate::models::torrents::{
    CreateTorrentRequest, CreateTorrentResponse, EditTorrentRequest, ListTorrentsOptions,
    RequestDownloadBatchOptions, RequestDownloadLink, RequestDownloadOptions, Torrent,
    TorrentAction, TorrentControlTarget, TorrentInfo, TorrentInfoRequest, TorrentInfoSource,
    TorrentSource,
};

/// Namespace for Torrent operations.
pub struct Torrents<'a> {
    pub(crate) http: &'a HttpClient,
}

impl<'a> Torrents<'a> {
    pub(crate) fn new(http: &'a HttpClient) -> Self {
        Self { http }
    }

    /// Retrieve a list of active and completed torrents in the account (`GET /v1/api/torrents/mylist`).
    #[tracing::instrument(skip(self))]
    pub async fn list(&self, opts: ListTorrentsOptions) -> Result<Vec<Torrent>> {
        let mut url = self.http.url("torrents/mylist")?;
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
        opts.torrent_filters.append_to(&mut url);

        let req = self.http.get_url(url);
        self.http.execute_json(req).await
    }

    /// Retrieve a specific torrent by its ID (`GET /v1/api/torrents/mylist?id=...`).
    ///
    /// Decodes the documented single-object response strictly.
    #[tracing::instrument(skip(self))]
    pub async fn get(&self, id: TorrentId, bypass_cache: bool) -> Result<Torrent> {
        let mut url = self.http.url("torrents/mylist")?;
        url.query_pairs_mut()
            .append_pair("id", &id.get().to_string())
            .append_pair("bypass_cache", &bypass_cache.to_string());

        let req = self.http.get_url(url);
        self.http.execute_json(req).await
    }

    /// Create a new torrent download synchronously (`POST /v1/api/torrents/createtorrent`).
    #[tracing::instrument(skip(self, req))]
    pub async fn create(&self, req: CreateTorrentRequest) -> Result<CreateTorrentResponse> {
        let form = build_torrent_form(req);
        let http_req = self.http.post("torrents/createtorrent")?.multipart(form);
        self.http.execute_json(http_req).await
    }

    /// Create a new torrent download asynchronously (`POST /v1/api/torrents/asynccreatetorrent`).
    ///
    /// Background processing returns immediately with success and no payload data.
    #[tracing::instrument(skip(self, req))]
    pub async fn async_create(&self, req: CreateTorrentRequest) -> Result<()> {
        let form = build_torrent_form(req);
        let http_req = self
            .http
            .post("torrents/asynccreatetorrent")?
            .multipart(form);
        self.http.execute_empty(http_req).await
    }

    /// Control an active torrent or all torrents (`POST /v1/api/torrents/controltorrent`).
    #[tracing::instrument(skip(self))]
    pub async fn control(&self, target: TorrentControlTarget, action: TorrentAction) -> Result<()> {
        #[derive(Serialize)]
        struct ControlReq {
            #[serde(skip_serializing_if = "Option::is_none")]
            torrent_id: Option<u64>,
            operation: TorrentAction,
            #[serde(skip_serializing_if = "Option::is_none")]
            all: Option<bool>,
        }

        let (torrent_id, all) = match target {
            TorrentControlTarget::Id(id) => (Some(id.get()), None),
            TorrentControlTarget::All => (None, Some(true)),
        };

        let req = self
            .http
            .post("torrents/controltorrent")?
            .json(&ControlReq {
                torrent_id,
                operation: action,
                all,
            });
        self.http.execute_empty(req).await
    }

    /// Request a download link for a torrent or file (`GET /v1/api/torrents/requestdl`).
    #[tracing::instrument(skip(self))]
    pub async fn request_download(
        &self,
        torrent_id: TorrentId,
        opts: RequestDownloadOptions<'_>,
    ) -> Result<String> {
        let token = self.http.api_key().ok_or_else(|| {
            TorBoxError::Config("API key is required to request download links".to_string())
        })?;

        let mut url = self.http.url("torrents/requestdl")?;
        {
            let mut pairs = url.query_pairs_mut();
            pairs.append_pair("token", token.as_str());
            pairs.append_pair("torrent_id", &torrent_id.get().to_string());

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
    /// (`POST /v1/api/torrents/requestdl/batch`).
    #[tracing::instrument(skip(self, file_ids))]
    pub async fn request_download_batch(
        &self,
        torrent_id: TorrentId,
        file_ids: &[FileId],
        opts: RequestDownloadBatchOptions<'_>,
    ) -> Result<Vec<RequestDownloadLink>> {
        let token = self.http.api_key().ok_or_else(|| {
            TorBoxError::Config("API key is required to request download links".to_string())
        })?;

        let mut url = self.http.url("torrents/requestdl/batch")?;
        {
            let mut pairs = url.query_pairs_mut();
            pairs.append_pair("token", token.as_str());
            pairs.append_pair("torrent_id", &torrent_id.get().to_string());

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

    /// Check cached availability of torrent hashes in batch (`POST /v1/api/torrents/checkcached`).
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
        let mut url = self.http.url("torrents/checkcached")?;
        url.query_pairs_mut()
            .append_pair("format", "object")
            .append_pair("list_files", &list_files.to_string());

        let req = self
            .http
            .post_url(url)
            .json(&CheckCachedReq { hashes: hash_refs });
        self.http.execute_json(req).await
    }

    /// Export torrent data as a Magnet link URI (`GET /v1/api/torrents/exportdata?type=magnet`).
    #[tracing::instrument(skip(self))]
    pub async fn export_magnet(&self, torrent_id: TorrentId) -> Result<String> {
        let mut url = self.http.url("torrents/exportdata")?;
        url.query_pairs_mut()
            .append_pair("torrent_id", &torrent_id.get().to_string())
            .append_pair("type", "magnet");

        let req = self.http.get_url(url);
        self.http.execute_json(req).await
    }

    /// Export torrent data as raw `.torrent` file bytes (`GET /v1/api/torrents/exportdata?type=file`).
    #[tracing::instrument(skip(self))]
    pub async fn export_torrent_file(&self, torrent_id: TorrentId) -> Result<Vec<u8>> {
        let mut url = self.http.url("torrents/exportdata")?;
        url.query_pairs_mut()
            .append_pair("torrent_id", &torrent_id.get().to_string())
            .append_pair("type", "file");

        let req = self.http.get_url(url);
        self.http.execute_bytes(req).await
    }

    /// Convert a magnet URI to raw `.torrent` file bytes (`POST /v1/api/torrents/magnettofile`).
    #[tracing::instrument(skip(self, magnet))]
    pub async fn magnet_to_file(&self, magnet: &str) -> Result<Vec<u8>> {
        #[derive(Serialize)]
        struct MagnetReq<'a> {
            magnet: &'a str,
        }

        let req = self
            .http
            .post("torrents/magnettofile")?
            .json(&MagnetReq { magnet });
        self.http.execute_bytes(req).await
    }

    /// Edit metadata and tags for an existing cached torrent (`PUT /v1/api/torrents/edittorrent`).
    #[tracing::instrument(skip(self))]
    pub async fn edit(&self, req: EditTorrentRequest) -> Result<()> {
        let http_req = self.http.put("torrents/edittorrent")?.json(&req);
        self.http.execute_empty(http_req).await
    }

    /// Retrieve torrent metadata and peer information (`GET /v1/api/torrents/torrentinfo`).
    #[tracing::instrument(skip(self))]
    pub async fn info(
        &self,
        hash: &str,
        timeout: Option<u64>,
        use_cache_lookup: Option<bool>,
    ) -> Result<TorrentInfo> {
        let mut url = self.http.url("torrents/torrentinfo")?;
        {
            let mut pairs = url.query_pairs_mut();
            pairs.append_pair("hash", hash);
            if let Some(t) = timeout {
                pairs.append_pair("timeout", &t.to_string());
            }
            if let Some(cache) = use_cache_lookup {
                pairs.append_pair("use_cache_lookup", &cache.to_string());
            }
        }

        let req = self.http.get_url(url);
        self.http.execute_json(req).await
    }

    /// Retrieve torrent metadata and peer information from a hash, magnet or
    /// `.torrent` file (`POST /v1/api/torrents/torrentinfo`).
    #[tracing::instrument(skip(self, req))]
    pub async fn info_post(&self, req: TorrentInfoRequest) -> Result<TorrentInfo> {
        let source = req.source.ok_or_else(|| {
            TorBoxError::Config("torrent info requires one of hash, magnet or file".to_string())
        })?;

        let mut form = multipart::Form::new();
        match source {
            TorrentInfoSource::Hash(hash) => {
                form = form.text("hash", hash);
            }
            TorrentInfoSource::Magnet(magnet) => {
                form = form.text("magnet", magnet);
            }
            TorrentInfoSource::File { name, bytes } => {
                let part = multipart::Part::bytes(bytes)
                    .file_name(name)
                    .mime_str("application/octet-stream")
                    .expect("valid mime type");
                form = form.part("file", part);
            }
        }
        if let Some(timeout) = req.timeout {
            form = form.text("timeout", timeout.to_string());
        }
        if let Some(use_cache_lookup) = req.use_cache_lookup {
            form = form.text("use_cache_lookup", use_cache_lookup.to_string());
        }
        if let Some(peers_only) = req.peers_only {
            form = form.text("peers_only", peers_only.to_string());
        }

        let http_req = self.http.post("torrents/torrentinfo")?.multipart(form);
        self.http.execute_json(http_req).await
    }
}

fn build_torrent_form(req: CreateTorrentRequest) -> multipart::Form {
    let mut form = multipart::Form::new();

    match req.source {
        TorrentSource::Magnet(magnet) => {
            form = form.text("magnet", magnet);
        }
        TorrentSource::File { name, bytes } => {
            let part = multipart::Part::bytes(bytes)
                .file_name(name)
                .mime_str("application/octet-stream")
                .expect("valid mime type");
            form = form.part("file", part);
        }
    }

    if let Some(seed) = req.seed {
        form = form.text("seed", seed.as_i64().to_string());
    }
    if let Some(allow_zip) = req.allow_zip {
        form = form.text("allow_zip", allow_zip.to_string());
    }
    if let Some(name) = req.name {
        form = form.text("name", name);
    }
    if let Some(as_queued) = req.as_queued {
        form = form.text("as_queued", as_queued.to_string());
    }
    if let Some(add_only) = req.add_only_if_cached {
        form = form.text("add_only_if_cached", add_only.to_string());
    }

    form
}
