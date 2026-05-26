use torbox_api_rs::{TorBoxClient, api::torrents::RequestDlOptions};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Note: Provide a dummy or real API key via env or hardcoded for testing.
    let api_key = "3cbc12ae-6c23-48a7-84e6-751676ff332f";

    let client = TorBoxClient::new(api_key)?;

    tracing_subscriber::fmt::init();
    let t_list = client.torrents().list(None).await?;
    for torrent in &t_list {
        if torrent.name.contains("Mr.Robot") {
            println!("{:#}", torrent.name);
            println!("Number of files: {}", torrent.files.len());
            for file in &torrent.files {
                if file.name.ends_with(".mkv") {
                    tracing::info!("{file:#?}");
                    let dl_link = client
                        .torrents()
                        .request_download_for(
                            &torrent,
                            RequestDlOptions::builder()
                                .redirect(true)
                                .file_ids(vec![file.id])
                                .build(),
                        )
                        .await?;
                    tracing::info!("dl: {dl_link}");
                }
            }
        }
    }

    // client.torrents().create(CreateTorrentRequest::builder().source(source))

    Ok(())
}
