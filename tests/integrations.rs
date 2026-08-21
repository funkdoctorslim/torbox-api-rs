use mockito::Server;
use torbox_api_rs::client::TorBoxClient;
use torbox_api_rs::models::integrations::*;

async fn setup_client(server: &Server) -> TorBoxClient {
    let base_url = format!("{}/", server.url());
    TorBoxClient::builder()
        .api_key("fake_key")
        .base_url(url::Url::parse(&base_url).unwrap())
        .build()
        .unwrap()
}

#[tokio::test]
async fn test_get_specific_job() {
    let mut server = Server::new_async().await;

    let mock = server.mock("GET", "/integration/job/123")
        .with_status(200)
        .with_header("content-type", "application/json")
        .with_body(r#"{
            "success": true,
            "error": null,
            "detail": "Job retrieved",
            "data": {
                "id": 123,
                "status": "completed",
                "progress": 1.0
            }
        }"#)
        .create_async().await;

    let client = setup_client(&server).await;
    let job = client.integrations().get_specific_job(123).await.unwrap();

    mock.assert_async().await;
    assert_eq!(job.id, 123);
    assert_eq!(job.status, Some("completed".to_string()));
}

#[tokio::test]
async fn test_cloud_export_googledrive() {
    let mut server = Server::new_async().await;

    let mock = server.mock("POST", "/integration/googledrive")
        .with_status(200)
        .with_header("content-type", "application/json")
        .with_body(r#"{
            "success": true,
            "error": null,
            "detail": "Export started",
            "data": {
                "job_id": 999,
                "status": "queued"
            }
        }"#)
        .create_async().await;

    let client = setup_client(&server).await;
    let req = CloudExportRequest {
        id: 456,
        ..Default::default()
    };
    let res = client.integrations().export_to_googledrive(req).await.unwrap();

    mock.assert_async().await;
    assert_eq!(res.job_id, Some(999));
    assert_eq!(res.status, Some("queued".to_string()));
}
