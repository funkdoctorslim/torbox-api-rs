use mockito::Server;
use torbox_api_rs::TorBoxClient;
use torbox_api_rs::models::id::RssFeedId;
use torbox_api_rs::models::rss::{AddRssRequest, ModifyRssRequest, RssControlAction, RssType};

#[tokio::test]
async fn test_rss_add_control_modify() {
    let mut server = Server::new_async().await;
    let url = format!("{}/v1/api/", server.url());

    let mock_add = server
        .mock("POST", "/v1/api/rss/addrss")
        .match_body(r#"{"url":"https://feed.example.com/rss","name":"Linux Releases","rss_type":"torrent","scan_interval":30}"#)
        .with_status(200)
        .with_header("content-type", "application/json")
        .with_body(r#"{"success":true,"detail":"Feed added"}"#)
        .create_async()
        .await;

    let mock_control = server
        .mock("POST", "/v1/api/rss/controlrss")
        .match_body(r#"{"rss_feed_id":77,"operation":"scan"}"#)
        .with_status(200)
        .with_header("content-type", "application/json")
        .with_body(r#"{"success":true,"detail":"Scan triggered"}"#)
        .create_async()
        .await;

    let mock_modify = server
        .mock("POST", "/v1/api/rss/modifyrss")
        .match_body(r#"{"rss_feed_id":77,"scan_interval":15}"#)
        .with_status(200)
        .with_header("content-type", "application/json")
        .with_body(r#"{"success":true,"detail":"Feed modified"}"#)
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
        "Linux Releases",
        RssType::Torrent,
    )
    .scan_interval(30);
    client.rss().add(req_add).await.unwrap();

    client
        .rss()
        .control(RssFeedId(77), RssControlAction::Scan)
        .await
        .unwrap();

    let req_mod = ModifyRssRequest::new(RssFeedId(77)).scan_interval(15);
    client.rss().modify(req_mod).await.unwrap();

    mock_add.assert_async().await;
    mock_control.assert_async().await;
    mock_modify.assert_async().await;
}

#[tokio::test]
async fn test_rss_get_feeds_and_items() {
    let mut server = Server::new_async().await;
    let url = format!("{}/v1/api/", server.url());

    let mock_feeds = server
        .mock("GET", "/v1/api/rss/getfeeds")
        .with_status(200)
        .with_header("content-type", "application/json")
        .with_body(r#"{"success":true,"detail":"Feeds","data":[{"id":77,"name":"Linux Feeds","url":"https://feed.example.com","active":true}]}"#)
        .create_async()
        .await;

    let mock_items = server
        .mock("GET", "/v1/api/rss/getfeeditems?rss_feed_id=77")
        .with_status(200)
        .with_header("content-type", "application/json")
        .with_body(r#"{"success":true,"detail":"Feed items","data":[{"id":1,"title":"Ubuntu 24.04","link":"https://torrent.example.com/ubuntu.torrent"}]}"#)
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

    let items = client.rss().items(RssFeedId(77)).await.unwrap();
    assert_eq!(items.len(), 1);
    assert_eq!(items[0].title.as_deref(), Some("Ubuntu 24.04"));

    mock_feeds.assert_async().await;
    mock_items.assert_async().await;
}
