# torbox-api-rs

A fast, reliable, type-safe async Rust SDK for the [TorBox](https://torbox.app) HTTP API (v1).

[![Crates.io](https://img.shields.io/crates/v/torbox-api-rs.svg)](https://crates.io/crates/torbox-api-rs)
[![Documentation](https://docs.rs/torbox-api-rs/badge.svg)](https://docs.rs/torbox-api-rs)
[![License](https://img.shields.io/badge/license-MIT%2FApache--2.0-blue.svg)](#license)

---

## Features

- **Strict API Contract Alignment**: Implemented against authoritative TorBox OpenAPI v1 specifications.
- **Strong Typing**: Clean domain models, typed IDs (`TorrentId`, `WebDownloadId`, `UsenetId`, `QueuedId`, `RssFeedId`, `FileId`, `JobId`), and strongly-typed requests/responses.
- **Secret Safety**: `ApiKey` and `SessionToken` newtypes with redacted `Debug` implementations to prevent accidental secret leakage in logs.
- **Structured Error Handling**: Deterministic `TorBoxError` and `TorBoxApiError` variants with raw response snippet capture for effortless debugging.
- **Modular Namespaces**: Clean domain-driven namespaces matching TorBox API endpoints:
  - `general` — Server statistics, uptime status, 30-day stats, changelogs, speed test servers.
  - `user` — User profile, settings, bandwidth usage, subscriptions, billing transactions, invoice PDFs, device auth flow.
  - `torrents` — Torrent creation (magnet or file), lifecycle controls, list/get, cached checks, file info, metadata export.
  - `webdl` — Debrid web download creation (form-urlencoded), controls, link requests, hosters list, cache checks.
  - `usenet` — Usenet NZB creation (multipart), controls, cache checks, news server / provider account info & password reset.
  - `queued` — Queue management, inspection, starting/deleting queued downloads.
  - `rss` — RSS feed automation, creation, modification, feeds list, item listing, scan triggers.
  - `notifications` — User notification management, mark read / clear, test alerts, RSS notification feed.
  - `stream` — Video/Audio streaming session creation and metadata lookup.
  - `integrations` — Cloud storage transfers (1Fichier, Dropbox, Gofile, Google Drive, OneDrive, Pixeldrain) and OAuth integrations (Discord, etc.).
  - `vendors` — Vendor account administration and user management.
- **High-Level One-Shot Helpers**: Configurable polling with timeout, caching detection, and deterministic post-download cleanup.

---

## Installation

Add `torbox-api-rs` to your `Cargo.toml`:

```toml
[dependencies]
torbox-api-rs = "0.1.0"
tokio = { version = "1", features = ["full"] }
```

---

## Quickstart

### Initializing the Client

```rust,no_run
use torbox_api_rs::{ApiKey, TorBoxClient};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let api_key = std::env::var("TORBOX_API_KEY")?;
    let client = TorBoxClient::new(api_key)?;

    // Retrieve user profile
    let me = client.user().me(false).await?;
    println!("Logged in as: {:?}", me.email);

    Ok(())
}
```

### Adding and Managing Torrents

```rust,no_run
use torbox_api_rs::TorBoxClient;
use torbox_api_rs::models::torrents::{CreateTorrentRequest, ListTorrentsOptions, TorrentAction, TorrentControlTarget};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let client = TorBoxClient::new(std::env::var("TORBOX_API_KEY")?)?;

    // Create a new torrent from magnet
    let magnet = "magnet:?xt=urn:btih:...";
    let req = CreateTorrentRequest::magnet(magnet)
        .name("Ubuntu ISO")
        .seed(1);

    let res = client.torrents().create(req).await?;
    println!("Created torrent with hash: {:?}", res.hash);

    // List torrents in account
    let torrents = client.torrents().list(ListTorrentsOptions::new()).await?;
    for torrent in torrents {
        println!("Torrent [{}]: {} (progress: {:.1}%)", torrent.id, torrent.name, torrent.progress * 100.0);
    }

    Ok(())
}
```

### One-Shot Download Workflow

Download a torrent link and automatically delete it from your account upon completion:

```rust,no_run
use torbox_api_rs::TorBoxClient;
use torbox_api_rs::models::torrents::CreateTorrentRequest;
use torbox_api_rs::convenience::OneShotOptions;
use std::time::Duration;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let client = TorBoxClient::new(std::env::var("TORBOX_API_KEY")?)?;

    let req = CreateTorrentRequest::magnet("magnet:?xt=urn:btih:...");
    let opts = OneShotOptions::new()
        .poll_interval(Duration::from_secs(2))
        .poll_timeout(Duration::from_secs(60));

    let download = client.download_torrent_one_shot(req, opts).await?;
    println!("Direct download URL: {}", download.url);
    println!("Cleanup status: {:?}", download.cleanup);

    Ok(())
}
```

---

## License

Licensed under either of:
- Apache License, Version 2.0 (<http://www.apache.org/licenses/LICENSE-2.0>)
- MIT license (<http://opensource.org/licenses/MIT>)

at your option.
