# TorBox v9.4 SDK Update (`torbox-api-rs` 0.3.0)

This release tracks the TorBox v9.4 API (AI update) and the new OpenAPI schema
at <https://api.torbox.app/openapi.json>. The refreshed schema and the complete
documentation export are checked in under `api-docs/`.

## New Namespaces

- `downloads` — `GET /v1/api/downloads/mylist` and `/downloads/search`, with the
  shared `DownloadFilters` (active, cached, airlocked, has_tags, tags,
  tag_match, download_state, progress, download_speed, eta, size, files), type
  and per-type id filters, and offset/limit paging.
- `tags` — `GET /tags/mytags` (returns a map keyed by tag name),
  `PUT /tags/edittag`, `POST /tags/controltag` (`delete`).
- `assistant` — `POST /assistant/chat` (server-sent events parsed into
  `AssistantEvent`), `GET /assistant/usage`,
  `GET|DELETE /assistant/conversations`, and
  `GET|DELETE /assistant/conversations/{session_id}` with the optional `since`
  revision cursor.

## Updated Existing Endpoints

- Torrent, Usenet and web-download list endpoints now accept the same filter
  set as the unified downloads list. `ListTorrentsOptions` additionally exposes
  the torrent-only filters (`private`, `seed`, `has_magnet`, `seeds`, `peers`,
  `upload_speed`, `ratio`).
- `general.changelogs_json_with` / `changelogs_rss_with` add `offset`/`limit`.
- `user.me_with(UserProfileOptions)` adds `download_stats` and `referral`.
- `notifications.list_with(bypass_cache)` bypasses the server cache.
- `webdl.hosters()` now models `note`, `nsfw`, daily link/bandwidth limits,
  `per_link_size_limit` and the hoster `regex`.
- Web and Usenet list items model `airlocked`, `original_url`, `download_id`,
  `server` and `cached_at`; created web downloads expose `link_list`.
- Hugging Face, Ollama, Docker Hub, Kaggle, ModelScope and CivitAI downloads use
  the normal web-download flow; the hoster list identifies supported links.

## Quality Gates

- Added mock coverage for downloads list/search, tags, assistant usage,
  conversations, null conversation revisions and the SSE chat stream.
- `cargo fmt --check`, `cargo check --all-targets --all-features`,
  `cargo test --all-targets --all-features`, clippy with `-D warnings` and
  `cargo doc --no-deps` all pass.

---

# TorBox Rust SDK Final Hardening Report (`torbox-api-rs`)

## Executive Summary

The final surgical hardening pass for `torbox-api-rs` has been completed. All endpoint contracts, parameter encodings, type mappings, and secret safety guarantees have been independently checked and hardened against the authoritative TorBox OpenAPI specification (`api-docs/openapi.json`) and Postman collection documentation (`api-docs/Main API.postman_collection-updated.json`).

---

## 1. Contract Bugs Found & Fixed

1. **`SeedPolicy` Mapping Fixed**:
   - Corrected torrent seeding integer values:
     - `SeedPolicy::Auto` &rarr; `1`
     - `SeedPolicy::Seed` &rarr; `2`
     - `SeedPolicy::DoNotSeed` &rarr; `3`
   - Removed `Custom(i64)` open escape hatch. Closed enum strictly enforces the API contract.
   - Added multipart regex tests verifying `name="seed"\r\n\r\n1`, `2`, and `3`.

2. **Removed Unsupported Usenet Action**:
   - Removed invalid `UsenetAction::Reannounce`.
   - Verified valid closed set: `Pause`, `Resume`, `Delete`.

3. **Typed Usenet Post-Processing**:
   - Replaced raw `Option<i64>` with strongly typed `UsenetPostProcessing` enum:
     - `Default` &rarr; `-1`
     - `None` &rarr; `0`
     - `Repair` &rarr; `1`
     - `RepairAndUnpack` &rarr; `2`
     - `RepairUnpackAndDelete` &rarr; `3`
   - Verified with multipart contract tests.

4. **Strict `get()` Single-Object Decoding**:
   - Removed untagged `OneOrMany<T>` and `list.pop()` workarounds across `torrents().get()`, `webdl().get()`, and `usenet().get()`.
   - All `get()` methods now strictly deserialize single object structures. An unexpected array payload triggers a deserialization error rather than silent fallback.

5. **Empty Success Responses (`204 No Content` / Empty Body)**:
   - `execute_empty()` explicitly accepts `204 No Content` and empty 2xx bodies alongside standard `{"success": true, "data": null}` envelopes.

---

## 2. Type-Safety Changes

1. **`TorrentInfo` & `TorrentInfoFile`**:
   - Fully modeled `torrents().info()` response structure (`name`, `hash`, `size`, `trackers`, `seeds`, `peers`, `files`, and forward-compatible `extra`).
2. **`StreamDetails` & `StreamType`**:
   - Typed `stream().create_stream()` return type as `StreamDetails`.
   - Replaced string slice with `StreamType` enum (`Torrent`, `Usenet`, `WebDownload`).
3. **`BandwidthGrouping`**:
   - Added `BandwidthGrouping` enum (`Hour`, `Day`, `Week`, `Month`) to `UserStatsOptions`.
4. **`QueuedItemType`**:
   - Added `QueuedItemType` enum (`Torrent`, `Usenet`, `WebDownload`) to `ListQueuedOptions`.

---

## 3. Secret-Safety & Logging Protections

1. **Conservative Debug Implementations**:
   - `TorrentSource`: `Magnet([REDACTED])` and `File { name, bytes_len }`.
   - `CreateWebDownloadRequest`: `link: "[REDACTED]"` and `password: "[REDACTED]"`.
   - `UsenetSource`: `Link([REDACTED])` and `File { name, bytes_len }`.
   - `CreateUsenetRequest`: `password: "[REDACTED]"`.
   - `AddRssRequest`: `url: "[REDACTED]"`.
   - `ApiKey`, `SessionToken`, `OAuthToken`: custom redacted `Debug` (`TypeName([REDACTED])`) and `Display`.
   - `UserSettings`: passwords and external service API keys redacted.
   - `UsenetResetPasswordResponse`: generated password redacted.
   - Cloud integration export structs: tokens and keys redacted.
2. **Tracing Safety**:
   - All sensitive request objects skipped via `#[tracing::instrument(skip(...))]`.

---

## 4. Intentionally Untyped `serde_json::Value` Endpoints

| Method | Reason for `serde_json::Value` |
|---|---|
| `torrents().check_cached` | Open-ended map of hashes to dynamic cached status objects (`format=object`). |
| `webdl().check_cached` | Open-ended map of hashes to dynamic cached status objects. |
| `usenet().check_cached` | Open-ended map of hashes to dynamic cached status objects. |
| `integrations().export_*` | Upstream OpenAPI schema defines empty object `{}` with no fixed properties across external cloud providers (1Fichier, Dropbox, Gofile, Google Drive, OneDrive, Pixeldrain). |
| `integrations().oauth_me` | Upstream OpenAPI schema defines empty object `{}` for dynamic user connected OAuth integrations. |

---

## 5. Contract Matrix

| Namespace | Method | Endpoint | Description |
|---|---|---|---|
| General | `GET` | `/v1/api/stats` | Server statistics |
| General | `GET` | `/` | Root server status |
| General | `GET` | `/v1/api/stats/30days` | 30-day stats |
| General | `GET` | `/v1/api/changelogs/json` | Changelogs (JSON) |
| General | `GET` | `/v1/api/changelogs/rss` | Changelogs (RSS XML) |
| General | `GET` | `/v1/api/speedtest` | Speedtest endpoints |
| User | `GET` | `/v1/api/user/me` | Profile & settings |
| User | `GET` | `/v1/api/user/stats` | Usage statistics |
| User | `POST` | `/v1/api/user/refreshtoken` | Refresh API key |
| User | `POST` | `/v1/api/user/addreferral` | Add referral (query param) |
| User | `GET` | `/v1/api/user/getconfirmation` | Confirmation email code |
| User | `GET` | `/v1/api/user/referraldata` | Referral overview |
| User | `GET` | `/v1/api/user/subscriptions` | Subscription list |
| User | `GET` | `/v1/api/user/transactions` | Billing transactions |
| User | `GET` | `/v1/api/user/transaction/pdf` | Invoice PDF |
| User | `PUT` | `/v1/api/user/settings/editsettings` | Update settings |
| User | `DELETE` | `/v1/api/user/deleteme` | Delete account |
| User | `GET` | `/v1/api/user/auth/device/start` | Device auth start |
| User | `POST` | `/v1/api/user/auth/device/token` | Device token exchange |
| Torrents | `POST` | `/v1/api/torrents/createtorrent` | Add torrent (sync) |
| Torrents | `POST` | `/v1/api/torrents/asynccreatetorrent` | Add torrent (async) |
| Torrents | `GET` | `/v1/api/torrents/mylist` | List / get torrents |
| Torrents | `POST` | `/v1/api/torrents/controltorrent` | Control torrents |
| Torrents | `GET` | `/v1/api/torrents/requestdl` | Request download link |
| Torrents | `POST` | `/v1/api/torrents/checkcached` | Check cached status |
| Torrents | `GET` | `/v1/api/torrents/exportdata` | Export magnet / torrent |
| Torrents | `POST` | `/v1/api/torrents/magnettofile` | Magnet to torrent file |
| Torrents | `PUT` | `/v1/api/torrents/edittorrent` | Edit metadata / tags |
| Torrents | `GET` | `/v1/api/torrents/torrentinfo` | Peer & metadata info |
| WebDL | `POST` | `/v1/api/webdl/createwebdownload` | Create web download |
| WebDL | `POST` | `/v1/api/webdl/asynccreatewebdownload` | Async web download |
| WebDL | `GET` | `/v1/api/webdl/mylist` | List / get web downloads |
| WebDL | `POST` | `/v1/api/webdl/controlwebdownload` | Control web download |
| WebDL | `GET` | `/v1/api/webdl/requestdl` | Request download link |
| WebDL | `POST` | `/v1/api/webdl/checkcached` | Check cached status |
| WebDL | `GET` | `/v1/api/webdl/hosters` | List supported hosters |
| WebDL | `PUT` | `/v1/api/webdl/editwebdownload` | Edit metadata / tags |
| Usenet | `POST` | `/v1/api/usenet/createusenetdownload` | Create usenet download |
| Usenet | `POST` | `/v1/api/usenet/asynccreateusenetdownload` | Async usenet download |
| Usenet | `GET` | `/v1/api/usenet/mylist` | List / get usenet downloads |
| Usenet | `POST` | `/v1/api/usenet/controlusenetdownload` | Control usenet download |
| Usenet | `GET` | `/v1/api/usenet/requestdl` | Request download link |
| Usenet | `POST` | `/v1/api/usenet/checkcached` | Check cached status |
| Usenet | `PUT` | `/v1/api/usenet/editusenetdownload` | Edit metadata / tags |
| Usenet | `GET` | `/v1/api/usenet/provider/connection` | News server connection |
| Usenet | `GET` | `/v1/api/usenet/provider/account` | News server account |
| Usenet | `POST` | `/v1/api/usenet/provider/account/resetpw` | Reset account password |
| Queued | `GET` | `/v1/api/queued/getqueued` | List queued items |
| Queued | `POST` | `/v1/api/queued/controlqueued` | Start / delete queued |
| RSS | `POST` | `/v1/api/rss/addrss` | Add RSS feed |
| RSS | `POST` | `/v1/api/rss/controlrss` | Scan / delete / toggle |
| RSS | `POST` | `/v1/api/rss/modifyrss` | Modify RSS feed |
| RSS | `GET` | `/v1/api/rss/getfeeds` | List / get RSS feeds |
| RSS | `GET` | `/v1/api/rss/getfeeditems` | List RSS feed items |
| Notifications | `GET` | `/v1/api/notifications/mynotifications` | List user alerts |
| Notifications | `POST` | `/v1/api/notifications/clear` | Clear all alerts |
| Notifications | `POST` | `/v1/api/notifications/clear/{id}` | Clear one alert |
| Notifications | `POST` | `/v1/api/notifications/test` | Send test alert |
| Notifications | `GET` | `/v1/api/notifications/rss` | Notifications RSS feed |
| Stream | `GET` | `/v1/api/stream/createstream` | Initialize media stream |
| Stream | `GET` | `/v1/api/stream/getstreamdata` | Streaming track data |
| Integrations | `GET` | `/v1/api/integration/jobs` | List cloud export jobs |
| Integrations | `GET` | `/v1/api/integration/job/{job_id}` | Get job status |
| Integrations | `GET` | `/v1/api/integration/jobs/{hash}` | Get jobs by hash |
| Integrations | `DELETE` | `/v1/api/integration/job/{job_id}` | Cancel cloud job |
| Integrations | `POST` | `/v1/api/integration/1fichier` | Export to 1Fichier |
| Integrations | `POST` | `/v1/api/integration/dropbox` | Export to Dropbox |
| Integrations | `POST` | `/v1/api/integration/gofile` | Export to Gofile |
| Integrations | `POST` | `/v1/api/integration/googledrive` | Export to Google Drive |
| Integrations | `POST` | `/v1/api/integration/onedrive` | Export to OneDrive |
| Integrations | `POST` | `/v1/api/integration/pixeldrain` | Export to Pixeldrain |
| Integrations | `GET` | `/v1/api/integration/oauth/me` | User OAuth integrations |
| Integrations | `POST` | `/v1/api/integration/oauth/{p}/register` | Register OAuth tokens |
| Integrations | `DELETE` | `/v1/api/integration/oauth/{p}/unregister` | Unregister OAuth |
| Integrations | `POST` | `/v1/api/integration/oauth/discord/linked_roles` | Sync Discord roles |
| Vendors | `GET` | `/v1/api/vendors/account` | Vendor account details |
| Vendors | `GET` | `/v1/api/vendors/getaccount` | Vendor user details |
| Vendors | `GET` | `/v1/api/vendors/getaccounts` | List vendor users |
| Vendors | `PATCH` | `/v1/api/vendors/refresh` | Refresh vendor user |
| Vendors | `POST` | `/v1/api/vendors/register` | Register vendor |
| Vendors | `POST` | `/v1/api/vendors/registeruser` | Register vendor user |
| Vendors | `DELETE` | `/v1/api/vendors/removeuser` | Remove vendor user |
| Vendors | `PUT` | `/v1/api/vendors/updateaccount` | Update vendor details |

---

## 6. Quality-Gate Results

- `cargo fmt --all --check` &rarr; Passed (0 formatting diffs)
- `cargo check --all-targets --all-features` &rarr; Passed (0 warnings)
- `cargo test --all-targets --all-features` &rarr; Passed (73 tests passed, 0 failed, 0 ignored)
- `cargo clippy --all-targets --all-features -- -D warnings` &rarr; Passed (0 clippy warnings)
- `cargo doc --no-deps` &rarr; Passed (documentation built cleanly)
