use reqwest::Client as ReqwestClient;
use std::fmt;
use std::time::Duration;
use url::Url;

use crate::api::{
    general::General, integrations::Integrations, notifications::Notifications, queued::Queued,
    rss::Rss, stream::Stream, torrents::Torrents, usenet::Usenet, user::User, vendors::Vendors,
    webdl::WebDl,
};
use crate::auth::ApiKey;
use crate::convenience::{
    OneShotDownload, OneShotOptions, download_torrent_one_shot, download_webdl_one_shot,
};
use crate::error::{Result, TorBoxError};
use crate::http::HttpClient;
use crate::models::torrents::CreateTorrentRequest;
use crate::models::webdl::CreateWebDownloadRequest;

const DEFAULT_BASE_URL: &str = "https://api.torbox.app/v1/api/";
const DEFAULT_TIMEOUT: Duration = Duration::from_secs(30);

/// The primary client for interacting with the TorBox HTTP API.
#[derive(Clone)]
pub struct TorBoxClient {
    http: HttpClient,
}

impl fmt::Debug for TorBoxClient {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("TorBoxClient")
            .field("base_url", &self.http.base_url)
            .field("api_key", &self.http.api_key)
            .finish()
    }
}

impl TorBoxClient {
    /// Creates a new `TorBoxClient` with the default base URL and provided API key.
    pub fn new(api_key: impl Into<ApiKey>) -> Result<Self> {
        Self::builder().api_key(api_key).build()
    }

    /// Creates an unauthenticated `TorBoxClient` (e.g. for device authorization or public routes).
    pub fn anonymous() -> Result<Self> {
        Self::builder().build()
    }

    /// Starts building a `TorBoxClient` with custom configuration.
    pub fn builder() -> TorBoxClientBuilder {
        TorBoxClientBuilder::default()
    }

    /// Access General API operations (stats, status, speedtest, changelogs).
    pub fn general(&self) -> General<'_> {
        General::new(&self.http)
    }

    /// Access User and account management operations.
    pub fn user(&self) -> User<'_> {
        User::new(&self.http)
    }

    /// Access Torrent management and download operations.
    pub fn torrents(&self) -> Torrents<'_> {
        Torrents::new(&self.http)
    }

    /// Access Web Download (Debrid) operations.
    pub fn webdl(&self) -> WebDl<'_> {
        WebDl::new(&self.http)
    }

    /// Access Usenet download operations.
    pub fn usenet(&self) -> Usenet<'_> {
        Usenet::new(&self.http)
    }

    /// Access Queued downloads operations.
    pub fn queued(&self) -> Queued<'_> {
        Queued::new(&self.http)
    }

    /// Access RSS feed automation operations.
    pub fn rss(&self) -> Rss<'_> {
        Rss::new(&self.http)
    }

    /// Access User notifications operations.
    pub fn notifications(&self) -> Notifications<'_> {
        Notifications::new(&self.http)
    }

    /// Access Media streaming operations.
    pub fn stream(&self) -> Stream<'_> {
        Stream::new(&self.http)
    }

    /// Access Cloud integrations and OAuth operations.
    pub fn integrations(&self) -> Integrations<'_> {
        Integrations::new(&self.http)
    }

    /// Access Vendor management operations.
    pub fn vendors(&self) -> Vendors<'_> {
        Vendors::new(&self.http)
    }

    /// Returns the configured API base URL.
    pub fn base_url(&self) -> &Url {
        &self.http.base_url
    }

    /// Returns the configured API key, if present.
    pub fn api_key(&self) -> Option<&ApiKey> {
        self.http.api_key()
    }

    /// Helper method to perform a one-shot torrent download:
    /// adds the torrent, waits for completion, retrieves the download URL,
    /// and deletes the item from the account.
    #[tracing::instrument(skip(self, req))]
    pub async fn download_torrent_one_shot(
        &self,
        req: CreateTorrentRequest,
        opts: OneShotOptions<'_>,
    ) -> Result<OneShotDownload> {
        download_torrent_one_shot(&self.torrents(), req, opts).await
    }

    /// Helper method to perform a one-shot web download:
    /// adds the link, waits for completion, retrieves the download URL,
    /// and deletes the item from the account.
    #[tracing::instrument(skip(self, req))]
    pub async fn download_webdl_one_shot(
        &self,
        req: CreateWebDownloadRequest,
        opts: OneShotOptions<'_>,
    ) -> Result<OneShotDownload> {
        download_webdl_one_shot(&self.webdl(), req, opts).await
    }
}

/// Builder for constructing a [`TorBoxClient`].
#[derive(Default)]
pub struct TorBoxClientBuilder {
    api_key: Option<ApiKey>,
    base_url: Option<Url>,
    timeout: Option<Duration>,
    custom_client: Option<ReqwestClient>,
}

impl TorBoxClientBuilder {
    /// Sets the API key to use for authenticated requests.
    pub fn api_key(mut self, key: impl Into<ApiKey>) -> Self {
        self.api_key = Some(key.into());
        self
    }

    /// Sets a custom base URL. Defaults to `https://api.torbox.app/v1/api/`.
    pub fn base_url(mut self, url: impl IntoUrl) -> Result<Self> {
        self.base_url = Some(url.into_url()?);
        Ok(self)
    }

    /// Sets a request timeout duration. Defaults to 30 seconds.
    pub fn timeout(mut self, timeout: Duration) -> Self {
        self.timeout = Some(timeout);
        self
    }

    /// Replaces the default `reqwest::Client` with a custom instance.
    pub fn reqwest_client(mut self, client: ReqwestClient) -> Self {
        self.custom_client = Some(client);
        self
    }

    /// Builds and initializes the [`TorBoxClient`].
    pub fn build(self) -> Result<TorBoxClient> {
        let base_url = self
            .base_url
            .unwrap_or_else(|| Url::parse(DEFAULT_BASE_URL).expect("Default base URL is valid"));

        let client = match self.custom_client {
            Some(c) => c,
            None => {
                let timeout = self.timeout.unwrap_or(DEFAULT_TIMEOUT);
                ReqwestClient::builder()
                    .redirect(reqwest::redirect::Policy::none())
                    .timeout(timeout)
                    .build()
                    .map_err(TorBoxError::Transport)?
            }
        };

        let http = HttpClient::new(client, base_url, self.api_key);
        Ok(TorBoxClient { http })
    }
}

/// Trait helper for parsing URL inputs cleanly.
pub trait IntoUrl {
    fn into_url(self) -> Result<Url>;
}

impl IntoUrl for Url {
    fn into_url(self) -> Result<Url> {
        Ok(self)
    }
}

impl IntoUrl for &str {
    fn into_url(self) -> Result<Url> {
        Url::parse(self).map_err(TorBoxError::Url)
    }
}

impl IntoUrl for String {
    fn into_url(self) -> Result<Url> {
        Url::parse(&self).map_err(TorBoxError::Url)
    }
}
