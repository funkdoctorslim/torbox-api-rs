use reqwest::{Client as ReqwestClient, RequestBuilder, StatusCode, header};
use serde::de::DeserializeOwned;
use std::sync::Arc;
use std::time::Duration;
use url::Url;

use crate::auth::ApiKey;
use crate::error::{Result, TorBoxApiError, TorBoxError};
use crate::models::response::ApiResponse;

const MAX_SNIPPET_LEN: usize = 512;
const RETRY_DELAYS_SECS: [u64; 3] = [2, 5, 15];

/// Internal HTTP transport engine for communicating with the TorBox API.
#[derive(Clone)]
pub(crate) struct HttpClient {
    pub(crate) client: ReqwestClient,
    pub(crate) base_url: Arc<Url>,
    pub(crate) api_key: Option<ApiKey>,
    pub(crate) auth_header: Option<header::HeaderValue>,
    max_retries: u32,
}

impl HttpClient {
    pub(crate) fn new(
        client: ReqwestClient,
        base_url: Url,
        api_key: Option<ApiKey>,
        auth_header: Option<header::HeaderValue>,
        max_retries: u32,
    ) -> Self {
        let mut normalized_base = base_url;
        if !normalized_base.path().ends_with('/') {
            let mut new_path = normalized_base.path().to_string();
            new_path.push('/');
            normalized_base.set_path(&new_path);
        }

        Self {
            client,
            base_url: Arc::new(normalized_base),
            api_key,
            auth_header,
            max_retries,
        }
    }

    /// Resolves a path relative to the base URL.
    ///
    /// If `path == "/"`, resolves against the domain root (`https://api.torbox.app/`).
    pub(crate) fn url(&self, path: &str) -> Result<Url> {
        if path == "/" {
            return self.base_url.join("/").map_err(TorBoxError::from);
        }
        let clean_path = path.trim_start_matches('/');
        self.base_url.join(clean_path).map_err(TorBoxError::from)
    }

    /// Returns a reference to the API key if configured.
    pub(crate) fn api_key(&self) -> Option<&ApiKey> {
        self.api_key.as_ref()
    }

    /// Prepares a request builder with default headers and authorization.
    pub(crate) fn prepare(&self, builder: RequestBuilder) -> RequestBuilder {
        self.prepare_accept(builder, "application/json")
    }

    /// Prepares a request builder that accepts server-sent events.
    pub(crate) fn prepare_sse(&self, builder: RequestBuilder) -> RequestBuilder {
        self.prepare_accept(builder, "text/event-stream")
    }

    fn prepare_accept(&self, mut builder: RequestBuilder, accept: &'static str) -> RequestBuilder {
        builder = builder.header(header::ACCEPT, accept);
        if let Some(auth_val) = &self.auth_header {
            builder = builder.header(header::AUTHORIZATION, auth_val.clone());
        }
        builder
    }

    pub(crate) fn get(&self, path: &str) -> Result<RequestBuilder> {
        let url = self.url(path)?;
        Ok(self.prepare(self.client.get(url)))
    }

    pub(crate) fn post(&self, path: &str) -> Result<RequestBuilder> {
        let url = self.url(path)?;
        Ok(self.prepare(self.client.post(url)))
    }

    /// Prepares a POST request that asks the server for an SSE response.
    pub(crate) fn post_sse(&self, path: &str) -> Result<RequestBuilder> {
        let url = self.url(path)?;
        Ok(self.prepare_sse(self.client.post(url)))
    }

    pub(crate) fn put(&self, path: &str) -> Result<RequestBuilder> {
        let url = self.url(path)?;
        Ok(self.prepare(self.client.put(url)))
    }

    pub(crate) fn delete(&self, path: &str) -> Result<RequestBuilder> {
        let url = self.url(path)?;
        Ok(self.prepare(self.client.delete(url)))
    }

    pub(crate) fn patch(&self, path: &str) -> Result<RequestBuilder> {
        let url = self.url(path)?;
        Ok(self.prepare(self.client.patch(url)))
    }

    pub(crate) fn get_url(&self, url: Url) -> RequestBuilder {
        self.prepare(self.client.get(url))
    }

    pub(crate) fn post_url(&self, url: Url) -> RequestBuilder {
        self.prepare(self.client.post(url))
    }

    pub(crate) fn delete_url(&self, url: Url) -> RequestBuilder {
        self.prepare(self.client.delete(url))
    }

    /// Sends a request, retrying `429`, `500` and `503` answers.
    ///
    /// `Retry-After` is honoured when present. Otherwise the delay grows from
    /// 2s to 5s to 15s. Bodies that cannot be cloned (streamed multipart
    /// uploads) are sent once and never retried.
    pub(crate) async fn send_request(&self, builder: RequestBuilder) -> Result<reqwest::Response> {
        let mut attempt = 0u32;
        loop {
            let Some(attempt_builder) = builder.try_clone() else {
                return builder.send().await.map_err(TorBoxError::Transport);
            };
            let response = attempt_builder
                .send()
                .await
                .map_err(TorBoxError::Transport)?;
            let status = response.status();

            if attempt < self.max_retries && is_retryable(status) {
                let delay = retry_delay(&response, attempt);
                tracing::warn!(
                    status = %status,
                    attempt = attempt + 1,
                    max_attempts = self.max_retries + 1,
                    wait_secs = delay.as_secs(),
                    "retrying TorBox request"
                );
                drop(response);
                tokio::time::sleep(delay).await;
                attempt += 1;
                continue;
            }

            return Ok(response);
        }
    }

    /// Executes a request and deserializes the `data` field of the TorBox response.
    pub(crate) async fn execute_json<T: DeserializeOwned>(
        &self,
        builder: RequestBuilder,
    ) -> Result<T> {
        let response = self.send_request(builder).await?;
        let status = response.status();
        let bytes = response.bytes().await.map_err(TorBoxError::Transport)?;

        if status.is_success() {
            // 1. Try parsing as standard ApiResponse<T>
            match serde_json::from_slice::<ApiResponse<T>>(&bytes) {
                Ok(envelope) => {
                    if envelope.success {
                        if let Some(data) = envelope.data {
                            Ok(data)
                        } else {
                            Err(TorBoxError::UnexpectedResponse {
                                status,
                                message: "API reported success but response payload 'data' was null or missing"
                                    .to_string(),
                                body: format_snippet(&bytes),
                            })
                        }
                    } else {
                        let data = serde_json::from_slice::<ApiResponse<serde_json::Value>>(&bytes)
                            .ok()
                            .and_then(|parsed| parsed.data);
                        Err(TorBoxError::Api(TorBoxApiError {
                            status,
                            error: envelope.error,
                            detail: envelope.detail,
                            data,
                        }))
                    }
                }
                Err(parse_err) => {
                    // Check if the body contains a TorBox error envelope even on 2xx
                    if let Ok(envelope) =
                        serde_json::from_slice::<ApiResponse<serde_json::Value>>(&bytes)
                        && !envelope.success
                    {
                        return Err(TorBoxError::Api(TorBoxApiError {
                            status,
                            error: envelope.error,
                            detail: envelope.detail,
                            data: envelope.data,
                        }));
                    }

                    Err(TorBoxError::Json {
                        source: parse_err,
                        body: format_snippet(&bytes),
                    })
                }
            }
        } else {
            // Non-2xx HTTP status: Check for standard TorBox error envelope
            if let Ok(envelope) = serde_json::from_slice::<ApiResponse<serde_json::Value>>(&bytes) {
                return Err(TorBoxError::Api(TorBoxApiError {
                    status,
                    error: envelope.error,
                    detail: envelope.detail,
                    data: envelope.data,
                }));
            }

            Err(TorBoxError::UnexpectedResponse {
                status,
                message: format!(
                    "HTTP error {} with non-standard response body",
                    status.as_u16()
                ),
                body: format_snippet(&bytes),
            })
        }
    }

    /// Executes a request and deserializes the optional `data` field of the response.
    ///
    /// Unlike [`execute_json`](Self::execute_json), a successful response with
    /// `"data": null` returns `Ok(None)` instead of an error.
    pub(crate) async fn execute_json_optional<T: DeserializeOwned>(
        &self,
        builder: RequestBuilder,
    ) -> Result<Option<T>> {
        let response = self.send_request(builder).await?;
        let status = response.status();
        let bytes = response.bytes().await.map_err(TorBoxError::Transport)?;

        if status.is_success() {
            match serde_json::from_slice::<ApiResponse<T>>(&bytes) {
                Ok(envelope) => {
                    if envelope.success {
                        Ok(envelope.data)
                    } else {
                        let data = serde_json::from_slice::<ApiResponse<serde_json::Value>>(&bytes)
                            .ok()
                            .and_then(|parsed| parsed.data);
                        Err(TorBoxError::Api(TorBoxApiError {
                            status,
                            error: envelope.error,
                            detail: envelope.detail,
                            data,
                        }))
                    }
                }
                Err(parse_err) => {
                    if let Ok(envelope) =
                        serde_json::from_slice::<ApiResponse<serde_json::Value>>(&bytes)
                        && !envelope.success
                    {
                        return Err(TorBoxError::Api(TorBoxApiError {
                            status,
                            error: envelope.error,
                            detail: envelope.detail,
                            data: envelope.data,
                        }));
                    }

                    Err(TorBoxError::Json {
                        source: parse_err,
                        body: format_snippet(&bytes),
                    })
                }
            }
        } else if let Ok(envelope) =
            serde_json::from_slice::<ApiResponse<serde_json::Value>>(&bytes)
        {
            Err(TorBoxError::Api(TorBoxApiError {
                status,
                error: envelope.error,
                detail: envelope.detail,
                data: envelope.data,
            }))
        } else {
            Err(TorBoxError::UnexpectedResponse {
                status,
                message: format!(
                    "HTTP error {} with non-standard response body",
                    status.as_u16()
                ),
                body: format_snippet(&bytes),
            })
        }
    }

    /// Executes a request expecting an empty or ignored data payload on success.
    pub(crate) async fn execute_empty(&self, builder: RequestBuilder) -> Result<()> {
        let response = self.send_request(builder).await?;
        let status = response.status();
        let bytes = response.bytes().await.map_err(TorBoxError::Transport)?;

        if status == reqwest::StatusCode::NO_CONTENT || (status.is_success() && bytes.is_empty()) {
            return Ok(());
        }

        if status.is_success() {
            match serde_json::from_slice::<ApiResponse<serde_json::Value>>(&bytes) {
                Ok(envelope) => {
                    if envelope.success {
                        Ok(())
                    } else {
                        let data = serde_json::from_slice::<ApiResponse<serde_json::Value>>(&bytes)
                            .ok()
                            .and_then(|parsed| parsed.data);
                        Err(TorBoxError::Api(TorBoxApiError {
                            status,
                            error: envelope.error,
                            detail: envelope.detail,
                            data,
                        }))
                    }
                }
                Err(parse_err) => Err(TorBoxError::Json {
                    source: parse_err,
                    body: format_snippet(&bytes),
                }),
            }
        } else {
            if let Ok(envelope) = serde_json::from_slice::<ApiResponse<serde_json::Value>>(&bytes) {
                return Err(TorBoxError::Api(TorBoxApiError {
                    status,
                    error: envelope.error,
                    detail: envelope.detail,
                    data: envelope.data,
                }));
            }

            Err(TorBoxError::UnexpectedResponse {
                status,
                message: format!(
                    "HTTP error {} with non-standard response body",
                    status.as_u16()
                ),
                body: format_snippet(&bytes),
            })
        }
    }

    /// Executes a request and returns the raw string body (e.g. for RSS feeds, plaintext).
    pub(crate) async fn execute_text(&self, builder: RequestBuilder) -> Result<String> {
        let response = self.send_request(builder).await?;
        let status = response.status();
        let text = response.text().await.map_err(TorBoxError::Transport)?;

        if !status.is_success() {
            if let Ok(envelope) = serde_json::from_str::<ApiResponse<serde_json::Value>>(&text) {
                return Err(TorBoxError::Api(TorBoxApiError {
                    status,
                    error: envelope.error,
                    detail: envelope.detail,
                    data: envelope.data,
                }));
            }

            return Err(TorBoxError::UnexpectedResponse {
                status,
                message: format!("HTTP error {} while fetching text content", status.as_u16()),
                body: Some(truncate_str(&text, MAX_SNIPPET_LEN)),
            });
        }

        Ok(text)
    }

    /// Executes a request and returns the raw byte payload (e.g. for binary PDF download, .torrent file).
    pub(crate) async fn execute_bytes(&self, builder: RequestBuilder) -> Result<Vec<u8>> {
        let response = self.send_request(builder).await?;
        let status = response.status();
        let bytes = response.bytes().await.map_err(TorBoxError::Transport)?;

        if !status.is_success() {
            if let Ok(envelope) = serde_json::from_slice::<ApiResponse<serde_json::Value>>(&bytes) {
                return Err(TorBoxError::Api(TorBoxApiError {
                    status,
                    error: envelope.error,
                    detail: envelope.detail,
                    data: envelope.data,
                }));
            }

            return Err(TorBoxError::UnexpectedResponse {
                status,
                message: format!(
                    "HTTP error {} while fetching binary content",
                    status.as_u16()
                ),
                body: format_snippet(&bytes),
            });
        }

        Ok(bytes.to_vec())
    }

    /// Executes a download request that might return a 3xx redirect or a JSON URL string.
    pub(crate) async fn execute_download_link(&self, builder: RequestBuilder) -> Result<String> {
        let response = self.send_request(builder).await?;
        let status = response.status();

        // 1. Check for 3xx redirect response
        if status.is_redirection() {
            if let Some(loc) = response.headers().get(header::LOCATION)
                && let Ok(loc_str) = loc.to_str()
            {
                return Ok(loc_str.to_string());
            }
            return Err(TorBoxError::UnexpectedResponse {
                status,
                message: "Received redirect response without a valid Location header".to_string(),
                body: None,
            });
        }

        let bytes = response.bytes().await.map_err(TorBoxError::Transport)?;

        if status.is_success() {
            // Try parsing as ApiResponse<String>
            match serde_json::from_slice::<ApiResponse<String>>(&bytes) {
                Ok(envelope) => {
                    if envelope.success {
                        if let Some(link) = envelope.data {
                            Ok(link)
                        } else {
                            Err(TorBoxError::UnexpectedResponse {
                                status,
                                message:
                                    "API reported success for download link, but data was null"
                                        .to_string(),
                                body: format_snippet(&bytes),
                            })
                        }
                    } else {
                        let data = serde_json::from_slice::<ApiResponse<serde_json::Value>>(&bytes)
                            .ok()
                            .and_then(|parsed| parsed.data);
                        Err(TorBoxError::Api(TorBoxApiError {
                            status,
                            error: envelope.error,
                            detail: envelope.detail,
                            data,
                        }))
                    }
                }
                Err(parse_err) => {
                    // Check if it was an error envelope
                    if let Ok(envelope) =
                        serde_json::from_slice::<ApiResponse<serde_json::Value>>(&bytes)
                        && !envelope.success
                    {
                        return Err(TorBoxError::Api(TorBoxApiError {
                            status,
                            error: envelope.error,
                            detail: envelope.detail,
                            data: envelope.data,
                        }));
                    }

                    Err(TorBoxError::UnexpectedResponse {
                        status,
                        message: format!(
                            "Failed to parse download link string from response: {parse_err}"
                        ),
                        body: format_snippet(&bytes),
                    })
                }
            }
        } else {
            if let Ok(envelope) = serde_json::from_slice::<ApiResponse<serde_json::Value>>(&bytes) {
                return Err(TorBoxError::Api(TorBoxApiError {
                    status,
                    error: envelope.error,
                    detail: envelope.detail,
                    data: envelope.data,
                }));
            }

            Err(TorBoxError::UnexpectedResponse {
                status,
                message: format!("HTTP error {} requesting download link", status.as_u16()),
                body: format_snippet(&bytes),
            })
        }
    }
}

fn format_snippet(bytes: &[u8]) -> Option<String> {
    if bytes.is_empty() {
        return None;
    }
    let s = String::from_utf8_lossy(bytes);
    Some(truncate_str(&s, MAX_SNIPPET_LEN))
}

fn is_retryable(status: StatusCode) -> bool {
    matches!(
        status,
        StatusCode::TOO_MANY_REQUESTS
            | StatusCode::INTERNAL_SERVER_ERROR
            | StatusCode::SERVICE_UNAVAILABLE
    )
}

fn retry_delay(response: &reqwest::Response, attempt: u32) -> Duration {
    response
        .headers()
        .get(header::RETRY_AFTER)
        .and_then(|value| value.to_str().ok())
        .and_then(|value| value.trim().parse::<u64>().ok())
        .map(Duration::from_secs)
        .unwrap_or_else(|| {
            Duration::from_secs(
                RETRY_DELAYS_SECS[attempt.min(RETRY_DELAYS_SECS.len() as u32 - 1) as usize],
            )
        })
}

fn truncate_str(s: &str, max_len: usize) -> String {
    if s.len() <= max_len {
        s.to_string()
    } else {
        let mut truncated = s.chars().take(max_len).collect::<String>();
        truncated.push_str("... (truncated)");
        truncated
    }
}
