use std::fmt;
use thiserror::Error;

/// An error returned by the TorBox API in its JSON response envelope.
#[derive(Debug, Clone, PartialEq)]
pub struct TorBoxApiError {
    /// The HTTP status code returned by the server.
    pub status: reqwest::StatusCode,
    /// An optional error code returned in the envelope (e.g. `"ENDPOINT_NOT_FOUND"`, `"BAD_TOKEN"`).
    pub error: Option<String>,
    /// An optional human-readable detail or error message.
    pub detail: Option<String>,
    /// Optional structured context returned alongside the error.
    ///
    /// TorBox uses this for account limits, for example `ACTIVE_LIMIT` returns
    /// `active_limit` and `current_active_downloads`.
    pub data: Option<serde_json::Value>,
}

impl fmt::Display for TorBoxApiError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "TorBox API error (status {})", self.status)?;
        if let Some(err) = &self.error {
            write!(f, " [{err}]")?;
        }
        if let Some(detail) = &self.detail {
            write!(f, ": {detail}")?;
        }
        Ok(())
    }
}

impl std::error::Error for TorBoxApiError {}

/// Main error type for `torbox-api-rs`.
#[derive(Error, Debug)]
pub enum TorBoxError {
    /// A network or transport failure occurred when contacting the TorBox API.
    #[error("HTTP transport error: {0}")]
    Transport(#[from] reqwest::Error),

    /// A local operation or polling loop timed out.
    #[error("Operation '{operation}' timed out after {duration:?}")]
    Timeout {
        /// The timeout duration that was exceeded.
        duration: std::time::Duration,
        /// Context or description of the operation that timed out.
        operation: &'static str,
    },

    /// The client was configured incorrectly (e.g. invalid URL or missing credentials).
    #[error("Configuration error: {0}")]
    Config(String),

    /// Failed to parse or construct a valid URL.
    #[error("URL error: {0}")]
    Url(#[from] url::ParseError),

    /// JSON serialization or deserialization failed.
    #[error("JSON error: {source}{}", .body.as_ref().map(|b| format!(" (raw response snippet: '{b}')")).unwrap_or_default())]
    Json {
        /// The underlying serde_json error.
        source: serde_json::Error,
        /// A safely bounded snippet of the raw response payload for debugging.
        body: Option<String>,
    },

    /// The TorBox API returned an error envelope or non-success response.
    #[error("{0}")]
    Api(#[from] TorBoxApiError),

    /// The API response was unexpected (e.g. non-JSON HTML error page, empty body, missing redirect).
    #[error("Unexpected response from server (status {status}): {message}{}", .body.as_ref().map(|b| format!(" (snippet: '{b}')")).unwrap_or_default())]
    UnexpectedResponse {
        /// The HTTP status code.
        status: reqwest::StatusCode,
        /// Explanation of why the response was unexpected.
        message: String,
        /// Bounded raw body snippet if available.
        body: Option<String>,
    },
}

/// Convenience alias for `std::result::Result<T, TorBoxError>`.
pub type Result<T> = std::result::Result<T, TorBoxError>;
