use reqwest::{Client as ReqwestClient, header};
use std::fmt;
use std::time::Duration;
use url::Url;

use crate::api::{
    assistant::Assistant, downloads::Downloads, general::General, integrations::Integrations,
    notifications::Notifications, queued::Queued, rss::Rss, stream::Stream, tags::Tags,
    torrents::Torrents, usenet::Usenet, user::User, vendors::Vendors, webdl::WebDl,
};
use crate::auth::ApiKey;
use crate::error::{Result, TorBoxError};
use crate::http::HttpClient;

const DEFAULT_BASE_URL: &str = "https://api.torbox.app/v1/api/";
const DEFAULT_TIMEOUT: Duration = Duration::from_secs(30);
const DEFAULT_CONNECT_TIMEOUT: Duration = Duration::from_secs(10);
const DEFAULT_MAX_RETRIES: u32 = 3;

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

    /// Access the unified downloads routes (torrents, Usenet and web downloads).
    pub fn downloads(&self) -> Downloads<'_> {
        Downloads::new(&self.http)
    }

    /// Access tag management operations.
    pub fn tags(&self) -> Tags<'_> {
        Tags::new(&self.http)
    }

    /// Access the TorBox AI assistant.
    pub fn assistant(&self) -> Assistant<'_> {
        Assistant::new(&self.http)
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
}

/// Builder for constructing a [`TorBoxClient`].
#[derive(Default)]
pub struct TorBoxClientBuilder {
    api_key: Option<ApiKey>,
    base_url: Option<Url>,
    timeout: Option<Duration>,
    connect_timeout: Option<Duration>,
    custom_client: Option<ReqwestClient>,
    max_retries: Option<u32>,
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
    ///
    /// The timeout applies to a single attempt, so a request that exhausts its
    /// retries can take up to `timeout * (max_retries + 1)` plus backoff.
    pub fn timeout(mut self, timeout: Duration) -> Self {
        self.timeout = Some(timeout);
        self
    }

    /// Sets how long to wait for the TCP/TLS connection to a TorBox host.
    ///
    /// Defaults to 10 seconds. A short connect timeout matters because failed
    /// connections are retried: without it, an unroutable host would burn the
    /// full request timeout on every attempt.
    pub fn connect_timeout(mut self, connect_timeout: Duration) -> Self {
        self.connect_timeout = Some(connect_timeout);
        self
    }

    /// Replaces the default `reqwest::Client` with a custom instance.
    pub fn reqwest_client(mut self, client: ReqwestClient) -> Self {
        self.custom_client = Some(client);
        self
    }

    /// Sets how many times a transient failure is retried.
    ///
    /// The default is 3. Retried answers are `429`, `500`, `502`, `503`, `504`
    /// and the Cloudflare `520`-`524` range; retries honour `Retry-After` and
    /// otherwise wait 2s, 5s and 15s with jitter. Read-only requests (GET and
    /// DELETE) are also re-sent after a transport failure such as a dropped
    /// connection or a timed-out attempt. Mutating requests are never replayed
    /// after a transport failure, because the server may already have applied
    /// them. Set to `0` to disable retries.
    pub fn max_retries(mut self, max_retries: u32) -> Self {
        self.max_retries = Some(max_retries);
        self
    }

    /// Builds and initializes the [`TorBoxClient`].
    pub fn build(self) -> Result<TorBoxClient> {
        let base_url = self
            .base_url
            .unwrap_or_else(|| Url::parse(DEFAULT_BASE_URL).expect("Default base URL is valid"));

        let auth_header = if let Some(key) = &self.api_key {
            let mut val = header::HeaderValue::from_str(&format!("Bearer {}", key.as_str()))
                .map_err(|e| {
                    TorBoxError::Config(format!("Invalid API key characters for HTTP header: {e}"))
                })?;
            val.set_sensitive(true);
            Some(val)
        } else {
            None
        };

        let client = match self.custom_client {
            Some(c) => c,
            None => {
                let timeout = self.timeout.unwrap_or(DEFAULT_TIMEOUT);
                let connect_timeout = self.connect_timeout.unwrap_or(DEFAULT_CONNECT_TIMEOUT);
                ReqwestClient::builder()
                    .redirect(reqwest::redirect::Policy::none())
                    .timeout(timeout)
                    .connect_timeout(connect_timeout)
                    .build()
                    .map_err(TorBoxError::Transport)?
            }
        };

        let max_retries = self.max_retries.unwrap_or(DEFAULT_MAX_RETRIES);
        let http = HttpClient::new(client, base_url, self.api_key, auth_header, max_retries);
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
