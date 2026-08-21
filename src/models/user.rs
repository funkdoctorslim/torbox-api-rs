use crate::auth::SessionToken;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// Profile and account data for the authenticated TorBox user.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct UserProfile {
    pub id: Option<u64>,
    pub auth_id: Option<String>,
    pub email: Option<String>,
    pub plan: Option<u32>,
    pub total_downloaded: Option<u64>,
    pub is_subscribed: Option<bool>,
    pub premium_expires_at: Option<String>,
    pub customer: Option<String>,
    pub created_at: Option<String>,
    pub updated_at: Option<String>,
    pub settings: Option<UserSettings>,
    #[serde(flatten)]
    pub extra: BTreeMap<String, serde_json::Value>,
}

/// User account preferences and behavior settings.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
pub struct UserSettings {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub auto_delete: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub rss_notification: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub discord_notifications: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub email_notifications: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tg_notifications: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub language: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub timezone: Option<String>,
    #[serde(flatten)]
    pub extra: BTreeMap<String, serde_json::Value>,
}

/// Summary bandwidth and usage statistics for a user.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct UserStats {
    pub total_bytes_downloaded: Option<u64>,
    pub total_bytes_downloaded_month: Option<u64>,
    pub total_bytes_downloaded_day: Option<u64>,
    pub total_torrents: Option<u64>,
    pub total_web_downloads: Option<u64>,
    pub total_usenet_downloads: Option<u64>,
    #[serde(flatten)]
    pub extra: BTreeMap<String, serde_json::Value>,
}

/// Query parameters for retrieving detailed user statistics.
#[derive(Debug, Clone, Default)]
pub struct UserStatsOptions<'a> {
    pub general: Option<bool>,
    pub bandwidth: Option<bool>,
    pub bandwidth_grouping: Option<&'a str>,
}

impl<'a> UserStatsOptions<'a> {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn general(mut self, general: bool) -> Self {
        self.general = Some(general);
        self
    }

    pub fn bandwidth(mut self, bandwidth: bool) -> Self {
        self.bandwidth = Some(bandwidth);
        self
    }

    pub fn bandwidth_grouping(mut self, grouping: &'a str) -> Self {
        self.bandwidth_grouping = Some(grouping);
        self
    }
}

/// Referral data for a user account.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ReferralData {
    #[serde(default)]
    pub referral_code: Option<String>,
    #[serde(default)]
    pub referral_count: Option<u64>,
    #[serde(default)]
    pub total_earned: Option<f64>,
    #[serde(flatten)]
    pub extra: BTreeMap<String, serde_json::Value>,
}

/// User subscription details.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct UserSubscription {
    #[serde(default)]
    pub id: Option<u64>,
    #[serde(default)]
    pub plan: Option<String>,
    #[serde(default)]
    pub expires_at: Option<String>,
    #[serde(default)]
    pub active: Option<bool>,
    #[serde(flatten)]
    pub extra: BTreeMap<String, serde_json::Value>,
}

/// User transaction details.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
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
    #[serde(flatten)]
    pub extra: BTreeMap<String, serde_json::Value>,
}

/// Device code authorization initiation response.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DeviceAuthStartResponse {
    pub device_code: String,
    pub user_code: String,
    pub verification_uri: String,
    #[serde(default)]
    pub expires_in: u64,
    #[serde(default)]
    pub interval: u64,
}

/// Result of polling a device authorization code.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DeviceTokenResponse {
    #[serde(default)]
    pub token: Option<String>,
    #[serde(default)]
    pub access_token: Option<String>,
    #[serde(default)]
    pub session_token: Option<SessionToken>,
    #[serde(default)]
    pub token_type: Option<String>,
    #[serde(flatten)]
    pub extra: BTreeMap<String, serde_json::Value>,
}

/// Response from refreshing an API or session token.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RefreshTokenResponse {
    #[serde(default)]
    pub token: Option<String>,
    #[serde(default)]
    pub api_token: Option<String>,
    #[serde(default)]
    pub session_token: Option<SessionToken>,
    #[serde(default)]
    pub expires_at: Option<String>,
    #[serde(flatten)]
    pub extra: BTreeMap<String, serde_json::Value>,
}
