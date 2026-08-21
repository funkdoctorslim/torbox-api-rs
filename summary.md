# TorBox Rust SDK Rewrite (`torbox-api-rs`)

## Executive Summary

`torbox-api-rs` has been rewritten from the ground up into a reliable, small, idiomatic Rust SDK strictly aligned with the authoritative TorBox HTTP API (v1).

---

## Key Architectural Highlights

1. **Strict API Contract Alignment & Encoding Correctness**:
   - **Torrent Creation**: Uses multipart field `seed` (replacing legacy incorrect `seed_time`).
   - **Web Downloads (Debrid)**: Implements `application/x-www-form-urlencoded` request bodies as required by TorBox API specification.
   - **Usenet Creation**: Supports multipart with `file` (.nzb bytes) or `link`, and post-processing integer levels.
   - **Vendors**: Implements `application/x-www-form-urlencoded` payloads for `register`, `registeruser`, and `updateaccount`.
   - **Cloud Integrations**: Distinguishes provider-specific credentials (`onefichier_token`, `dropbox_token`, `gofile_token`, `google_token`, `onedrive_token`, `pixeldrain_token`).
   - **Session Token Guards**: Separate, typed authorization for session-token routes (`refreshtoken`, `deleteme`).
   - **RSS Feed Automation**: Fully typed `rss_feed_id` identifier across control, modify, and items endpoints.
   - **Media Streaming**: Implements `GET /v1/api/stream/getstreamdata` query model.
   - **Download Links**: Intercepts HTTP 3xx redirects or parses JSON download URL strings cleanly.

2. **Type Safety & Domain Models**:
   - Strongly typed identifiers (`TorrentId`, `WebDownloadId`, `UsenetId`, `QueuedId`, `RssFeedId`, `FileId`, `JobId`).
   - Sane enum state mappings with non-breaking `Other(String)` fallback variants.
   - Preserves unmapped fields via `extra: BTreeMap<String, serde_json::Value>`.

3. **Secret Safety**:
   - `ApiKey` and `SessionToken` newtypes with redacted `Debug` (`ApiKey([REDACTED])`) and `Display` implementations.
   - `TorBoxClient` debug representation automatically redacts API credentials.

4. **Predictable Error Handling**:
   - Centralized `TorBoxError` enum (`Transport`, `Timeout`, `Config`, `Url`, `Json`, `Api`, `UnexpectedResponse`).
   - Detailed `TorBoxApiError` capturing HTTP status, error codes, and detail strings.
   - Preserves up to 512 bytes of raw response body snippets on unexpected responses for easy debugging.

5. **High-Level Convenience One-Shot Operations**:
   - `client.download_torrent_one_shot` and `client.download_webdl_one_shot`.
   - Configurable polling intervals and timeouts with backoff.
   - Deterministic post-download cleanup reporting (`CleanupStatus::Success`, `CleanupStatus::Failed`, `CleanupStatus::Skipped`).

---

## API Coverage & Contract Mapping

| Namespace | Method | Endpoint | Description | Status |
| :--- | :--- | :--- | :--- | :--- |
| **General** | `GET` | `/v1/api/general/stats` | Server statistics | ✅ Complete |
| **General** | `GET` | `/v1/api/general/status` | Server status | ✅ Complete |
| **General** | `GET` | `/v1/api/general/30days` | 30-day bandwidth stats | ✅ Complete |
| **General** | `GET` | `/v1/api/general/changelogs` | API changelogs | ✅ Complete |
| **General** | `GET` | `/v1/api/general/speedtest` | Speed test file links | ✅ Complete |
| **User** | `GET` | `/v1/api/user/me` | User profile & settings | ✅ Complete |
| **User** | `GET` | `/v1/api/user/stats` | User usage stats | ✅ Complete |
| **User** | `POST` | `/v1/api/user/refreshtoken` | Refresh session token | ✅ Complete |
| **User** | `POST` | `/v1/api/user/addreferral` | Add referral code | ✅ Complete |
| **User** | `GET` | `/v1/api/user/getconfirmation` | Send confirmation code | ✅ Complete |
| **User** | `GET` | `/v1/api/user/referraldata` | Referral data & users | ✅ Complete |
| **User** | `GET` | `/v1/api/user/subscriptions` | User subscription list | ✅ Complete |
| **User** | `GET` | `/v1/api/user/transactions` | Billing transactions | ✅ Complete |
| **User** | `GET` | `/v1/api/user/transaction/pdf`| Transaction invoice PDF | ✅ Complete |
| **User** | `POST` | `/v1/api/user/editsettings` | Update user settings | ✅ Complete |
| **User** | `DELETE`| `/v1/api/user/deleteme` | Delete user account | ✅ Complete |
| **User** | `POST` | `/v1/api/user/device/start` | Start device OAuth flow | ✅ Complete |
| **User** | `POST` | `/v1/api/user/device/token` | Exchange device code | ✅ Complete |
| **Torrents**| `GET` | `/v1/api/torrents/mylist` | List torrents | ✅ Complete |
| **Torrents**| `POST` | `/v1/api/torrents/createtorrent` | Add torrent (sync) | ✅ Complete |
| **Torrents**| `POST` | `/v1/api/torrents/asynccreatetorrent` | Add torrent (async) | ✅ Complete |
| **Torrents**| `POST` | `/v1/api/torrents/controltorrent` | Control / Delete torrent | ✅ Complete |
| **Torrents**| `GET` | `/v1/api/torrents/requestdl` | Request download link | ✅ Complete |
| **Torrents**| `POST` | `/v1/api/torrents/checkcached` | Check cached status | ✅ Complete |
| **Torrents**| `GET` | `/v1/api/torrents/exportdata` | Export .torrent/magnet | ✅ Complete |
| **Torrents**| `POST` | `/v1/api/torrents/magnettofile`| Magnet to .torrent data | ✅ Complete |
| **Torrents**| `PUT` | `/v1/api/torrents/edittorrent` | Edit metadata & tags | ✅ Complete |
| **Torrents**| `GET` | `/v1/api/torrents/torrentinfo` | Torrent info & peers | ✅ Complete |
| **WebDL** | `POST` | `/v1/api/webdl/createwebdownload` | Create web download | ✅ Complete |
| **WebDL** | `POST` | `/v1/api/webdl/asynccreatewebdownload` | Async web download | ✅ Complete |
| **WebDL** | `GET` | `/v1/api/webdl/mylist` | List web downloads | ✅ Complete |
| **WebDL** | `POST` | `/v1/api/webdl/controlwebdownload` | Delete web download | ✅ Complete |
| **WebDL** | `GET` | `/v1/api/webdl/requestdl` | Request download link | ✅ Complete |
| **WebDL** | `POST` | `/v1/api/webdl/checkcached` | Check cached status | ✅ Complete |
| **WebDL** | `GET` | `/v1/api/webdl/hosters` | List supported hosters | ✅ Complete |
| **WebDL** | `PUT` | `/v1/api/webdl/editwebdownload` | Edit metadata & tags | ✅ Complete |
| **Usenet** | `POST` | `/v1/api/usenet/createusenetdownload` | Create NZB download | ✅ Complete |
| **Usenet** | `POST` | `/v1/api/usenet/asynccreateusenetdownload` | Async NZB download | ✅ Complete |
| **Usenet** | `GET` | `/v1/api/usenet/mylist` | List usenet downloads | ✅ Complete |
| **Usenet** | `POST` | `/v1/api/usenet/controlusenetdownload` | Control usenet download| ✅ Complete |
| **Usenet** | `GET` | `/v1/api/usenet/requestdl` | Request download link | ✅ Complete |
| **Usenet** | `POST` | `/v1/api/usenet/checkcached` | Check cached status | ✅ Complete |
| **Usenet** | `PUT` | `/v1/api/usenet/editusenetdownload` | Edit metadata & tags | ✅ Complete |
| **Usenet** | `GET` | `/v1/api/usenet/provider/connection` | News server connection | ✅ Complete |
| **Usenet** | `GET` | `/v1/api/usenet/provider/account` | News server account | ✅ Complete |
| **Usenet** | `POST` | `/v1/api/usenet/provider/account/resetpw` | Reset account password | ✅ Complete |
| **Queued** | `GET` | `/v1/api/queued/getqueued` | List queued downloads | ✅ Complete |
| **Queued** | `POST` | `/v1/api/queued/controlqueued` | Start / Delete queued | ✅ Complete |
| **RSS** | `POST` | `/v1/api/rss/addrss` | Add RSS feed | ✅ Complete |
| **RSS** | `POST` | `/v1/api/rss/controlrss` | Scan / Delete / Toggle | ✅ Complete |
| **RSS** | `POST` | `/v1/api/rss/modifyrss` | Modify RSS feed | ✅ Complete |
| **RSS** | `GET` | `/v1/api/rss/getfeeds` | List RSS feeds | ✅ Complete |
| **RSS** | `GET` | `/v1/api/rss/getfeeditems` | List RSS feed items | ✅ Complete |
| **Notifications** | `GET` | `/v1/api/notifications/mynotifications` | List user notifications| ✅ Complete |
| **Notifications** | `POST`| `/v1/api/notifications/clear` | Clear all notifications| ✅ Complete |
| **Notifications** | `POST`| `/v1/api/notifications/clear/{id}` | Clear one notification | ✅ Complete |
| **Notifications** | `POST`| `/v1/api/notifications/test` | Send test alert | ✅ Complete |
| **Notifications** | `GET` | `/v1/api/notifications/rss` | Notifications RSS XML | ✅ Complete |
| **Stream** | `GET` | `/v1/api/stream/createstream` | Initialize media stream| ✅ Complete |
| **Stream** | `GET` | `/v1/api/stream/getstreamdata`| Stream track metadata | ✅ Complete |
| **Integrations**| `GET` | `/v1/api/integration/jobs` | List cloud jobs | ✅ Complete |
| **Integrations**| `GET` | `/v1/api/integration/job/{job_id}`| Get job details | ✅ Complete |
| **Integrations**| `GET` | `/v1/api/integration/jobs/{hash}` | Get jobs by hash | ✅ Complete |
| **Integrations**| `DELETE`| `/v1/api/integration/job/{job_id}`| Cancel job | ✅ Complete |
| **Integrations**| `POST` | `/v1/api/integration/1fichier` | Export to 1Fichier | ✅ Complete |
| **Integrations**| `POST` | `/v1/api/integration/dropbox` | Export to Dropbox | ✅ Complete |
| **Integrations**| `POST` | `/v1/api/integration/gofile` | Export to Gofile | ✅ Complete |
| **Integrations**| `POST` | `/v1/api/integration/googledrive` | Export to Google Drive | ✅ Complete |
| **Integrations**| `POST` | `/v1/api/integration/onedrive` | Export to OneDrive | ✅ Complete |
| **Integrations**| `POST` | `/v1/api/integration/pixeldrain`| Export to Pixeldrain | ✅ Complete |
| **Integrations**| `GET` | `/v1/api/integration/oauth/me` | List connected OAuth | ✅ Complete |
| **Integrations**| `POST` | `/v1/api/integration/oauth/{p}/register` | Register OAuth tokens | ✅ Complete |
| **Integrations**| `DELETE`| `/v1/api/integration/oauth/{p}/unregister` | Unregister OAuth | ✅ Complete |
| **Integrations**| `POST` | `/v1/api/integration/oauth/discord/linked_roles` | Sync Discord roles | ✅ Complete |
| **Vendors** | `GET` | `/v1/api/vendors/account` | Vendor account details | ✅ Complete |
| **Vendors** | `GET` | `/v1/api/vendors/getaccount` | Get vendor user | ✅ Complete |
| **Vendors** | `GET` | `/v1/api/vendors/getaccounts` | List vendor users | ✅ Complete |
| **Vendors** | `PATCH`| `/v1/api/vendors/refresh` | Refresh vendor users | ✅ Complete |
| **Vendors** | `POST` | `/v1/api/vendors/register` | Register vendor | ✅ Complete |
| **Vendors** | `POST` | `/v1/api/vendors/registeruser` | Register vendor user | ✅ Complete |
| **Vendors** | `DELETE`| `/v1/api/vendors/removeuser` | Remove vendor user | ✅ Complete |
| **Vendors** | `PUT` | `/v1/api/vendors/updateaccount`| Update vendor details | ✅ Complete |
