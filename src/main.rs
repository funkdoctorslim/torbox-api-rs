use torbox_api_rs::{
    TorBoxClient,
    api::torrents::{CreateTorrentRequest, TorrentSource, TorrentControlTarget, TorrentAction, RequestDlOptions},
};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    // 1. Initialize the TorBox client with your API key
    let api_key = std::env::var("TORBOX_API_KEY").unwrap_or_else(|_| "YOUR_API_KEY_HERE".to_string());
    let client = TorBoxClient::new(api_key)?;

    println!("--- 1. Fetching User Data & Stats ---");
    match client.user().get_user_data().await {
        Ok(user) => println!("User Email: {:?}", user.email),
        Err(e) => println!("Could not fetch user data (check API key): {e}"),
    }

    match client.user().get_user_stats().await {
        Ok(stats) => println!("User Stats: {stats:?}"),
        Err(e) => println!("Could not fetch user stats: {e}"),
    }

    println!("\n--- 2. Creating a Torrent from Magnet ---");
    let magnet = "magnet:?xt=urn:btih:08ada5a7a618aab5c77d8f58b667905952a1b54a&dn=Ubuntu";
    let create_req = CreateTorrentRequest::builder()
        .source(TorrentSource::Magnet(magnet.to_string()))
        .seed_time(100)
        .allow_zip(true)
        .build();

    match client.torrents().create(create_req).await {
        Ok(res) => {
            println!("Torrent Created! ID: {:?}, Hash: {}", res.torrent_id, res.hash);
            
            if let Some(torrent_id) = res.torrent_id {
                println!("\n--- 3. Listing Active Torrents ---");
                let torrents = client.torrents().list(Some(true)).await?;
                for t in &torrents {
                    println!("Torrent #{} - Name: {}, Progress: {:.1}%", t.id, t.name, t.progress * 100.0);
                }

                println!("\n--- 4. Requesting Download Link ---");
                let opts = RequestDlOptions::builder()
                    .zip_link(true)
                    .build();
                
                match client.torrents().request_dl(torrent_id, opts.file_ids, opts.zip_link, opts.user_ip, opts.redirect, opts.append_name).await {
                    Ok(dl_link) => println!("Download Link: {dl_link}"),
                    Err(e) => println!("Could not request download link (file might still be downloading): {e}"),
                }

                println!("\n--- 5. Deleting Torrent ---");
                client.torrents().control(TorrentControlTarget::Id(torrent_id), TorrentAction::Delete).await?;
                println!("Torrent #{} deleted successfully.", torrent_id);
            }
        }
        Err(e) => println!("Torrent creation error (expected with dummy key): {e}"),
    }

    Ok(())
}
