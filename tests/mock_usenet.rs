use mockito::Server;
use torbox_api_rs::TorBoxClient;
use torbox_api_rs::models::id::UsenetId;
use torbox_api_rs::models::usenet::CreateUsenetRequest;

#[tokio::test]
async fn test_usenet_create_multipart() {
    let mut server = Server::new_async().await;
    let url = format!("{}/v1/api/", server.url());

    let mock = server
        .mock("POST", "/v1/api/usenet/createusenetdownload")
        .with_status(200)
        .with_header("content-type", "application/json")
        .with_body(r#"{"success":true,"detail":"Created","data":{"usenet_id":99,"hash":"usenet_hash_99","name":"test.nzb"}}"#)
        .create_async()
        .await;

    let client = TorBoxClient::builder()
        .api_key("test_key")
        .base_url(url.as_str())
        .unwrap()
        .build()
        .unwrap();

    let req = CreateUsenetRequest::file("test.nzb", b"<nzb>test content</nzb>".to_vec())
        .name("test.nzb")
        .post_processing(1);

    let res = client.usenet().create(req).await.unwrap();
    assert_eq!(res.usenet_id, Some(UsenetId(99)));
    mock.assert_async().await;
}

#[tokio::test]
async fn test_usenet_provider_endpoints() {
    let mut server = Server::new_async().await;
    let url = format!("{}/v1/api/", server.url());

    let mock_conn = server
        .mock("GET", "/v1/api/usenet/provider/connection")
        .with_status(200)
        .with_header("content-type", "application/json")
        .with_body(r#"{"success":true,"detail":"Connection info","data":{"host":"news.torbox.app","port":563,"ssl":true,"connections":50}}"#)
        .create_async()
        .await;

    let mock_acct = server
        .mock("GET", "/v1/api/usenet/provider/account")
        .with_status(200)
        .with_header("content-type", "application/json")
        .with_body(r#"{"success":true,"detail":"Account info","data":{"host":"news.torbox.app","port":563,"ssl":true,"connections":50,"username":"user_usenet_123"}}"#)
        .create_async()
        .await;

    let client = TorBoxClient::builder()
        .api_key("test_key")
        .base_url(url.as_str())
        .unwrap()
        .build()
        .unwrap();

    let conn = client.usenet().provider_connection().await.unwrap();
    assert_eq!(conn.host.as_deref(), Some("news.torbox.app"));
    assert_eq!(conn.port, Some(563));
    assert_eq!(conn.ssl, Some(true));

    let acct = client.usenet().provider_account().await.unwrap();
    assert_eq!(acct.username.as_deref(), Some("user_usenet_123"));

    mock_conn.assert_async().await;
    mock_acct.assert_async().await;
}
