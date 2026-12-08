use mockito::{Matcher, Server};
use torbox_api_rs::TorBoxClient;
use torbox_api_rs::models::assistant::{AssistantEvent, ChatRequest};
use torbox_api_rs::models::downloads::{
    DownloadType, ListDownloadsOptions, SearchDownloadsOptions,
};
use torbox_api_rs::models::filters::{DownloadFilters, NumberFilter, ProgressFilter, TagMatch};
use torbox_api_rs::models::tags::EditTagRequest;

fn client(server: &Server, key: &str) -> TorBoxClient {
    TorBoxClient::builder()
        .api_key(key)
        .base_url(format!("{}/v1/api/", server.url()).as_str())
        .unwrap()
        .build()
        .unwrap()
}

#[tokio::test]
async fn test_downloads_list_filters_and_types() {
    let mut server = Server::new_async().await;
    let mock = server
        .mock("GET", "/v1/api/downloads/mylist")
        .match_query(Matcher::Any)
        .with_status(200)
        .with_header("content-type", "application/json")
        .with_body(
            r#"{"success":true,"detail":"ok","data":[
                {"download_type":"torrent","id":5,"name":"Qwen3-8B","size":42,"progress":1.0,"cached":true,"tags":["models"]},
                {"download_type":"webdl","id":9,"name":"DeepSeek","size":7,"progress":0.0,"cached":false,"tags":[]},
                {"download_type":"usenet","id":3,"name":"Dataset","size":1,"progress":0.5,"cached":true,"tags":["data"]}
            ]}"#,
        )
        .create_async()
        .await;

    let items = client(&server, "test_key")
        .downloads()
        .list(
            ListDownloadsOptions::new()
                .limit(10)
                .download_type(DownloadType::Torrent)
                .download_type(DownloadType::Webdl)
                .filters(
                    DownloadFilters::new()
                        .cached(true)
                        .tag("models")
                        .tag_match(TagMatch::All)
                        .progress(ProgressFilter::gte(0.5))
                        .size(NumberFilter::gt(1024)),
                ),
        )
        .await
        .unwrap();

    assert_eq!(items.len(), 3);
    assert_eq!(items[0].resource_ref(), "t:5");
    assert_eq!(items[1].resource_ref(), "w:9");
    assert_eq!(items[2].resource_ref(), "u:3");
    assert_eq!(items[0].download_type, DownloadType::Torrent);
    assert_eq!(items[0].tags, vec!["models"]);
    mock.assert_async().await;
}

#[tokio::test]
async fn test_downloads_search() {
    let mut server = Server::new_async().await;
    let mock = server
        .mock("GET", "/v1/api/downloads/search")
        .match_query(Matcher::Any)
        .with_status(200)
        .with_header("content-type", "application/json")
        .with_body(
            r#"{"success":true,"detail":"ok","data":[{"download_type":"webdl","id":9,"name":"DeepSeek-V4","size":7,"cached":true,"tags":["models"]}]}"#,
        )
        .create_async()
        .await;

    let items = client(&server, "test_key")
        .downloads()
        .search(
            SearchDownloadsOptions::new("deepseek")
                .cached(true)
                .tag("models")
                .download_type(DownloadType::Webdl)
                .files(true),
        )
        .await
        .unwrap();

    assert_eq!(items.len(), 1);
    assert_eq!(items[0].name, "DeepSeek-V4");
    mock.assert_async().await;
}

#[tokio::test]
async fn test_tags_list_edit_delete() {
    let mut server = Server::new_async().await;
    let url = format!("{}/v1/api/", server.url());

    let list = server
        .mock("GET", "/v1/api/tags/mytags")
        .with_status(200)
        .with_header("content-type", "application/json")
        .with_body(
            r#"{"success":true,"detail":"ok","data":{"models":{"id":1,"display_name":"models","torrent_ids":[5],"usenet_ids":[],"web_ids":[9],"num_downloads":2,"total_size":42}}}"#,
        )
        .create_async()
        .await;

    let edit = server
        .mock("PUT", "/v1/api/tags/edittag")
        .match_body(Matcher::JsonString(r#"{"id":1,"new_name":"ai"}"#.into()))
        .with_status(200)
        .with_header("content-type", "application/json")
        .with_body(
            r#"{"success":true,"detail":"Tag renamed successfully.","data":{"id":1,"name":"ai","display_name":"ai"}}"#,
        )
        .create_async()
        .await;

    let delete = server
        .mock("POST", "/v1/api/tags/controltag")
        .match_body(Matcher::JsonString(
            r#"{"id":1,"operation":"delete"}"#.into(),
        ))
        .with_status(200)
        .with_header("content-type", "application/json")
        .with_body(r#"{"success":true,"detail":"Tag deleted successfully.","data":null}"#)
        .create_async()
        .await;

    let client = TorBoxClient::builder()
        .api_key("test_key")
        .base_url(url.as_str())
        .unwrap()
        .build()
        .unwrap();

    let tags = client.tags().list().await.unwrap();
    let tag = tags.get("models").unwrap();
    assert_eq!(tag.id.get(), 1);
    assert_eq!(tag.num_downloads, 2.0);
    assert_eq!(tag.torrent_ids, vec![5]);
    assert_eq!(tag.web_ids, vec![9]);

    let renamed = client
        .tags()
        .edit(EditTagRequest::new(1, "ai"))
        .await
        .unwrap();
    assert_eq!(renamed.name.as_deref(), Some("ai"));

    client.tags().delete(1).await.unwrap();

    list.assert_async().await;
    edit.assert_async().await;
    delete.assert_async().await;
}

#[tokio::test]
async fn test_assistant_usage_and_conversations() {
    let mut server = Server::new_async().await;
    let url = format!("{}/v1/api/", server.url());

    let usage = server
        .mock("GET", "/v1/api/assistant/usage")
        .with_status(200)
        .with_header("content-type", "application/json")
        .with_body(
            r#"{"success":true,"detail":"ok","data":{"used":0.0123,"resets_at":"2026-01-01T00:00:00Z"}}"#,
        )
        .create_async()
        .await;

    let conversations = server
        .mock("GET", "/v1/api/assistant/conversations")
        .with_status(200)
        .with_header("content-type", "application/json")
        .with_body(
            r#"{"success":true,"detail":"ok","data":[{"id":"abc","title":"Downloads","created_at":1,"updated_at":2,"messages":4,"support":null}]}"#,
        )
        .create_async()
        .await;

    let conversation = server
        .mock("GET", "/v1/api/assistant/conversations/abc?since=5")
        .with_status(200)
        .with_header("content-type", "application/json")
        .with_body(r#"{"success":true,"detail":"No changes.","data":null}"#)
        .create_async()
        .await;

    let client = TorBoxClient::builder()
        .api_key("test_key")
        .base_url(url.as_str())
        .unwrap()
        .build()
        .unwrap();

    let assistant_usage = client.assistant().usage().await.unwrap();
    assert_eq!(assistant_usage.used, 0.0123);

    let list = client.assistant().conversations().await.unwrap();
    assert_eq!(list.len(), 1);
    assert_eq!(list[0].id, "abc");

    let unchanged = client
        .assistant()
        .conversation("abc", Some(5))
        .await
        .unwrap();
    assert!(unchanged.is_none());

    usage.assert_async().await;
    conversations.assert_async().await;
    conversation.assert_async().await;
}

#[tokio::test]
async fn test_assistant_chat_stream() {
    let mut server = Server::new_async().await;
    let url = format!("{}/v1/api/", server.url());

    let mock = server
        .mock("POST", "/v1/api/assistant/chat")
        .match_header("accept", "text/event-stream")
        .match_body(Matcher::JsonString(
            r#"{"message":"hello","session_id":"s1"}"#.into(),
        ))
        .with_status(200)
        .with_header("content-type", "text/event-stream")
        .with_header("x-session-id", "s1")
        .with_body(concat!(
            "event: tool\ndata: {\"name\":\"get_torrent_list\"}\n\n",
            "event: text\ndata: {\"text\":\"You have 2 \"}\n\n",
            "event: text\ndata: {\"text\":\"torrents.\"}\n\n",
            "event: usage\ndata: {\"used\":0.5,\"resets_at\":\"2026-01-01T00:00:00Z\"}\n\n",
            "event: done\ndata: {}\n\n"
        ))
        .create_async()
        .await;

    let client = TorBoxClient::builder()
        .api_key("test_key")
        .base_url(url.as_str())
        .unwrap()
        .build()
        .unwrap();

    let mut stream = client
        .assistant()
        .chat(ChatRequest::new("hello").session_id("s1"))
        .await
        .unwrap();
    assert_eq!(stream.session_id(), Some("s1"));

    let mut events = Vec::new();
    while let Some(event) = stream.next_event().await.unwrap() {
        events.push(event);
    }

    assert_eq!(
        events,
        vec![
            AssistantEvent::Tool {
                name: "get_torrent_list".into(),
                extra: Default::default()
            },
            AssistantEvent::Text {
                text: "You have 2 ".into()
            },
            AssistantEvent::Text {
                text: "torrents.".into()
            },
            AssistantEvent::Usage {
                used: 0.5,
                resets_at: Some("2026-01-01T00:00:00Z".into()),
                extra: Default::default()
            },
            AssistantEvent::Done,
        ]
    );
    mock.assert_async().await;
}
