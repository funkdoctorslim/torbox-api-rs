use serde::{Deserialize, Serialize};

/// Data for video/audio streaming.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StreamData {
    pub stream_url: String,
    #[serde(default)]
    pub mime_type: Option<String>,
    #[serde(default)]
    pub duration: Option<f64>,
}
