use torbox_api_rs::models::torrents::{DownloadState, Torrent};

#[test]
fn torrent_files_null_deserializes_as_empty() {
    let torrent: Torrent = serde_json::from_str(
        r#"{
            "id": 80782274,
            "download_state": "checking",
            "files": null
        }"#,
    )
    .expect("checking torrent with null files should deserialize");

    assert!(torrent.files.is_empty());
    assert_eq!(
        torrent.download_state,
        DownloadState::Other("checking".to_string())
    );
}

#[test]
fn torrent_files_missing_deserializes_as_empty() {
    let torrent: Torrent = serde_json::from_str(
        r#"{
            "id": 80782274,
            "download_state": "checking"
        }"#,
    )
    .expect("torrent with missing files should deserialize");

    assert!(torrent.files.is_empty());
}
