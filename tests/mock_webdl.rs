use mockito::Server;
use torbox_api_rs::TorBoxClient;
use torbox_api_rs::models::id::{FileId, WebDownloadId};
use torbox_api_rs::models::webdl::{CreateWebDownloadRequest, RequestWebDownloadOptions};

#[tokio::test]
async fn test_webdl_create_form_urlencoded() {
    let mut server = Server::new_async().await;
    let url = format!("{}/v1/api/", server.url());

    let mock = server
        .mock("POST", "/v1/api/webdl/createwebdownload")
        .match_header("content-type", "application/x-www-form-urlencoded")
        .match_body(mockito::Matcher::Regex(
            "link=https%3A%2F%2Fexample.com%2Ffile.zip".to_string(),
        ))
        .with_status(200)
        .with_header("content-type", "application/json")
        .with_body(
            r#"{"success":true,"detail":"Created","data":{"webdownload_id":88,"hash":"webdl_hash_88","name":"file.zip"}}"#,
        )
        .create_async()
        .await;

    let client = TorBoxClient::builder()
        .api_key("test_key")
        .base_url(url.as_str())
        .unwrap()
        .build()
        .unwrap();

    let req = CreateWebDownloadRequest::new("https://example.com/file.zip").name("file.zip");

    let res = client.webdl().create(req).await.unwrap();
    assert_eq!(res.webdownload_id, Some(WebDownloadId(88)));
    mock.assert_async().await;
}

#[tokio::test]
async fn test_webdl_request_download() {
    let mut server = Server::new_async().await;
    let url = format!("{}/v1/api/", server.url());

    let mock_dl = server
        .mock(
            "GET",
            "/v1/api/webdl/requestdl?token=test_key&web_id=88&file_id=1&zip_link=true",
        )
        .with_status(200)
        .with_header("content-type", "application/json")
        .with_body(
            r#"{"success":true,"detail":"Download link","data":"https://dl.torbox.app/web/88"}"#,
        )
        .create_async()
        .await;

    let client = TorBoxClient::builder()
        .api_key("test_key")
        .base_url(url.as_str())
        .unwrap()
        .build()
        .unwrap();

    let opts = RequestWebDownloadOptions::new()
        .file_id(FileId(1))
        .zip_link(true);
    let link = client
        .webdl()
        .request_download(WebDownloadId(88), opts)
        .await
        .unwrap();
    assert_eq!(link, "https://dl.torbox.app/web/88");
    mock_dl.assert_async().await;
}

#[tokio::test]
async fn test_webdl_hosters() {
    let mut server = Server::new_async().await;
    let url = format!("{}/v1/api/", server.url());

    let mock = server
        .mock("GET", "/v1/api/webdl/hosters")
        .with_status(200)
        .with_header("content-type", "application/json")
        .with_body(
            r#"{"success":true,"detail":"Hosters list","data":[{"name":"Rapidgator","status":"online"}]}"#,
        )
        .create_async()
        .await;

    let client = TorBoxClient::builder()
        .api_key("test_key")
        .base_url(url.as_str())
        .unwrap()
        .build()
        .unwrap();

    let hosters = client.webdl().hosters().await.unwrap();
    assert!(!hosters.as_array().unwrap().is_empty());
    mock.assert_async().await;
}
