use std::env;
use std::time::Duration;
use torbox_api_rs::TorBoxClient;
use torbox_api_rs::convenience::OneShotOptions;
use torbox_api_rs::models::torrents::CreateTorrentRequest;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let api_key = env::var("TORBOX_API_KEY").unwrap_or_else(|_| "dummy_api_key".to_string());
    let client = TorBoxClient::new(api_key)?;

    let magnet = "magnet:?xt=urn:btih:08ada5a7a618aab5c77d8f58b667905952a1b54a&dn=Ubuntu";
    let req = CreateTorrentRequest::magnet(magnet).name("Ubuntu ISO");

    let opts = OneShotOptions::new()
        .poll_interval(Duration::from_secs(2))
        .poll_timeout(Duration::from_secs(30));

    println!("Starting one-shot download operation...");
    match client.download_torrent_one_shot(req, opts).await {
        Ok(res) => {
            println!("Got download URL: {}", res.url);
            println!("Post-download cleanup outcome: {:?}", res.cleanup);
        }
        Err(e) => println!("One-shot operation failed: {e}"),
    }

    Ok(())
}
