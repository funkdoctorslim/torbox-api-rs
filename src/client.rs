use crate::error::{TorBoxError, Result};
use reqwest::{header, Client as ReqwestClient};
use url::Url;
use typed_builder::TypedBuilder;

/// The main client for interacting with the TorBox API.
#[derive(Debug, Clone)]
pub struct TorBoxClient {
    client: ReqwestClient,
    base_url: Url,
    token: String,
}

impl TorBoxClient {
    /// Creates a new `TorBoxClient` with the default base URL and the provided API key.
    #[tracing::instrument(skip(api_key))]
    pub fn new(api_key: impl Into<String>) -> Result<Self> {
        Self::builder().api_key(api_key).build()
    }

    /// Creates a builder for `TorBoxClient`, allowing customization of the base URL and HTTP client.
    pub fn builder() -> TorBoxClientBuilder {
        TorBoxClientBuilder::default()
    }

    /// Access the Torrents API namespace.
    pub fn torrents(&self) -> crate::api::torrents::Torrents<'_> {
        crate::api::torrents::Torrents::new(self)
    }

    /// Access the Web Downloads API namespace.
    pub fn webdl(&self) -> crate::api::webdl::WebDl<'_> {
        crate::api::webdl::WebDl::new(self)
    }

    /// Access the Usenet API namespace.
    pub fn usenet(&self) -> crate::api::usenet::Usenet<'_> {
        crate::api::usenet::Usenet::new(self)
    }

    /// Access the General API namespace.
    pub fn general(&self) -> crate::api::general::General<'_> {
        crate::api::general::General::new(self)
    }

    /// Access the Notifications API namespace.
    pub fn notifications(&self) -> crate::api::notifications::Notifications<'_> {
        crate::api::notifications::Notifications::new(self)
    }

    /// Access the User API namespace.
    pub fn user(&self) -> crate::api::user::User<'_> {
        crate::api::user::User::new(self)
    }

    /// Access the RSS API namespace.
    pub fn rss(&self) -> crate::api::rss::Rss<'_> {
        crate::api::rss::Rss::new(self)
    }

    /// Access the Integrations API namespace.
    pub fn integrations(&self) -> crate::api::integrations::Integrations<'_> {
        crate::api::integrations::Integrations::new(self)
    }

    /// Access the Queued API namespace.
    pub fn queued(&self) -> crate::api::queued::Queued<'_> {
        crate::api::queued::Queued::new(self)
    }

    /// Access the Stream API namespace.
    pub fn stream(&self) -> crate::api::stream::Stream<'_> {
        crate::api::stream::Stream::new(self)
    }

    /// Access the Vendors API namespace.
    pub fn vendors(&self) -> crate::api::vendors::Vendors<'_> {
        crate::api::vendors::Vendors::new(self)
    }

    /// Get a reference to the underlying reqwest client.
    pub(crate) fn reqwest_client(&self) -> &ReqwestClient {
        &self.client
    }

    /// Get the base URL configured for this client.
    pub(crate) fn base_url(&self) -> &Url {
        &self.base_url
    }

    /// Get the raw API token.
    pub fn token(&self) -> &str {
        &self.token
    }

    /// Helper method to perform a one-shot torrent download link generation:
    /// 1. Adds the torrent (magnet/file).
    /// 2. Polls/waits until it is completed/cached in the user's account (supporting both cached and queued inputs).
    /// 3. Automatically retrieves all file IDs.
    /// 4. Requests the download link.
    /// 5. Automatically deletes the torrent from the account.
    ///
    /// This ensures no leftover files are kept on the account.
    #[tracing::instrument(skip(self, req))]
    pub async fn download_torrent_one_shot(
        &self,
        req: crate::api::torrents::CreateTorrentRequest,
        opts: TorrentOneShotOptions<'_>,
    ) -> Result<String> {
        let torrent_res = self.torrents().create(req).await?;
        let hash = torrent_res.hash.clone();
        let mut torrent_id = torrent_res.torrent_id;

        let link_res = async {
            let start = std::time::Instant::now();
            loop {
                if start.elapsed() > opts.poll_timeout {
                    return Err(TorBoxError::Api {
                        status: 408,
                        message: "Timeout waiting for torrent to complete/cache".to_string(),
                    });
                }

                // If not active yet, find the torrent ID in the active list using its hash
                if torrent_id.is_none() {
                    let list = self.torrents().list(Some(true)).await?;
                    if let Some(t) = list.iter().find(|t| t.hash.as_ref().map(|h| h.to_lowercase()) == Some(hash.to_lowercase())) {
                        torrent_id = Some(t.id);
                    }
                }

                if let Some(id) = torrent_id {
                    let list = self.torrents().list(Some(true)).await?;
                    if let Some(torrent) = list.iter().find(|t| t.id == id) {
                        if (torrent.download_finished || torrent.cached || torrent.progress >= 1.0) && !torrent.files.is_empty() {
                            let fids: Vec<u64> = torrent.files.iter().map(|f| f.id).collect();
                            let dl_link = self.torrents().request_dl(
                                id,
                                fids,
                                opts.zip_link,
                                opts.user_ip,
                                opts.redirect,
                                opts.append_name
                            ).await?;
                            return Ok(dl_link);
                        }
                    }
                }

                tokio::time::sleep(opts.poll_interval).await;
            }
        }.await;

        // Clean up: delete torrent from account (either active or queued)
        if let Some(id) = torrent_id {
            let _ = self.torrents().control(
                crate::api::torrents::TorrentControlTarget::Id(id),
                crate::api::torrents::TorrentAction::Delete,
            ).await;
        } else if let Some(qid) = torrent_res.queued_id {
            let _ = self.torrents().control_queued(
                qid,
                crate::api::torrents::TorrentAction::Delete,
            ).await;
        }

        link_res
    }

    /// Helper method to perform a one-shot WebDL download link generation:
    /// 1. Adds the WebDL download link.
    /// 2. Polls/waits until it is completed/downloaded.
    /// 3. Requests the download link.
    /// 4. Automatically deletes the WebDL from the account.
    #[tracing::instrument(skip(self, req))]
    pub async fn download_webdl_one_shot(
        &self,
        req: crate::api::webdl::CreateWebDlRequest,
        opts: WebDlOneShotOptions<'_>,
    ) -> Result<String> {
        let webdl_res = self.webdl().create(req).await?;
        let web_id = webdl_res.webdownload_id;

        let link_res = async {
            let start = std::time::Instant::now();
            loop {
                if start.elapsed() > opts.poll_timeout {
                    return Err(TorBoxError::Api {
                        status: 408,
                        message: "Timeout waiting for WebDL to complete".to_string(),
                    });
                }

                let list = self.webdl().list(Some(true)).await?;
                if let Some(download) = list.iter().find(|d| d.id == web_id) {
                    use crate::models::webdl::WebDownloadState;
                    if download.download_state == WebDownloadState::Completed ||
                       download.download_state == WebDownloadState::Downloaded ||
                       download.progress >= 1.0 {
                        let dl_link = self.webdl().request_dl(
                            web_id,
                            opts.file_ids.clone(),
                            opts.zip_link,
                            opts.user_ip,
                            opts.redirect,
                            opts.append_name
                        ).await?;
                        return Ok(dl_link);
                    }
                }

                tokio::time::sleep(opts.poll_interval).await;
            }
        }.await;

        // Clean up: delete webdl from account
        let _ = self.webdl().control(
            crate::api::webdl::WebDlControlTarget::Id(web_id),
            crate::api::webdl::WebDlAction::Delete,
        ).await;

        link_res
    }
}

/// A builder for constructing a `TorBoxClient`.
#[derive(Default)]
pub struct TorBoxClientBuilder {
    api_key: Option<String>,
    base_url: Option<Url>,
}

impl TorBoxClientBuilder {
    /// Sets the API key to use for requests. This is required.
    pub fn api_key(mut self, key: impl Into<String>) -> Self {
        self.api_key = Some(key.into());
        self
    }

    /// Sets a custom base URL for the API. Defaults to `https://api.torbox.app/v1/api/`.
    pub fn base_url(mut self, url: impl Into<Url>) -> Self {
        self.base_url = Some(url.into());
        self
    }

    /// Builds and returns the `TorBoxClient`.
    #[tracing::instrument(skip(self))]
    pub fn build(self) -> Result<TorBoxClient> {
        let api_key = self.api_key.ok_or_else(|| TorBoxError::Config(
            "API key is required to build TorBoxClient".into()
        ))?;

        let base_url = self.base_url.unwrap_or_else(|| {
            "https://api.torbox.app/v1/api/".parse().expect("Default base URL is valid")
        });

        let mut headers = header::HeaderMap::new();
        let mut auth_val = header::HeaderValue::from_str(&format!("Bearer {}", api_key))
            .map_err(|_| TorBoxError::Config("Invalid characters in API key".into()))?;
        auth_val.set_sensitive(true);
        headers.insert(header::AUTHORIZATION, auth_val);
        // It's good practice to set Accept to application/json
        headers.insert(header::ACCEPT, header::HeaderValue::from_static("application/json"));

        let client = ReqwestClient::builder()
            .redirect(reqwest::redirect::Policy::none())
            .default_headers(headers)
            .build()?;

        Ok(TorBoxClient { client, base_url, token: api_key })
    }
}

/// Options for the one-shot torrent download helper.
#[derive(TypedBuilder, Debug, Clone)]
pub struct TorrentOneShotOptions<'a> {
    #[builder(default, setter(strip_option))]
    pub zip_link: Option<bool>,
    
    #[builder(default, setter(strip_option))]
    pub user_ip: Option<&'a str>,
    
    #[builder(default, setter(strip_option))]
    pub redirect: Option<bool>,
    
    #[builder(default, setter(strip_option))]
    pub append_name: Option<bool>,
    
    #[builder(default = std::time::Duration::from_millis(500))]
    pub poll_interval: std::time::Duration,
    
    #[builder(default = std::time::Duration::from_secs(60))]
    pub poll_timeout: std::time::Duration,
}

/// Options for the one-shot WebDL download helper.
#[derive(TypedBuilder, Debug, Clone, Default)]
pub struct WebDlOneShotOptions<'a> {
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
    
    #[builder(default = std::time::Duration::from_millis(500))]
    pub poll_interval: std::time::Duration,
    
    #[builder(default = std::time::Duration::from_secs(60))]
    pub poll_timeout: std::time::Duration,
}
