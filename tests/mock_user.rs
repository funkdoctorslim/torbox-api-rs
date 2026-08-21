use mockito::Server;
use torbox_api_rs::TorBoxClient;
use torbox_api_rs::auth::SessionToken;
use torbox_api_rs::models::user::UserStatsOptions;

#[tokio::test]
async fn test_user_me() {
    let mut server = Server::new_async().await;
    let url = format!("{}/v1/api/", server.url());

    let mock = server
        .mock("GET", "/v1/api/user/me?settings=true")
        .match_header("authorization", "Bearer test_key")
        .with_status(200)
        .with_header("content-type", "application/json")
        .with_body(r#"{"success":true,"detail":"User profile","data":{"id":123,"email":"test@example.com","plan":2,"customer":"cus_12345","is_subscribed":true,"settings":{"auto_delete":true,"rss_notification":false}}}"#)
        .create_async()
        .await;

    let client = TorBoxClient::builder()
        .api_key("test_key")
        .base_url(url.as_str())
        .unwrap()
        .build()
        .unwrap();

    let me = client.user().me(true).await.unwrap();
    assert_eq!(me.id, Some(123));
    assert_eq!(me.email.as_deref(), Some("test@example.com"));
    assert_eq!(me.plan, Some(2));
    assert_eq!(me.customer.as_deref(), Some("cus_12345"));
    assert_eq!(me.settings.unwrap().auto_delete, Some(true));
    mock.assert_async().await;
}

#[tokio::test]
async fn test_user_stats() {
    let mut server = Server::new_async().await;
    let url = format!("{}/v1/api/", server.url());

    let mock = server
        .mock("GET", "/v1/api/user/stats?general=true&bandwidth=true&bandwidth_grouping=day")
        .with_status(200)
        .with_header("content-type", "application/json")
        .with_body(r#"{"success":true,"detail":"User stats","data":{"total_bytes_downloaded":1024000,"total_bytes_downloaded_month":512000}}"#)
        .create_async()
        .await;

    let client = TorBoxClient::builder()
        .api_key("test_key")
        .base_url(url.as_str())
        .unwrap()
        .build()
        .unwrap();

    let opts = UserStatsOptions::new()
        .general(true)
        .bandwidth(true)
        .bandwidth_grouping("day");
    let stats = client.user().stats(opts).await.unwrap();
    assert_eq!(stats.total_bytes_downloaded, Some(1024000));
    assert_eq!(stats.total_bytes_downloaded_month, Some(512000));
    mock.assert_async().await;
}

#[tokio::test]
async fn test_user_refresh_token() {
    let mut server = Server::new_async().await;
    let url = format!("{}/v1/api/", server.url());

    let mock = server
        .mock("POST", "/v1/api/user/refreshtoken")
        .match_body(r#"{"session_token":"old_sess_123"}"#)
        .with_status(200)
        .with_header("content-type", "application/json")
        .with_body(r#"{"success":true,"detail":"Refreshed","data":{"session_token":"new_sess_456","expires_at":"2026-12-31T23:59:59Z"}}"#)
        .create_async()
        .await;

    let client = TorBoxClient::builder()
        .api_key("test_key")
        .base_url(url.as_str())
        .unwrap()
        .build()
        .unwrap();

    let sess = SessionToken::new("old_sess_123");
    let res = client.user().refresh_token(&sess).await.unwrap();
    assert_eq!(res.session_token.unwrap().as_str(), "new_sess_456");
    mock.assert_async().await;
}

#[tokio::test]
async fn test_user_delete_account() {
    let mut server = Server::new_async().await;
    let url = format!("{}/v1/api/", server.url());

    let mock = server
        .mock("DELETE", "/v1/api/user/deleteme")
        .match_body(r#"{"session_token":"sess_del","confirmation_code":987654}"#)
        .with_status(200)
        .with_header("content-type", "application/json")
        .with_body(r#"{"success":true,"detail":"Account deleted"}"#)
        .create_async()
        .await;

    let client = TorBoxClient::builder()
        .api_key("test_key")
        .base_url(url.as_str())
        .unwrap()
        .build()
        .unwrap();

    let sess = SessionToken::new("sess_del");
    client.user().delete_account(&sess, 987654).await.unwrap();
    mock.assert_async().await;
}

#[tokio::test]
async fn test_user_device_auth_flow() {
    let mut server = Server::new_async().await;
    let url = format!("{}/v1/api/", server.url());

    let mock_start = server
        .mock("POST", "/v1/api/user/device/start")
        .match_body(r#"{"client_id":"client_abc"}"#)
        .with_status(200)
        .with_header("content-type", "application/json")
        .with_body(r#"{"success":true,"detail":"Started","data":{"device_code":"dev_123","user_code":"USER-123","verification_uri":"https://torbox.app/device","expires_in":900,"interval":5}}"#)
        .create_async()
        .await;

    let mock_token = server
        .mock("POST", "/v1/api/user/device/token")
        .match_body(r#"{"client_id":"client_abc","device_code":"dev_123"}"#)
        .with_status(200)
        .with_header("content-type", "application/json")
        .with_body(r#"{"success":true,"detail":"Authorized","data":{"access_token":"api_key_granted_xyz","token_type":"Bearer","expires_in":3600}}"#)
        .create_async()
        .await;

    let client = TorBoxClient::builder()
        .base_url(url.as_str())
        .unwrap()
        .build()
        .unwrap();

    let start = client.user().device_auth_start("client_abc").await.unwrap();
    assert_eq!(start.device_code, "dev_123");
    assert_eq!(start.user_code, "USER-123");

    let token = client
        .user()
        .device_auth_token("client_abc", "dev_123")
        .await
        .unwrap();
    assert_eq!(token.access_token.as_deref(), Some("api_key_granted_xyz"));

    mock_start.assert_async().await;
    mock_token.assert_async().await;
}
