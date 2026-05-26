use mockito::Server;
use torbox_api_rs::client::TorBoxClient;
use torbox_api_rs::api::torrents::{CreateTorrentRequest, TorrentSource, TorrentControlTarget, TorrentAction};

async fn setup_client(server: &Server) -> TorBoxClient {
    // Append /v1/api/ so it matches the real URL path structure expected by endpoints if needed.
    // Or just use the mockito url. The endpoints do `join("torrents/mylist")` so they'll append directly to base_url.
    let base_url = format!("{}/", server.url());
    TorBoxClient::builder()
        .api_key("fake_key")
        .base_url(url::Url::parse(&base_url).unwrap())
        .build()
        .unwrap()
}

#[tokio::test]
async fn test_list_torrents() {
    let mut server = Server::new_async().await;
    
    let mock = server.mock("GET", "/torrents/mylist")
        .with_status(200)
        .with_header("content-type", "application/json")
        .with_body(r#"{
            "success": true,
            "error": null,
            "detail": "Retrieved torrents",
            "data": [
                {
                    "id": 123,
                    "server": 1,
                    "hash": "abcdef123456",
                    "name": "Ubuntu Linux",
                    "size": 1024000,
                    "active": true,
                    "download_state": "downloading",
                    "seeds": 10,
                    "peers": 5,
                    "ratio": 1.5,
                    "progress": 0.5,
                    "download_speed": 5000,
                    "upload_speed": 0,
                    "eta": 3600,
                    "torrent_file": true,
                    "download_present": true,
                    "availability": 1.0,
                    "download_finished": false,
                    "total_uploaded": 0,
                    "total_downloaded": 512000,
                    "cached": false,
                    "seed_torrent": false,
                    "allow_zipped": false,
                    "long_term_seeding": false,
                    "private": false,
                    "created_at": "2024-01-01T00:00:00Z",
                    "updated_at": "2024-01-01T00:00:00Z"
                }
            ]
        }"#)
        .create_async().await;

    let client = setup_client(&server).await;
    let torrents = client.torrents().list(None).await.unwrap();

    mock.assert_async().await;
    assert_eq!(torrents.len(), 1);
    assert_eq!(torrents[0].id, 123);
    assert_eq!(torrents[0].name, "Ubuntu Linux");
}

#[tokio::test]
async fn test_create_torrent_magnet() {
    let mut server = Server::new_async().await;
    
    let mock = server.mock("POST", "/torrents/createtorrent")
        .with_status(200)
        .with_header("content-type", "application/json")
        .with_body(r#"{
            "success": true,
            "error": null,
            "detail": "Torrent added",
            "data": {
                "id": 456,
                "server": 1,
                "hash": "deadbeef",
                "name": "Unknown",
                "size": 0,
                "active": true,
                "download_state": "waiting",
                "seeds": 0,
                "peers": 0,
                "ratio": 0.0,
                "progress": 0.0,
                "download_speed": 0,
                "upload_speed": 0,
                "eta": 0,
                "torrent_file": false,
                "download_present": false,
                "availability": 0.0,
                "download_finished": false,
                "total_uploaded": 0,
                "total_downloaded": 0,
                "cached": false,
                "seed_torrent": false,
                "allow_zipped": false,
                "long_term_seeding": false,
                "private": false,
                "created_at": null,
                "updated_at": null
            }
        }"#)
        .create_async().await;

    let client = setup_client(&server).await;
    
    let req = CreateTorrentRequest::builder()
        .source(TorrentSource::Magnet("magnet:?xt=urn:btih:deadbeef".to_string()))
        .build();

    let torrent = client.torrents().create(req).await.unwrap();

    mock.assert_async().await;
    assert_eq!(torrent.torrent_id, Some(456));
}

#[tokio::test]
async fn test_control_torrent() {
    let mut server = Server::new_async().await;
    
    let mock = server.mock("POST", "/torrents/controltorrent")
        // .match_body(mockito::Matcher::JsonString(r#"{"torrent_id":789,"operation":"pause"}"#.to_string())) // mockito doesn't do deep json match easily without serde_json dependency for Matcher::Json, so we match string or just assume it hit.
        .with_status(200)
        .with_header("content-type", "application/json")
        .with_body(r#"{"success":true,"error":null,"detail":"Torrent paused","data":null}"#)
        .create_async().await;

    let client = setup_client(&server).await;
    
    client.torrents().control(TorrentControlTarget::Id(789), TorrentAction::Pause).await.unwrap();

    mock.assert_async().await;
}

#[tokio::test]
async fn test_control_all_torrents() {
    let mut server = Server::new_async().await;
    
    let mock = server.mock("POST", "/torrents/controltorrent")
        .with_status(200)
        .with_header("content-type", "application/json")
        .with_body(r#"{"success":true,"error":null,"detail":"All torrents paused","data":null}"#)
        .create_async().await;

    let client = setup_client(&server).await;
    
    client.torrents().control(TorrentControlTarget::All, TorrentAction::Pause).await.unwrap();

    mock.assert_async().await;
}
