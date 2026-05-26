use thiserror::Error;

#[derive(Error, Debug)]
pub enum TorBoxError {
    #[error("HTTP request failed: {0}")]
    Reqwest(#[from] reqwest::Error),

    #[error("Serialization failed: {0}")]
    Serde(#[from] serde_json::Error),

    #[error("API returned an error ({status}): {message}")]
    Api {
        status: u16,
        message: String,
    },

    #[error("URL parsing error: {0}")]
    Url(#[from] url::ParseError),
    
    #[error("Configuration error: {0}")]
    Config(String),
}

pub type Result<T> = std::result::Result<T, TorBoxError>;
