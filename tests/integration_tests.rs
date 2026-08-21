use std::env;
use torbox_api_rs::TorBoxClient;
use torbox_api_rs::models::id::{
    FileId, JobId, QueuedId, RssFeedId, TorrentId, UsenetId, WebDownloadId,
};
use torbox_api_rs::models::torrents::ListTorrentsOptions;
use torbox_api_rs::models::usenet::ListUsenetOptions;
use torbox_api_rs::models::user::{UserSettings, UserStatsOptions};
use torbox_api_rs::models::webdl::ListWebDownloadsOptions;

fn get_live_client() -> Option<TorBoxClient> {
    let api_key = env::var("TORBOX_API_KEY").ok()?;
    if api_key.trim().is_empty() || api_key.contains("YOUR_") {
        return None;
    }
    TorBoxClient::new(api_key).ok()
}

#[test]
fn test_strongly_typed_ids() {
    let t_id = TorrentId::from(100);
    assert_eq!(t_id.get(), 100);
    assert_eq!(t_id.to_string(), "100");
    let raw_u64: u64 = t_id.into();
    assert_eq!(raw_u64, 100);

    let w_id = WebDownloadId::new(200);
    assert_eq!(w_id.get(), 200);

    let u_id = UsenetId::new(300);
    assert_eq!(u_id.get(), 300);

    let q_id = QueuedId::new(400);
    assert_eq!(q_id.get(), 400);

    let r_id = RssFeedId::new(500);
    assert_eq!(r_id.get(), 500);

    let f_id = FileId::new(600);
    assert_eq!(f_id.get(), 600);

    let j_id = JobId::new(700);
    assert_eq!(j_id.get(), 700);
}

#[test]
fn test_models_json_roundtrip() {
    let settings = UserSettings {
        auto_delete: Some(true),
        rss_notification: Some(false),
        discord_notifications: Some(true),
        ..Default::default()
    };
    let json_str = serde_json::to_string(&settings).expect("serialize settings");
    let deserialized: UserSettings = serde_json::from_str(&json_str).expect("deserialize settings");
    assert_eq!(deserialized.auto_delete, Some(true));
    assert_eq!(deserialized.rss_notification, Some(false));
}

#[tokio::test]
async fn test_live_general_and_user_endpoints() {
    let Some(client) = get_live_client() else {
        eprintln!("Skipping live integration test (TORBOX_API_KEY not set)");
        return;
    };

    let stats = client
        .general()
        .stats()
        .await
        .expect("Failed to fetch general stats");
    println!("Live Stats: active_torrents={:?}", stats.active_torrents);

    let user_data = client
        .user()
        .me(true)
        .await
        .expect("Failed to fetch user data");
    println!(
        "Live User: email={:?}, plan={:?}",
        user_data.email, user_data.plan
    );

    let user_stats = client
        .user()
        .stats(UserStatsOptions::new().general(true))
        .await
        .expect("Failed to fetch user stats");
    println!(
        "Live User Stats: total_downloaded={:?}",
        user_stats.total_bytes_downloaded
    );

    let torrents = client
        .torrents()
        .list(ListTorrentsOptions::new())
        .await
        .expect("Failed to list torrents");
    println!("Live Torrents: count={}", torrents.len());

    let webdls = client
        .webdl()
        .list(ListWebDownloadsOptions::new())
        .await
        .expect("Failed to list web downloads");
    println!("Live WebDLs: count={}", webdls.len());

    let usenets = client
        .usenet()
        .list(ListUsenetOptions::new())
        .await
        .expect("Failed to list usenet downloads");
    println!("Live Usenet: count={}", usenets.len());
}
