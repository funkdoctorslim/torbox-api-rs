use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

use crate::models::id::{FileId, JobId};

/// Status and metadata for an asynchronous integration job.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct IntegrationJob {
    pub id: JobId,
    pub auth_id: Option<String>,
    pub hash: Option<String>,
    pub status: Option<String>,
    pub progress: Option<f64>,
    pub created_at: Option<String>,
    pub updated_at: Option<String>,
    #[serde(flatten)]
    pub extra: BTreeMap<String, serde_json::Value>,
}

/// Request to export a download to 1Fichier.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExportTo1FichierRequest {
    pub id: u64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub file_id: Option<FileId>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub zip: Option<bool>,
    #[serde(rename = "type", skip_serializing_if = "Option::is_none")]
    pub item_type: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub onefichier_token: Option<String>,
}

pub type ExportToOneFichierRequest = ExportTo1FichierRequest;

/// Request to export a download to Dropbox.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExportToDropboxRequest {
    pub id: u64,
    pub dropbox_token: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub file_id: Option<FileId>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub zip: Option<bool>,
    #[serde(rename = "type", skip_serializing_if = "Option::is_none")]
    pub item_type: Option<String>,
}

/// Request to export a download to Gofile.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExportToGofileRequest {
    pub id: u64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub file_id: Option<FileId>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub zip: Option<bool>,
    #[serde(rename = "type", skip_serializing_if = "Option::is_none")]
    pub item_type: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub gofile_token: Option<String>,
}

/// Request to export a download to Google Drive.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExportToGoogleDriveRequest {
    pub id: u64,
    pub google_token: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub file_id: Option<FileId>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub zip: Option<bool>,
    #[serde(rename = "type", skip_serializing_if = "Option::is_none")]
    pub item_type: Option<String>,
}

/// Request to export a download to Microsoft OneDrive.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExportToOneDriveRequest {
    pub id: u64,
    pub onedrive_token: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub file_id: Option<FileId>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub zip: Option<bool>,
    #[serde(rename = "type", skip_serializing_if = "Option::is_none")]
    pub item_type: Option<String>,
}

/// Request to export a download to Pixeldrain.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExportToPixeldrainRequest {
    pub id: u64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub file_id: Option<FileId>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub zip: Option<bool>,
    #[serde(rename = "type", skip_serializing_if = "Option::is_none")]
    pub item_type: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pixeldrain_token: Option<String>,
}

/// OAuth token registration request.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OAuthRegisterRequest {
    pub token: String,
    pub refresh_token: String,
}

/// Discord linked roles authorization data.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DiscordLinkedRolesRequest {
    pub discord_token: String,
}
