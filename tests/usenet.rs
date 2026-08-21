use mockito::Server;
use torbox_api_rs::client::TorBoxClient;

async fn setup_client(server: &Server) -> TorBoxClient {
    let base_url = format!("{}/", server.url());
    TorBoxClient::builder()
        .api_key("fake_key")
        .base_url(url::Url::parse(&base_url).unwrap())
        .build()
        .unwrap()
}

#[tokio::test]
async fn test_get_news_server_connection() {
    let mut server = Server::new_async().await;

    let mock = server.mock("GET", "/usenet/provider/connection")
        .with_status(200)
        .with_header("content-type", "application/json")
        .with_body(r#"{
            "success": true,
            "error": null,
            "detail": "Connection info retrieved",
            "data": {
                "host": "nntp.torbox.app",
                "port": 563,
                "ssl": true,
                "connections": 10
            }
        }"#)
        .create_async().await;

    let client = setup_client(&server).await;
    let conn = client.usenet().get_news_server_connection().await.unwrap();

    mock.assert_async().await;
    assert_eq!(conn.host, "nntp.torbox.app");
    assert_eq!(conn.port, 563);
    assert!(conn.ssl);
    assert_eq!(conn.connections, 10);
}

#[tokio::test]
async fn test_get_news_server_account() {
    let mut server = Server::new_async().await;

    let mock = server.mock("GET", "/usenet/provider/account")
        .with_status(200)
        .with_header("content-type", "application/json")
        .with_body(r#"{
            "success": true,
            "error": null,
            "detail": "Account details retrieved",
            "data": {
                "host": "nntp.torbox.app",
                "port": 563,
                "ssl": true,
                "connections": 10,
                "username": "user123"
            }
        }"#)
        .create_async().await;

    let client = setup_client(&server).await;
    let acc = client.usenet().get_news_server_account().await.unwrap();

    mock.assert_async().await;
    assert_eq!(acc.username, "user123");
    assert_eq!(acc.host, "nntp.torbox.app");
}

#[tokio::test]
async fn test_reset_news_server_password() {
    let mut server = Server::new_async().await;

    let mock = server.mock("POST", "/usenet/provider/account/resetpw")
        .with_status(200)
        .with_header("content-type", "application/json")
        .with_body(r#"{
            "success": true,
            "error": null,
            "detail": "Password reset successfully",
            "data": {
                "host": "nntp.torbox.app",
                "port": 563,
                "ssl": true,
                "connections": 10,
                "username": "user123",
                "password": "new_secret_password"
            }
        }"#)
        .create_async().await;

    let client = setup_client(&server).await;
    let res = client.usenet().reset_news_server_password().await.unwrap();

    mock.assert_async().await;
    assert_eq!(res.password, "new_secret_password");
    assert_eq!(res.username, "user123");
}
