use std::env;
use torbox_api_rs::TorBoxClient;
use torbox_api_rs::models::torrents::{
    CreateTorrentRequest, ListTorrentsOptions, RequestDownloadOptions, SeedPolicy, TorrentAction,
    TorrentControlTarget,
};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let api_key = env::var("TORBOX_API_KEY").unwrap_or_else(|_| "dummy_api_key".to_string());
    let client = TorBoxClient::new(api_key)?;

    println!("--- 1. Creating Torrent from Magnet ---");
    let magnet = "magnet:?xt=urn:btih:08ada5a7a618aab5c77d8f58b667905952a1b54a&dn=Ubuntu";
    let req = CreateTorrentRequest::magnet(magnet)
        .name("Ubuntu ISO")
        .seed(SeedPolicy::Auto)
        .allow_zip(true);

    match client.torrents().create(req).await {
        Ok(res) => {
            println!(
                "Created torrent! Torrent ID: {:?}, Queued ID: {:?}, Hash: {:?}",
                res.torrent_id, res.queued_id, res.hash
            );

            if let Some(id) = res.torrent_id {
                println!("\n--- 2. Requesting Download Link ---");
                let opts = RequestDownloadOptions::new().zip_link(true);
                match client.torrents().request_download(id, opts).await {
                    Ok(link) => println!("Download Link: {link}"),
                    Err(e) => println!("Could not get link yet: {e}"),
                }

                println!("\n--- 3. Deleting Torrent ---");
                client
                    .torrents()
                    .control(TorrentControlTarget::Id(id), TorrentAction::Delete)
                    .await?;
                println!("Deleted torrent {id}");
            }
        }
        Err(e) => println!("Create error (expected with dummy key): {e}"),
    }

    println!("\n--- 4. Listing Torrents ---");
    match client
        .torrents()
        .list(ListTorrentsOptions::new().bypass_cache(true))
        .await
    {
        Ok(torrents) => {
            for t in torrents {
                println!(
                    "Torrent [{}]: {} ({:.1}%)",
                    t.id,
                    t.name,
                    t.progress * 100.0
                );
            }
        }
        Err(e) => println!("List error: {e}"),
    }

    Ok(())
}
