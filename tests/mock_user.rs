use mockito::Server;
use torbox_api_rs::TorBoxClient;
use torbox_api_rs::auth::SessionToken;
use torbox_api_rs::models::user::{UserSettings, UserStatsOptions};

#[tokio::test]
async fn test_user_me() {
    let mut server = Server::new_async().await;
    let url = format!("{}/v1/api/", server.url());

    let mock = server
        .mock("GET", "/v1/api/user/me?settings=true")
        .match_header("authorization", "Bearer test_key")
        .with_status(200)
        .with_header("content-type", "application/json")
        .with_body(r#"{"success":true,"detail":"User profile","data":{"id":123,"email":"test@example.com","plan":2,"customer":"cus_12345","is_subscribed":true,"settings":{"email_notifications":true,"rss_notifications":false}}}"#)
        .create_async()
        .await;

    let client = TorBoxClient::builder()
        .api_key("test_key")
        .base_url(url.as_str())
        .unwrap()
        .build()
        .unwrap();

    let me = client.user().me(true).await.unwrap();
    assert_eq!(me.id, Some(123));
    assert_eq!(me.email.as_deref(), Some("test@example.com"));
    assert_eq!(me.plan, Some(2));
    assert_eq!(me.customer.as_deref(), Some("cus_12345"));
    assert_eq!(
        me.settings.as_ref().and_then(|s| s.email_notifications),
        Some(true)
    );
    mock.assert_async().await;
}

#[tokio::test]
async fn test_user_stats() {
    let mut server = Server::new_async().await;
    let url = format!("{}/v1/api/", server.url());

    let mock = server
        .mock("GET", "/v1/api/user/stats?general=true&bandwidth=true&bandwidth_grouping=day")
        .with_status(200)
        .with_header("content-type", "application/json")
        .with_body(r#"{"success":true,"detail":"User stats","data":{"general":{"total_downloaded":52387288994,"total_uploaded":7186249682,"ratio":0.137,"total_items_downloaded":36},"bandwidth":[{"date":"2026-04-27T00:00:00Z","bytes_downloaded":1024}]}}"#)
        .create_async()
        .await;

    let client = TorBoxClient::builder()
        .api_key("test_key")
        .base_url(url.as_str())
        .unwrap()
        .build()
        .unwrap();

    let opts = UserStatsOptions::new()
        .general(true)
        .bandwidth(true)
        .bandwidth_grouping(torbox_api_rs::models::user::BandwidthGrouping::Day);
    let stats = client.user().stats(opts).await.unwrap();
    let general_stats = stats.general.unwrap();
    assert_eq!(general_stats.total_downloaded, Some(52387288994));
    assert_eq!(general_stats.total_uploaded, Some(7186249682));
    assert_eq!(general_stats.total_items_downloaded, Some(36));

    let bw = stats.bandwidth.unwrap();
    assert_eq!(bw.len(), 1);
    assert_eq!(bw[0].bytes_downloaded, Some(1024));
    mock.assert_async().await;
}

#[tokio::test]
async fn test_user_refresh_token() {
    let mut server = Server::new_async().await;
    let url = format!("{}/v1/api/", server.url());

    let mock = server
        .mock("POST", "/v1/api/user/refreshtoken")
        .match_body(r#"{"session_token":"old_sess_123"}"#)
        .with_status(200)
        .with_header("content-type", "application/json")
        .with_body(
            r#"{"success":true,"detail":"Refreshed API key.","data":"new_api_key_string_xyz"}"#,
        )
        .create_async()
        .await;

    let client = TorBoxClient::builder()
        .api_key("test_key")
        .base_url(url.as_str())
        .unwrap()
        .build()
        .unwrap();

    let sess = SessionToken::new("old_sess_123");
    let new_key = client.user().refresh_token(&sess).await.unwrap();
    assert_eq!(new_key.as_str(), "new_api_key_string_xyz");
    mock.assert_async().await;
}

#[tokio::test]
async fn test_user_add_referral() {
    let mut server = Server::new_async().await;
    let url = format!("{}/v1/api/", server.url());

    let mock = server
        .mock("POST", "/v1/api/user/addreferral?referral=friend_ref_123")
        .match_header("authorization", "Bearer test_key")
        .with_status(200)
        .with_header("content-type", "application/json")
        .with_body(r#"{"success":true,"detail":"Referral added successfully.","data":null}"#)
        .create_async()
        .await;

    let client = TorBoxClient::builder()
        .api_key("test_key")
        .base_url(url.as_str())
        .unwrap()
        .build()
        .unwrap();

    let res = client.user().add_referral("friend_ref_123").await;
    assert!(res.is_ok());
    mock.assert_async().await;
}

#[tokio::test]
async fn test_user_get_confirmation() {
    let mut server = Server::new_async().await;
    let url = format!("{}/v1/api/", server.url());

    let mock = server
        .mock("GET", "/v1/api/user/getconfirmation")
        .match_header("authorization", "Bearer test_key")
        .with_status(200)
        .with_header("content-type", "application/json")
        .with_body(
            r#"{"success":true,"detail":"Confirmation code sent to your email.","data":null}"#,
        )
        .create_async()
        .await;

    let client = TorBoxClient::builder()
        .api_key("test_key")
        .base_url(url.as_str())
        .unwrap()
        .build()
        .unwrap();

    let res = client.user().get_confirmation().await;
    assert!(res.is_ok());
    mock.assert_async().await;
}

#[tokio::test]
async fn test_user_referral_data() {
    let mut server = Server::new_async().await;
    let url = format!("{}/v1/api/", server.url());

    let mock = server
        .mock("GET", "/v1/api/user/referraldata")
        .match_header("authorization", "Bearer test_key")
        .with_status(200)
        .with_header("content-type", "application/json")
        .with_body(r#"{"success":true,"detail":"Successfully retrieved referral data.","data":{"referred_accounts":5,"referral_code":"ref_abc","purchases_referred":2}}"#)
        .create_async()
        .await;

    let client = TorBoxClient::builder()
        .api_key("test_key")
        .base_url(url.as_str())
        .unwrap()
        .build()
        .unwrap();

    let data = client.user().referral_data().await.unwrap();
    assert_eq!(data.referral_code.as_deref(), Some("ref_abc"));
    assert_eq!(data.referred_accounts, Some(5));
    assert_eq!(data.purchases_referred, Some(2));
    mock.assert_async().await;
}

#[tokio::test]
async fn test_user_subscriptions_and_transactions() {
    let mut server = Server::new_async().await;
    let url = format!("{}/v1/api/", server.url());

    let mock_sub = server
        .mock("GET", "/v1/api/user/subscriptions")
        .with_status(200)
        .with_header("content-type", "application/json")
        .with_body(r#"{"success":true,"detail":"Subscriptions retrieved.","data":[{"subscription_code":"sub_1","plan_code":"pro","status":"active","gateway":"stripe","plan_name":"Pro Plan"}]}"#)
        .create_async()
        .await;

    let mock_tx = server
        .mock("GET", "/v1/api/user/transactions")
        .with_status(200)
        .with_header("content-type", "application/json")
        .with_body(r#"{"success":true,"detail":"Transactions retrieved.","data":[{"at":"2025-01-01T00:00:00Z","type":"payment","amount":10.0,"transaction_id":"tx_999"}]}"#)
        .create_async()
        .await;

    let client = TorBoxClient::builder()
        .api_key("test_key")
        .base_url(url.as_str())
        .unwrap()
        .build()
        .unwrap();

    let subs = client.user().subscriptions().await.unwrap();
    assert_eq!(subs.len(), 1);
    assert_eq!(subs[0].plan_name.as_deref(), Some("Pro Plan"));

    let txs = client.user().transactions().await.unwrap();
    assert_eq!(txs.len(), 1);
    assert_eq!(txs[0].transaction_id.as_deref(), Some("tx_999"));

    mock_sub.assert_async().await;
    mock_tx.assert_async().await;
}

#[tokio::test]
async fn test_user_transaction_pdf() {
    let mut server = Server::new_async().await;
    let url = format!("{}/v1/api/", server.url());

    let pdf_bytes = b"%PDF-1.4 test invoice content";

    let mock = server
        .mock("GET", "/v1/api/user/transaction/pdf?transaction_id=tx_999")
        .with_status(200)
        .with_header("content-type", "application/pdf")
        .with_body(pdf_bytes)
        .create_async()
        .await;

    let client = TorBoxClient::builder()
        .api_key("test_key")
        .base_url(url.as_str())
        .unwrap()
        .build()
        .unwrap();

    let bytes = client.user().transaction_pdf("tx_999").await.unwrap();
    assert_eq!(bytes, pdf_bytes);
    mock.assert_async().await;
}

#[tokio::test]
async fn test_user_edit_settings() {
    let mut server = Server::new_async().await;
    let url = format!("{}/v1/api/", server.url());

    let mock = server
        .mock("PUT", "/v1/api/user/settings/editsettings")
        .match_header("authorization", "Bearer test_key")
        .with_status(200)
        .with_header("content-type", "application/json")
        .with_body(r#"{"success":true,"detail":"Settings updated successfully.","data":null}"#)
        .create_async()
        .await;

    let client = TorBoxClient::builder()
        .api_key("test_key")
        .base_url(url.as_str())
        .unwrap()
        .build()
        .unwrap();

    let settings = UserSettings {
        email_notifications: Some(true),
        discord_id: Some("123456789".to_string()),
        ..Default::default()
    };

    let res = client.user().edit_settings(settings).await;
    assert!(res.is_ok());
    mock.assert_async().await;
}

#[tokio::test]
async fn test_user_delete_account() {
    let mut server = Server::new_async().await;
    let url = format!("{}/v1/api/", server.url());

    let mock = server
        .mock("DELETE", "/v1/api/user/deleteme")
        .match_body(r#"{"session_token":"sess_del","confirmation_code":987654}"#)
        .with_status(200)
        .with_header("content-type", "application/json")
        .with_body(r#"{"success":true,"detail":"Account deleted"}"#)
        .create_async()
        .await;

    let client = TorBoxClient::builder()
        .api_key("test_key")
        .base_url(url.as_str())
        .unwrap()
        .build()
        .unwrap();

    let sess = SessionToken::new("sess_del");
    client.user().delete_account(&sess, 987654).await.unwrap();
    mock.assert_async().await;
}

#[tokio::test]
async fn test_user_device_auth_flow() {
    let mut server = Server::new_async().await;
    let url = format!("{}/v1/api/", server.url());

    let mock_start = server
        .mock("GET", "/v1/api/user/auth/device/start?app=my_desktop_app")
        .with_status(200)
        .with_header("content-type", "application/json")
        .with_body(r#"{"success":true,"detail":"Started","data":{"device_code":"dev_123","code":"C123","verification_url":"https://torbox.app/auth/device","friendly_verification_url":"https://torbox.app/auth/device?code=C123","interval":5,"expires_at":"2026-12-31T23:59:59Z"}}"#)
        .create_async()
        .await;

    let mock_token = server
        .mock("POST", "/v1/api/user/auth/device/token")
        .match_body(r#"{"device_code":"dev_123"}"#)
        .with_status(200)
        .with_header("content-type", "application/json")
        .with_body(r#"{"success":true,"detail":"Authorized","data":{"access_token":"api_key_granted_xyz","token_type":"Bearer"}}"#)
        .create_async()
        .await;

    let client = TorBoxClient::builder()
        .base_url(url.as_str())
        .unwrap()
        .build()
        .unwrap();

    let start = client
        .user()
        .device_auth_start(Some("my_desktop_app"))
        .await
        .unwrap();
    assert_eq!(start.device_code, "dev_123");
    assert_eq!(start.code.as_deref(), Some("C123"));

    let token = client.user().device_auth_token("dev_123").await.unwrap();
    assert_eq!(
        token.access_token.as_ref().map(|k| k.as_str()),
        Some("api_key_granted_xyz")
    );

    mock_start.assert_async().await;
    mock_token.assert_async().await;
}
