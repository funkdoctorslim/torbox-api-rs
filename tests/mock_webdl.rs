use mockito::Server;
use torbox_api_rs::TorBoxClient;
use torbox_api_rs::models::id::{FileId, WebDownloadId};
use torbox_api_rs::models::webdl::{
    CreateWebDownloadRequest, ListWebDownloadsOptions, RequestWebDownloadOptions,
    WebDownloadAction, WebDownloadControlTarget,
};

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
async fn test_webdl_async_create() {
    let mut server = Server::new_async().await;
    let url = format!("{}/v1/api/", server.url());

    let mock = server
        .mock("POST", "/v1/api/webdl/asynccreatewebdownload")
        .match_header("content-type", "application/x-www-form-urlencoded")
        .with_status(200)
        .with_header("content-type", "application/json")
        .with_body(r#"{"success":true,"detail":"Web download queued.","data":null}"#)
        .create_async()
        .await;

    let client = TorBoxClient::builder()
        .api_key("test_key")
        .base_url(url.as_str())
        .unwrap()
        .build()
        .unwrap();

    let req = CreateWebDownloadRequest::new("https://example.com/file.zip");
    let res = client.webdl().async_create(req).await;
    assert!(res.is_ok());
    mock.assert_async().await;
}

#[tokio::test]
async fn test_webdl_list_and_get() {
    let mut server = Server::new_async().await;
    let url = format!("{}/v1/api/", server.url());

    let mock_list = server
        .mock("GET", "/v1/api/webdl/mylist?bypass_cache=true&offset=0&limit=25")
        .with_status(200)
        .with_header("content-type", "application/json")
        .with_body(r#"{"success":true,"detail":"List web downloads","data":[{"id":88,"name":"file.zip","size":5000,"download_state":"completed","active":true,"files":[]}]}"#)
        .create_async()
        .await;

    let mock_get = server
        .mock("GET", "/v1/api/webdl/mylist?id=88&bypass_cache=false")
        .with_status(200)
        .with_header("content-type", "application/json")
        .with_body(r#"{"success":true,"detail":"Found web download","data":{"id":88,"name":"file.zip","size":5000,"download_state":"completed","active":true,"files":[]}}"#)
        .create_async()
        .await;

    let client = TorBoxClient::builder()
        .api_key("test_key")
        .base_url(url.as_str())
        .unwrap()
        .build()
        .unwrap();

    let list = client
        .webdl()
        .list(
            ListWebDownloadsOptions::new()
                .bypass_cache(true)
                .offset(0)
                .limit(25),
        )
        .await
        .unwrap();
    assert_eq!(list.len(), 1);
    assert_eq!(list[0].id, WebDownloadId(88));

    let item = client.webdl().get(WebDownloadId(88), false).await.unwrap();
    assert_eq!(item.id, WebDownloadId(88));
    assert_eq!(item.name, "file.zip");

    mock_list.assert_async().await;
    mock_get.assert_async().await;
}

#[tokio::test]
async fn test_webdl_control() {
    let mut server = Server::new_async().await;
    let url = format!("{}/v1/api/", server.url());

    let mock = server
        .mock("POST", "/v1/api/webdl/controlwebdownload")
        .match_body(r#"{"webdl_id":88,"operation":"delete"}"#)
        .with_status(200)
        .with_header("content-type", "application/json")
        .with_body(r#"{"success":true,"detail":"Deleted download"}"#)
        .create_async()
        .await;

    let client = TorBoxClient::builder()
        .api_key("test_key")
        .base_url(url.as_str())
        .unwrap()
        .build()
        .unwrap();

    client
        .webdl()
        .control(
            WebDownloadControlTarget::Id(WebDownloadId(88)),
            WebDownloadAction::Delete,
        )
        .await
        .unwrap();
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
async fn test_webdl_request_download_batch() {
    let mut server = Server::new_async().await;
    let url = format!("{}/v1/api/", server.url());

    let mock_dl = server
        .mock("POST", "/v1/api/webdl/requestdl/batch?token=test_key&web_id=88")
        .match_body(mockito::Matcher::Json(serde_json::json!({"file_ids": [1, 2]})))
        .with_status(200)
        .with_header("content-type", "application/json")
        .with_body(r#"{"success":true,"detail":"Links ready","data":[{"file_id":1,"success":true,"url":"https://dl.torbox.app/web/1","error":null},{"file_id":2,"success":false,"url":null,"error":"not cached"}]}"#)
        .create_async()
        .await;

    let client = TorBoxClient::builder()
        .api_key("test_key")
        .base_url(url.as_str())
        .unwrap()
        .build()
        .unwrap();

    let links = client
        .webdl()
        .request_download_batch(
            WebDownloadId(88),
            &[FileId(1), FileId(2)],
            torbox_api_rs::models::webdl::RequestDownloadBatchOptions::new(),
        )
        .await
        .unwrap();
    assert_eq!(links.len(), 2);
    assert_eq!(links[0].url.as_deref(), Some("https://dl.torbox.app/web/1"));
    assert!(!links[1].success);
    assert_eq!(
        links[1].error.as_ref().and_then(|v| v.as_str()),
        Some("not cached")
    );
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
            r#"{"success":true,"detail":"Hosters list","data":[{"id":1,"name":"Rapidgator","domains":["rapidgator.net"],"status":true,"type":"hoster"}]}"#,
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
    assert_eq!(hosters.len(), 1);
    assert_eq!(hosters[0].name.as_deref(), Some("Rapidgator"));
    assert_eq!(hosters[0].status, Some(true));
    mock.assert_async().await;
}
