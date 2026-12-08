use reqwest::{Client as ReqwestClient, RequestBuilder, StatusCode, header, multipart};
use serde::Serialize;
use serde::de::DeserializeOwned;
use std::sync::Arc;
use std::time::Duration;
use url::Url;

use crate::auth::ApiKey;
use crate::error::{Result, TorBoxApiError, TorBoxError};
use crate::models::response::ApiResponse;

const MAX_SNIPPET_LEN: usize = 512;
const RETRY_DELAYS_SECS: [u64; 3] = [2, 5, 15];

/// Error text that identifies a TLS failure, which no retry can fix.
const TLS_FAILURE_MARKERS: [&str; 6] = [
    "certificate",
    "unknownissuer",
    "self-signed",
    "invalid dnsname",
    "hostname mismatch",
    "tls alert",
];

/// Whether a request may be replayed after a transport-level failure.
///
/// A transport failure leaves the outcome unknown: the server may or may not
/// have processed the request. Only requests that are safe to apply twice are
/// therefore re-sent.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Replay {
    /// Read-only or idempotent: re-sent when the connection drops.
    Safe,
    /// Mutating: sent at most once, so a create is never applied twice.
    Unsafe,
}

/// A prepared request together with its replay policy.
///
/// It deliberately does not `Deref` to [`RequestBuilder`]: builder methods
/// return a bare `RequestBuilder`, which would silently drop the policy.
pub(crate) struct Request {
    builder: RequestBuilder,
    replay: Replay,
}

impl Request {
    fn new(builder: RequestBuilder, replay: Replay) -> Self {
        Self { builder, replay }
    }

    /// Attaches a JSON body, keeping the replay policy.
    pub(crate) fn json<T: Serialize + ?Sized>(mut self, value: &T) -> Self {
        self.builder = self.builder.json(value);
        self
    }

    /// Attaches a URL-encoded form body, keeping the replay policy.
    pub(crate) fn form<T: Serialize + ?Sized>(mut self, value: &T) -> Self {
        self.builder = self.builder.form(value);
        self
    }

    /// Attaches a multipart body.
    ///
    /// Multipart bodies are streamed, so they cannot be cloned for another
    /// attempt; such a request is therefore always sent at most once.
    pub(crate) fn multipart(mut self, form: multipart::Form) -> Self {
        self.builder = self.builder.multipart(form);
        self.replay = Replay::Unsafe;
        self
    }
}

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

    pub(crate) fn get(&self, path: &str) -> Result<Request> {
        let url = self.url(path)?;
        Ok(self.get_url(url))
    }

    pub(crate) fn post(&self, path: &str) -> Result<Request> {
        let url = self.url(path)?;
        Ok(self.post_url(url))
    }

    /// Prepares a POST request that asks the server for an SSE response.
    pub(crate) fn post_sse(&self, path: &str) -> Result<Request> {
        let url = self.url(path)?;
        Ok(Request::new(
            self.prepare_sse(self.client.post(url)),
            Replay::Unsafe,
        ))
    }

    pub(crate) fn put(&self, path: &str) -> Result<Request> {
        let url = self.url(path)?;
        Ok(Request::new(
            self.prepare(self.client.put(url)),
            Replay::Unsafe,
        ))
    }

    pub(crate) fn delete(&self, path: &str) -> Result<Request> {
        let url = self.url(path)?;
        Ok(Request::new(
            self.prepare(self.client.delete(url)),
            Replay::Safe,
        ))
    }

    pub(crate) fn patch(&self, path: &str) -> Result<Request> {
        let url = self.url(path)?;
        Ok(Request::new(
            self.prepare(self.client.patch(url)),
            Replay::Unsafe,
        ))
    }

    pub(crate) fn get_url(&self, url: Url) -> Request {
        Request::new(self.prepare(self.client.get(url)), Replay::Safe)
    }

    pub(crate) fn post_url(&self, url: Url) -> Request {
        Request::new(self.prepare(self.client.post(url)), Replay::Unsafe)
    }

    pub(crate) fn delete_url(&self, url: Url) -> Request {
        Request::new(self.prepare(self.client.delete(url)), Replay::Safe)
    }

    /// Sends a request and hands the streaming response to the caller.
    ///
    /// Used for server-sent events, where buffering the body is not possible.
    /// Transient failures are retried before the response is returned.
    pub(crate) async fn send_request(&self, request: Request) -> Result<reqwest::Response> {
        let Request { builder, replay } = request;
        let mut attempt = 0u32;
        loop {
            let Some(attempt_builder) = builder.try_clone() else {
                return builder.send().await.map_err(TorBoxError::Transport);
            };

            let response = match attempt_builder.send().await {
                Ok(response) => response,
                Err(err) => {
                    if let Some(delay) = self.transport_retry_delay(&err, replay, attempt) {
                        warn_transport(&err, attempt, self.max_retries, delay);
                        tokio::time::sleep(delay).await;
                        attempt += 1;
                        continue;
                    }
                    return Err(TorBoxError::Transport(err));
                }
            };

            if let Some(delay) = self.status_retry_delay(&response, attempt) {
                warn_status(response.status(), attempt, self.max_retries, delay);
                drop(response);
                tokio::time::sleep(delay).await;
                attempt += 1;
                continue;
            }

            return Ok(response);
        }
    }

    /// Sends a request, buffers the response and retries transient failures.
    ///
    /// Retries cover transport-level failures (dropped connections, timeouts,
    /// truncated bodies) as well as `429`, `500`, `502`, `503` and `504`
    /// answers. `Retry-After` is honoured when present, otherwise the delay
    /// grows from 2s to 5s to 15s with jitter. Streamed bodies that cannot be
    /// cloned (multipart uploads) are sent once and never retried.
    async fn fetch(&self, request: Request) -> Result<(StatusCode, header::HeaderMap, Vec<u8>)> {
        let Request { builder, replay } = request;
        let mut attempt = 0u32;
        loop {
            let Some(attempt_builder) = builder.try_clone() else {
                let response = builder.send().await.map_err(TorBoxError::Transport)?;
                return read_body(response).await;
            };

            let response = match attempt_builder.send().await {
                Ok(response) => response,
                Err(err) => {
                    if let Some(delay) = self.transport_retry_delay(&err, replay, attempt) {
                        warn_transport(&err, attempt, self.max_retries, delay);
                        tokio::time::sleep(delay).await;
                        attempt += 1;
                        continue;
                    }
                    return Err(TorBoxError::Transport(err));
                }
            };

            if let Some(delay) = self.status_retry_delay(&response, attempt) {
                warn_status(response.status(), attempt, self.max_retries, delay);
                drop(response);
                tokio::time::sleep(delay).await;
                attempt += 1;
                continue;
            }

            match read_body(response).await {
                Ok(body) => return Ok(body),
                Err(err) => {
                    let delay = match &err {
                        TorBoxError::Transport(source) => {
                            self.transport_retry_delay(source, replay, attempt)
                        }
                        _ => None,
                    };
                    if let Some(delay) = delay {
                        tracing::warn!(
                            attempt = attempt + 1,
                            max_attempts = self.max_retries + 1,
                            wait_secs = delay.as_secs_f32(),
                            "retrying TorBox request after the body read failed"
                        );
                        tokio::time::sleep(delay).await;
                        attempt += 1;
                        continue;
                    }
                    return Err(err);
                }
            }
        }
    }

    /// Backoff for a transport failure worth retrying, if any.
    fn transport_retry_delay(
        &self,
        err: &reqwest::Error,
        replay: Replay,
        attempt: u32,
    ) -> Option<Duration> {
        if attempt >= self.max_retries || replay != Replay::Safe || !is_retryable_transport(err) {
            return None;
        }
        Some(backoff_delay(attempt))
    }

    /// Backoff before retrying a retryable status answer, if any.
    fn status_retry_delay(&self, response: &reqwest::Response, attempt: u32) -> Option<Duration> {
        if attempt >= self.max_retries || !is_retryable_status(response.status()) {
            return None;
        }
        Some(retry_delay(response, attempt))
    }

    /// Executes a request and deserializes the `data` field of the TorBox response.
    pub(crate) async fn execute_json<T: DeserializeOwned>(&self, request: Request) -> Result<T> {
        let (status, _, bytes) = self.fetch(request).await?;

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
        request: Request,
    ) -> Result<Option<T>> {
        let (status, _, bytes) = self.fetch(request).await?;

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
    pub(crate) async fn execute_empty(&self, request: Request) -> Result<()> {
        let (status, _, bytes) = self.fetch(request).await?;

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
    pub(crate) async fn execute_text(&self, request: Request) -> Result<String> {
        let (status, _, bytes) = self.fetch(request).await?;
        let text = String::from_utf8_lossy(&bytes).into_owned();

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
    pub(crate) async fn execute_bytes(&self, request: Request) -> Result<Vec<u8>> {
        let (status, _, bytes) = self.fetch(request).await?;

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

        Ok(bytes)
    }

    /// Executes a download request that might return a 3xx redirect or a JSON URL string.
    pub(crate) async fn execute_download_link(&self, request: Request) -> Result<String> {
        let (status, headers, bytes) = self.fetch(request).await?;

        // 1. Check for 3xx redirect response
        if status.is_redirection() {
            if let Some(loc) = headers.get(header::LOCATION)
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

/// Buffers a response body into memory.
async fn read_body(
    response: reqwest::Response,
) -> Result<(StatusCode, header::HeaderMap, Vec<u8>)> {
    let status = response.status();
    let headers = response.headers().clone();
    let bytes = response.bytes().await.map_err(TorBoxError::Transport)?;
    Ok((status, headers, bytes.to_vec()))
}

/// Status answers worth another attempt: rate limiting, server errors and the
/// gateway/Cloudflare failures a proxy in front of TorBox produces.
fn is_retryable_status(status: StatusCode) -> bool {
    matches!(
        status,
        StatusCode::TOO_MANY_REQUESTS
            | StatusCode::INTERNAL_SERVER_ERROR
            | StatusCode::BAD_GATEWAY
            | StatusCode::SERVICE_UNAVAILABLE
            | StatusCode::GATEWAY_TIMEOUT
    ) || (520..=524).contains(&status.as_u16())
}

/// Transport failures that another attempt could plausibly fix.
///
/// Builder errors and redirect handling are deterministic, and a TLS failure
/// (expired certificate, hostname mismatch) fails identically every time, so
/// those are never retried.
fn is_retryable_transport(err: &reqwest::Error) -> bool {
    if err.is_builder() || err.is_redirect() || is_tls_failure(err) {
        return false;
    }
    if err.is_decode() {
        // A body truncated by a dropped connection is reported as a decode
        // error wrapping a body error. Genuine payload decoding failures are
        // deterministic and must not be retried.
        return decode_wraps_body_failure(err);
    }
    err.is_timeout() || err.is_connect() || err.is_request() || err.is_body()
}

/// Whether a decode error is really a body read that was cut short.
fn decode_wraps_body_failure(err: &reqwest::Error) -> bool {
    let mut source = std::error::Error::source(err);
    while let Some(current) = source {
        if let Some(inner) = current.downcast_ref::<reqwest::Error>() {
            return inner.is_body() || inner.is_request() || inner.is_timeout();
        }
        source = current.source();
    }
    false
}

/// Detects TLS failures by walking the error's source chain.
fn is_tls_failure(err: &reqwest::Error) -> bool {
    messages_indicate_tls_failure(err)
}

/// Whether any message in an error chain looks like a TLS failure.
fn messages_indicate_tls_failure(err: &(dyn std::error::Error + 'static)) -> bool {
    let mut source: Option<&(dyn std::error::Error + 'static)> = Some(err);
    while let Some(current) = source {
        let text = current.to_string().to_ascii_lowercase();
        if TLS_FAILURE_MARKERS
            .iter()
            .any(|marker| text.contains(marker))
        {
            return true;
        }
        source = current.source();
    }
    false
}

fn warn_transport(err: &reqwest::Error, attempt: u32, max_retries: u32, delay: Duration) {
    tracing::warn!(
        error = %err,
        attempt = attempt + 1,
        max_attempts = max_retries + 1,
        wait_secs = delay.as_secs_f32(),
        "retrying TorBox request after a transport failure"
    );
}

fn warn_status(status: StatusCode, attempt: u32, max_retries: u32, delay: Duration) {
    tracing::warn!(
        status = %status,
        attempt = attempt + 1,
        max_attempts = max_retries + 1,
        wait_secs = delay.as_secs_f32(),
        "retrying TorBox request"
    );
}

/// Delay before the next attempt, honouring `Retry-After` when present.
fn retry_delay(response: &reqwest::Response, attempt: u32) -> Duration {
    response
        .headers()
        .get(header::RETRY_AFTER)
        .and_then(|value| value.to_str().ok())
        .and_then(|value| value.trim().parse::<u64>().ok())
        .map(Duration::from_secs)
        .unwrap_or_else(|| backoff_delay(attempt))
}

/// Backoff before the next attempt, with jitter so that parallel commands and
/// polling loops do not retry in lockstep.
fn backoff_delay(attempt: u32) -> Duration {
    let last = RETRY_DELAYS_SECS.len() as u32 - 1;
    let base_ms = RETRY_DELAYS_SECS[attempt.min(last) as usize] * 1000;
    Duration::from_millis(base_ms + jitter_millis(base_ms))
}

/// Up to a quarter of the base delay, derived from the clock so no RNG
/// dependency is needed.
fn jitter_millis(base_ms: u64) -> u64 {
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|elapsed| u64::from(elapsed.subsec_nanos()))
        .unwrap_or(0);
    nanos % (base_ms / 4).max(1)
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

#[cfg(test)]
mod tests {
    use super::*;
    use std::fmt;

    /// An error chain that can be built without a live connection.
    #[derive(Debug)]
    struct Chain {
        message: &'static str,
        source: Option<Box<Chain>>,
    }

    impl fmt::Display for Chain {
        fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
            f.write_str(self.message)
        }
    }

    impl std::error::Error for Chain {
        fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
            self.source
                .as_deref()
                .map(|source| source as &(dyn std::error::Error + 'static))
        }
    }

    #[test]
    fn detects_tls_failures_anywhere_in_the_source_chain() {
        let error = Chain {
            message: "error sending request",
            source: Some(Box::new(Chain {
                message: "invalid peer certificate: UnknownIssuer",
                source: None,
            })),
        };
        assert!(messages_indicate_tls_failure(&error));
    }

    #[test]
    fn transient_failures_are_not_mistaken_for_tls_failures() {
        let error = Chain {
            message: "connection reset by peer",
            source: Some(Box::new(Chain {
                message: "connection reset",
                source: None,
            })),
        };
        assert!(!messages_indicate_tls_failure(&error));
    }

    #[test]
    fn retryable_statuses_cover_gateway_failures() {
        for status in [
            StatusCode::TOO_MANY_REQUESTS,
            StatusCode::INTERNAL_SERVER_ERROR,
            StatusCode::BAD_GATEWAY,
            StatusCode::SERVICE_UNAVAILABLE,
            StatusCode::GATEWAY_TIMEOUT,
            StatusCode::from_u16(522).unwrap(),
        ] {
            assert!(is_retryable_status(status), "{status} should be retryable");
        }
        for status in [
            StatusCode::OK,
            StatusCode::NOT_FOUND,
            StatusCode::UNAUTHORIZED,
            StatusCode::from_u16(519).unwrap(),
        ] {
            assert!(!is_retryable_status(status), "{status} should not retry");
        }
    }

    #[test]
    fn backoff_grows_then_stays_bounded() {
        let first = backoff_delay(0).as_millis();
        let last = backoff_delay(9).as_millis();
        assert!(
            (2000..=2500).contains(&first),
            "unexpected first delay {first}"
        );
        assert!(
            (15000..=18750).contains(&last),
            "unexpected last delay {last}"
        );
    }
}
