use reqwest::{Client as ReqwestClient, RequestBuilder, header};
use serde::de::DeserializeOwned;
use std::sync::Arc;
use url::Url;

use crate::auth::ApiKey;
use crate::error::{Result, TorBoxApiError, TorBoxError};
use crate::models::response::ApiResponse;

const MAX_SNIPPET_LEN: usize = 512;

/// Internal HTTP transport engine for communicating with the TorBox API.
#[derive(Clone)]
pub(crate) struct HttpClient {
    pub(crate) client: ReqwestClient,
    pub(crate) base_url: Arc<Url>,
    pub(crate) api_key: Option<ApiKey>,
}

impl HttpClient {
    pub(crate) fn new(client: ReqwestClient, base_url: Url, api_key: Option<ApiKey>) -> Self {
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
        }
    }

    /// Resolves a path relative to the base URL.
    pub(crate) fn url(&self, path: &str) -> Result<Url> {
        let clean_path = path.trim_start_matches('/');
        self.base_url.join(clean_path).map_err(TorBoxError::from)
    }

    /// Returns a reference to the API key if configured.
    pub(crate) fn api_key(&self) -> Option<&ApiKey> {
        self.api_key.as_ref()
    }

    /// Prepares a request builder with default headers and authorization.
    pub(crate) fn prepare(&self, mut builder: RequestBuilder) -> RequestBuilder {
        builder = builder.header(header::ACCEPT, "application/json");
        if let Some(key) = &self.api_key {
            let mut auth_val = header::HeaderValue::from_str(&format!("Bearer {}", key.as_str()))
                .expect("ApiKey contains valid header characters");
            auth_val.set_sensitive(true);
            builder = builder.header(header::AUTHORIZATION, auth_val);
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

    /// Executes a request and deserializes the `data` field of the TorBox response.
    pub(crate) async fn execute_json<T: DeserializeOwned>(
        &self,
        builder: RequestBuilder,
    ) -> Result<T> {
        let response = builder.send().await.map_err(TorBoxError::Transport)?;
        let status = response.status();
        let bytes = response.bytes().await.map_err(TorBoxError::Transport)?;

        // 1. Try parsing as standard ApiResponse<T>
        match serde_json::from_slice::<ApiResponse<T>>(&bytes) {
            Ok(envelope) => {
                if envelope.success {
                    if let Some(data) = envelope.data {
                        Ok(data)
                    } else {
                        Err(TorBoxError::UnexpectedResponse {
                            status,
                            message: "API reported success but response payload 'data' was null or missing".to_string(),
                            body: format_snippet(&bytes),
                        })
                    }
                } else {
                    Err(TorBoxError::Api(TorBoxApiError {
                        status,
                        error: envelope.error,
                        detail: envelope.detail,
                    }))
                }
            }
            Err(parse_err) => {
                // 2. Fallback: try parsing generic error envelope
                if let Ok(envelope) =
                    serde_json::from_slice::<ApiResponse<serde_json::Value>>(&bytes)
                    && !envelope.success
                {
                    return Err(TorBoxError::Api(TorBoxApiError {
                        status,
                        error: envelope.error,
                        detail: envelope.detail,
                    }));
                }

                // 3. If response was non-2xx, treat as unexpected HTTP error
                if !status.is_success() {
                    return Err(TorBoxError::UnexpectedResponse {
                        status,
                        message: format!(
                            "HTTP error {} with non-standard response body",
                            status.as_u16()
                        ),
                        body: format_snippet(&bytes),
                    });
                }

                // 4. Failed to parse expected JSON on a 2xx response
                Err(TorBoxError::Json {
                    source: parse_err,
                    body: format_snippet(&bytes),
                })
            }
        }
    }

    /// Executes a request expecting an empty or ignored data payload on success.
    pub(crate) async fn execute_empty(&self, builder: RequestBuilder) -> Result<()> {
        let response = builder.send().await.map_err(TorBoxError::Transport)?;
        let status = response.status();
        let bytes = response.bytes().await.map_err(TorBoxError::Transport)?;

        match serde_json::from_slice::<ApiResponse<serde_json::Value>>(&bytes) {
            Ok(envelope) => {
                if envelope.success {
                    Ok(())
                } else {
                    Err(TorBoxError::Api(TorBoxApiError {
                        status,
                        error: envelope.error,
                        detail: envelope.detail,
                    }))
                }
            }
            Err(parse_err) => {
                if !status.is_success() {
                    Err(TorBoxError::UnexpectedResponse {
                        status,
                        message: format!(
                            "HTTP error {} with non-standard response body",
                            status.as_u16()
                        ),
                        body: format_snippet(&bytes),
                    })
                } else {
                    Err(TorBoxError::Json {
                        source: parse_err,
                        body: format_snippet(&bytes),
                    })
                }
            }
        }
    }

    /// Executes a request and returns the raw string body (e.g. for RSS feeds, plaintext).
    pub(crate) async fn execute_text(&self, builder: RequestBuilder) -> Result<String> {
        let response = builder.send().await.map_err(TorBoxError::Transport)?;
        let status = response.status();
        let text = response.text().await.map_err(TorBoxError::Transport)?;

        if !status.is_success() {
            if let Ok(envelope) = serde_json::from_str::<ApiResponse<serde_json::Value>>(&text)
                && !envelope.success
            {
                return Err(TorBoxError::Api(TorBoxApiError {
                    status,
                    error: envelope.error,
                    detail: envelope.detail,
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

    /// Executes a request and returns the raw byte payload (e.g. for binary PDF download).
    pub(crate) async fn execute_bytes(&self, builder: RequestBuilder) -> Result<Vec<u8>> {
        let response = builder.send().await.map_err(TorBoxError::Transport)?;
        let status = response.status();
        let bytes = response.bytes().await.map_err(TorBoxError::Transport)?;

        if !status.is_success() {
            if let Ok(envelope) = serde_json::from_slice::<ApiResponse<serde_json::Value>>(&bytes)
                && !envelope.success
            {
                return Err(TorBoxError::Api(TorBoxApiError {
                    status,
                    error: envelope.error,
                    detail: envelope.detail,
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
        let response = builder.send().await.map_err(TorBoxError::Transport)?;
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

        // 2. Check for ApiResponse<String> or ApiResponse<serde_json::Value>
        match serde_json::from_slice::<ApiResponse<serde_json::Value>>(&bytes) {
            Ok(envelope) => {
                if envelope.success {
                    if let Some(data) = envelope.data {
                        if let Some(s) = data.as_str() {
                            return Ok(s.to_string());
                        }
                        if let Some(obj) = data.as_object()
                            && let Some(link) = obj
                                .get("link")
                                .or_else(|| obj.get("url"))
                                .and_then(|v| v.as_str())
                        {
                            return Ok(link.to_string());
                        }
                        Ok(data.to_string())
                    } else {
                        Err(TorBoxError::UnexpectedResponse {
                            status,
                            message: "API reported success for download link, but data was null"
                                .to_string(),
                            body: format_snippet(&bytes),
                        })
                    }
                } else {
                    Err(TorBoxError::Api(TorBoxApiError {
                        status,
                        error: envelope.error,
                        detail: envelope.detail,
                    }))
                }
            }
            Err(parse_err) => {
                if !status.is_success() {
                    return Err(TorBoxError::UnexpectedResponse {
                        status,
                        message: format!("HTTP error {} requesting download link", status.as_u16()),
                        body: format_snippet(&bytes),
                    });
                }

                Err(TorBoxError::Json {
                    source: parse_err,
                    body: format_snippet(&bytes),
                })
            }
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

fn truncate_str(s: &str, max_len: usize) -> String {
    if s.len() <= max_len {
        s.to_string()
    } else {
        let mut truncated = s.chars().take(max_len).collect::<String>();
        truncated.push_str("... (truncated)");
        truncated
    }
}
