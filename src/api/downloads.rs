use crate::error::Result;
use crate::http::HttpClient;
use crate::models::downloads::{
    DownloadItem, DownloadType, ListDownloadsOptions, SearchDownloadsOptions,
};

/// Namespace for the unified downloads routes (`/v1/api/downloads/*`).
pub struct Downloads<'a> {
    pub(crate) http: &'a HttpClient,
}

impl<'a> Downloads<'a> {
    pub(crate) fn new(http: &'a HttpClient) -> Self {
        Self { http }
    }

    /// Retrieve torrents, Usenet downloads and web downloads in one list
    /// (`GET /v1/api/downloads/mylist`).
    #[tracing::instrument(skip(self))]
    pub async fn list(&self, opts: ListDownloadsOptions) -> Result<Vec<DownloadItem>> {
        let mut url = self.http.url("downloads/mylist")?;
        {
            let mut pairs = url.query_pairs_mut();
            if let Some(bypass) = opts.bypass_cache {
                pairs.append_pair("bypass_cache", &bypass.to_string());
            }
            if let Some(offset) = opts.offset {
                pairs.append_pair("offset", &offset.to_string());
            }
            if let Some(limit) = opts.limit {
                pairs.append_pair("limit", &limit.to_string());
            }
            for download_type in &opts.types {
                pairs.append_pair("type", download_type.as_str());
            }
            for id in &opts.torrent_ids {
                pairs.append_pair("torrent_id", &id.to_string());
            }
            for id in &opts.usenet_ids {
                pairs.append_pair("usenet_id", &id.to_string());
            }
            for id in &opts.webdl_ids {
                pairs.append_pair("webdl_id", &id.to_string());
            }
        }
        opts.filters.append_to(&mut url);

        let req = self.http.get_url(url);
        self.http.execute_json(req).await
    }

    /// Search torrents, Usenet downloads and web downloads by name and file name
    /// (`GET /v1/api/downloads/search`).
    #[tracing::instrument(skip(self))]
    pub async fn search(&self, opts: SearchDownloadsOptions) -> Result<Vec<DownloadItem>> {
        let mut url = self.http.url("downloads/search")?;
        {
            let mut pairs = url.query_pairs_mut();
            pairs.append_pair("query", &opts.query);
            if let Some(offset) = opts.offset {
                pairs.append_pair("offset", &offset.to_string());
            }
            if let Some(limit) = opts.limit {
                pairs.append_pair("limit", &limit.to_string());
            }
            if let Some(files) = opts.files {
                pairs.append_pair("files", &files.to_string());
            }
            if let Some(cached) = opts.cached {
                pairs.append_pair("cached", &cached.to_string());
            }
            for download_type in &opts.types {
                pairs.append_pair("type", download_type.as_str());
            }
            for tag in &opts.tags {
                pairs.append_pair("tag", tag);
            }
        }

        let req = self.http.get_url(url);
        self.http.execute_json(req).await
    }

    /// Convenience wrapper that lists only one download type.
    #[tracing::instrument(skip(self, filters))]
    pub async fn list_type(
        &self,
        download_type: DownloadType,
        filters: crate::models::filters::DownloadFilters,
    ) -> Result<Vec<DownloadItem>> {
        self.list(
            ListDownloadsOptions::new()
                .download_type(download_type)
                .filters(filters),
        )
        .await
    }
}
