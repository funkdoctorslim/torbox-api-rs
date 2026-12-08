# torbox-api-rs

A fast, reliable, type-safe async Rust SDK for the [TorBox](https://torbox.app) HTTP API (v1).

[![License](https://img.shields.io/badge/license-MIT%2FApache--2.0-blue.svg)](#license)
[![CI](https://github.com/funkdoctorslim/torbox-api-rs/actions/workflows/ci.yml/badge.svg)](https://github.com/funkdoctorslim/torbox-api-rs/actions)

---

## Features

- **Strict API Contract Alignment**: Implemented and verified directly against the authoritative TorBox OpenAPI v1 specifications.
- **Strong Typing**: Clean domain models, typed IDs (`TorrentId`, `WebDownloadId`, `UsenetId`, `QueuedId`, `RssFeedId`, `FileId`, `JobId`, `TagId`), and strongly-typed request and response structures.
- **Resilient Deserialization**: Numeric fields accept integers, floats, numeric strings and `null`; missing or `null` collections become empty; newer API fields are kept in `extra`.
- **Secret Safety**: `ApiKey`, `SessionToken`, and `OAuthToken` newtypes with redacted `Debug` and `Display` implementations to prevent accidental secret leakage in logs or distributed traces.
- **Structured Error Handling**: Deterministic `TorBoxError` and `TorBoxApiError` variants with raw response snippet capture and the API's structured `data` payload for straightforward debugging.
- **Automatic Retries**: `429`, `500`, `502`, `503`, `504` and the Cloudflare `520`-`524` range are retried with `Retry-After` support or 2s/5s/15s jittered backoff. Read-only requests are also re-sent after a transport failure (dropped connection, timeout, truncated body); mutating ones never are. Configurable with `TorBoxClientBuilder::max_retries`.
- **Modular Namespaces**: Clean domain-driven namespaces matching TorBox API endpoints:
  - `general` — Server operational statistics, uptime root status, 30-day stats, paged changelogs (JSON/RSS), speed test endpoints.
  - `user` — User profile, settings, bandwidth usage, subscriptions, billing transactions, invoice PDFs, device auth flow.
  - `torrents` — Torrent creation (magnet or file), async creation, lifecycle controls (resume, reannounce, stop seeding, delete), list/get, cached checks, single and batch download-link requests, torrent metadata from a hash/magnet/`.torrent` file (GET and POST), metadata export (magnet & raw `.torrent` file), magnet-to-file conversion.
  - `webdl` — Debrid web download creation (form-urlencoded), async creation, controls, single and batch link requests, hoster list with limits/NSFW/regex metadata (including Hugging Face, Ollama, Docker Hub, Kaggle, ModelScope and CivitAI), cache checks.
  - `usenet` — Usenet NZB creation (multipart), async creation, controls, single and batch link requests, cache checks, news server / provider account info & password reset.
  - `queued` — Queue management, inspection, starting/deleting queued downloads.
  - `rss` — RSS feed automation, creation, modification, feeds list, item listing, scan triggers.
  - `notifications` — User notification management, mark read / clear, test alerts, RSS notification feed.
  - `stream` — Video/Audio streaming session creation and metadata lookup.
  - `integrations` — Cloud storage transfers (1Fichier, Dropbox, Gofile, Google Drive, OneDrive, Pixeldrain) and OAuth integrations (Discord Linked Roles, etc.).
  - `vendors` — Vendor account administration and user management.
  - `downloads` — Unified list and full-text search across torrents, Usenet downloads and web downloads, with rich filters (tags, state, progress, speed, ETA, size, ids, types).
  - `tags` — Account tag listing, rename and delete.
  - `assistant` — TorBox AI assistant chat (server-sent events), usage, and conversation management.

---

## Installation

Add `torbox-api-rs` to your `Cargo.toml`:

```toml
[dependencies]
torbox-api-rs = "0.3.0"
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

### AI Model Downloads from Hugging Face

TorBox v9.4 added downloaders for Hugging Face, Ollama, Docker Hub, Kaggle,
ModelScope and CivitAI. They all use the regular web download endpoints, so no
special client is required. The hoster list tells you which links are supported,
their size limits and any notes (for example, only public, non-gated models):

```rust,no_run
use torbox_api_rs::TorBoxClient;
use torbox_api_rs::models::webdl::CreateWebDownloadRequest;

# async fn run() -> Result<(), Box<dyn std::error::Error>> {
let client = TorBoxClient::new(std::env::var("TORBOX_API_KEY")?)?;

for hoster in client.webdl().hosters().await? {
    if hoster.name.as_deref() == Some("HuggingFace") {
        println!("note: {:?}", hoster.note);
        println!("per-link limit: {:?}", hoster.per_link_size_limit);
    }
}

let req = CreateWebDownloadRequest::new(
    "https://huggingface.co/Qwen/Qwen3-8B/resolve/main/config.json",
);
let res = client.webdl().create(req).await?;
println!("web download: {:?}", res.webdownload_id);
# Ok(())
# }
```

### Unified Downloads, Tags and the Assistant

```rust,no_run
use torbox_api_rs::TorBoxClient;
use torbox_api_rs::models::assistant::ChatRequest;
use torbox_api_rs::models::downloads::{DownloadType, ListDownloadsOptions, SearchDownloadsOptions};
use torbox_api_rs::models::filters::{DownloadFilters, TagMatch};

# async fn run() -> Result<(), Box<dyn std::error::Error>> {
let client = TorBoxClient::new(std::env::var("TORBOX_API_KEY")?)?;

// One list across torrents, Usenet and web downloads, filtered by tag and type.
let items = client
    .downloads()
    .list(
        ListDownloadsOptions::new()
            .download_type(DownloadType::Webdl)
            .filters(DownloadFilters::new().tag("models").tag_match(TagMatch::All)),
    )
    .await?;

// Full-text search by download and file name.
let matches = client
    .downloads()
    .search(SearchDownloadsOptions::new("deepseek"))
    .await?;

// Tags.
let tags = client.tags().list().await?;

// Streamed assistant answer.
let mut chat = client
    .assistant()
    .chat(ChatRequest::new("How many downloads do I have?"))
    .await?;
while let Some(event) = chat.next_event().await? {
    println!("{event:?}");
}
# Ok(())
# }
```

---

## Retries

The client retries transient failures three times by default and waits for the `Retry-After`
header when present, otherwise 2s, 5s and 15s with jitter.

Two kinds of failure are retried:

- **Status answers** — `429`, `500`, `502`, `503`, `504` and Cloudflare's `520`-`524`, for every
  method. A rate-limited or gateway-failed request was not processed, so replaying it is safe.
- **Transport failures** — a dropped connection, a timed-out attempt, or a body truncated by the
  peer. These are only replayed for read-only requests (`GET` and `DELETE`), because a transport
  failure leaves the outcome unknown: the server may already have applied a mutation.

Deterministic failures are never retried: request building, redirect handling, payload decoding and
TLS problems (expired certificate, hostname mismatch) all fail identically on a second attempt.

Requests with non-cloneable bodies (streamed multipart uploads) are sent once and never retried.
A short `connect_timeout` (default 10s) keeps a dead host from burning the full request timeout on
every attempt.

```rust,no_run
use std::time::Duration;
use torbox_api_rs::TorBoxClient;

# async fn run() -> Result<(), Box<dyn std::error::Error>> {
let client = TorBoxClient::builder()
    .api_key("your-key")
    .max_retries(5)
    .build()?;
# Ok(()) }
```

API errors expose the server's structured `data`, which is useful for plan and account limits:

```rust,no_run
use torbox_api_rs::{TorBoxClient, TorBoxError};
use torbox_api_rs::models::torrents::CreateTorrentRequest;

# async fn run() -> Result<(), Box<dyn std::error::Error>> {
let client = TorBoxClient::new("your-key")?;
match client
    .torrents()
    .create(CreateTorrentRequest::magnet("magnet:?xt=urn:btih:..."))
    .await
{
    Err(TorBoxError::Api(err)) if err.error.as_deref() == Some("ACTIVE_LIMIT") => {
        println!("{:?}", err.data); // active_limit, current_active_downloads
    }
    _ => {}
}
# Ok(()) }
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

The OpenAPI coverage check compares the routes implemented in `src/api` with
`https://api.torbox.app/openapi.json`. It needs network access and runs in its
own workflow:

```bash
cargo test --test openapi_coverage -- --ignored --nocapture
```

---

## License

Licensed under either of:
- Apache License, Version 2.0 ([LICENSE-APACHE](http://www.apache.org/licenses/LICENSE-2.0))
- MIT license ([LICENSE-MIT](http://opensource.org/licenses/MIT))

at your option.
