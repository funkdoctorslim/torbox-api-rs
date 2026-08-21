use mockito::Server;
use torbox_api_rs::TorBoxClient;
use torbox_api_rs::models::id::RssFeedId;
use torbox_api_rs::models::rss::{
    AddRssRequest, ModifyRssRequest, RssControlAction, RssTorrentSeeding, RssType,
};

#[tokio::test]
async fn test_rss_add_and_modify_typed_contracts() {
    let mut server = Server::new_async().await;
    let url = format!("{}/v1/api/", server.url());

    let mock_add = server
        .mock("POST", "/v1/api/rss/addrss")
        .match_body(r#"{"url":"https://feed.example.com/rss","name":"Direct Downloads","rss_type":"webdl","scan_interval":30}"#)
        .with_status(200)
        .with_header("content-type", "application/json")
        .with_body(r#"{"success":true,"detail":"Feed added","data":null}"#)
        .create_async()
        .await;

    let mock_modify = server
        .mock("POST", "/v1/api/rss/modifyrss")
        .match_body(
            r#"{"rss_feed_id":77,"rss_type":"torrent","dont_older_than":7,"torrent_seeding":2}"#,
        )
        .with_status(200)
        .with_header("content-type", "application/json")
        .with_body(r#"{"success":true,"detail":"Feed modified","data":null}"#)
        .create_async()
        .await;

    let client = TorBoxClient::builder()
        .api_key("test_key")
        .base_url(url.as_str())
        .unwrap()
        .build()
        .unwrap();

    let req_add = AddRssRequest::new(
        "https://feed.example.com/rss",
        "Direct Downloads",
        RssType::WebDl,
    )
    .scan_interval(30);
    client.rss().add(req_add).await.unwrap();

    let req_mod = ModifyRssRequest::new(RssFeedId(77))
        .rss_type(RssType::Torrent)
        .dont_older_than(7)
        .torrent_seeding(RssTorrentSeeding::Always);
    client.rss().modify(req_mod).await.unwrap();

    mock_add.assert_async().await;
    mock_modify.assert_async().await;
}

#[tokio::test]
async fn test_rss_control_operations() {
    let mut server = Server::new_async().await;
    let url = format!("{}/v1/api/", server.url());

    let mut mocks = Vec::new();
    for operation in ["update", "delete", "resume", "pause"] {
        mocks.push(
            server
                .mock("POST", "/v1/api/rss/controlrss")
                .match_body(mockito::Matcher::Exact(format!(
                    r#"{{"rss_feed_id":77,"operation":"{operation}"}}"#
                )))
                .with_status(200)
                .with_header("content-type", "application/json")
                .with_body(r#"{"success":true,"detail":"RSS operation successful","data":null}"#)
                .create_async()
                .await,
        );
    }

    let client = TorBoxClient::builder()
        .api_key("test_key")
        .base_url(url.as_str())
        .unwrap()
        .build()
        .unwrap();

    for action in [
        RssControlAction::Update,
        RssControlAction::Delete,
        RssControlAction::Resume,
        RssControlAction::Pause,
    ] {
        client.rss().control(RssFeedId(77), action).await.unwrap();
    }

    for mock in mocks {
        mock.assert_async().await;
    }
}

#[tokio::test]
async fn test_rss_get_feeds_and_items() {
    let mut server = Server::new_async().await;
    let url = format!("{}/v1/api/", server.url());

    let mock_feeds = server
        .mock("GET", "/v1/api/rss/getfeeds")
        .with_status(200)
        .with_header("content-type", "application/json")
        .with_body(r#"{"success":true,"detail":"Feeds","data":[{"id":77,"created_at":"2026-03-10T00:00:00Z","last_checked":"2026-03-10T01:00:00Z","name":"Linux Feeds","url":"https://feed.example.com","source":"https://feed.example.com/source","type":"webdl","torrent_seeding":3,"status":"active","state":"idle"}]}"#)
        .create_async()
        .await;

    let mock_items = server
        .mock("GET", "/v1/api/rss/getfeeditems?rss_feed_id=77")
        .with_status(200)
        .with_header("content-type", "application/json")
        .with_body(r#"{"success":true,"detail":"Feed items","data":[{"id":1,"created_at":"2026-03-10T02:30:13Z","rss_name":"Linux Feeds","rss_url":"https://feed.example.com","ignored":false,"downloaded":true,"link":"https://download.example.com/file","name":"Ubuntu 24.04","status":"downloaded","status_message":"Done","seed_torrents":0,"type":"webdl"}]}"#)
        .create_async()
        .await;

    let client = TorBoxClient::builder()
        .api_key("test_key")
        .base_url(url.as_str())
        .unwrap()
        .build()
        .unwrap();

    let feeds = client.rss().list(None).await.unwrap();
    assert_eq!(feeds.len(), 1);
    assert_eq!(feeds[0].id, RssFeedId(77));
    assert_eq!(feeds[0].rss_type.as_deref(), Some("webdl"));
    assert_eq!(feeds[0].torrent_seeding, Some(RssTorrentSeeding::Never));
    assert_eq!(feeds[0].status.as_deref(), Some("active"));

    let items = client.rss().items(RssFeedId(77)).await.unwrap();
    assert_eq!(items.len(), 1);
    assert_eq!(items[0].name.as_deref(), Some("Ubuntu 24.04"));
    assert_eq!(items[0].item_type.as_deref(), Some("webdl"));
    assert_eq!(items[0].downloaded, Some(true));

    mock_feeds.assert_async().await;
    mock_items.assert_async().await;
}
