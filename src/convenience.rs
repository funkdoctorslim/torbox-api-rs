use crate::api::torrents::Torrents;
use crate::api::webdl::WebDl;
use crate::error::{Result, TorBoxError};
use crate::models::torrents::{
    CreateTorrentRequest, DownloadState, ListTorrentsOptions, RequestDownloadOptions,
    TorrentAction, TorrentControlTarget,
};
use crate::models::webdl::{
    CreateWebDownloadRequest, ListWebDownloadsOptions, RequestWebDownloadOptions,
    WebDownloadAction, WebDownloadControlTarget, WebDownloadState,
};
use std::time::{Duration, Instant};

/// Status of the cleanup step in a one-shot helper.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CleanupStatus {
    /// The temporary item was successfully deleted from the account.
    Success,
    /// Deleting the temporary item failed.
    Failed(String),
    /// Cleanup was not attempted.
    Skipped,
}

/// The result of a one-shot download operation.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OneShotDownload {
    /// The direct download URL.
    pub url: String,
    /// The outcome of the post-download cleanup step.
    pub cleanup: CleanupStatus,
}

/// Configuration options for one-shot download helpers.
#[derive(Debug, Clone)]
pub struct OneShotOptions<'a> {
    /// The duration to wait between polling attempts. Defaults to 1.5 seconds.
    pub poll_interval: Duration,
    /// The maximum total duration to poll before timing out. Defaults to 2 minutes.
    pub poll_timeout: Duration,
    /// Whether to generate a single ZIP archive link if multiple files exist.
    pub zip_link: Option<bool>,
    /// Optional client IP address to bind the download link to.
    pub user_ip: Option<&'a str>,
    /// Whether the server should return an HTTP 302 redirect instead of JSON.
    pub redirect: Option<bool>,
    /// Whether to append filename to link URL.
    pub append_name: Option<bool>,
}

impl<'a> Default for OneShotOptions<'a> {
    fn default() -> Self {
        Self {
            poll_interval: Duration::from_millis(1500),
            poll_timeout: Duration::from_secs(120),
            zip_link: None,
            user_ip: None,
            redirect: Some(false),
            append_name: None,
        }
    }
}

impl<'a> OneShotOptions<'a> {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn poll_interval(mut self, interval: Duration) -> Self {
        self.poll_interval = interval;
        self
    }

    pub fn poll_timeout(mut self, timeout: Duration) -> Self {
        self.poll_timeout = timeout;
        self
    }

    pub fn zip_link(mut self, zip: bool) -> Self {
        self.zip_link = Some(zip);
        self
    }

    pub fn user_ip(mut self, ip: &'a str) -> Self {
        self.user_ip = Some(ip);
        self
    }

    pub fn redirect(mut self, redirect: bool) -> Self {
        self.redirect = Some(redirect);
        self
    }

    pub fn append_name(mut self, append_name: bool) -> Self {
        self.append_name = Some(append_name);
        self
    }
}

/// Executes a one-shot torrent download link generation:
/// 1. Adds the torrent.
/// 2. Polls until completed/cached.
/// 3. Requests the download link.
/// 4. Deletes the torrent from the account.
pub async fn download_torrent_one_shot(
    torrents: &Torrents<'_>,
    req: CreateTorrentRequest,
    opts: OneShotOptions<'_>,
) -> Result<OneShotDownload> {
    let created = torrents.create(req).await?;
    let mut torrent_id = created.torrent_id;
    let queued_id = created.queued_id;
    let hash = created.hash;

    let start = Instant::now();

    let dl_result: Result<String> = async {
        loop {
            if start.elapsed() > opts.poll_timeout {
                return Err(TorBoxError::Timeout {
                    duration: opts.poll_timeout,
                    operation: "waiting for torrent to complete/cache",
                });
            }

            // If not active yet, look up in active list by hash
            if torrent_id.is_none()
                && let Some(h) = &hash
            {
                let list = torrents
                    .list(ListTorrentsOptions::new().bypass_cache(true))
                    .await?;
                if let Some(t) = list
                    .iter()
                    .find(|t| t.hash.as_ref().map(|x| x.eq_ignore_ascii_case(h)) == Some(true))
                {
                    torrent_id = Some(t.id);
                }
            }

            if let Some(id) = torrent_id {
                let list = torrents
                    .list(ListTorrentsOptions::new().id(id).bypass_cache(true))
                    .await?;
                if let Some(torrent) = list.into_iter().find(|t| t.id == id) {
                    let is_ready = torrent.download_finished
                        || torrent.cached
                        || torrent.progress >= 1.0
                        || torrent.download_state == DownloadState::Completed
                        || torrent.download_state == DownloadState::Cached;

                    if is_ready {
                        let req_opts = RequestDownloadOptions {
                            file_id: None,
                            zip_link: opts.zip_link,
                            user_ip: opts.user_ip,
                            redirect: opts.redirect,
                            append_name: opts.append_name,
                        };
                        let dl_link = torrents.request_download(id, req_opts).await?;
                        return Ok(dl_link);
                    }
                }
            }

            tokio::time::sleep(opts.poll_interval).await;
        }
    }
    .await;

    // Teardown / Cleanup
    let cleanup = if let Some(id) = torrent_id {
        match torrents
            .control(TorrentControlTarget::Id(id), TorrentAction::Delete)
            .await
        {
            Ok(_) => CleanupStatus::Success,
            Err(e) => CleanupStatus::Failed(e.to_string()),
        }
    } else if let Some(qid) = queued_id {
        match torrents.http.post("queued/controlqueued") {
            Ok(builder) => {
                #[derive(serde::Serialize)]
                struct ControlQueuedReq {
                    queued_id: u64,
                    operation: &'static str,
                }
                let req = builder.json(&ControlQueuedReq {
                    queued_id: qid.get(),
                    operation: "delete",
                });
                match torrents.http.execute_empty(req).await {
                    Ok(_) => CleanupStatus::Success,
                    Err(e) => CleanupStatus::Failed(e.to_string()),
                }
            }
            Err(e) => CleanupStatus::Failed(e.to_string()),
        }
    } else {
        CleanupStatus::Skipped
    };

    match dl_result {
        Ok(url) => Ok(OneShotDownload { url, cleanup }),
        Err(e) => Err(e),
    }
}

/// Executes a one-shot web download link generation:
/// 1. Adds the web download.
/// 2. Polls until completed/cached.
/// 3. Requests the download link.
/// 4. Deletes the web download from the account.
pub async fn download_webdl_one_shot(
    webdl: &WebDl<'_>,
    req: CreateWebDownloadRequest,
    opts: OneShotOptions<'_>,
) -> Result<OneShotDownload> {
    let created = webdl.create(req).await?;
    let mut web_id = created.webdownload_id;
    let queued_id = created.queued_id;

    let start = Instant::now();

    let dl_result: Result<String> = async {
        loop {
            if start.elapsed() > opts.poll_timeout {
                return Err(TorBoxError::Timeout {
                    duration: opts.poll_timeout,
                    operation: "waiting for web download to complete",
                });
            }

            if web_id.is_none() {
                let list = webdl
                    .list(ListWebDownloadsOptions::new().bypass_cache(true))
                    .await?;
                if let Some(w) = list.into_iter().next() {
                    web_id = Some(w.id);
                }
            }

            if let Some(id) = web_id {
                let list = webdl
                    .list(ListWebDownloadsOptions::new().id(id).bypass_cache(true))
                    .await?;
                if let Some(download) = list.into_iter().find(|d| d.id == id) {
                    let is_ready = download.download_finished
                        || download.cached
                        || download.progress >= 1.0
                        || download.download_state == WebDownloadState::Completed
                        || download.download_state == WebDownloadState::Downloaded;

                    if is_ready {
                        let req_opts = RequestWebDownloadOptions {
                            file_id: None,
                            zip_link: opts.zip_link,
                            user_ip: opts.user_ip,
                            redirect: opts.redirect,
                            append_name: opts.append_name,
                        };
                        let link = webdl.request_download(id, req_opts).await?;
                        return Ok(link);
                    }
                }
            }

            tokio::time::sleep(opts.poll_interval).await;
        }
    }
    .await;

    // Teardown / Cleanup
    let cleanup = if let Some(id) = web_id {
        match webdl
            .control(WebDownloadControlTarget::Id(id), WebDownloadAction::Delete)
            .await
        {
            Ok(_) => CleanupStatus::Success,
            Err(e) => CleanupStatus::Failed(e.to_string()),
        }
    } else if let Some(qid) = queued_id {
        match webdl.http.post("queued/controlqueued") {
            Ok(builder) => {
                #[derive(serde::Serialize)]
                struct ControlQueuedReq {
                    queued_id: u64,
                    operation: &'static str,
                }
                let req = builder.json(&ControlQueuedReq {
                    queued_id: qid.get(),
                    operation: "delete",
                });
                match webdl.http.execute_empty(req).await {
                    Ok(_) => CleanupStatus::Success,
                    Err(e) => CleanupStatus::Failed(e.to_string()),
                }
            }
            Err(e) => CleanupStatus::Failed(e.to_string()),
        }
    } else {
        CleanupStatus::Skipped
    };

    match dl_result {
        Ok(url) => Ok(OneShotDownload { url, cleanup }),
        Err(e) => Err(e),
    }
}
