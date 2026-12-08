use mockito::Server;
use torbox_api_rs::TorBoxClient;
use torbox_api_rs::models::general::SpeedtestOptions;

#[tokio::test]
async fn test_general_stats() {
    let mut server = Server::new_async().await;
    let url = format!("{}/v1/api/", server.url());

    let mock = server
        .mock("GET", "/v1/api/stats")
        .with_status(200)
        .with_header("content-type", "application/json")
        .with_body(r#"{"success":true,"detail":"Fetched stats","data":{"active_torrents":100,"total_downloaded":5000000000,"total_users":42,"total_servers":10}}"#)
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
    assert_eq!(stats.total_servers, Some(10));
    mock.assert_async().await;
}

#[tokio::test]
async fn test_general_thirty_day_stats() {
    let mut server = Server::new_async().await;
    let url = format!("{}/v1/api/", server.url());

    let mock = server
        .mock("GET", "/v1/api/stats/30days")
        .with_status(200)
        .with_header("content-type", "application/json")
        .with_body(r#"{"success":true,"detail":"Fetched 30 day stats","data":{"total_downloaded":987654321,"total_uploaded":1234567,"total_torrents":55}}"#)
        .create_async()
        .await;

    let client = TorBoxClient::builder()
        .api_key("test_key")
        .base_url(url.as_str())
        .unwrap()
        .build()
        .unwrap();

    let stats = client.general().thirty_day_stats().await.unwrap();
    assert_eq!(stats.total_downloaded, Some(987654321));
    assert_eq!(stats.total_uploaded, Some(1234567));
    assert_eq!(stats.total_torrents, Some(55));
    mock.assert_async().await;
}

#[tokio::test]
async fn test_general_root_status() {
    let mut server = Server::new_async().await;
    let url = format!("{}/v1/api/", server.url());

    let mock = server
        .mock("GET", "/")
        .with_status(200)
        .with_header("content-type", "application/json")
        .with_body(r#"{"success":true,"detail":"API is up and running.","data":null}"#)
        .create_async()
        .await;

    let client = TorBoxClient::builder()
        .base_url(url.as_str())
        .unwrap()
        .build()
        .unwrap();

    let res = client.general().status().await;
    assert!(res.is_ok());
    mock.assert_async().await;
}

#[tokio::test]
async fn test_general_changelogs_json() {
    let mut server = Server::new_async().await;
    let url = format!("{}/v1/api/", server.url());

    let mock = server
        .mock("GET", "/v1/api/changelogs/json")
        .with_status(200)
        .with_header("content-type", "application/json")
        .with_body(r#"{"success":true,"detail":"Changelogs found.","data":[{"id":1,"name":"v1.0.0","html":"<p>Initial</p>","markdown":"Initial release","link":"https://torbox.app","created_at":"2025-01-01"}]}"#)
        .create_async()
        .await;

    let client = TorBoxClient::builder()
        .base_url(url.as_str())
        .unwrap()
        .build()
        .unwrap();

    let logs = client.general().changelogs_json().await.unwrap();
    assert_eq!(logs.len(), 1);
    assert_eq!(
        logs[0].id.as_ref().map(ToString::to_string).as_deref(),
        Some("1")
    );
    assert_eq!(logs[0].name.as_deref(), Some("v1.0.0"));
    assert_eq!(logs[0].markdown.as_deref(), Some("Initial release"));
    mock.assert_async().await;
}

#[tokio::test]
async fn test_general_changelogs_rss() {
    let mut server = Server::new_async().await;
    let url = format!("{}/v1/api/", server.url());

    let xml_payload = r#"<?xml version="1.0" encoding="UTF-8"?><rss version="2.0"><channel><title>TorBox</title></channel></rss>"#;

    let mock = server
        .mock("GET", "/v1/api/changelogs/rss")
        .with_status(200)
        .with_header("content-type", "application/rss+xml")
        .with_body(xml_payload)
        .create_async()
        .await;

    let client = TorBoxClient::builder()
        .base_url(url.as_str())
        .unwrap()
        .build()
        .unwrap();

    let rss = client.general().changelogs_rss().await.unwrap();
    assert!(rss.contains("<rss version=\"2.0\">"));
    mock.assert_async().await;
}

#[tokio::test]
async fn test_general_speedtest() {
    let mut server = Server::new_async().await;
    let url = format!("{}/v1/api/", server.url());

    let mock = server
        .mock("GET", "/v1/api/speedtest?user_ip=1.2.3.4&region=us-east&test_length=10")
        .with_status(200)
        .with_header("content-type", "application/json")
        .with_body(r#"{"success":true,"detail":"Speedtest data","data":[{"url":"https://speed.torbox.app/file100mb","name":"100MB","domain":"speed.torbox.app","path":"/file100mb","region":"us-east","closest":true,"coordinates":{"lat":40.7128,"lng":-74.006}}]}"#)
        .create_async()
        .await;

    let client = TorBoxClient::builder()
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
    assert_eq!(files[0].name.as_deref(), Some("100MB"));
    assert_eq!(files[0].closest, Some(true));
    assert_eq!(
        files[0].coordinates.as_ref().and_then(|c| c.lat),
        Some(40.7128)
    );
    mock.assert_async().await;
}
