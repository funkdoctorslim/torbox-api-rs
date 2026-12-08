use mockito::Server;
use torbox_api_rs::TorBoxClient;
use torbox_api_rs::error::TorBoxError;
use torbox_api_rs::models::id::TorrentId;
use torbox_api_rs::models::torrents::RequestDownloadOptions;

#[tokio::test]
async fn test_error_401_api_envelope() {
    let mut server = Server::new_async().await;
    let url = format!("{}/v1/api/", server.url());

    let mock = server
        .mock("GET", "/v1/api/user/me")
        .with_status(401)
        .with_header("content-type", "application/json")
        .with_body(r#"{"success":false,"error":"BAD_TOKEN","detail":"Your API key is invalid."}"#)
        .create_async()
        .await;

    let client = TorBoxClient::builder()
        .api_key("bad_key")
        .base_url(url.as_str())
        .unwrap()
        .build()
        .unwrap();

    let err = client.user().me(false).await.unwrap_err();
    match err {
        TorBoxError::Api(api_err) => {
            assert_eq!(api_err.status, reqwest::StatusCode::UNAUTHORIZED);
            assert_eq!(api_err.error.as_deref(), Some("BAD_TOKEN"));
            assert_eq!(api_err.detail.as_deref(), Some("Your API key is invalid."));
        }
        other => panic!("Expected TorBoxError::Api, got: {other:?}"),
    }
    mock.assert_async().await;
}

#[tokio::test]
async fn test_error_429_rate_limited() {
    let mut server = Server::new_async().await;
    let url = format!("{}/v1/api/", server.url());

    let mock = server
        .mock("GET", "/v1/api/stats")
        .with_status(429)
        .with_header("content-type", "application/json")
        .with_body(
            r#"{"success":false,"error":"RATE_LIMITED","detail":"Too many requests, slow down."}"#,
        )
        .create_async()
        .await;

    let client = TorBoxClient::builder()
        .base_url(url.as_str())
        .unwrap()
        .max_retries(0)
        .build()
        .unwrap();

    let err = client.general().stats().await.unwrap_err();
    match err {
        TorBoxError::Api(api_err) => {
            assert_eq!(api_err.status, reqwest::StatusCode::TOO_MANY_REQUESTS);
            assert_eq!(api_err.error.as_deref(), Some("RATE_LIMITED"));
        }
        other => panic!("Expected TorBoxError::Api, got: {other:?}"),
    }
    mock.assert_async().await;
}

#[tokio::test]
async fn test_error_data_preserved() {
    let mut server = Server::new_async().await;
    let url = format!("{}/v1/api/", server.url());

    let mock = server
        .mock("GET", "/v1/api/stats")
        .with_status(403)
        .with_header("content-type", "application/json")
        .with_body(
            r#"{"success":false,"error":"ACTIVE_LIMIT","detail":"Active download limit reached.","data":{"active_limit":2,"current_active_downloads":2}}"#,
        )
        .create_async()
        .await;

    let client = TorBoxClient::builder()
        .base_url(url.as_str())
        .unwrap()
        .max_retries(0)
        .build()
        .unwrap();

    let err = client.general().stats().await.unwrap_err();
    match err {
        TorBoxError::Api(api_err) => {
            assert_eq!(api_err.error.as_deref(), Some("ACTIVE_LIMIT"));
            assert_eq!(
                api_err.data,
                Some(serde_json::json!({
                    "active_limit": 2,
                    "current_active_downloads": 2
                }))
            );
        }
        other => panic!("Expected TorBoxError::Api, got: {other:?}"),
    }
    mock.assert_async().await;
}

#[tokio::test]
async fn test_retries_429_honouring_retry_after() {
    let mut server = Server::new_async().await;
    let url = format!("{}/v1/api/", server.url());

    let mock = server
        .mock("GET", "/v1/api/stats")
        .with_status(429)
        .with_header("content-type", "application/json")
        .with_header("retry-after", "0")
        .with_body(r#"{"success":false,"error":"RATE_LIMITED","detail":"slow down"}"#)
        .expect(2)
        .create_async()
        .await;

    let client = TorBoxClient::builder()
        .base_url(url.as_str())
        .unwrap()
        .max_retries(1)
        .build()
        .unwrap();

    let err = client.general().stats().await.unwrap_err();
    assert!(matches!(err, TorBoxError::Api(_)));
    mock.assert_async().await;
}

#[tokio::test]
async fn test_retries_500_honouring_retry_after() {
    let mut server = Server::new_async().await;
    let url = format!("{}/v1/api/", server.url());

    let mock = server
        .mock("GET", "/v1/api/stats")
        .with_status(500)
        .with_header("content-type", "application/json")
        .with_header("retry-after", "0")
        .with_body(r#"{"success":false,"error":"DOWNLOAD_SERVER_ERROR","detail":"try again"}"#)
        .expect(2)
        .create_async()
        .await;

    let client = TorBoxClient::builder()
        .base_url(url.as_str())
        .unwrap()
        .max_retries(1)
        .build()
        .unwrap();

    let err = client.general().stats().await.unwrap_err();
    assert!(matches!(err, TorBoxError::Api(_)));
    mock.assert_async().await;
}

#[tokio::test]
async fn test_error_500_html_response() {
    let mut server = Server::new_async().await;
    let url = format!("{}/v1/api/", server.url());

    let mock = server
        .mock("GET", "/v1/api/stats")
        .with_status(502)
        .with_header("content-type", "text/html")
        .with_body("<html><body>502 Bad Gateway - Cloudflare</body></html>")
        .create_async()
        .await;

    let client = TorBoxClient::builder()
        .base_url(url.as_str())
        .unwrap()
        // 502 is retryable, but this test covers HTML error bodies, not retries.
        .max_retries(0)
        .build()
        .unwrap();

    let err = client.general().stats().await.unwrap_err();
    match err {
        TorBoxError::UnexpectedResponse { status, body, .. } => {
            assert_eq!(status, reqwest::StatusCode::BAD_GATEWAY);
            assert!(body.unwrap().contains("502 Bad Gateway"));
        }
        other => panic!("Expected TorBoxError::UnexpectedResponse, got: {other:?}"),
    }
    mock.assert_async().await;
}

#[tokio::test]
async fn test_error_200_malformed_json() {
    let mut server = Server::new_async().await;
    let url = format!("{}/v1/api/", server.url());

    let mock = server
        .mock("GET", "/v1/api/stats")
        .with_status(200)
        .with_header("content-type", "application/json")
        .with_body(r#"{"success":true,"detail":"Broken", "data": { broken json"#)
        .create_async()
        .await;

    let client = TorBoxClient::builder()
        .base_url(url.as_str())
        .unwrap()
        .build()
        .unwrap();

    let err = client.general().stats().await.unwrap_err();
    match err {
        TorBoxError::Json { body, .. } => {
            assert!(body.unwrap().contains("broken json"));
        }
        other => panic!("Expected TorBoxError::Json, got: {other:?}"),
    }
    mock.assert_async().await;
}

#[tokio::test]
async fn test_error_200_missing_required_data() {
    let mut server = Server::new_async().await;
    let url = format!("{}/v1/api/", server.url());

    let mock = server
        .mock("GET", "/v1/api/stats")
        .with_status(200)
        .with_header("content-type", "application/json")
        .with_body(r#"{"success":true,"detail":"No data field"}"#)
        .create_async()
        .await;

    let client = TorBoxClient::builder()
        .base_url(url.as_str())
        .unwrap()
        .build()
        .unwrap();

    let err = client.general().stats().await.unwrap_err();
    match err {
        TorBoxError::UnexpectedResponse {
            status, message, ..
        } => {
            assert_eq!(status, reqwest::StatusCode::OK);
            assert!(message.contains("data' was null or missing"));
        }
        other => panic!("Expected TorBoxError::UnexpectedResponse, got: {other:?}"),
    }
    mock.assert_async().await;
}

#[tokio::test]
async fn test_error_redirect_missing_location() {
    let mut server = Server::new_async().await;
    let url = format!("{}/v1/api/", server.url());

    let mock = server
        .mock(
            "GET",
            "/v1/api/torrents/requestdl?token=test_key&torrent_id=1&redirect=true",
        )
        .with_status(302)
        // No location header
        .create_async()
        .await;

    let client = TorBoxClient::builder()
        .api_key("test_key")
        .base_url(url.as_str())
        .unwrap()
        .build()
        .unwrap();

    let err = client
        .torrents()
        .request_download(TorrentId(1), RequestDownloadOptions::new().redirect(true))
        .await
        .unwrap_err();

    match err {
        TorBoxError::UnexpectedResponse {
            status, message, ..
        } => {
            assert_eq!(status, reqwest::StatusCode::FOUND);
            assert!(message.contains("Location header"));
        }
        other => panic!("Expected TorBoxError::UnexpectedResponse, got: {other:?}"),
    }
    mock.assert_async().await;
}
