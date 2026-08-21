use serde::{Deserialize, Serialize};

/// Represents user profile data returned by `user/me`.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UserData {
    #[serde(default)]
    pub id: u64,
    #[serde(default)]
    pub auth_id: Option<String>,
    #[serde(default)]
    pub email: Option<String>,
    #[serde(default)]
    pub plan: Option<u32>,
    #[serde(default)]
    pub total_downloaded: Option<u64>,
    #[serde(default)]
    pub user_referral: Option<String>,
    #[serde(default)]
    pub base_settings: Option<BaseSettings>,
    #[serde(default)]
    pub created_at: Option<String>,
    #[serde(default)]
    pub updated_at: Option<String>,
}

/// Base settings for a TorBox user account.
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct BaseSettings {
    #[serde(default)]
    pub email_notifications: Option<bool>,
    #[serde(default)]
    pub web_notifications: Option<bool>,
    #[serde(default)]
    pub mobile_notifications: Option<bool>,
    #[serde(default)]
    pub rss_notifications: Option<bool>,
    #[serde(default)]
    pub download_speed_in_tab: Option<bool>,
    #[serde(default)]
    pub show_tracker_in_torrents: Option<bool>,
    #[serde(default)]
    pub stremio_quality: Option<Vec<i64>>,
    #[serde(default)]
    pub stremio_resolution: Option<Vec<i64>>,
    #[serde(default)]
    pub stremio_language: Option<Vec<i64>>,
    #[serde(default)]
    pub stremio_cache: Option<Vec<i64>>,
    #[serde(default)]
    pub stremio_size_lower: Option<i64>,
    #[serde(default)]
    pub google_drive_folder_id: Option<String>,
    #[serde(default)]
    pub onedrive_save_path: Option<String>,
    #[serde(default)]
    pub discord_id: Option<String>,
    #[serde(default)]
    pub discord_notifications: Option<bool>,
    #[serde(default)]
    pub stremio_allow_adult: Option<bool>,
    #[serde(default)]
    pub stremio_seed_torrents: Option<i64>,
    #[serde(default)]
    pub seed_torrents: Option<i64>,
    #[serde(default)]
    pub allow_zipped: Option<bool>,
    #[serde(default)]
    pub stremio_allow_zipped: Option<bool>,
    #[serde(default)]
    pub onefichier_folder_id: Option<String>,
    #[serde(default)]
    pub gofile_folder_id: Option<String>,
    #[serde(default)]
    pub jdownloader_notifications: Option<bool>,
}

/// Represents a search engine configuration for a user.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SearchEngine {
    #[serde(default)]
    pub id: Option<u64>,
    #[serde(default)]
    pub name: Option<String>,
    #[serde(default)]
    pub url: Option<String>,
    #[serde(default)]
    pub search_url: Option<String>,
}

/// Referral data for a user account.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ReferralData {
    #[serde(default)]
    pub referral_code: Option<String>,
    #[serde(default)]
    pub referral_count: Option<u64>,
    #[serde(default)]
    pub total_earned: Option<f64>,
}

/// User subscription details.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UserSubscription {
    #[serde(default)]
    pub id: Option<u64>,
    #[serde(default)]
    pub plan: Option<String>,
    #[serde(default)]
    pub expires_at: Option<String>,
    #[serde(default)]
    pub active: Option<bool>,
}

/// User transaction details.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UserTransaction {
    #[serde(default)]
    pub id: Option<String>,
    #[serde(default)]
    pub amount: Option<f64>,
    #[serde(default)]
    pub currency: Option<String>,
    #[serde(default)]
    pub status: Option<String>,
    #[serde(default)]
    pub date: Option<String>,
}

/// Device code auth start response.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DeviceCodeResponse {
    pub device_code: String,
    pub user_code: String,
    pub verification_uri: String,
    #[serde(default)]
    pub expires_in: u64,
    #[serde(default)]
    pub interval: u64,
}

/// Device code token poll response.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DeviceTokenResponse {
    pub access_token: String,
    pub token_type: String,
}
