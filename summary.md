# TorBox Rust SDK Second-Pass Correctness Audit Report (`torbox-api-rs`)

## Executive Summary

A comprehensive second-pass audit and correctness fix of `torbox-api-rs` has been completed. All endpoint contracts were verified directly against the authoritative TorBox OpenAPI v1 specification (`https://api.torbox.app/openapi.json` / `api-docs/openapi.json`) and Postman collection samples (`api-docs/Main API.postman_collection-updated.json`).

All application-level convenience workflows (`download_torrent_one_shot`, `download_webdl_one_shot`, `OneShotOptions`, `OneShotDownload`, `CleanupStatus`) were completely removed to keep the library strictly focused on primitive TorBox API operations.

---

## Contract Matrix & Verified Endpoint Mappings

| Namespace | Rust Method | HTTP Method | Exact API Path | Auth | Query Parameters | Body Encoding | Body Fields | Response `data` Shape |
|---|---|---|---|---|---|---|---|---|
| General | `stats()` | GET | `/v1/api/stats` | None | None | None | None | Object (`Stats`: `total_users`, `total_servers`, etc.) |
| General | `thirty_day_stats()` | GET | `/v1/api/stats/30days` | None | None | None | None | Object (`ThirtyDayStats`) |
| General | `status()` | GET | `/` | None | None | None | None | Null (`success: true`) |
| General | `changelogs_json()` | GET | `/v1/api/changelogs/json` | None | None | None | None | Array of objects (`Vec<ChangelogEntry>`) |
| General | `changelogs_rss()` | GET | `/v1/api/changelogs/rss` | None | None | None | None | Raw String (XML RSS text) |
| General | `speedtest(opts)` | GET | `/v1/api/speedtest` | None | `user_ip`, `region`, `test_length` | None | None | Array of objects (`Vec<SpeedtestFile>`) |
| User | `me(include_settings)` | GET | `/v1/api/user/me` | Bearer | `settings` (bool) | None | None | Object (`UserProfile`) |
| User | `stats(opts)` | GET | `/v1/api/user/stats` | Bearer | `general`, `bandwidth`, `bandwidth_grouping` | None | None | Object (`UserStats` with nested `general` & `bandwidth`) |
| User | `refresh_token(session_token)` | POST | `/v1/api/user/refreshtoken` | Bearer | None | JSON | `session_token` | String (new API key) |
| User | `add_referral(code)` | POST | `/v1/api/user/addreferral` | Bearer | `referral` (string) | None | None | Null (`success: true`) |
| User | `get_confirmation()` | GET | `/v1/api/user/getconfirmation` | Bearer | None | None | None | Null (`success: true`) |
| User | `referral_data()` | GET | `/v1/api/user/referraldata` | Bearer | None | None | None | Object (`ReferralData`) |
| User | `subscriptions()` | GET | `/v1/api/user/subscriptions` | Bearer | None | None | None | Array of objects (`Vec<UserSubscription>`) |
| User | `transactions()` | GET | `/v1/api/user/transactions` | Bearer | None | None | None | Array of objects (`Vec<UserTransaction>`) |
| User | `transaction_pdf(id)` | GET | `/v1/api/user/transaction/pdf` | Bearer | `transaction_id` | None | None | Raw Bytes (PDF binary) |
| User | `edit_settings(settings)` | PUT | `/v1/api/user/settings/editsettings` | Bearer | None | JSON | `UserSettings` (`BaseSettingsModel`) | Null (`success: true`) |
| User | `delete_account(session_token, code)` | DELETE | `/v1/api/user/deleteme` | Bearer | None | JSON | `session_token`, `confirmation_code` | Null (`success: true`) |
| User | `device_auth_start(app)` | GET | `/v1/api/user/auth/device/start` | None | `app` | None | None | Object (`DeviceAuthStartResponse`) |
| User | `device_auth_token(device_code)` | POST | `/v1/api/user/auth/device/token` | None | None | JSON | `device_code` | Object (`DeviceTokenResponse`) |
| Torrents | `create(req)` | POST | `/v1/api/torrents/createtorrent` | Bearer | None | multipart/form-data | `file` or `magnet`, `seed`, `allow_zip`, `name`, `as_queued`, `add_only_if_cached` | Object (`CreateTorrentResponse`) |
| Torrents | `async_create(req)` | POST | `/v1/api/torrents/asynccreatetorrent` | Bearer | None | multipart/form-data | `file` or `magnet`, `seed`, `allow_zip`, `name`, `as_queued`, `add_only_if_cached` | Null (`success: true`, `data: null`) |
| Torrents | `control(target, action)` | POST | `/v1/api/torrents/controltorrent` | Bearer | None | JSON | `torrent_id`, `operation`, `all` | Null (`success: true`) |
| Torrents | `request_download(id, opts)` | GET | `/v1/api/torrents/requestdl` | None (token query) | `token`, `torrent_id`, `file_id`, `zip_link`, `user_ip`, `redirect`, `append_name` | None | None | String (URL) or 3xx Redirect Location |
| Torrents | `list(opts)` | GET | `/v1/api/torrents/mylist` | Bearer | `bypass_cache`, `offset`, `limit` | None | None | Array of objects (`Vec<Torrent>`) |
| Torrents | `get(id, bypass_cache)` | GET | `/v1/api/torrents/mylist` | Bearer | `id`, `bypass_cache` | None | None | Object (`Torrent`) |
| Torrents | `check_cached(hashes, list_files)` | POST | `/v1/api/torrents/checkcached` | Bearer | `format=object`, `list_files` | JSON | `hashes` | Object (Hash -> Cache Info) |
| Torrents | `export_magnet(id)` | GET | `/v1/api/torrents/exportdata` | Bearer | `torrent_id`, `type=magnet` | None | None | String (magnet URI) |
| Torrents | `export_torrent_file(id)` | GET | `/v1/api/torrents/exportdata` | Bearer | `torrent_id`, `type=file` | None | None | Raw Bytes (`.torrent` binary file) |
| Torrents | `magnet_to_file(magnet)` | POST | `/v1/api/torrents/magnettofile` | None | None | JSON | `magnet` | Raw Bytes (`.torrent` binary file) |
| Torrents | `edit(req)` | PUT | `/v1/api/torrents/edittorrent` | Bearer | None | JSON | `torrent_id`, `name`, `tags`, `alternative_hashes`, `airlocked` | Null (`success: true`) |
| Torrents | `info(hash, timeout, cache_lookup)` | GET | `/v1/api/torrents/torrentinfo` | None | `hash`, `timeout`, `use_cache_lookup` | None | None | Object (`TorrentInfo`) |
| WebDl | `create(req)` | POST | `/v1/api/webdl/createwebdownload` | Bearer | None | application/x-www-form-urlencoded | `link`, `password`, `name`, `as_queued`, `add_only_if_cached` | Object (`CreateWebDownloadResponse`) |
| WebDl | `async_create(req)` | POST | `/v1/api/webdl/asynccreatewebdownload` | Bearer | None | application/x-www-form-urlencoded | `link`, `password`, `name`, `as_queued`, `add_only_if_cached` | Null (`success: true`, `data: null`) |
| WebDl | `control(target, action)` | POST | `/v1/api/webdl/controlwebdownload` | Bearer | None | JSON | `webdl_id`, `operation`, `all` | Null (`success: true`) |
| WebDl | `request_download(id, opts)` | GET | `/v1/api/webdl/requestdl` | None (token query) | `token`, `web_id`, `file_id`, `zip_link`, `user_ip`, `redirect`, `append_name` | None | None | String (URL) or 3xx Redirect Location |
| WebDl | `list(opts)` | GET | `/v1/api/webdl/mylist` | Bearer | `bypass_cache`, `offset`, `limit` | None | None | Array of objects (`Vec<WebDownload>`) |
| WebDl | `get(id, bypass_cache)` | GET | `/v1/api/webdl/mylist` | Bearer | `id`, `bypass_cache` | None | None | Object (`WebDownload`) |
| WebDl | `check_cached(hashes, list_files)` | POST | `/v1/api/webdl/checkcached` | Bearer | `format=object`, `list_files` | JSON | `hashes` | Object (Hash -> Cache Info) |
| WebDl | `hosters()` | GET | `/v1/api/webdl/hosters` | None | None | None | None | Array of objects (`Vec<HosterInfo>`) |
| WebDl | `edit(req)` | PUT | `/v1/api/webdl/editwebdownload` | Bearer | None | JSON | `webdl_id`, `name`, `tags`, `alternative_hashes`, `airlocked` | Null (`success: true`) |
| Usenet | `create(req)` | POST | `/v1/api/usenet/createusenetdownload` | Bearer | None | multipart/form-data | `link` or `file`, `name`, `password`, `post_processing`, `as_queued`, `add_only_if_cached` | Object (`CreateUsenetResponse`) |
| Usenet | `async_create(req)` | POST | `/v1/api/usenet/asynccreateusenetdownload` | Bearer | None | multipart/form-data | `link` or `file`, `name`, `password`, `post_processing`, `as_queued`, `add_only_if_cached` | Null (`success: true`, `data: null`) |
| Usenet | `control(target, action)` | POST | `/v1/api/usenet/controlusenetdownload` | Bearer | None | JSON | `usenet_id`, `operation`, `all` | Null (`success: true`) |
| Usenet | `request_download(id, opts)` | GET | `/v1/api/usenet/requestdl` | None (token query) | `token`, `usenet_id`, `file_id`, `zip_link`, `user_ip`, `redirect`, `append_name` | None | None | String (URL) or 3xx Redirect Location |
| Usenet | `list(opts)` | GET | `/v1/api/usenet/mylist` | Bearer | `bypass_cache`, `offset`, `limit` | None | None | Array of objects (`Vec<UsenetDownload>`) |
| Usenet | `get(id, bypass_cache)` | GET | `/v1/api/usenet/mylist` | Bearer | `id`, `bypass_cache` | None | None | Object (`UsenetDownload`) |
| Usenet | `check_cached(hashes, list_files)` | POST | `/v1/api/usenet/checkcached` | Bearer | `format=object`, `list_files` | JSON | `hashes` | Object (Hash -> Cache Info) |
| Usenet | `edit(req)` | PUT | `/v1/api/usenet/editusenetdownload` | Bearer | None | JSON | `usenet_download_id`, `name`, `tags`, `alternative_hashes`, `airlocked` | Null (`success: true`) |
| Usenet | `provider_connection()` | GET | `/v1/api/usenet/provider/connection` | None | None | None | None | Object (`UsenetConnectionInfo`) |
| Usenet | `provider_account()` | GET | `/v1/api/usenet/provider/account` | Bearer | None | None | None | Object (`UsenetAccountInfo`) |
| Usenet | `provider_reset_password()` | POST | `/v1/api/usenet/provider/account/resetpw` | Bearer | None | None | None | Object (`UsenetResetPasswordResponse`) |
| Queued | `list(opts)` | GET | `/v1/api/queued/getqueued` | Bearer | `bypass_cache`, `id`, `offset`, `limit`, `type` | None | None | Array of objects (`Vec<QueuedItem>`) |
| Queued | `control(target, action)` | POST | `/v1/api/queued/controlqueued` | Bearer | None | JSON | `queued_id`, `operation`, `all` | Null (`success: true`) |
| RSS | `add(req)` | POST | `/v1/api/rss/addrss` | Bearer | None | JSON | `AddRssRequest` | Null (`success: true`) |
| RSS | `control(id, action)` | POST | `/v1/api/rss/controlrss` | Bearer | None | JSON | `rss_feed_id`, `operation` | Null (`success: true`) |
| RSS | `modify(req)` | POST | `/v1/api/rss/modifyrss` | Bearer | None | JSON | `ModifyRssRequest` | Null (`success: true`) |
| RSS | `list(id)` | GET | `/v1/api/rss/getfeeds` | Bearer | `id` | None | None | Array of objects (`Vec<RssFeed>`) |
| RSS | `items(feed_id)` | GET | `/v1/api/rss/getfeeditems` | Bearer | `rss_feed_id` | None | None | Array of objects (`Vec<RssFeedItem>`) |
| Notifications | `list()` | GET | `/v1/api/notifications/mynotifications` | Bearer | None | None | None | Array of objects (`Vec<Notification>`) |
| Notifications | `clear_all()` | POST | `/v1/api/notifications/clear` | Bearer | None | None | None | Null (`success: true`) |
| Notifications | `clear_one(id)` | POST | `/v1/api/notifications/clear/{id}` | Bearer | Path: `id` | None | None | Null (`success: true`) |
| Notifications | `send_test()` | POST | `/v1/api/notifications/test` | Bearer | None | None | None | Null (`success: true`) |
| Notifications | `feed_rss()` | GET | `/v1/api/notifications/rss` | None (token query) | `token` | None | None | Raw String (XML RSS text) |
| Stream | `create_stream(id, opts)` | GET | `/v1/api/stream/createstream` | Bearer | `id`, `file_id`, `type`, `chosen_subtitle_index`, etc. | None | None | Object (`StreamDetails`) |
| Stream | `get_stream_data(presigned_token, opts)` | GET | `/v1/api/stream/getstreamdata` | Bearer (token query) | `token`, `presigned_token`, `chosen_subtitle_index`, etc. | None | None | Object (`StreamInfo`) |
| Integrations | `list_jobs()` | GET | `/v1/api/integration/jobs` | Bearer | None | None | None | Array of objects (`Vec<IntegrationJob>`) |
| Integrations | `get_job(id)` | GET | `/v1/api/integration/job/{job_id}` | Bearer | Path: `job_id` | None | None | Object (`IntegrationJob`) |
| Integrations | `get_jobs_by_hash(hash)` | GET | `/v1/api/integration/jobs/{hash}` | Bearer | Path: `hash` | None | None | Array of objects (`Vec<IntegrationJob>`) |
| Integrations | `cancel_job(id)` | DELETE | `/v1/api/integration/job/{job_id}` | Bearer | Path: `job_id` | None | None | Null (`success: true`) |
| Integrations | `export_1fichier(req)` | POST | `/v1/api/integration/1fichier` | Bearer | None | JSON | `ExportTo1FichierRequest` | Object |
| Integrations | `export_dropbox(req)` | POST | `/v1/api/integration/dropbox` | Bearer | None | JSON | `ExportToDropboxRequest` | Object |
| Integrations | `export_gofile(req)` | POST | `/v1/api/integration/gofile` | Bearer | None | JSON | `ExportToGofileRequest` | Object |
| Integrations | `export_google_drive(req)` | POST | `/v1/api/integration/googledrive` | Bearer | None | JSON | `ExportToGoogleDriveRequest` | Object |
| Integrations | `export_onedrive(req)` | POST | `/v1/api/integration/onedrive` | Bearer | None | JSON | `ExportToOneDriveRequest` | Object |
| Integrations | `export_pixeldrain(req)` | POST | `/v1/api/integration/pixeldrain` | Bearer | None | JSON | `ExportToPixeldrainRequest` | Object |
| Integrations | `oauth_me()` | GET | `/v1/api/integration/oauth/me` | Bearer | None | None | None | Object |
| Integrations | `oauth_register(provider, req)` | POST | `/v1/api/integration/oauth/{provider}/register` | Bearer | Path: `provider` | JSON | `OAuthRegisterRequest` | Null (`success: true`) |
| Integrations | `oauth_unregister(provider)` | DELETE | `/v1/api/integration/oauth/{provider}/unregister` | Bearer | Path: `provider` | None | None | Null (`success: true`) |
| Integrations | `discord_linked_roles(req)` | POST | `/v1/api/integration/oauth/discord/linked_roles` | Bearer | None | JSON | `DiscordLinkedRolesRequest` | Null (`success: true`) |
| Vendors | `get_account()` | GET | `/v1/api/vendors/account` | Bearer | None | None | None | Object (`VendorAccount`) |
| Vendors | `get_user_account(user_auth_id)` | GET | `/v1/api/vendors/getaccount` | Bearer | `user_auth_id` | None | None | Object (`VendorUser`) |
| Vendors | `list_accounts()` | GET | `/v1/api/vendors/getaccounts` | Bearer | None | None | None | Array of objects (`Vec<VendorUser>`) |
| Vendors | `refresh()` | PATCH | `/v1/api/vendors/refresh` | Bearer | None | None | None | Null (`success: true`) |
| Vendors | `register(req)` | POST | `/v1/api/vendors/register` | Bearer | None | application/x-www-form-urlencoded | `vendor_name`, `vendor_url` | Null (`success: true`) |
| Vendors | `register_user(req)` | POST | `/v1/api/vendors/registeruser` | Bearer | None | application/x-www-form-urlencoded | `user_email` | Null (`success: true`) |
| Vendors | `remove_user(user_auth_id)` | DELETE | `/v1/api/vendors/removeuser` | Bearer | `user_auth_id` | None | None | Null (`success: true`) |
| Vendors | `update_account(req)` | PUT | `/v1/api/vendors/updateaccount` | Bearer | None | application/x-www-form-urlencoded | `vendor_name`, `vendor_url` | Null (`success: true`) |

---

## Key Correctness Fixes Implemented

1. **General Namespace Corrections**:
   - Mapped `/v1/api/stats`, root status `GET /` (`https://api.torbox.app/`), `/v1/api/stats/30days`, `/v1/api/changelogs/json`, `/v1/api/changelogs/rss`, and `/v1/api/speedtest`.
2. **User Namespace Corrections**:
   - `add_referral`: uses query parameter `referral` with empty POST body.
   - `device_auth_start`: `GET /v1/api/user/auth/device/start?app=...`.
   - `device_auth_token`: `POST /v1/api/user/auth/device/token` with JSON `{"device_code": "..."}`.
   - `edit_settings`: `PUT /v1/api/user/settings/editsettings`.
   - `refresh_token`: returns new API key string directly wrapped in `ApiKey`.
   - `stats`: returns nested `general` and `bandwidth` models.
3. **Async Creation Null Semantics**:
   - `asynccreatetorrent`, `asynccreatewebdownload`, and `asynccreateusenetdownload` return `Result<()>` via `execute_empty()`, matching the API's `data: null` response.
4. **Export Data & Magnet-to-File**:
   - `export_magnet(id)` returns `Result<String>`.
   - `export_torrent_file(id)` returns `Result<Vec<u8>>`.
   - `magnet_to_file(magnet)` returns `Result<Vec<u8>>`.
5. **Secret Redaction & Tracing Safety**:
   - Redacted `Debug` implementations for `ApiKey`, `SessionToken`, `OAuthToken`, `UserSettings`, `DeviceTokenResponse`, `CreateWebDownloadRequest`, `CreateUsenetRequest`, `UsenetResetPasswordResponse`, and all cloud export request structs.
   - Applied `#[tracing::instrument(skip(...))]` across all sensitive methods.
   - Protected client construction against HTTP header injection/panics.
6. **Download Link & Redirect Handling**:
   - `execute_download_link()` strictly handles 3xx redirects via `Location` header or parses valid string JSON envelopes, returning `TorBoxError::UnexpectedResponse` on unexpected responses.
7. **Complete Quality Gates**:
   - 100% deterministic mock test suite (62 tests across 13 test files).
   - Zero clippy warnings with `-D warnings`.
   - GitHub Actions CI workflow configured in `.github/workflows/ci.yml`.
