use mockito::Server;
use torbox_api_rs::TorBoxClient;
use torbox_api_rs::models::id::{FileId, TorrentId};
use torbox_api_rs::models::torrents::{
    CreateTorrentRequest, ListTorrentsOptions, RequestDownloadOptions, TorrentAction,
    TorrentControlTarget,
};

#[tokio::test]
async fn test_torrent_create_and_list() {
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
        .with_body(r#"{"success":true,"detail":"List","data":[{"id":42,"name":"Test Torrent","hash":"abcdef123456","size":1048576,"progress":1.0,"download_state":"completed","cached":true,"download_finished":true,"files":[{"id":1,"name":"file.mkv","size":1048576}]}]}"#)
        .create_async()
        .await;

    let client = TorBoxClient::builder()
        .api_key("test_key")
        .base_url(url.as_str())
        .unwrap()
        .build()
        .unwrap();

    let req = CreateTorrentRequest::magnet("magnet:?xt=urn:btih:abcdef123456")
        .name("Test Torrent")
        .seed(1)
        .allow_zip(true);

    let created = client.torrents().create(req).await.unwrap();
    assert_eq!(created.torrent_id, Some(TorrentId(42)));
    assert_eq!(created.hash.as_deref(), Some("abcdef123456"));

    let torrents = client
        .torrents()
        .list(
            ListTorrentsOptions::new()
                .id(TorrentId(42))
                .bypass_cache(true),
        )
        .await
        .unwrap();
    assert_eq!(torrents.len(), 1);
    assert_eq!(torrents[0].id, TorrentId(42));
    assert_eq!(torrents[0].files.len(), 1);
    assert_eq!(torrents[0].files[0].id, FileId(1));

    mock_create.assert_async().await;
    mock_list.assert_async().await;
}

#[tokio::test]
async fn test_torrent_control_and_delete() {
    let mut server = Server::new_async().await;
    let url = format!("{}/v1/api/", server.url());

    let mock_control = server
        .mock("POST", "/v1/api/torrents/controltorrent")
        .match_body(r#"{"torrent_id":42,"operation":"delete"}"#)
        .with_status(200)
        .with_header("content-type", "application/json")
        .with_body(r#"{"success":true,"detail":"Torrent deleted"}"#)
        .create_async()
        .await;

    let client = TorBoxClient::builder()
        .api_key("test_key")
        .base_url(url.as_str())
        .unwrap()
        .build()
        .unwrap();

    client
        .torrents()
        .control(
            TorrentControlTarget::Id(TorrentId(42)),
            TorrentAction::Delete,
        )
        .await
        .unwrap();
    mock_control.assert_async().await;
}

#[tokio::test]
async fn test_torrent_request_download_json() {
    let mut server = Server::new_async().await;
    let url = format!("{}/v1/api/", server.url());

    let mock_dl = server
        .mock("GET", "/v1/api/torrents/requestdl?token=test_key&torrent_id=42&file_id=1&zip_link=true")
        .with_status(200)
        .with_header("content-type", "application/json")
        .with_body(r#"{"success":true,"detail":"Download link","data":"https://dl.torbox.app/download/12345"}"#)
        .create_async()
        .await;

    let client = TorBoxClient::builder()
        .api_key("test_key")
        .base_url(url.as_str())
        .unwrap()
        .build()
        .unwrap();

    let opts = RequestDownloadOptions::new()
        .file_id(FileId(1))
        .zip_link(true);
    let link = client
        .torrents()
        .request_download(TorrentId(42), opts)
        .await
        .unwrap();
    assert_eq!(link, "https://dl.torbox.app/download/12345");
    mock_dl.assert_async().await;
}

#[tokio::test]
async fn test_torrent_check_cached() {
    let mut server = Server::new_async().await;
    let url = format!("{}/v1/api/", server.url());

    let mock_check = server
        .mock("POST", "/v1/api/torrents/checkcached?format=object&list_files=true")
        .match_body(r#"{"hashes":["abcdef123456"]}"#)
        .with_status(200)
        .with_header("content-type", "application/json")
        .with_body(r#"{"success":true,"detail":"Cache check","data":{"abcdef123456":{"name":"Ubuntu ISO","size":1048576}}}"#)
        .create_async()
        .await;

    let client = TorBoxClient::builder()
        .api_key("test_key")
        .base_url(url.as_str())
        .unwrap()
        .build()
        .unwrap();

    let res = client
        .torrents()
        .check_cached(&["abcdef123456"], true)
        .await
        .unwrap();
    assert_eq!(res["abcdef123456"]["name"], "Ubuntu ISO");
    mock_check.assert_async().await;
}
