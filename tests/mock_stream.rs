use mockito::Server;
use torbox_api_rs::TorBoxClient;
use torbox_api_rs::models::id::FileId;
use torbox_api_rs::models::stream::{CreateStreamOptions, GetStreamDataOptions, StreamType};

#[tokio::test]
async fn test_stream_create_and_get_data() {
    let mut server = Server::new_async().await;
    let url = format!("{}/v1/api/", server.url());

    let mock_create = server
        .mock("GET", "/v1/api/stream/createstream?id=42&file_id=1&type=torrent")
        .with_status(200)
        .with_header("content-type", "application/json")
        .with_body(r#"{"success":true,"detail":"Stream created","data":{"hls_url":"https://stream.torbox.app/hls/master.m3u8","presigned_token":"presigned_tok_999"}}"#)
        .create_async()
        .await;

    let mock_data = server
        .mock("GET", "/v1/api/stream/getstreamdata?token=test_key&presigned_token=presigned_tok_999&chosen_subtitle_index=0&chosen_audio_index=1")
        .with_status(200)
        .with_header("content-type", "application/json")
        .with_body(r#"{"success":true,"detail":"Stream data","data":{"stream_url":"https://stream.torbox.app/hls/master.m3u8","mime_type":"application/x-mpegURL","duration":7200.0}}"#)
        .create_async()
        .await;

    let client = TorBoxClient::builder()
        .api_key("test_key")
        .base_url(url.as_str())
        .unwrap()
        .build()
        .unwrap();

    let opts = CreateStreamOptions::new()
        .file_id(FileId(1))
        .stream_type(StreamType::Torrent);
    let res = client.stream().create_stream(42, opts).await.unwrap();
    assert_eq!(res.presigned_token.as_deref(), Some("presigned_tok_999"));
    assert_eq!(
        res.hls_url.as_deref(),
        Some("https://stream.torbox.app/hls/master.m3u8")
    );

    let data_opts = GetStreamDataOptions::new().subtitle_index(0).audio_index(1);
    let info = client
        .stream()
        .get_stream_data("presigned_tok_999", data_opts)
        .await
        .unwrap();
    assert_eq!(info.duration, Some(7200.0));
    assert_eq!(info.mime_type.as_deref(), Some("application/x-mpegURL"));

    mock_create.assert_async().await;
    mock_data.assert_async().await;
}
