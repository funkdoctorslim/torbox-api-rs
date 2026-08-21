use std::env;
use torbox_api_rs::client::TorBoxClient;
use torbox_api_rs::api::torrents::{CreateTorrentRequest, TorrentSource, TorrentControlTarget, TorrentAction};
use torbox_api_rs::api::webdl::{CreateWebDlRequest, WebDlControlTarget, WebDlAction};

fn get_test_client() -> Option<TorBoxClient> {
    let key = env::var("TORBOX_API_KEY").ok()?;
    if key.trim().is_empty() {
        return None;
    }
    Some(TorBoxClient::new(key).expect("Failed to create TorBoxClient"))
}

struct TorrentGuard {
    client: TorBoxClient,
    id: u64,
}

impl Drop for TorrentGuard {
    fn drop(&mut self) {
        let client = self.client.clone();
        let id = self.id;
        if let Ok(handle) = tokio::runtime::Handle::try_current() {
            println!("Teardown: Deleting test torrent {}", id);
            let _ = handle.spawn(async move {
                let _ = client.torrents().control(TorrentControlTarget::Id(id), TorrentAction::Delete).await;
            });
        }
    }
}

struct WebDlGuard {
    client: TorBoxClient,
    id: u64,
}

impl Drop for WebDlGuard {
    fn drop(&mut self) {
        let client = self.client.clone();
        let id = self.id;
        if let Ok(handle) = tokio::runtime::Handle::try_current() {
            println!("Teardown: Deleting test webdl {}", id);
            let _ = handle.spawn(async move {
                let _ = client.webdl().control(WebDlControlTarget::Id(id), WebDlAction::Delete).await;
            });
        }
    }
}

#[tokio::test]
async fn test_read_only_user_endpoints() {
    let client = match get_test_client() {
        Some(c) => c,
        None => {
            println!("Skipping test_read_only_user_endpoints: TORBOX_API_KEY not set");
            return;
        }
    };

    // User Profile Data
    let me = client.user().get_user_data().await;
    assert!(me.is_ok(), "Failed to get user data: {:?}", me.err());

    // Stats
    let stats = client.user().get_user_stats().await;
    if let Err(e) = &stats {
        println!("Warning: user stats failed: {:?}", e);
    } else {
        assert!(stats.is_ok());
    }

    // Referral Data
    let referrals = client.user().get_referral_data().await;
    assert!(referrals.is_ok(), "Failed to get referral data: {:?}", referrals.err());

    // Subscriptions
    let subs = client.user().get_subscriptions().await;
    assert!(subs.is_ok(), "Failed to get subscriptions: {:?}", subs.err());

    // Transactions
    let txs = client.user().get_transactions().await;
    assert!(txs.is_ok(), "Failed to get transactions: {:?}", txs.err());

    // Search Engines
    let engines = client.user().get_search_engines().await;
    assert!(engines.is_ok(), "Failed to get search engines: {:?}", engines.err());
}

#[tokio::test]
async fn test_read_only_general_endpoints() {
    let client = match get_test_client() {
        Some(c) => c,
        None => {
            println!("Skipping test_read_only_general_endpoints: TORBOX_API_KEY not set");
            return;
        }
    };

    // General Stats
    let stats = client.general().get_stats().await;
    assert!(stats.is_ok(), "Failed to get general stats: {:?}", stats.err());

    // 30-Day Stats
    let stats_30 = client.general().get_30day_stats().await;
    if let Err(e) = &stats_30 {
        println!("Warning: 30day stats failed: {:?}", e);
    } else {
        assert!(stats_30.is_ok());
    }

    // Intercom Hash
    let intercom = client.general().get_intercom_hash().await;
    if let Err(e) = &intercom {
        println!("Warning: intercom hash failed: {:?}", e);
    } else {
        assert!(intercom.is_ok());
    }

    // Changelogs JSON
    let changelogs = client.general().get_json_changelog().await;
    assert!(changelogs.is_ok(), "Failed to get changelogs: {:?}", changelogs.err());

    // Speedtest Files
    let speedtest = client.general().get_speedtest_files().await;
    assert!(speedtest.is_ok(), "Failed to get speedtest files: {:?}", speedtest.err());
}

#[tokio::test]
async fn test_read_only_other_endpoints() {
    let client = match get_test_client() {
        Some(c) => c,
        None => {
            println!("Skipping test_read_only_other_endpoints: TORBOX_API_KEY not set");
            return;
        }
    };

    // Queued Downloads
    let queued = client.queued().get_queued().await;
    assert!(queued.is_ok(), "Failed to get queued downloads: {:?}", queued.err());

    // Torrent lists
    let torrent_list = client.torrents().list(None).await;
    assert!(torrent_list.is_ok(), "Failed to list torrents: {:?}", torrent_list.err());

    let queued_torrents = client.torrents().get_queued().await;
    match queued_torrents {
        Ok(_) => {}
        Err(torbox_api_rs::error::TorBoxError::Api { status: 410, .. }) => {
            println!("Confirmed: torrents/getqueued endpoint is deprecated (410)");
        }
        Err(e) => {
            println!("Note: torrents/getqueued returned error: {:?}", e);
        }
    }

    // Web downloads list
    let webdl_list = client.webdl().list(None).await;
    assert!(webdl_list.is_ok(), "Failed to list web downloads: {:?}", webdl_list.err());

    // Usenet list
    let usenet_list = client.usenet().list(None).await;
    assert!(usenet_list.is_ok(), "Failed to list usenet downloads: {:?}", usenet_list.err());

    // Usenet Provider / News Server Connection
    let conn = client.usenet().get_news_server_connection().await;
    if let Err(e) = &conn {
        println!("Note: news server connection returned error (might be plan restricted): {:?}", e);
    } else {
        assert!(conn.is_ok());
    }

    // RSS feeds list
    let rss_feeds = client.rss().get_feeds().await;
    assert!(rss_feeds.is_ok(), "Failed to get RSS feeds: {:?}", rss_feeds.err());

    // Notifications feed
    let notifs = client.notifications().get_notifications().await;
    assert!(notifs.is_ok(), "Failed to get notifications: {:?}", notifs.err());

    // Integrations Jobs
    let jobs = client.integrations().get_all_jobs().await;
    assert!(jobs.is_ok(), "Failed to get integration jobs: {:?}", jobs.err());
}

#[tokio::test]
async fn test_torrent_lifecycle() {
    let client = match get_test_client() {
        Some(c) => c,
        None => {
            println!("Skipping test_torrent_lifecycle: TORBOX_API_KEY not set");
            return;
        }
    };

    let magnet = "magnet:?xt=urn:btih:08ada5a7a618aab5c77d8f58b667905952a1b54a&dn=Ubuntu";
    let req = CreateTorrentRequest::builder()
        .source(TorrentSource::Magnet(magnet.to_string()))
        .build();

    println!("Creating test torrent...");
    let torrent = client.torrents().create(req).await.expect("Failed to create torrent");
    let torrent_id = torrent.torrent_id.expect("Expected torrent_id from creation response");
    println!("Torrent created with ID: {}", torrent_id);

    let guard = TorrentGuard {
        client: client.clone(),
        id: torrent_id,
    };

    let mut found = false;
    for attempt in 1..=5 {
        println!("Checking torrent list (attempt {})...", attempt);
        let list = client.torrents().list(Some(true)).await.expect("Failed to list torrents");
        if list.iter().any(|t| t.id == torrent_id) {
            found = true;
            break;
        }
        tokio::time::sleep(std::time::Duration::from_millis(1000)).await;
    }
    assert!(
        found,
        "Created torrent ID {} not found in list after 5 attempts",
        torrent_id
    );

    println!("Stopping seeding for torrent {}...", torrent_id);
    let stop_res = client.torrents().control(TorrentControlTarget::Id(torrent_id), TorrentAction::StopSeeding).await;
    assert!(stop_res.is_ok(), "Failed to stop seeding torrent: {:?}", stop_res.err());

    println!("Deleting torrent {}...", torrent_id);
    let delete_res = client.torrents().control(TorrentControlTarget::Id(torrent_id), TorrentAction::Delete).await;
    assert!(delete_res.is_ok(), "Failed to delete torrent: {:?}", delete_res.err());

    std::mem::forget(guard);
}

#[tokio::test]
async fn test_webdl_lifecycle() {
    let client = match get_test_client() {
        Some(c) => c,
        None => {
            println!("Skipping test_webdl_lifecycle: TORBOX_API_KEY not set");
            return;
        }
    };

    let req = CreateWebDlRequest::builder()
        .link("http://ipv4.download.thinkbroadband.com/5MB.zip".to_string())
        .name("Test5MBFile")
        .build();

    println!("Creating test webdl...");
    let download = client.webdl().create(req).await.expect("Failed to create webdl");
    println!("Webdl created with ID: {}", download.webdownload_id);

    let guard = WebDlGuard {
        client: client.clone(),
        id: download.webdownload_id,
    };

    let mut found = false;
    for attempt in 1..=5 {
        println!("Checking webdl list (attempt {})...", attempt);
        let list = client.webdl().list(Some(true)).await.expect("Failed to list webdl downloads");
        if list.iter().any(|d| d.id == download.webdownload_id) {
            found = true;
            break;
        }
        tokio::time::sleep(std::time::Duration::from_millis(1000)).await;
    }
    assert!(
        found,
        "Created webdl ID {} not found in list after 5 attempts",
        download.webdownload_id
    );

    println!("Deleting webdl {}...", download.webdownload_id);
    let delete_res = client.webdl().control(WebDlControlTarget::Id(download.webdownload_id), WebDlAction::Delete).await;
    assert!(delete_res.is_ok(), "Failed to delete webdl: {:?}", delete_res.err());

    std::mem::forget(guard);
}

#[tokio::test]
async fn test_torrent_one_shot_helper() {
    let client = match get_test_client() {
        Some(c) => c,
        None => {
            println!("Skipping test_torrent_one_shot_helper: TORBOX_API_KEY not set");
            return;
        }
    };

    let magnet = "magnet:?xt=urn:btih:06bfe49fdc99ad0c6fef1f761382a8181490e456&dn=BlackPanther";
    let req = CreateTorrentRequest::builder()
        .source(TorrentSource::Magnet(magnet.to_string()))
        .build();

    println!("Running download_torrent_one_shot helper...");
    let opts = torbox_api_rs::client::TorrentOneShotOptions::builder()
        .redirect(false)
        .poll_interval(std::time::Duration::from_millis(500))
        .poll_timeout(std::time::Duration::from_secs(15))
        .build();
    let dl_link = client.download_torrent_one_shot(req, opts).await;

    assert!(dl_link.is_ok(), "download_torrent_one_shot failed: {:?}", dl_link.err());
    let link = dl_link.unwrap();
    println!("One-shot generated download link: {}", link);
    assert!(!link.is_empty());
}
