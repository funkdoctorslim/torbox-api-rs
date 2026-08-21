use torbox_api_rs::TorBoxClient;
use torbox_api_rs::auth::{ApiKey, OAuthToken, SessionToken};
use torbox_api_rs::models::integrations::{
    DiscordLinkedRolesRequest, ExportToDropboxRequest, ExportToGoogleDriveRequest,
    OAuthRegisterRequest,
};
use torbox_api_rs::models::rss::{AddRssRequest, RssType};
use torbox_api_rs::models::torrents::{CreateTorrentRequest, TorrentSource};
use torbox_api_rs::models::usenet::{
    CreateUsenetRequest, UsenetResetPasswordResponse, UsenetSource,
};
use torbox_api_rs::models::user::{DeviceTokenResponse, UserSettings};
use torbox_api_rs::models::webdl::CreateWebDownloadRequest;

#[test]
fn test_api_key_secret_safety() {
    let secret = "super_secret_api_token_12345";
    let key = ApiKey::new(secret);

    // Debug representation MUST NOT leak the secret
    let debug_str = format!("{key:?}");
    assert!(!debug_str.contains(secret));
    assert_eq!(debug_str, "ApiKey([REDACTED])");

    // Display representation MUST NOT leak the secret
    let display_str = format!("{key}");
    assert!(!display_str.contains(secret));
    assert_eq!(display_str, "ApiKey([REDACTED])");

    // as_str provides raw secret explicitly when needed
    assert_eq!(key.as_str(), secret);
}

#[test]
fn test_session_token_secret_safety() {
    let secret = "session_token_xyz_987654";
    let token = SessionToken::new(secret);

    let debug_str = format!("{token:?}");
    assert!(!debug_str.contains(secret));
    assert_eq!(debug_str, "SessionToken([REDACTED])");

    let display_str = format!("{token}");
    assert!(!display_str.contains(secret));
    assert_eq!(display_str, "SessionToken([REDACTED])");

    assert_eq!(token.as_str(), secret);
}

#[test]
fn test_oauth_token_secret_safety() {
    let secret = "oauth_token_xyz_987654";
    let token = OAuthToken::new(secret);

    let debug_str = format!("{token:?}");
    assert!(!debug_str.contains(secret));
    assert_eq!(debug_str, "OAuthToken([REDACTED])");

    let display_str = format!("{token}");
    assert!(!display_str.contains(secret));
    assert_eq!(display_str, "OAuthToken([REDACTED])");

    assert_eq!(token.as_str(), secret);
}

#[test]
fn test_client_debug_redaction() {
    let secret = "very_confidential_key";
    let client = TorBoxClient::new(secret).expect("client creation succeeds");

    let debug_str = format!("{client:?}");
    assert!(!debug_str.contains(secret));
    assert!(debug_str.contains("[REDACTED]"));
}

#[test]
fn test_request_and_response_structs_debug_redaction() {
    // UserSettings
    let settings = UserSettings {
        mega_password: Some("mega_pass_123".to_string()),
        gofile_api_key: Some("gofile_key_456".to_string()),
        ..Default::default()
    };
    let settings_debug = format!("{settings:?}");
    assert!(!settings_debug.contains("mega_pass_123"));
    assert!(!settings_debug.contains("gofile_key_456"));

    // DeviceTokenResponse
    let dev_token = DeviceTokenResponse {
        access_token: Some(ApiKey::new("device_access_token_secret")),
        token_type: Some("Bearer".to_string()),
        extra: Default::default(),
    };
    let dev_debug = format!("{dev_token:?}");
    assert!(!dev_debug.contains("device_access_token_secret"));

    // CreateWebDownloadRequest
    let web_req = CreateWebDownloadRequest::new(
        "https://signed-cdn.example.com/file.zip?signature=secret_sig_xyz",
    )
    .password("super_secret_file_pass");
    let web_debug = format!("{web_req:?}");
    assert!(!web_debug.contains("secret_sig_xyz"));
    assert!(!web_debug.contains("super_secret_file_pass"));

    // CreateUsenetRequest & UsenetSource
    let usenet_req =
        CreateUsenetRequest::link("https://nzb.example.com/item.nzb?api_key=secret_nzb_key")
            .password("usenet_archive_pass");
    let usenet_debug = format!("{usenet_req:?}");
    assert!(!usenet_debug.contains("secret_nzb_key"));
    assert!(!usenet_debug.contains("usenet_archive_pass"));

    let usenet_source = UsenetSource::Link("https://nzb.example.com/secret_url".to_string());
    assert_eq!(format!("{usenet_source:?}"), "Link([REDACTED])");

    // TorrentSource
    let torrent_source =
        TorrentSource::Magnet("magnet:?xt=urn:btih:xyz&passkey=secret_passkey".to_string());
    assert_eq!(format!("{torrent_source:?}"), "Magnet([REDACTED])");

    let torrent_req =
        CreateTorrentRequest::magnet("magnet:?xt=urn:btih:xyz&passkey=secret_passkey");
    assert!(!format!("{torrent_req:?}").contains("secret_passkey"));

    // AddRssRequest
    let rss_req = AddRssRequest::new(
        "https://tracker.example.com/rss?passkey=secret_rss_key",
        "My Feed",
        RssType::Torrent,
    );
    let rss_debug = format!("{rss_req:?}");
    assert!(!rss_debug.contains("secret_rss_key"));

    // UsenetResetPasswordResponse
    let reset_resp = UsenetResetPasswordResponse {
        host: Some("news.torbox.app".to_string()),
        port: Some(563),
        ssl: Some(true),
        connections: Some(50),
        username: Some("user1".to_string()),
        password: Some("freshly_generated_password".to_string()),
        extra: Default::default(),
    };
    let reset_debug = format!("{reset_resp:?}");
    assert!(!reset_debug.contains("freshly_generated_password"));

    // Integrations requests
    let db_req = ExportToDropboxRequest {
        id: 1,
        dropbox_token: "dropbox_oauth_secret".to_string(),
        file_id: None,
        zip: None,
        item_type: None,
    };
    let db_debug = format!("{db_req:?}");
    assert!(!db_debug.contains("dropbox_oauth_secret"));

    let gd_req = ExportToGoogleDriveRequest {
        id: 1,
        google_token: "google_oauth_secret".to_string(),
        file_id: None,
        zip: None,
        item_type: None,
    };
    let gd_debug = format!("{gd_req:?}");
    assert!(!gd_debug.contains("google_oauth_secret"));

    let oauth_req = OAuthRegisterRequest {
        token: "oauth_access_secret".to_string(),
        refresh_token: "oauth_refresh_secret".to_string(),
    };
    let oauth_debug = format!("{oauth_req:?}");
    assert!(!oauth_debug.contains("oauth_access_secret"));
    assert!(!oauth_debug.contains("oauth_refresh_secret"));

    let discord_req = DiscordLinkedRolesRequest {
        discord_token: "discord_token_secret".to_string(),
    };
    let discord_debug = format!("{discord_req:?}");
    assert!(!discord_debug.contains("discord_token_secret"));
}

#[test]
fn test_api_key_header_safety_invalid_chars() {
    // API key with newline or invalid ASCII character should not panic
    let invalid_key = "invalid\nkey\rheader";
    let client_res = TorBoxClient::new(invalid_key);
    assert!(client_res.is_err());
}
