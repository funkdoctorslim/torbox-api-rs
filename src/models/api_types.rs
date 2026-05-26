use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Addrss {
    pub url: String,
    pub name: String,
    pub do_regex: Option<String>,
    pub dont_regex: Option<String>,
    pub dont_older_than: Option<i64>,
    pub pass_check: Option<bool>,
    pub scan_interval: Option<i64>,
    pub rss_type: Option<String>,
    pub torrent_seeding: Option<i64>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Addto1fichier {
    pub id: i64,
    pub file_id: Option<i64>,
    pub zip: Option<bool>,
    #[serde(rename = "type")]
    pub r#type: Option<String>,
    pub onefichier_token: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Addtodropbox {
    pub id: i64,
    pub file_id: Option<i64>,
    pub zip: Option<bool>,
    #[serde(rename = "type")]
    pub r#type: Option<String>,
    pub dropbox_token: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Addtogofile {
    pub id: i64,
    pub file_id: Option<i64>,
    pub zip: Option<bool>,
    #[serde(rename = "type")]
    pub r#type: Option<String>,
    pub gofile_token: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Addtogoogledrive {
    pub id: i64,
    pub file_id: Option<i64>,
    pub zip: Option<bool>,
    #[serde(rename = "type")]
    pub r#type: Option<String>,
    pub google_token: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Addtoonedrive {
    pub id: i64,
    pub file_id: Option<i64>,
    pub zip: Option<bool>,
    #[serde(rename = "type")]
    pub r#type: Option<String>,
    pub onedrive_token: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Addtopixeldrain {
    pub id: i64,
    pub file_id: Option<i64>,
    pub zip: Option<bool>,
    #[serde(rename = "type")]
    pub r#type: Option<String>,
    pub pixeldrain_token: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Basesettingsmodel {
    pub email_notifications: Option<bool>,
    pub web_notifications: Option<bool>,
    pub mobile_notifications: Option<bool>,
    pub rss_notifications: Option<bool>,
    pub download_speed_in_tab: Option<bool>,
    pub show_tracker_in_torrents: Option<bool>,
    pub stremio_quality: Option<Vec<i64>>,
    pub stremio_resolution: Option<Vec<i64>>,
    pub stremio_language: Option<Vec<i64>>,
    pub stremio_cache: Option<Vec<i64>>,
    pub stremio_size_lower: Option<i64>,
    pub google_drive_folder_id: Option<String>,
    pub onedrive_save_path: Option<String>,
    pub discord_id: Option<String>,
    pub discord_notifications: Option<bool>,
    pub stremio_allow_adult: Option<bool>,
    pub stremio_seed_torrents: Option<i64>,
    pub seed_torrents: Option<i64>,
    pub allow_zipped: Option<bool>,
    pub stremio_allow_zipped: Option<bool>,
    pub onefichier_folder_id: Option<String>,
    pub gofile_folder_id: Option<String>,
    pub jdownloader_notifications: Option<bool>,
    pub webhook_notifications: Option<bool>,
    pub webhook_url: Option<String>,
    pub telegram_notifications: Option<bool>,
    pub telegram_id: Option<String>,
    pub mega_email: Option<String>,
    pub mega_password: Option<String>,
    pub stremio_sort: Option<String>,
    pub cdn_selection: Option<String>,
    pub stremio_use_custom_search_engines: Option<bool>,
    pub stremio_result_sort: Option<String>,
    pub webdav_use_local_files: Option<bool>,
    pub stremio_legacy_your_media: Option<bool>,
    pub stremio_only_your_media_streams: Option<bool>,
    pub stremio_disable_your_media_streams: Option<bool>,
    pub webdav_use_folder_view: Option<bool>,
    pub webdav_flatten: Option<bool>,
    pub stremio_limit_per_resolution_torrent: Option<i64>,
    pub stremio_limit_per_resolution_usenet: Option<i64>,
    pub stremio_size_upper: Option<i64>,
    pub stremio_torrent_seeders_cutoff: Option<i64>,
    pub pixeldrain_api_key: Option<String>,
    pub onefichier_api_key: Option<String>,
    pub gofile_api_key: Option<String>,
    pub patreon_id: Option<String>,
    pub stremio_wait_for_download_usenet: Option<bool>,
    pub stremio_wait_for_download_torrent: Option<bool>,
    pub stremio_disable_filtered_note: Option<bool>,
    pub stremio_emoji_in_description: Option<bool>,
    pub dashboard_filter: Option<serde_json::Value>,
    pub web_player_always_transcode: Option<bool>,
    pub web_player_always_skip_intro: Option<bool>,
    pub web_player_audio_preferred_language: Option<String>,
    pub web_player_subtitle_preferred_language: Option<String>,
    pub web_player_disable_prestream_selector: Option<bool>,
    pub dashboard_sort: Option<String>,
    pub web_player_disable_next_up_dialogue: Option<bool>,
    pub web_player_enable_scrobbling: Option<bool>,
    pub append_filename_to_links: Option<bool>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AsyncCreateTorrentPayload {
    pub file: Option<String>,
    pub magnet: Option<String>,
    pub seed: Option<i64>,
    pub allow_zip: Option<bool>,
    pub name: Option<String>,
    pub as_queued: Option<bool>,
    pub add_only_if_cached: Option<bool>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AsyncCreateUsenetPayload {
    pub link: Option<String>,
    pub file: Option<String>,
    pub name: Option<String>,
    pub password: Option<String>,
    pub post_processing: Option<i64>,
    pub as_queued: Option<bool>,
    pub add_only_if_cached: Option<bool>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AsyncCreateWebDlPayload {
    pub link: String,
    pub password: Option<String>,
    pub name: Option<String>,
    pub as_queued: Option<bool>,
    pub add_only_if_cached: Option<bool>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CreateTorrentPayload {
    pub file: Option<String>,
    pub magnet: Option<String>,
    pub seed: Option<i64>,
    pub allow_zip: Option<bool>,
    pub name: Option<String>,
    pub as_queued: Option<bool>,
    pub add_only_if_cached: Option<bool>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CreateUsenetPayload {
    pub link: Option<String>,
    pub file: Option<String>,
    pub name: Option<String>,
    pub password: Option<String>,
    pub post_processing: Option<i64>,
    pub as_queued: Option<bool>,
    pub add_only_if_cached: Option<bool>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CreateWebDlPayload {
    pub link: String,
    pub password: Option<String>,
    pub name: Option<String>,
    pub as_queued: Option<bool>,
    pub add_only_if_cached: Option<bool>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GetTorrentInfoPayload {
    pub timeout: Option<i64>,
    pub hash: Option<String>,
    pub magnet: Option<String>,
    pub file: Option<String>,
    pub use_cache_lookup: Option<bool>,
    pub peers_only: Option<bool>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RegisterNewUserPayload {
    pub user_email: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RegisterVendorPayload {
    pub vendor_name: String,
    pub vendor_url: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UpdateVendorAccountPayload {
    pub vendor_name: Option<String>,
    pub vendor_url: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Checkcached {
    pub hashes: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Controlqueueddownload {
    pub operation: String,
    pub queued_id: Option<i64>,
    pub all: Option<bool>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Controlrss {
    pub operation: String,
    pub rss_feed_id: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Controlsearchengine {
    pub operation: Controlsearchengineoperation,
    pub id: Option<i64>,
    pub all: Option<bool>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Controlsearchengineoperation {
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Controltorrent {
    pub operation: String,
    pub torrent_id: Option<i64>,
    pub all: Option<bool>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Controlusenetdownload {
    pub operation: String,
    pub usenet_id: Option<i64>,
    pub all: Option<bool>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Controlwebdownload {
    pub operation: String,
    pub webdl_id: Option<i64>,
    pub all: Option<bool>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Deleteaccountschema {
    pub session_token: String,
    pub confirmation_code: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Devicetokenschema {
    pub device_code: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Edittorrent {
    pub torrent_id: i64,
    pub name: Option<String>,
    pub tags: Option<Vec<String>>,
    pub alternative_hashes: Option<Vec<String>>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Editusenetdownload {
    pub usenet_download_id: i64,
    pub name: Option<String>,
    pub tags: Option<Vec<String>>,
    pub alternative_hashes: Option<Vec<String>>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Editwebdownload {
    pub webdl_id: i64,
    pub name: Option<String>,
    pub tags: Option<Vec<String>>,
    pub alternative_hashes: Option<Vec<String>>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Httpvalidationerror {
    pub detail: Option<Vec<Validationerror>>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Linkedrolesdata {
    pub discord_token: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Magnettotorrent {
    pub magnet: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Modifyrss {
    pub rss_feed_id: i64,
    pub name: Option<String>,
    pub do_regex: Option<String>,
    pub dont_regex: Option<String>,
    pub scan_interval: Option<i64>,
    pub dont_older_than: Option<i64>,
    pub rss_type: Option<String>,
    pub torrent_seeding: Option<i64>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Oauthregisterrequest {
    pub token: String,
    pub refresh_token: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Refreshtokenschema {
    pub session_token: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Searchenginedownloadtype {
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Searchengineeditmodel {
    pub id: i64,
    #[serde(rename = "type")]
    pub r#type: Option<Searchenginetype>,
    pub url: Option<String>,
    pub apikey: Option<String>,
    pub download_type: Option<Searchenginedownloadtype>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Searchenginemodel {
    #[serde(rename = "type")]
    pub r#type: Searchenginetype,
    pub url: String,
    pub apikey: String,
    pub download_type: Searchenginedownloadtype,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Searchenginetype {
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Validationerror {
    pub loc: Vec<serde_json::Value>,
    pub msg: String,
    #[serde(rename = "type")]
    pub r#type: String,
    pub input: Option<serde_json::Value>,
    pub ctx: Option<serde_json::Value>,
}

