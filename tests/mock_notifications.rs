use mockito::Server;
use torbox_api_rs::TorBoxClient;

#[tokio::test]
async fn test_notifications_lifecycle() {
    let mut server = Server::new_async().await;
    let url = format!("{}/v1/api/", server.url());

    let mock_list = server
        .mock("GET", "/v1/api/notifications/mynotifications")
        .with_status(200)
        .with_header("content-type", "application/json")
        .with_body(r#"{"success":true,"detail":"Notifications","data":[{"id":101,"title":"Download Finished","message":"Ubuntu ISO is ready"}]}"#)
        .create_async()
        .await;

    let mock_clear_one = server
        .mock("POST", "/v1/api/notifications/clear/101")
        .with_status(200)
        .with_header("content-type", "application/json")
        .with_body(r#"{"success":true,"detail":"Cleared notification"}"#)
        .create_async()
        .await;

    let mock_rss = server
        .mock("GET", "/v1/api/notifications/rss?token=test_key")
        .with_status(200)
        .with_header("content-type", "application/xml")
        .with_body(r#"<rss version="2.0"><channel><title>Notifications</title></channel></rss>"#)
        .create_async()
        .await;

    let client = TorBoxClient::builder()
        .api_key("test_key")
        .base_url(url.as_str())
        .unwrap()
        .build()
        .unwrap();

    let notifs = client.notifications().list().await.unwrap();
    assert_eq!(notifs.len(), 1);
    assert_eq!(notifs[0].title.as_deref(), Some("Download Finished"));

    client.notifications().clear_one("101").await.unwrap();

    let rss = client.notifications().feed_rss().await.unwrap();
    assert!(rss.contains("<rss"));

    mock_list.assert_async().await;
    mock_clear_one.assert_async().await;
    mock_rss.assert_async().await;
}
