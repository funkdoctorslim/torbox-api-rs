# torbox-api-rs

A fast, reliable, type-safe async Rust SDK for the [TorBox](https://torbox.app) HTTP API (v1).

[![License](https://img.shields.io/badge/license-MIT%2FApache--2.0-blue.svg)](#license)
[![CI](https://github.com/funkdoctorslim/torbox-api-rs/actions/workflows/ci.yml/badge.svg)](https://github.com/funkdoctorslim/torbox-api-rs/actions)

---

## Features

- **Strict API Contract Alignment**: Implemented and verified directly against the authoritative TorBox OpenAPI v1 specifications.
- **Strong Typing**: Clean domain models, typed IDs (`TorrentId`, `WebDownloadId`, `UsenetId`, `QueuedId`, `RssFeedId`, `FileId`, `JobId`), and strongly-typed request and response structures.
- **Secret Safety**: `ApiKey`, `SessionToken`, and `OAuthToken` newtypes with redacted `Debug` and `Display` implementations to prevent accidental secret leakage in logs or distributed traces.
- **Structured Error Handling**: Deterministic `TorBoxError` and `TorBoxApiError` variants with raw response snippet capture for straightforward debugging.
- **Modular Namespaces**: Clean domain-driven namespaces matching TorBox API endpoints:
  - `general` — Server operational statistics, uptime root status, 30-day stats, changelogs (JSON/RSS), speed test endpoints.
  - `user` — User profile, settings, bandwidth usage, subscriptions, billing transactions, invoice PDFs, device auth flow.
  - `torrents` — Torrent creation (magnet or file), async creation, lifecycle controls, list/get, cached checks, single and batch download-link requests, file info, metadata export (magnet & raw `.torrent` file), magnet-to-file conversion.
  - `webdl` — Debrid web download creation (form-urlencoded), async creation, controls, single and batch link requests, hosters list, cache checks.
  - `usenet` — Usenet NZB creation (multipart), async creation, controls, single and batch link requests, cache checks, news server / provider account info & password reset.
  - `queued` — Queue management, inspection, starting/deleting queued downloads.
  - `rss` — RSS feed automation, creation, modification, feeds list, item listing, scan triggers.
  - `notifications` — User notification management, mark read / clear, test alerts, RSS notification feed.
  - `stream` — Video/Audio streaming session creation and metadata lookup.
  - `integrations` — Cloud storage transfers (1Fichier, Dropbox, Gofile, Google Drive, OneDrive, Pixeldrain) and OAuth integrations (Discord Linked Roles, etc.).
  - `vendors` — Vendor account administration and user management.

---

## Installation

Add `torbox-api-rs` to your `Cargo.toml`:

```toml
[dependencies]
torbox-api-rs = "0.2.0"
tokio = { version = "1", features = ["full"] }
```

---

## Quickstart

### Initializing the Client

```rust,no_run
use torbox_api_rs::TorBoxClient;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let api_key = std::env::var("TORBOX_API_KEY")?;
    let client = TorBoxClient::new(api_key)?;

    // Retrieve authenticated user profile
    let me = client.user().me(true).await?;
    println!("Logged in as: {:?}", me.email);

    Ok(())
}
```

### Adding and Managing Torrents

```rust,no_run
use torbox_api_rs::TorBoxClient;
use torbox_api_rs::models::torrents::{
    CreateTorrentRequest, ListTorrentsOptions, SeedPolicy, TorrentAction, TorrentControlTarget,
};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let client = TorBoxClient::new(std::env::var("TORBOX_API_KEY")?)?;

    // Create a new torrent from magnet link
    let magnet = "magnet:?xt=urn:btih:...";
    let req = CreateTorrentRequest::magnet(magnet)
        .name("Ubuntu ISO")
        .seed(SeedPolicy::Auto);

    let res = client.torrents().create(req).await?;
    println!("Created torrent with hash: {:?}", res.hash);

    // List torrents in account
    let torrents = client.torrents().list(ListTorrentsOptions::new()).await?;
    for torrent in torrents {
        println!(
            "Torrent [{}]: {} (progress: {:.1}%)",
            torrent.id,
            torrent.name,
            torrent.progress * 100.0
        );
    }

    Ok(())
}
```

### Debrid Web Downloads

```rust,no_run
use torbox_api_rs::TorBoxClient;
use torbox_api_rs::models::webdl::{CreateWebDownloadRequest, RequestWebDownloadOptions};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let client = TorBoxClient::new(std::env::var("TORBOX_API_KEY")?)?;

    let req = CreateWebDownloadRequest::new("https://example.com/file.zip")
        .name("file.zip");

    let res = client.webdl().create(req).await?;
    if let Some(id) = res.webdownload_id {
        let link = client.webdl().request_download(id, RequestWebDownloadOptions::new()).await?;
        println!("Direct download URL: {link}");
    }

    Ok(())
}
```

---

## Testing & Quality Gates

The test suite runs entirely offline and deterministically via mockito HTTP servers:

```bash
cargo fmt --all --check
cargo check --all-targets --all-features
cargo test --all-targets --all-features
cargo clippy --all-targets --all-features -- -D warnings
cargo doc --no-deps
```

---

## License

Licensed under either of:
- Apache License, Version 2.0 ([LICENSE-APACHE](http://www.apache.org/licenses/LICENSE-2.0))
- MIT license ([LICENSE-MIT](http://opensource.org/licenses/MIT))

at your option.
