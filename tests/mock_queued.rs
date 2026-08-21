use mockito::Server;
use torbox_api_rs::TorBoxClient;
use torbox_api_rs::models::id::QueuedId;
use torbox_api_rs::models::queued::{
    ListQueuedOptions, QueuedAction, QueuedControlTarget, QueuedItemType,
};

#[tokio::test]
async fn test_queued_list_and_control() {
    let mut server = Server::new_async().await;
    let url = format!("{}/v1/api/", server.url());

    let mock_list = server
        .mock("GET", "/v1/api/queued/getqueued?type=torrent&bypass_cache=true")
        .with_status(200)
        .with_header("content-type", "application/json")
        .with_body(r#"{"success":true,"detail":"Queued items","data":[{"id":55,"name":"Queued ISO","type":"torrent"}]}"#)
        .create_async()
        .await;

    let mock_webdl = server
        .mock("GET", "/v1/api/queued/getqueued?type=webdl")
        .with_status(200)
        .with_header("content-type", "application/json")
        .with_body(r#"{"success":true,"detail":"Queued web downloads","data":[{"id":56,"name":"Queued WebDL","type":"webdl"}]}"#)
        .create_async()
        .await;

    let mock_control = server
        .mock("POST", "/v1/api/queued/controlqueued")
        .match_body(r#"{"queued_id":55,"operation":"start"}"#)
        .with_status(200)
        .with_header("content-type", "application/json")
        .with_body(r#"{"success":true,"detail":"Started"}"#)
        .create_async()
        .await;

    let client = TorBoxClient::builder()
        .api_key("test_key")
        .base_url(url.as_str())
        .unwrap()
        .build()
        .unwrap();

    let list = client
        .queued()
        .list(
            ListQueuedOptions::new()
                .item_type(QueuedItemType::Torrent)
                .bypass_cache(true),
        )
        .await
        .unwrap();
    assert_eq!(list.len(), 1);
    assert_eq!(list[0].id, QueuedId(55));
    assert_eq!(list[0].name, "Queued ISO");

    let webdls = client
        .queued()
        .list(ListQueuedOptions::new().item_type(QueuedItemType::WebDownload))
        .await
        .unwrap();
    assert_eq!(webdls.len(), 1);
    assert_eq!(webdls[0].id, QueuedId(56));
    assert_eq!(QueuedItemType::WebDownload.as_str(), "webdl");

    client
        .queued()
        .control(QueuedControlTarget::Id(QueuedId(55)), QueuedAction::Start)
        .await
        .unwrap();

    mock_list.assert_async().await;
    mock_webdl.assert_async().await;
    mock_control.assert_async().await;
}
