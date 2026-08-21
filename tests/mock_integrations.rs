use mockito::Server;
use torbox_api_rs::TorBoxClient;
use torbox_api_rs::models::id::JobId;
use torbox_api_rs::models::integrations::{
    DiscordLinkedRolesRequest, ExportTo1FichierRequest, ExportToDropboxRequest,
    ExportToGoogleDriveRequest, ExportToOneDriveRequest,
};

#[tokio::test]
async fn test_integrations_provider_token_keys() {
    let mut server = Server::new_async().await;
    let url = format!("{}/v1/api/", server.url());

    // 1fichier expects onefichier_token
    let mock_1f = server
        .mock("POST", "/v1/api/integration/1fichier")
        .match_body(r#"{"id":42,"onefichier_token":"token_1f"}"#)
        .with_status(200)
        .with_header("content-type", "application/json")
        .with_body(r#"{"success":true,"detail":"Export queued","data":{"job_id":1001}}"#)
        .create_async()
        .await;

    // Dropbox expects dropbox_token
    let mock_db = server
        .mock("POST", "/v1/api/integration/dropbox")
        .match_body(r#"{"id":42,"dropbox_token":"db_secret"}"#)
        .with_status(200)
        .with_header("content-type", "application/json")
        .with_body(r#"{"success":true,"detail":"Export queued","data":{"job_id":1002}}"#)
        .create_async()
        .await;

    // Google Drive expects google_token
    let mock_gd = server
        .mock("POST", "/v1/api/integration/googledrive")
        .match_body(r#"{"id":42,"google_token":"gd_secret"}"#)
        .with_status(200)
        .with_header("content-type", "application/json")
        .with_body(r#"{"success":true,"detail":"Export queued","data":{"job_id":1003}}"#)
        .create_async()
        .await;

    // OneDrive expects onedrive_token
    let mock_od = server
        .mock("POST", "/v1/api/integration/onedrive")
        .match_body(r#"{"id":42,"onedrive_token":"od_secret"}"#)
        .with_status(200)
        .with_header("content-type", "application/json")
        .with_body(r#"{"success":true,"detail":"Export queued","data":{"job_id":1004}}"#)
        .create_async()
        .await;

    let client = TorBoxClient::builder()
        .api_key("test_key")
        .base_url(url.as_str())
        .unwrap()
        .build()
        .unwrap();

    let req_1f = ExportTo1FichierRequest {
        id: 42,
        file_id: None,
        zip: None,
        item_type: None,
        onefichier_token: Some("token_1f".to_string()),
    };
    client.integrations().export_1fichier(req_1f).await.unwrap();

    let req_db = ExportToDropboxRequest {
        id: 42,
        dropbox_token: "db_secret".to_string(),
        file_id: None,
        zip: None,
        item_type: None,
    };
    client.integrations().export_dropbox(req_db).await.unwrap();

    let req_gd = ExportToGoogleDriveRequest {
        id: 42,
        google_token: "gd_secret".to_string(),
        file_id: None,
        zip: None,
        item_type: None,
    };
    client
        .integrations()
        .export_google_drive(req_gd)
        .await
        .unwrap();

    let req_od = ExportToOneDriveRequest {
        id: 42,
        onedrive_token: "od_secret".to_string(),
        file_id: None,
        zip: None,
        item_type: None,
    };
    client.integrations().export_onedrive(req_od).await.unwrap();

    mock_1f.assert_async().await;
    mock_db.assert_async().await;
    mock_gd.assert_async().await;
    mock_od.assert_async().await;
}

#[tokio::test]
async fn test_integrations_jobs_and_oauth() {
    let mut server = Server::new_async().await;
    let url = format!("{}/v1/api/", server.url());

    let mock_job = server
        .mock("GET", "/v1/api/integration/job/1001")
        .with_status(200)
        .with_header("content-type", "application/json")
        .with_body(r#"{"success":true,"detail":"Job details","data":{"id":1001,"status":"completed","progress":1.0}}"#)
        .create_async()
        .await;

    let mock_cancel = server
        .mock("DELETE", "/v1/api/integration/job/1001")
        .with_status(200)
        .with_header("content-type", "application/json")
        .with_body(r#"{"success":true,"detail":"Job cancelled"}"#)
        .create_async()
        .await;

    let mock_discord = server
        .mock("POST", "/v1/api/integration/oauth/discord/linked_roles")
        .match_body(r#"{"discord_token":"discord_tok_xyz"}"#)
        .with_status(200)
        .with_header("content-type", "application/json")
        .with_body(r#"{"success":true,"detail":"Roles synchronized"}"#)
        .create_async()
        .await;

    let client = TorBoxClient::builder()
        .api_key("test_key")
        .base_url(url.as_str())
        .unwrap()
        .build()
        .unwrap();

    let job = client.integrations().get_job(JobId(1001)).await.unwrap();
    assert_eq!(job.id, JobId(1001));
    assert_eq!(job.status.as_deref(), Some("completed"));

    client.integrations().cancel_job(JobId(1001)).await.unwrap();

    client
        .integrations()
        .discord_linked_roles(DiscordLinkedRolesRequest {
            discord_token: "discord_tok_xyz".to_string(),
        })
        .await
        .unwrap();

    mock_job.assert_async().await;
    mock_cancel.assert_async().await;
    mock_discord.assert_async().await;
}
