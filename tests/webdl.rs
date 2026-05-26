use mockito::Server;
use torbox_api_rs::client::TorBoxClient;
use torbox_api_rs::api::webdl::{CreateWebDlRequest, WebDlControlTarget, WebDlAction};

async fn setup_client(server: &Server) -> TorBoxClient {
    let base_url = format!("{}/", server.url());
    TorBoxClient::builder()
        .api_key("fake_key")
        .base_url(url::Url::parse(&base_url).unwrap())
        .build()
        .unwrap()
}

#[tokio::test]
async fn test_list_webdl() {
    let mut server = Server::new_async().await;
    
    let mock = server.mock("GET", "/webdl/mylist")
        .with_status(200)
        .with_header("content-type", "application/json")
        .with_body(r#"{
            "success": true,
            "error": null,
            "detail": "Retrieved web downloads",
            "data": [
                {
                    "id": 123,
                    "hash": "abcdef123456",
                    "name": "Ubuntu Linux ISO",
                    "size": 1024000,
                    "download_state": "downloading",
                    "download_speed": 5000,
                    "progress": 0.5,
                    "created_at": "2024-01-01T00:00:00Z",
                    "updated_at": "2024-01-01T00:00:00Z"
                }
            ]
        }"#)
        .create_async().await;

    let client = setup_client(&server).await;
    let downloads = client.webdl().list(None).await.unwrap();

    mock.assert_async().await;
    assert_eq!(downloads.len(), 1);
    assert_eq!(downloads[0].id, 123);
    assert_eq!(downloads[0].name, "Ubuntu Linux ISO");
}

#[tokio::test]
async fn test_create_webdl() {
    let mut server = Server::new_async().await;
    
    let mock = server.mock("POST", "/webdl/createwebdownload")
        .with_status(200)
        .with_header("content-type", "application/json")
        .with_body(r#"{
            "success": true,
            "error": null,
            "detail": "Web download added",
            "data": {
                "id": 456,
                "hash": "deadbeef",
                "name": "Unknown",
                "size": 0,
                "download_state": "waiting",
                "download_speed": 0,
                "progress": 0.0,
                "created_at": null,
                "updated_at": null
            }
        }"#)
        .create_async().await;

    let client = setup_client(&server).await;
    
    let req = CreateWebDlRequest::builder()
        .link("https://example.com/file.zip".to_string())
        .build();

    let download = client.webdl().create(req).await.unwrap();

    mock.assert_async().await;
    assert_eq!(download.webdownload_id, 456);
}

#[tokio::test]
async fn test_control_webdl() {
    let mut server = Server::new_async().await;
    
    let mock = server.mock("POST", "/webdl/controlwebdownload")
        .with_status(200)
        .with_header("content-type", "application/json")
        .with_body(r#"{"success":true,"error":null,"detail":"Web download paused","data":null}"#)
        .create_async().await;

    let client = setup_client(&server).await;
    
    client.webdl().control(WebDlControlTarget::Id(789), WebDlAction::Pause).await.unwrap();

    mock.assert_async().await;
}
