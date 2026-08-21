use serde::{Deserialize, Serialize};

/// Status of an integration job.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct JobStatus {
    pub id: u64,
    #[serde(default)]
    pub hash: Option<String>,
    #[serde(default)]
    pub status: Option<String>,
    #[serde(default)]
    pub progress: Option<f64>,
    #[serde(default)]
    pub created_at: Option<String>,
    #[serde(default)]
    pub updated_at: Option<String>,
}

/// Details of connected OAuth integrations.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OAuthIntegration {
    #[serde(default)]
    pub provider: Option<String>,
    #[serde(default)]
    pub connected: Option<bool>,
    #[serde(default)]
    pub username: Option<String>,
}

/// Request structure for cloud storage export integrations.
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct CloudExportRequest {
    pub id: u64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub file_id: Option<u64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub zip: Option<bool>,
    #[serde(rename = "type", default, skip_serializing_if = "Option::is_none")]
    pub item_type: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub token: Option<String>,
}

/// Response returned when a cloud export job is created.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CloudExportResponse {
    pub job_id: Option<u64>,
    #[serde(default)]
    pub hash: Option<String>,
    #[serde(default)]
    pub status: Option<String>,
}
