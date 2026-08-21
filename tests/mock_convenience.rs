use mockito::Server;
use std::time::Duration;
use torbox_api_rs::TorBoxClient;
use torbox_api_rs::convenience::{CleanupStatus, OneShotOptions};
use torbox_api_rs::models::torrents::CreateTorrentRequest;

#[tokio::test]
async fn test_one_shot_torrent_happy_path() {
    let mut server = Server::new_async().await;
    let url = format!("{}/v1/api/", server.url());

    let mock_create = server
        .mock("POST", "/v1/api/torrents/createtorrent")
        .with_status(200)
        .with_header("content-type", "application/json")
        .with_body(r#"{"success":true,"detail":"Created","data":{"torrent_id":42,"hash":"abcdef123456","name":"Test Torrent"}}"#)
        .create_async()
        .await;

    let mock_list = server
        .mock("GET", "/v1/api/torrents/mylist?id=42&bypass_cache=true")
        .with_status(200)
        .with_header("content-type", "application/json")
        .with_body(r#"{"success":true,"detail":"List","data":[{"id":42,"name":"Test Torrent","hash":"abcdef123456","size":1048576,"progress":1.0,"download_state":"completed","cached":true,"download_finished":true}]}"#)
        .create_async()
        .await;

    let mock_dl = server
        .mock("GET", "/v1/api/torrents/requestdl?token=test_key&torrent_id=42&redirect=false")
        .with_status(200)
        .with_header("content-type", "application/json")
        .with_body(r#"{"success":true,"detail":"Download link","data":"https://dl.torbox.app/download/ready_file.mkv"}"#)
        .create_async()
        .await;

    let mock_del = server
        .mock("POST", "/v1/api/torrents/controltorrent")
        .match_body(r#"{"torrent_id":42,"operation":"delete"}"#)
        .with_status(200)
        .with_header("content-type", "application/json")
        .with_body(r#"{"success":true,"detail":"Deleted"}"#)
        .create_async()
        .await;

    let client = TorBoxClient::builder()
        .api_key("test_key")
        .base_url(url.as_str())
        .unwrap()
        .build()
        .unwrap();

    let req = CreateTorrentRequest::magnet("magnet:?xt=urn:btih:abcdef123456");
    let opts = OneShotOptions::new()
        .poll_interval(Duration::from_millis(50))
        .poll_timeout(Duration::from_secs(5));

    let res = client.download_torrent_one_shot(req, opts).await.unwrap();
    assert_eq!(res.url, "https://dl.torbox.app/download/ready_file.mkv");
    assert_eq!(res.cleanup, CleanupStatus::Success);

    mock_create.assert_async().await;
    mock_list.assert_async().await;
    mock_dl.assert_async().await;
    mock_del.assert_async().await;
}

#[tokio::test]
async fn test_one_shot_cleanup_failure_reported() {
    let mut server = Server::new_async().await;
    let url = format!("{}/v1/api/", server.url());

    let mock_create = server
        .mock("POST", "/v1/api/torrents/createtorrent")
        .with_status(200)
        .with_header("content-type", "application/json")
        .with_body(r#"{"success":true,"detail":"Created","data":{"torrent_id":42,"hash":"abcdef123456","name":"Test Torrent"}}"#)
        .create_async()
        .await;

    let mock_list = server
        .mock("GET", "/v1/api/torrents/mylist?id=42&bypass_cache=true")
        .with_status(200)
        .with_header("content-type", "application/json")
        .with_body(r#"{"success":true,"detail":"List","data":[{"id":42,"name":"Test Torrent","hash":"abcdef123456","size":1048576,"progress":1.0,"download_state":"completed","cached":true,"download_finished":true}]}"#)
        .create_async()
        .await;

    let mock_dl = server
        .mock("GET", "/v1/api/torrents/requestdl?token=test_key&torrent_id=42&redirect=false")
        .with_status(200)
        .with_header("content-type", "application/json")
        .with_body(r#"{"success":true,"detail":"Download link","data":"https://dl.torbox.app/download/ready_file.mkv"}"#)
        .create_async()
        .await;

    // Delete fails with 500 error
    let mock_del = server
        .mock("POST", "/v1/api/torrents/controltorrent")
        .match_body(r#"{"torrent_id":42,"operation":"delete"}"#)
        .with_status(500)
        .with_header("content-type", "application/json")
        .with_body(r#"{"success":false,"detail":"Internal deletion error"}"#)
        .create_async()
        .await;

    let client = TorBoxClient::builder()
        .api_key("test_key")
        .base_url(url.as_str())
        .unwrap()
        .build()
        .unwrap();

    let req = CreateTorrentRequest::magnet("magnet:?xt=urn:btih:abcdef123456");
    let opts = OneShotOptions::new()
        .poll_interval(Duration::from_millis(50))
        .poll_timeout(Duration::from_secs(5));

    let res = client.download_torrent_one_shot(req, opts).await.unwrap();
    assert_eq!(res.url, "https://dl.torbox.app/download/ready_file.mkv");
    // Assert cleanup error is preserved and reported
    match res.cleanup {
        CleanupStatus::Failed(err) => assert!(err.contains("Internal deletion error")),
        other => panic!("Expected CleanupStatus::Failed, got: {:?}", other),
    }

    mock_create.assert_async().await;
    mock_list.assert_async().await;
    mock_dl.assert_async().await;
    mock_del.assert_async().await;
}
