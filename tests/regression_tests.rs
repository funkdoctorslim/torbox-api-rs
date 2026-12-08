//! Regression test suite covering previously discovered contract bugs and edge cases.
//!
//! These tests ensure that past contract mismatches, improper HTTP encodings,
//! or dangerous debug/fallback behaviors never silently reappear.

use mockito::Server;
use torbox_api_rs::TorBoxClient;
use torbox_api_rs::error::TorBoxError;
use torbox_api_rs::models::id::{FileId, TorrentId};
use torbox_api_rs::models::torrents::{CreateTorrentRequest, RequestDownloadOptions, SeedPolicy};
use torbox_api_rs::models::usenet::CreateUsenetRequest;
use torbox_api_rs::models::webdl::CreateWebDownloadRequest;

#[tokio::test]
async fn test_regression_seed_policy_mappings_auto_1_seed_2_donotseed_3() {
    let mut server = Server::new_async().await;
    let url = format!("{}/v1/api/", server.url());

    let mock_auto = server
        .mock("POST", "/v1/api/torrents/createtorrent")
        .match_body(mockito::Matcher::Regex(
            r#"name="seed"\r?\n\r?\n1\r?\n"#.to_string(),
        ))
        .with_status(200)
        .with_header("content-type", "application/json")
        .with_body(r#"{"success":true,"detail":"Created","data":{"torrent_id":1}}"#)
        .create_async()
        .await;

    let mock_seed = server
        .mock("POST", "/v1/api/torrents/createtorrent")
        .match_body(mockito::Matcher::Regex(
            r#"name="seed"\r?\n\r?\n2\r?\n"#.to_string(),
        ))
        .with_status(200)
        .with_header("content-type", "application/json")
        .with_body(r#"{"success":true,"detail":"Created","data":{"torrent_id":2}}"#)
        .create_async()
        .await;

    let mock_donotseed = server
        .mock("POST", "/v1/api/torrents/createtorrent")
        .match_body(mockito::Matcher::Regex(
            r#"name="seed"\r?\n\r?\n3\r?\n"#.to_string(),
        ))
        .with_status(200)
        .with_header("content-type", "application/json")
        .with_body(r#"{"success":true,"detail":"Created","data":{"torrent_id":3}}"#)
        .create_async()
        .await;

    let client = TorBoxClient::builder()
        .api_key("test_key")
        .base_url(url.as_str())
        .unwrap()
        .build()
        .unwrap();

    let res1 = client
        .torrents()
        .create(CreateTorrentRequest::magnet("magnet:?xt=urn:btih:111").seed(SeedPolicy::Auto))
        .await
        .unwrap();
    assert_eq!(res1.torrent_id, Some(TorrentId(1)));

    let res2 = client
        .torrents()
        .create(CreateTorrentRequest::magnet("magnet:?xt=urn:btih:222").seed(SeedPolicy::Seed))
        .await
        .unwrap();
    assert_eq!(res2.torrent_id, Some(TorrentId(2)));

    let res3 = client
        .torrents()
        .create(CreateTorrentRequest::magnet("magnet:?xt=urn:btih:333").seed(SeedPolicy::DoNotSeed))
        .await
        .unwrap();
    assert_eq!(res3.torrent_id, Some(TorrentId(3)));

    mock_auto.assert_async().await;
    mock_seed.assert_async().await;
    mock_donotseed.assert_async().await;
}

#[tokio::test]
async fn test_regression_general_stats_path_is_v1_api_stats() {
    let mut server = Server::new_async().await;
    let url = format!("{}/v1/api/", server.url());

    let mock = server
        .mock("GET", "/v1/api/stats")
        .with_status(200)
        .with_header("content-type", "application/json")
        .with_body(
            r#"{"success":true,"detail":"Stats","data":{"total_users":1000,"total_servers":10}}"#,
        )
        .create_async()
        .await;

    let client = TorBoxClient::builder()
        .api_key("test_key")
        .base_url(url.as_str())
        .unwrap()
        .build()
        .unwrap();

    let stats = client.general().stats().await.unwrap();
    assert_eq!(stats.total_users, Some(1000));
    mock.assert_async().await;
}

#[tokio::test]
async fn test_regression_device_auth_start_is_get_with_app_query() {
    let mut server = Server::new_async().await;
    let url = format!("{}/v1/api/", server.url());

    let mock = server
        .mock("GET", "/v1/api/user/auth/device/start?app=my_app")
        .with_status(200)
        .with_header("content-type", "application/json")
        .with_body(r#"{"success":true,"detail":"Device auth started","data":{"device_code":"d_123","code":"C_456","verification_url":"https://torbox.app/auth/device","friendly_verification_url":"https://torbox.app/auth/device?code=C_456","interval":5,"expires_at":"2026-12-31T00:00:00Z"}}"#)
        .create_async()
        .await;

    let client = TorBoxClient::builder()
        .api_key("test_key")
        .base_url(url.as_str())
        .unwrap()
        .build()
        .unwrap();

    let res = client
        .user()
        .device_auth_start(Some("my_app"))
        .await
        .unwrap();
    assert_eq!(res.device_code, "d_123");
    mock.assert_async().await;
}

#[tokio::test]
async fn test_regression_referral_is_post_query_param_empty_body() {
    let mut server = Server::new_async().await;
    let url = format!("{}/v1/api/", server.url());

    let mock = server
        .mock("POST", "/v1/api/user/addreferral?referral=friend_123")
        .match_header("authorization", "Bearer test_key")
        .with_status(200)
        .with_header("content-type", "application/json")
        .with_body(r#"{"success":true,"detail":"Referral added.","data":null}"#)
        .create_async()
        .await;

    let client = TorBoxClient::builder()
        .api_key("test_key")
        .base_url(url.as_str())
        .unwrap()
        .build()
        .unwrap();

    let res = client.user().add_referral("friend_123").await;
    assert!(res.is_ok());
    mock.assert_async().await;
}

#[tokio::test]
async fn test_regression_async_create_empty_data_null_is_valid_success() {
    let mut server = Server::new_async().await;
    let url = format!("{}/v1/api/", server.url());

    let mock_torrent = server
        .mock("POST", "/v1/api/torrents/asynccreatetorrent")
        .with_status(200)
        .with_header("content-type", "application/json")
        .with_body(r#"{"success":true,"detail":"Async torrent added","data":null}"#)
        .create_async()
        .await;

    let mock_webdl = server
        .mock("POST", "/v1/api/webdl/asynccreatewebdownload")
        .with_status(200)
        .with_header("content-type", "application/json")
        .with_body(r#"{"success":true,"detail":"Async webdl added","data":null}"#)
        .create_async()
        .await;

    let client = TorBoxClient::builder()
        .api_key("test_key")
        .base_url(url.as_str())
        .unwrap()
        .build()
        .unwrap();

    let t_res = client
        .torrents()
        .async_create(CreateTorrentRequest::magnet("magnet:?xt=urn:btih:abc"))
        .await;
    assert!(t_res.is_ok());

    let w_res = client
        .webdl()
        .async_create(CreateWebDownloadRequest::new(
            "https://example.com/file.zip",
        ))
        .await;
    assert!(w_res.is_ok());

    mock_torrent.assert_async().await;
    mock_webdl.assert_async().await;
}

#[tokio::test]
async fn test_regression_mylist_id_returns_single_object_not_array() {
    let mut server = Server::new_async().await;
    let url = format!("{}/v1/api/", server.url());

    let mock = server
        .mock("GET", "/v1/api/torrents/mylist?id=42&bypass_cache=false")
        .with_status(200)
        .with_header("content-type", "application/json")
        .with_body(r#"{"success":true,"detail":"Torrent found","data":{"id":42,"name":"Single Torrent","size":1000,"files":[]}}"#)
        .create_async()
        .await;

    let client = TorBoxClient::builder()
        .api_key("test_key")
        .base_url(url.as_str())
        .unwrap()
        .build()
        .unwrap();

    let item = client.torrents().get(TorrentId(42), false).await.unwrap();
    assert_eq!(item.id, TorrentId(42));
    assert_eq!(item.name, "Single Torrent");
    mock.assert_async().await;
}

#[tokio::test]
async fn test_regression_download_file_id_parameter() {
    let mut server = Server::new_async().await;
    let url = format!("{}/v1/api/", server.url());

    let mock = server
        .mock(
            "GET",
            "/v1/api/torrents/requestdl?token=test_key&torrent_id=42&file_id=7",
        )
        .with_status(200)
        .with_header("content-type", "application/json")
        .with_body(r#"{"success":true,"detail":"Ready","data":"https://dl.torbox.app/file7"}"#)
        .create_async()
        .await;

    let client = TorBoxClient::builder()
        .api_key("test_key")
        .base_url(url.as_str())
        .unwrap()
        .build()
        .unwrap();

    let link = client
        .torrents()
        .request_download(
            TorrentId(42),
            RequestDownloadOptions::new().file_id(FileId(7)),
        )
        .await
        .unwrap();
    assert_eq!(link, "https://dl.torbox.app/file7");
    mock.assert_async().await;
}

#[tokio::test]
async fn test_regression_torrent_export_file_returns_binary_bytes() {
    let mut server = Server::new_async().await;
    let url = format!("{}/v1/api/", server.url());

    let raw_bytes = b"d8:announce33:http://tracker.example.com/announcee";
    let mock = server
        .mock("GET", "/v1/api/torrents/exportdata?torrent_id=42&type=file")
        .with_status(200)
        .with_header("content-type", "application/x-bittorrent")
        .with_body(raw_bytes)
        .create_async()
        .await;

    let client = TorBoxClient::builder()
        .api_key("test_key")
        .base_url(url.as_str())
        .unwrap()
        .build()
        .unwrap();

    let bytes = client
        .torrents()
        .export_torrent_file(TorrentId(42))
        .await
        .unwrap();
    assert_eq!(bytes, raw_bytes);
    mock.assert_async().await;
}

#[tokio::test]
async fn test_regression_download_link_json_object_returns_unexpected_response() {
    let mut server = Server::new_async().await;
    let url = format!("{}/v1/api/", server.url());

    let mock = server
        .mock(
            "GET",
            "/v1/api/torrents/requestdl?token=test_key&torrent_id=42",
        )
        .with_status(200)
        .with_header("content-type", "application/json")
        .with_body(
            r#"{"success":true,"detail":"Wrong data type","data":{"unexpected_object":123}}"#,
        )
        .create_async()
        .await;

    let client = TorBoxClient::builder()
        .api_key("test_key")
        .base_url(url.as_str())
        .unwrap()
        .build()
        .unwrap();

    let err = client
        .torrents()
        .request_download(TorrentId(42), RequestDownloadOptions::new())
        .await
        .unwrap_err();

    match err {
        TorBoxError::UnexpectedResponse { message, .. } => {
            assert!(
                message.contains("Failed to parse download link string")
                    || message.contains("not a string URL")
            );
        }
        other => panic!("Expected UnexpectedResponse, got {:?}", other),
    }
    mock.assert_async().await;
}

#[test]
fn test_regression_secret_request_debug_does_not_leak_secrets() {
    let private_magnet = "magnet:?xt=urn:btih:abcdef&passkey=very_private_passkey_123";
    let req = CreateTorrentRequest::magnet(private_magnet);
    let debug_output = format!("{req:?}");
    assert!(!debug_output.contains("very_private_passkey_123"));

    let private_link = "https://cdn.example.com/protected.rar?token=secret_token_456";
    let web_req = CreateWebDownloadRequest::new(private_link).password("secret_file_pass");
    let web_debug = format!("{web_req:?}");
    assert!(!web_debug.contains("secret_token_456"));
    assert!(!web_debug.contains("secret_file_pass"));

    let usenet_req = CreateUsenetRequest::link(private_link).password("secret_nzb_pass");
    let usenet_debug = format!("{usenet_req:?}");
    assert!(!usenet_debug.contains("secret_token_456"));
    assert!(!usenet_debug.contains("secret_nzb_pass"));
}

#[test]
fn test_regression_torrent_accepts_float_string_and_null_numbers() {
    let torrent: torbox_api_rs::models::torrents::Torrent = serde_json::from_str(
        r#"{
            "id": 1,
            "name": null,
            "size": "1024",
            "active": null,
            "download_speed": 12.5,
            "upload_speed": 0,
            "eta": 1.9,
            "progress": "0.5",
            "ratio": 1,
            "seeds": 2.0,
            "peers": null,
            "cached": null,
            "download_present": null,
            "download_finished": null,
            "total_uploaded": null,
            "total_downloaded": "5",
            "allow_zipped": null,
            "long_term_seeding": null,
            "private": null,
            "airlocked": null,
            "files": null
        }"#,
    )
    .unwrap();

    assert_eq!(torrent.name, "");
    assert_eq!(torrent.size, 1024);
    assert_eq!(torrent.download_speed, 12);
    assert_eq!(torrent.eta, 1);
    assert_eq!(torrent.progress, 0.5);
    assert_eq!(torrent.seeds, 2);
    assert_eq!(torrent.total_downloaded, 5);
    assert!(!torrent.active);
    assert!(!torrent.cached);
    assert!(!torrent.airlocked);
    assert!(torrent.files.is_empty());
}

#[test]
fn test_regression_web_download_keeps_error_and_tolerates_numbers() {
    let web: torbox_api_rs::models::webdl::WebDownload = serde_json::from_str(
        r#"{
            "id": 7,
            "name": null,
            "download_speed": "3.5",
            "error": "hoster failed",
            "airlocked": null,
            "size": null,
            "files": null
        }"#,
    )
    .unwrap();

    assert_eq!(web.name, "");
    assert_eq!(web.download_speed, 3);
    assert_eq!(web.size, 0);
    assert_eq!(web.error.as_deref(), Some("hoster failed"));
}

#[test]
fn test_regression_user_stats_accepts_airlock_fields_and_floats() {
    let stats: torbox_api_rs::models::user::UserStats = serde_json::from_str(
        r#"{
            "general": {
                "total_downloaded": 123.0,
                "total_uploaded": "456",
                "ratio": 0.5,
                "total_items_downloaded": 2,
                "airlock_storage_limit": 322122547200,
                "airlocked_downloads": 0
            },
            "bandwidth": null
        }"#,
    )
    .unwrap();

    let general = stats.general.unwrap();
    assert_eq!(general.total_downloaded, Some(123));
    assert_eq!(general.total_uploaded, Some(456));
    assert_eq!(general.airlock_storage_limit, Some(322122547200));
    assert_eq!(general.airlocked_downloads, Some(0));
}
