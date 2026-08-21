use mockito::Server;
use torbox_api_rs::TorBoxClient;
use torbox_api_rs::models::general::SpeedtestOptions;

#[tokio::test]
async fn test_general_stats() {
    let mut server = Server::new_async().await;
    let url = format!("{}/v1/api/", server.url());

    let mock = server
        .mock("GET", "/v1/api/general/stats")
        .match_header("authorization", "Bearer test_key")
        .with_status(200)
        .with_header("content-type", "application/json")
        .with_body(r#"{"success":true,"detail":"Fetched stats","data":{"active_torrents":100,"total_downloaded":5000000000,"total_users":42}}"#)
        .create_async()
        .await;

    let client = TorBoxClient::builder()
        .api_key("test_key")
        .base_url(url.as_str())
        .unwrap()
        .build()
        .unwrap();

    let stats = client.general().stats().await.unwrap();
    assert_eq!(stats.active_torrents, Some(100));
    assert_eq!(stats.total_downloaded, Some(5000000000));
    assert_eq!(stats.total_users, Some(42));
    mock.assert_async().await;
}

#[tokio::test]
async fn test_general_status() {
    let mut server = Server::new_async().await;
    let url = format!("{}/v1/api/", server.url());

    let mock = server
        .mock("GET", "/v1/api/general/status")
        .with_status(200)
        .with_header("content-type", "application/json")
        .with_body(r#"{"success":true,"detail":"All systems operational","data":{"status":"operational"}}"#)
        .create_async()
        .await;

    let client = TorBoxClient::builder()
        .api_key("test_key")
        .base_url(url.as_str())
        .unwrap()
        .build()
        .unwrap();

    let status = client.general().status().await.unwrap();
    assert_eq!(status["status"], "operational");
    mock.assert_async().await;
}

#[tokio::test]
async fn test_general_speedtest() {
    let mut server = Server::new_async().await;
    let url = format!("{}/v1/api/", server.url());

    let mock = server
        .mock("GET", "/v1/api/general/speedtest?user_ip=1.2.3.4&region=us-east&test_length=10")
        .with_status(200)
        .with_header("content-type", "application/json")
        .with_body(r#"{"success":true,"detail":"Speedtest data","data":[{"url":"https://speed.torbox.app/file100mb","size":104857600,"region":"us-east"}]}"#)
        .create_async()
        .await;

    let client = TorBoxClient::builder()
        .api_key("test_key")
        .base_url(url.as_str())
        .unwrap()
        .build()
        .unwrap();

    let opts = SpeedtestOptions::new()
        .user_ip("1.2.3.4")
        .region("us-east")
        .test_length("10");
    let files = client.general().speedtest(opts).await.unwrap();
    assert_eq!(files.len(), 1);
    assert_eq!(files[0].region.as_deref(), Some("us-east"));
    mock.assert_async().await;
}
