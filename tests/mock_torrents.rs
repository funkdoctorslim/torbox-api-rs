use mockito::{Matcher, Server};
use torbox_api_rs::TorBoxClient;
use torbox_api_rs::models::id::{FileId, TorrentId};
use torbox_api_rs::models::torrents::{
    CreateTorrentRequest, EditTorrentRequest, ListTorrentsOptions, RequestDownloadOptions,
    SeedPolicy, TorrentAction, TorrentControlTarget, TorrentInfoRequest,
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
        .mock("GET", "/v1/api/torrents/mylist?bypass_cache=true&offset=0&limit=50")
        .with_status(200)
        .with_header("content-type", "application/json")
        .with_body(r#"{"success":true,"detail":"List","data":[{"id":42,"name":"Test Torrent","hash":"abcdef123456","size":1048576,"progress":1.0,"download_state":"completed","cached":true,"download_finished":true,"seed_torrent":true,"files":[{"id":1,"name":"file.mkv","size":1048576}]}]}"#)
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
        .seed(SeedPolicy::Auto)
        .allow_zip(true);

    let created = client.torrents().create(req).await.unwrap();
    assert_eq!(created.torrent_id, Some(TorrentId(42)));
    assert_eq!(created.hash.as_deref(), Some("abcdef123456"));

    let torrents = client
        .torrents()
        .list(
            ListTorrentsOptions::new()
                .bypass_cache(true)
                .offset(0)
                .limit(50),
        )
        .await
        .unwrap();
    assert_eq!(torrents.len(), 1);
    assert_eq!(torrents[0].id, TorrentId(42));
    assert_eq!(torrents[0].files.len(), 1);
    assert_eq!(torrents[0].files[0].id, FileId(1));
    assert_eq!(torrents[0].seed_torrent, Some(true));

    mock_create.assert_async().await;
    mock_list.assert_async().await;
}

#[tokio::test]
async fn test_torrent_seed_policy_multipart_values() {
    let mut server = Server::new_async().await;
    let url = format!("{}/v1/api/", server.url());

    // 1 = Auto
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

    // 2 = Seed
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

    // 3 = DoNotSeed
    let mock_no_seed = server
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
        .create(
            CreateTorrentRequest::magnet(
                "magnet:?xt=urn:btih:1111111111111111111111111111111111111111",
            )
            .seed(SeedPolicy::Auto),
        )
        .await
        .unwrap();
    assert_eq!(res1.torrent_id, Some(TorrentId(1)));

    let res2 = client
        .torrents()
        .create(
            CreateTorrentRequest::magnet(
                "magnet:?xt=urn:btih:2222222222222222222222222222222222222222",
            )
            .seed(SeedPolicy::Seed),
        )
        .await
        .unwrap();
    assert_eq!(res2.torrent_id, Some(TorrentId(2)));

    let res3 = client
        .torrents()
        .create(
            CreateTorrentRequest::magnet(
                "magnet:?xt=urn:btih:3333333333333333333333333333333333333333",
            )
            .seed(SeedPolicy::DoNotSeed),
        )
        .await
        .unwrap();
    assert_eq!(res3.torrent_id, Some(TorrentId(3)));

    mock_auto.assert_async().await;
    mock_seed.assert_async().await;
    mock_no_seed.assert_async().await;
}

#[tokio::test]
async fn test_torrent_get() {
    let mut server = Server::new_async().await;
    let url = format!("{}/v1/api/", server.url());

    let mock_get = server
        .mock("GET", "/v1/api/torrents/mylist?id=42&bypass_cache=false")
        .with_status(200)
        .with_header("content-type", "application/json")
        .with_body(r#"{"success":true,"detail":"Found torrent","data":{"id":42,"name":"Single Torrent","hash":"11223344","size":2048,"progress":1.0,"download_state":"completed","cached":true,"download_finished":true,"files":[]}}"#)
        .create_async()
        .await;

    let client = TorBoxClient::builder()
        .api_key("test_key")
        .base_url(url.as_str())
        .unwrap()
        .build()
        .unwrap();

    let torrent = client.torrents().get(TorrentId(42), false).await.unwrap();
    assert_eq!(torrent.id, TorrentId(42));
    assert_eq!(torrent.name, "Single Torrent");
    mock_get.assert_async().await;
}

#[tokio::test]
async fn test_torrent_async_create() {
    let mut server = Server::new_async().await;
    let url = format!("{}/v1/api/", server.url());

    let mock_async = server
        .mock("POST", "/v1/api/torrents/asynccreatetorrent")
        .with_status(200)
        .with_header("content-type", "application/json")
        .with_body(r#"{"success":true,"detail":"Torrent queued for async creation","data":null}"#)
        .create_async()
        .await;

    let client = TorBoxClient::builder()
        .api_key("test_key")
        .base_url(url.as_str())
        .unwrap()
        .build()
        .unwrap();

    let req =
        CreateTorrentRequest::magnet("magnet:?xt=urn:btih:abcdef123456").name("Async Torrent");

    let res = client.torrents().async_create(req).await;
    assert!(res.is_ok());
    mock_async.assert_async().await;
}

#[tokio::test]
async fn test_torrent_control_and_delete() {
    let mut server = Server::new_async().await;
    let url = format!("{}/v1/api/", server.url());

    let mock_stop_seeding = server
        .mock("POST", "/v1/api/torrents/controltorrent")
        .match_body(r#"{"torrent_id":42,"operation":"stop_seeding"}"#)
        .with_status(200)
        .with_header("content-type", "application/json")
        .with_body(r#"{"success":true,"detail":"Stopped seeding"}"#)
        .create_async()
        .await;

    let mock_del_all = server
        .mock("POST", "/v1/api/torrents/controltorrent")
        .match_body(r#"{"operation":"delete","all":true}"#)
        .with_status(200)
        .with_header("content-type", "application/json")
        .with_body(r#"{"success":true,"detail":"All deleted"}"#)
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
            TorrentAction::StopSeeding,
        )
        .await
        .unwrap();
    client
        .torrents()
        .control(TorrentControlTarget::All, TorrentAction::Delete)
        .await
        .unwrap();

    mock_stop_seeding.assert_async().await;
    mock_del_all.assert_async().await;
}

#[tokio::test]
async fn test_torrent_request_download_json() {
    let mut server = Server::new_async().await;
    let url = format!("{}/v1/api/", server.url());

    let mock_dl = server
        .mock("GET", "/v1/api/torrents/requestdl?token=test_key&torrent_id=42&file_id=1&zip_link=false&user_ip=1.2.3.4")
        .with_status(200)
        .with_header("content-type", "application/json")
        .with_body(r#"{"success":true,"detail":"Link ready","data":"https://cdn.torbox.app/direct/file.mkv"}"#)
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
        .zip_link(false)
        .user_ip("1.2.3.4");

    let link = client
        .torrents()
        .request_download(TorrentId(42), opts)
        .await
        .unwrap();
    assert_eq!(link, "https://cdn.torbox.app/direct/file.mkv");
    mock_dl.assert_async().await;
}

#[tokio::test]
async fn test_torrent_request_download_batch() {
    let mut server = Server::new_async().await;
    let url = format!("{}/v1/api/", server.url());

    let mock_dl = server
        .mock("POST", "/v1/api/torrents/requestdl/batch?token=test_key&torrent_id=42")
        .match_body(mockito::Matcher::Json(serde_json::json!({"file_ids": [1, 2]})))
        .with_status(200)
        .with_header("content-type", "application/json")
        .with_body(r#"{"success":true,"detail":"Links ready","data":[{"file_id":1,"success":true,"url":"https://cdn.torbox.app/1","error":null},{"file_id":2,"success":true,"url":"https://cdn.torbox.app/2","error":null}]}"#)
        .create_async()
        .await;

    let client = TorBoxClient::builder()
        .api_key("test_key")
        .base_url(url.as_str())
        .unwrap()
        .build()
        .unwrap();

    let links = client
        .torrents()
        .request_download_batch(
            TorrentId(42),
            &[FileId(1), FileId(2)],
            torbox_api_rs::models::torrents::RequestDownloadBatchOptions::new(),
        )
        .await
        .unwrap();
    assert_eq!(links.len(), 2);
    assert_eq!(links[0].file_id, Some(FileId(1)));
    assert_eq!(links[0].url.as_deref(), Some("https://cdn.torbox.app/1"));
    assert!(links[1].success);
    mock_dl.assert_async().await;
}

#[tokio::test]
async fn test_torrent_request_download_redirect() {
    let mut server = Server::new_async().await;
    let url = format!("{}/v1/api/", server.url());

    let mock_dl = server
        .mock(
            "GET",
            "/v1/api/torrents/requestdl?token=test_key&torrent_id=42&redirect=true",
        )
        .with_status(302)
        .with_header("location", "https://cdn.torbox.app/direct/file.mkv")
        .create_async()
        .await;

    let client = TorBoxClient::builder()
        .api_key("test_key")
        .base_url(url.as_str())
        .unwrap()
        .build()
        .unwrap();

    let opts = RequestDownloadOptions::new().redirect(true);

    let link = client
        .torrents()
        .request_download(TorrentId(42), opts)
        .await
        .unwrap();
    assert_eq!(link, "https://cdn.torbox.app/direct/file.mkv");
    mock_dl.assert_async().await;
}

#[tokio::test]
async fn test_torrent_export_data() {
    let mut server = Server::new_async().await;
    let url = format!("{}/v1/api/", server.url());

    let mock_magnet = server
        .mock(
            "GET",
            "/v1/api/torrents/exportdata?torrent_id=42&type=magnet",
        )
        .with_status(200)
        .with_header("content-type", "application/json")
        .with_body(
            r#"{"success":true,"detail":"Exported magnet","data":"magnet:?xt=urn:btih:112233"}"#,
        )
        .create_async()
        .await;

    let torrent_file_bytes = b"d8:announce33:http://tracker.example.com/announcee";
    let mock_file = server
        .mock("GET", "/v1/api/torrents/exportdata?torrent_id=42&type=file")
        .with_status(200)
        .with_header("content-type", "application/x-bittorrent")
        .with_body(torrent_file_bytes)
        .create_async()
        .await;

    let client = TorBoxClient::builder()
        .api_key("test_key")
        .base_url(url.as_str())
        .unwrap()
        .build()
        .unwrap();

    let magnet = client
        .torrents()
        .export_magnet(TorrentId(42))
        .await
        .unwrap();
    assert_eq!(magnet, "magnet:?xt=urn:btih:112233");

    let file = client
        .torrents()
        .export_torrent_file(TorrentId(42))
        .await
        .unwrap();
    assert_eq!(file, torrent_file_bytes);

    mock_magnet.assert_async().await;
    mock_file.assert_async().await;
}

#[tokio::test]
async fn test_torrent_magnet_to_file() {
    let mut server = Server::new_async().await;
    let url = format!("{}/v1/api/", server.url());

    let torrent_file_bytes = b"d8:announce33:http://tracker.example.com/announcee";
    let mock = server
        .mock("POST", "/v1/api/torrents/magnettofile")
        .match_body(r#"{"magnet":"magnet:?xt=urn:btih:112233"}"#)
        .with_status(200)
        .with_header("content-type", "application/x-bittorrent")
        .with_body(torrent_file_bytes)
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
        .magnet_to_file("magnet:?xt=urn:btih:112233")
        .await
        .unwrap();
    assert_eq!(bytes, torrent_file_bytes);
    mock.assert_async().await;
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

#[tokio::test]
async fn test_torrent_info_and_edit() {
    let mut server = Server::new_async().await;
    let url = format!("{}/v1/api/", server.url());

    let mock_info = server
        .mock("GET", "/v1/api/torrents/torrentinfo?hash=abcdef123456&timeout=30&use_cache_lookup=true")
        .with_status(200)
        .with_header("content-type", "application/json")
        .with_body(r#"{"success":true,"detail":"Retrieved info","data":{"name":"Ubuntu ISO","hash":"abcdef123456","size":1048576,"seeds":10,"peers":2,"files":[{"name":"ubuntu.iso","size":1048576}]}}"#)
        .create_async()
        .await;

    let mock_edit = server
        .mock("PUT", "/v1/api/torrents/edittorrent")
        .match_body(r#"{"torrent_id":42,"name":"New Name"}"#)
        .with_status(200)
        .with_header("content-type", "application/json")
        .with_body(r#"{"success":true,"detail":"Torrent edited"}"#)
        .create_async()
        .await;

    let client = TorBoxClient::builder()
        .api_key("test_key")
        .base_url(url.as_str())
        .unwrap()
        .build()
        .unwrap();

    let info = client
        .torrents()
        .info("abcdef123456", Some(30), Some(true))
        .await
        .unwrap();
    assert_eq!(info.name.as_deref(), Some("Ubuntu ISO"));
    assert_eq!(info.seeds, Some(10));
    assert_eq!(info.files.as_ref().map(|f| f.len()), Some(1));

    let edit_req = EditTorrentRequest::new(TorrentId(42)).name("New Name");
    client.torrents().edit(edit_req).await.unwrap();

    mock_info.assert_async().await;
    mock_edit.assert_async().await;
}

#[tokio::test]
async fn test_torrent_info_from_magnet_with_peers_only() {
    let mut server = Server::new_async().await;
    let url = format!("{}/v1/api/", server.url());

    let mock_info = server
        .mock("POST", "/v1/api/torrents/torrentinfo")
        .match_header(
            "content-type",
            Matcher::Regex("multipart/form-data".to_string()),
        )
        .with_status(200)
        .with_header("content-type", "application/json")
        .with_body(
            r#"{"success":true,"detail":"Retrieved info","data":{"name":"Ubuntu ISO","hash":"abcdef123456","seeds":10,"peers":2}}"#,
        )
        .create_async()
        .await;

    let client = TorBoxClient::builder()
        .api_key("test_key")
        .base_url(url.as_str())
        .unwrap()
        .build()
        .unwrap();

    let info = client
        .torrents()
        .info_post(
            TorrentInfoRequest::magnet("magnet:?xt=urn:btih:abcdef123456")
                .peers_only(true)
                .use_cache_lookup(true),
        )
        .await
        .unwrap();
    assert_eq!(info.name.as_deref(), Some("Ubuntu ISO"));
    assert_eq!(info.seeds, Some(10));
    mock_info.assert_async().await;
}
