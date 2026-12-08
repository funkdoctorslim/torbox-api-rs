use crate::auth::ApiKey;
use crate::models::serde_helpers::{flex_opt_f64, flex_opt_u32, flex_opt_u64};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::fmt;

/// Options for `GET /v1/api/user/me`.
#[derive(Debug, Clone, Default)]
pub struct UserProfileOptions {
    /// Include the account's settings in the response.
    pub settings: Option<bool>,
    /// Include aggregate download statistics in the response.
    pub download_stats: Option<bool>,
    /// Include referral information in the response.
    pub referral: Option<bool>,
}

impl UserProfileOptions {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn settings(mut self, value: bool) -> Self {
        self.settings = Some(value);
        self
    }

    pub fn download_stats(mut self, value: bool) -> Self {
        self.download_stats = Some(value);
        self
    }

    pub fn referral(mut self, value: bool) -> Self {
        self.referral = Some(value);
        self
    }

    /// Appends the enabled parameters to `url`.
    ///
    /// `false` is the server default, so it is omitted to keep request URLs stable.
    pub fn append_to(&self, url: &mut url::Url) {
        let enabled: Vec<&str> = [
            ("settings", self.settings),
            ("download_stats", self.download_stats),
            ("referral", self.referral),
        ]
        .into_iter()
        .filter_map(|(name, value)| (value == Some(true)).then_some(name))
        .collect();
        if enabled.is_empty() {
            return;
        }
        let mut pairs = url.query_pairs_mut();
        for name in enabled {
            pairs.append_pair(name, "true");
        }
    }
}

/// Profile and account data for the authenticated TorBox user (`GET /v1/api/user/me`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct UserProfile {
    #[serde(default, deserialize_with = "flex_opt_u64")]
    pub id: Option<u64>,
    pub auth_id: Option<String>,
    pub email: Option<String>,
    pub base_email: Option<String>,
    #[serde(default, deserialize_with = "flex_opt_u32")]
    pub plan: Option<u32>,
    #[serde(default, deserialize_with = "flex_opt_u64")]
    pub total_downloaded: Option<u64>,
    #[serde(default, deserialize_with = "flex_opt_u64")]
    pub total_bytes_downloaded: Option<u64>,
    #[serde(default, deserialize_with = "flex_opt_u64")]
    pub total_bytes_uploaded: Option<u64>,
    #[serde(default, deserialize_with = "flex_opt_u64")]
    pub torrents_downloaded: Option<u64>,
    #[serde(default, deserialize_with = "flex_opt_u64")]
    pub web_downloads_downloaded: Option<u64>,
    #[serde(default, deserialize_with = "flex_opt_u64")]
    pub usenet_downloads_downloaded: Option<u64>,
    pub is_subscribed: Option<bool>,
    pub premium_expires_at: Option<String>,
    pub cooldown_until: Option<String>,
    pub customer: Option<String>,
    pub user_referral: Option<String>,
    pub is_vendor: Option<bool>,
    #[serde(default, deserialize_with = "flex_opt_u64")]
    pub vendor_id: Option<u64>,
    #[serde(default, deserialize_with = "flex_opt_u64")]
    pub purchases_referred: Option<u64>,
    #[serde(default, deserialize_with = "flex_opt_u64")]
    pub additional_concurrent_slots: Option<u64>,
    pub long_term_seeding: Option<bool>,
    pub long_term_storage: Option<bool>,
    pub created_at: Option<String>,
    pub updated_at: Option<String>,
    pub settings: Option<UserSettings>,
    #[serde(flatten)]
    pub extra: BTreeMap<String, serde_json::Value>,
}

/// User account preferences and behavior settings (`BaseSettingsModel`).
#[derive(Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
pub struct UserSettings {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub email_notifications: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub web_notifications: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub mobile_notifications: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub rss_notifications: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub discord_notifications: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub telegram_notifications: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub jdownloader_notifications: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub webhook_notifications: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub webhook_url: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub discord_id: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub telegram_id: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub patreon_id: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub download_speed_in_tab: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub show_tracker_in_torrents: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub allow_zipped: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub append_filename_to_links: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub seed_torrents: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cdn_selection: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub dashboard_sort: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub mega_email: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub mega_password: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub google_drive_folder_id: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub onedrive_save_path: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub onefichier_api_key: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub onefichier_folder_id: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub gofile_api_key: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub gofile_folder_id: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pixeldrain_api_key: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub webdav_use_folder_view: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub webdav_use_local_files: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub webdav_flatten: Option<bool>,
    #[serde(flatten)]
    pub extra: BTreeMap<String, serde_json::Value>,
}

impl fmt::Debug for UserSettings {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("UserSettings")
            .field("email_notifications", &self.email_notifications)
            .field("web_notifications", &self.web_notifications)
            .field("mobile_notifications", &self.mobile_notifications)
            .field("rss_notifications", &self.rss_notifications)
            .field("discord_notifications", &self.discord_notifications)
            .field("telegram_notifications", &self.telegram_notifications)
            .field("jdownloader_notifications", &self.jdownloader_notifications)
            .field("webhook_notifications", &self.webhook_notifications)
            .field(
                "webhook_url",
                &self.webhook_url.as_ref().map(|_| "[REDACTED]"),
            )
            .field("mega_email", &self.mega_email)
            .field(
                "mega_password",
                &self.mega_password.as_ref().map(|_| "[REDACTED]"),
            )
            .field(
                "onefichier_api_key",
                &self.onefichier_api_key.as_ref().map(|_| "[REDACTED]"),
            )
            .field(
                "gofile_api_key",
                &self.gofile_api_key.as_ref().map(|_| "[REDACTED]"),
            )
            .field(
                "pixeldrain_api_key",
                &self.pixeldrain_api_key.as_ref().map(|_| "[REDACTED]"),
            )
            .finish_non_exhaustive()
    }
}

/// Structured user statistics (`GET /v1/api/user/stats`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct UserStats {
    pub general: Option<UserGeneralStats>,
    pub bandwidth: Option<Vec<UserBandwidthStats>>,
    #[serde(flatten)]
    pub extra: BTreeMap<String, serde_json::Value>,
}

/// General summary stats within [`UserStats`].
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct UserGeneralStats {
    #[serde(default, deserialize_with = "flex_opt_u64")]
    pub total_downloaded: Option<u64>,
    #[serde(default, deserialize_with = "flex_opt_u64")]
    pub total_uploaded: Option<u64>,
    #[serde(default, deserialize_with = "flex_opt_f64")]
    pub ratio: Option<f64>,
    #[serde(default, deserialize_with = "flex_opt_u64")]
    pub total_items_downloaded: Option<u64>,
    #[serde(default, deserialize_with = "flex_opt_u64")]
    pub airlock_storage_limit: Option<u64>,
    #[serde(default, deserialize_with = "flex_opt_u64")]
    pub airlocked_downloads: Option<u64>,
    #[serde(flatten)]
    pub extra: BTreeMap<String, serde_json::Value>,
}

/// Time-bucketed bandwidth stats within [`UserStats`].
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct UserBandwidthStats {
    pub date: Option<String>,
    #[serde(default, deserialize_with = "flex_opt_u64")]
    pub bytes_downloaded: Option<u64>,
    #[serde(flatten)]
    pub extra: BTreeMap<String, serde_json::Value>,
}

/// Granularity for grouping bandwidth statistics.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum BandwidthGrouping {
    Hour,
    Day,
    Week,
    Month,
}

impl BandwidthGrouping {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Hour => "hour",
            Self::Day => "day",
            Self::Week => "week",
            Self::Month => "month",
        }
    }
}

/// Query parameters for retrieving detailed user statistics.
#[derive(Debug, Clone, Default)]
pub struct UserStatsOptions {
    pub general: Option<bool>,
    pub bandwidth: Option<bool>,
    pub bandwidth_grouping: Option<BandwidthGrouping>,
}

impl UserStatsOptions {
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

    pub fn bandwidth_grouping(mut self, grouping: BandwidthGrouping) -> Self {
        self.bandwidth_grouping = Some(grouping);
        self
    }
}

/// Referral data for a user account (`GET /v1/api/user/referraldata`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ReferralData {
    pub referral_code: Option<String>,
    pub referred_accounts: Option<u64>,
    pub purchases_referred: Option<u64>,
    #[serde(flatten)]
    pub extra: BTreeMap<String, serde_json::Value>,
}

/// User subscription details (`GET /v1/api/user/subscriptions`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct UserSubscription {
    pub subscription_code: Option<String>,
    pub email_token: Option<String>,
    pub auth_id: Option<String>,
    pub plan_code: Option<String>,
    pub status: Option<String>,
    pub gateway: Option<String>,
    pub plan_name: Option<String>,
    pub created_at: Option<String>,
    pub updated_at: Option<String>,
    #[serde(flatten)]
    pub extra: BTreeMap<String, serde_json::Value>,
}

/// User transaction details (`GET /v1/api/user/transactions`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct UserTransaction {
    pub at: Option<String>,
    #[serde(rename = "type")]
    pub transaction_type: Option<String>,
    pub amount: Option<f64>,
    pub transaction_id: Option<String>,
    #[serde(flatten)]
    pub extra: BTreeMap<String, serde_json::Value>,
}

/// Device code authorization initiation response (`GET /v1/api/user/auth/device/start`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DeviceAuthStartResponse {
    pub device_code: String,
    pub user_code: Option<String>,
    #[serde(alias = "code")]
    pub code: Option<String>,
    pub interval: Option<u64>,
    pub expires_at: Option<String>,
    pub verification_url: Option<String>,
    pub friendly_verification_url: Option<String>,
    #[serde(flatten)]
    pub extra: BTreeMap<String, serde_json::Value>,
}

/// Result of redeeming a device authorization code (`POST /v1/api/user/auth/device/token`).
#[derive(Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DeviceTokenResponse {
    pub access_token: Option<ApiKey>,
    pub token_type: Option<String>,
    #[serde(flatten)]
    pub extra: BTreeMap<String, serde_json::Value>,
}

impl fmt::Debug for DeviceTokenResponse {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("DeviceTokenResponse")
            .field("access_token", &self.access_token)
            .field("token_type", &self.token_type)
            .finish()
    }
}
