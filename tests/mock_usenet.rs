use mockito::Server;
use torbox_api_rs::TorBoxClient;
use torbox_api_rs::models::id::{FileId, UsenetId};
use torbox_api_rs::models::usenet::{
    CreateUsenetRequest, ListUsenetOptions, RequestUsenetDownloadOptions, UsenetAction,
    UsenetControlTarget, UsenetPostProcessing,
};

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
        .post_processing(UsenetPostProcessing::Repair);

    let res = client.usenet().create(req).await.unwrap();
    assert_eq!(res.usenet_id, Some(UsenetId(99)));
    mock.assert_async().await;
}

#[tokio::test]
async fn test_usenet_post_processing_values() {
    let mut server = Server::new_async().await;
    let url = format!("{}/v1/api/", server.url());

    let mock_default = server
        .mock("POST", "/v1/api/usenet/createusenetdownload")
        .match_body(mockito::Matcher::Regex(
            r#"name="post_processing"\r?\n\r?\n-1\r?\n"#.to_string(),
        ))
        .with_status(200)
        .with_header("content-type", "application/json")
        .with_body(r#"{"success":true,"detail":"Created","data":{"usenet_id":1}}"#)
        .create_async()
        .await;

    let mock_none = server
        .mock("POST", "/v1/api/usenet/createusenetdownload")
        .match_body(mockito::Matcher::Regex(
            r#"name="post_processing"\r?\n\r?\n0\r?\n"#.to_string(),
        ))
        .with_status(200)
        .with_header("content-type", "application/json")
        .with_body(r#"{"success":true,"detail":"Created","data":{"usenet_id":2}}"#)
        .create_async()
        .await;

    let mock_repair_unpack = server
        .mock("POST", "/v1/api/usenet/createusenetdownload")
        .match_body(mockito::Matcher::Regex(
            r#"name="post_processing"\r?\n\r?\n2\r?\n"#.to_string(),
        ))
        .with_status(200)
        .with_header("content-type", "application/json")
        .with_body(r#"{"success":true,"detail":"Created","data":{"usenet_id":3}}"#)
        .create_async()
        .await;

    let client = TorBoxClient::builder()
        .api_key("test_key")
        .base_url(url.as_str())
        .unwrap()
        .build()
        .unwrap();

    let res1 = client
        .usenet()
        .create(
            CreateUsenetRequest::link("https://example.com/1.nzb")
                .post_processing(UsenetPostProcessing::Default),
        )
        .await
        .unwrap();
    assert_eq!(res1.usenet_id, Some(UsenetId(1)));

    let res2 = client
        .usenet()
        .create(
            CreateUsenetRequest::link("https://example.com/2.nzb")
                .post_processing(UsenetPostProcessing::None),
        )
        .await
        .unwrap();
    assert_eq!(res2.usenet_id, Some(UsenetId(2)));

    let res3 = client
        .usenet()
        .create(
            CreateUsenetRequest::link("https://example.com/3.nzb")
                .post_processing(UsenetPostProcessing::RepairAndUnpack),
        )
        .await
        .unwrap();
    assert_eq!(res3.usenet_id, Some(UsenetId(3)));

    mock_default.assert_async().await;
    mock_none.assert_async().await;
    mock_repair_unpack.assert_async().await;
}

#[tokio::test]
async fn test_usenet_async_create() {
    let mut server = Server::new_async().await;
    let url = format!("{}/v1/api/", server.url());

    let mock = server
        .mock("POST", "/v1/api/usenet/asynccreateusenetdownload")
        .with_status(200)
        .with_header("content-type", "application/json")
        .with_body(r#"{"success":true,"detail":"Queued usenet download","data":null}"#)
        .create_async()
        .await;

    let client = TorBoxClient::builder()
        .api_key("test_key")
        .base_url(url.as_str())
        .unwrap()
        .build()
        .unwrap();

    let req = CreateUsenetRequest::link("https://example.com/item.nzb");
    let res = client.usenet().async_create(req).await;
    assert!(res.is_ok());
    mock.assert_async().await;
}

#[tokio::test]
async fn test_usenet_list_and_get() {
    let mut server = Server::new_async().await;
    let url = format!("{}/v1/api/", server.url());

    let mock_list = server
        .mock("GET", "/v1/api/usenet/mylist?bypass_cache=true&offset=0&limit=10")
        .with_status(200)
        .with_header("content-type", "application/json")
        .with_body(r#"{"success":true,"detail":"Usenet list","data":[{"id":99,"name":"test.nzb","size":12345,"download_state":"completed","active":true,"files":[]}]}"#)
        .create_async()
        .await;

    let mock_get = server
        .mock("GET", "/v1/api/usenet/mylist?id=99&bypass_cache=false")
        .with_status(200)
        .with_header("content-type", "application/json")
        .with_body(r#"{"success":true,"detail":"Usenet item","data":{"id":99,"name":"test.nzb","size":12345,"download_state":"completed","active":true,"files":[]}}"#)
        .create_async()
        .await;

    let client = TorBoxClient::builder()
        .api_key("test_key")
        .base_url(url.as_str())
        .unwrap()
        .build()
        .unwrap();

    let list = client
        .usenet()
        .list(
            ListUsenetOptions::new()
                .bypass_cache(true)
                .offset(0)
                .limit(10),
        )
        .await
        .unwrap();
    assert_eq!(list.len(), 1);
    assert_eq!(list[0].id, UsenetId(99));

    let item = client.usenet().get(UsenetId(99), false).await.unwrap();
    assert_eq!(item.id, UsenetId(99));
    assert_eq!(item.name, "test.nzb");

    mock_list.assert_async().await;
    mock_get.assert_async().await;
}

#[tokio::test]
async fn test_usenet_control_valid_actions() {
    let mut server = Server::new_async().await;
    let url = format!("{}/v1/api/", server.url());

    let mock_pause = server
        .mock("POST", "/v1/api/usenet/controlusenetdownload")
        .match_body(r#"{"usenet_id":99,"operation":"pause"}"#)
        .with_status(200)
        .with_header("content-type", "application/json")
        .with_body(r#"{"success":true,"detail":"Paused usenet download"}"#)
        .create_async()
        .await;

    let mock_resume = server
        .mock("POST", "/v1/api/usenet/controlusenetdownload")
        .match_body(r#"{"usenet_id":99,"operation":"resume"}"#)
        .with_status(200)
        .with_header("content-type", "application/json")
        .with_body(r#"{"success":true,"detail":"Resumed usenet download"}"#)
        .create_async()
        .await;

    let mock_delete_all = server
        .mock("POST", "/v1/api/usenet/controlusenetdownload")
        .match_body(r#"{"operation":"delete","all":true}"#)
        .with_status(200)
        .with_header("content-type", "application/json")
        .with_body(r#"{"success":true,"detail":"Deleted all usenet downloads"}"#)
        .create_async()
        .await;

    let client = TorBoxClient::builder()
        .api_key("test_key")
        .base_url(url.as_str())
        .unwrap()
        .build()
        .unwrap();

    client
        .usenet()
        .control(UsenetControlTarget::Id(UsenetId(99)), UsenetAction::Pause)
        .await
        .unwrap();

    client
        .usenet()
        .control(UsenetControlTarget::Id(UsenetId(99)), UsenetAction::Resume)
        .await
        .unwrap();

    client
        .usenet()
        .control(UsenetControlTarget::All, UsenetAction::Delete)
        .await
        .unwrap();

    mock_pause.assert_async().await;
    mock_resume.assert_async().await;
    mock_delete_all.assert_async().await;
}

#[tokio::test]
async fn test_usenet_request_download() {
    let mut server = Server::new_async().await;
    let url = format!("{}/v1/api/", server.url());

    let mock = server
        .mock(
            "GET",
            "/v1/api/usenet/requestdl?token=test_key&usenet_id=99&file_id=1",
        )
        .with_status(200)
        .with_header("content-type", "application/json")
        .with_body(
            r#"{"success":true,"detail":"Link ready","data":"https://dl.torbox.app/usenet/99"}"#,
        )
        .create_async()
        .await;

    let client = TorBoxClient::builder()
        .api_key("test_key")
        .base_url(url.as_str())
        .unwrap()
        .build()
        .unwrap();

    let opts = RequestUsenetDownloadOptions::new().file_id(FileId(1));
    let link = client
        .usenet()
        .request_download(UsenetId(99), opts)
        .await
        .unwrap();
    assert_eq!(link, "https://dl.torbox.app/usenet/99");
    mock.assert_async().await;
}

#[tokio::test]
async fn test_usenet_request_download_batch() {
    let mut server = Server::new_async().await;
    let url = format!("{}/v1/api/", server.url());

    let mock = server
        .mock("POST", "/v1/api/usenet/requestdl/batch?token=test_key&usenet_id=99")
        .match_body(mockito::Matcher::Json(serde_json::json!({"file_ids": [1, 2]})))
        .with_status(200)
        .with_header("content-type", "application/json")
        .with_body(r#"{"success":true,"detail":"Links ready","data":[{"file_id":1,"success":true,"url":"https://dl.torbox.app/usenet/1","error":null},{"file_id":2,"success":true,"url":"https://dl.torbox.app/usenet/2","error":null}]}"#)
        .create_async()
        .await;

    let client = TorBoxClient::builder()
        .api_key("test_key")
        .base_url(url.as_str())
        .unwrap()
        .build()
        .unwrap();

    let links = client
        .usenet()
        .request_download_batch(
            UsenetId(99),
            &[FileId(1), FileId(2)],
            torbox_api_rs::models::usenet::RequestDownloadBatchOptions::new(),
        )
        .await
        .unwrap();
    assert_eq!(links.len(), 2);
    assert_eq!(links[1].file_id, Some(FileId(2)));
    assert_eq!(
        links[1].url.as_deref(),
        Some("https://dl.torbox.app/usenet/2")
    );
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

    let mock_pw = server
        .mock("POST", "/v1/api/usenet/provider/account/resetpw")
        .with_status(200)
        .with_header("content-type", "application/json")
        .with_body(r#"{"success":true,"detail":"Password reset","data":{"host":"news.torbox.app","port":563,"ssl":true,"connections":50,"username":"user_usenet_123","password":"new_secret_password"}}"#)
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

    let pw = client.usenet().provider_reset_password().await.unwrap();
    assert_eq!(pw.password.as_deref(), Some("new_secret_password"));

    mock_conn.assert_async().await;
    mock_acct.assert_async().await;
    mock_pw.assert_async().await;
}
