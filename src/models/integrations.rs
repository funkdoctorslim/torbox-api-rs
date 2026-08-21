use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::fmt;

use crate::models::id::{FileId, JobId};

/// Status and metadata for an asynchronous integration job (`GET /v1/api/integration/job/{job_id}`).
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
#[derive(Clone, Serialize, Deserialize)]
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

impl fmt::Debug for ExportTo1FichierRequest {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("ExportTo1FichierRequest")
            .field("id", &self.id)
            .field("file_id", &self.file_id)
            .field("zip", &self.zip)
            .field("item_type", &self.item_type)
            .field(
                "onefichier_token",
                &self.onefichier_token.as_ref().map(|_| "[REDACTED]"),
            )
            .finish()
    }
}

pub type ExportToOneFichierRequest = ExportTo1FichierRequest;

/// Request to export a download to Dropbox.
#[derive(Clone, Serialize, Deserialize)]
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

impl fmt::Debug for ExportToDropboxRequest {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("ExportToDropboxRequest")
            .field("id", &self.id)
            .field("dropbox_token", &"[REDACTED]")
            .field("file_id", &self.file_id)
            .field("zip", &self.zip)
            .field("item_type", &self.item_type)
            .finish()
    }
}

/// Request to export a download to Gofile.
#[derive(Clone, Serialize, Deserialize)]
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

impl fmt::Debug for ExportToGofileRequest {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("ExportToGofileRequest")
            .field("id", &self.id)
            .field("file_id", &self.file_id)
            .field("zip", &self.zip)
            .field("item_type", &self.item_type)
            .field(
                "gofile_token",
                &self.gofile_token.as_ref().map(|_| "[REDACTED]"),
            )
            .finish()
    }
}

/// Request to export a download to Google Drive.
#[derive(Clone, Serialize, Deserialize)]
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

impl fmt::Debug for ExportToGoogleDriveRequest {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("ExportToGoogleDriveRequest")
            .field("id", &self.id)
            .field("google_token", &"[REDACTED]")
            .field("file_id", &self.file_id)
            .field("zip", &self.zip)
            .field("item_type", &self.item_type)
            .finish()
    }
}

/// Request to export a download to Microsoft OneDrive.
#[derive(Clone, Serialize, Deserialize)]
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

impl fmt::Debug for ExportToOneDriveRequest {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("ExportToOneDriveRequest")
            .field("id", &self.id)
            .field("onedrive_token", &"[REDACTED]")
            .field("file_id", &self.file_id)
            .field("zip", &self.zip)
            .field("item_type", &self.item_type)
            .finish()
    }
}

/// Request to export a download to Pixeldrain.
#[derive(Clone, Serialize, Deserialize)]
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

impl fmt::Debug for ExportToPixeldrainRequest {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("ExportToPixeldrainRequest")
            .field("id", &self.id)
            .field("file_id", &self.file_id)
            .field("zip", &self.zip)
            .field("item_type", &self.item_type)
            .field(
                "pixeldrain_token",
                &self.pixeldrain_token.as_ref().map(|_| "[REDACTED]"),
            )
            .finish()
    }
}

/// OAuth token registration request.
#[derive(Clone, Serialize, Deserialize)]
pub struct OAuthRegisterRequest {
    pub token: String,
    pub refresh_token: String,
}

impl fmt::Debug for OAuthRegisterRequest {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("OAuthRegisterRequest")
            .field("token", &"[REDACTED]")
            .field("refresh_token", &"[REDACTED]")
            .finish()
    }
}

/// Discord linked roles authorization data.
#[derive(Clone, Serialize, Deserialize)]
pub struct DiscordLinkedRolesRequest {
    pub discord_token: String,
}

impl fmt::Debug for DiscordLinkedRolesRequest {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("DiscordLinkedRolesRequest")
            .field("discord_token", &"[REDACTED]")
            .finish()
    }
}
