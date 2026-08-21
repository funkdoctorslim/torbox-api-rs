use serde::Serialize;

use crate::error::Result;
use crate::http::HttpClient;
use crate::models::id::RssFeedId;
use crate::models::rss::{AddRssRequest, ModifyRssRequest, RssControlAction, RssFeed, RssFeedItem};

/// Namespace for RSS feed operations.
pub struct Rss<'a> {
    pub(crate) http: &'a HttpClient,
}

impl<'a> Rss<'a> {
    pub(crate) fn new(http: &'a HttpClient) -> Self {
        Self { http }
    }

    /// Add a new RSS feed to the account (`POST /v1/api/rss/addrss`).
    #[tracing::instrument(skip(self, req))]
    pub async fn add(&self, req: AddRssRequest) -> Result<()> {
        let http_req = self.http.post("rss/addrss")?.json(&req);
        self.http.execute_empty(http_req).await
    }

    /// Control an RSS feed (update, delete, resume, pause) (`POST /v1/api/rss/controlrss`).
    ///
    /// Sends `rss_feed_id` and the documented operation value.
    #[tracing::instrument(skip(self))]
    pub async fn control(&self, rss_feed_id: RssFeedId, action: RssControlAction) -> Result<()> {
        #[derive(Serialize)]
        struct ControlRssReq {
            rss_feed_id: u64,
            operation: RssControlAction,
        }

        let http_req = self.http.post("rss/controlrss")?.json(&ControlRssReq {
            rss_feed_id: rss_feed_id.get(),
            operation: action,
        });
        self.http.execute_empty(http_req).await
    }

    /// Modify settings for an existing RSS feed (`POST /v1/api/rss/modifyrss`).
    #[tracing::instrument(skip(self, req))]
    pub async fn modify(&self, req: ModifyRssRequest) -> Result<()> {
        let http_req = self.http.post("rss/modifyrss")?.json(&req);
        self.http.execute_empty(http_req).await
    }

    /// Retrieve all configured RSS feeds, or a specific feed (`GET /v1/api/rss/getfeeds`).
    #[tracing::instrument(skip(self))]
    pub async fn list(&self, id: Option<RssFeedId>) -> Result<Vec<RssFeed>> {
        let mut url = self.http.url("rss/getfeeds")?;
        if let Some(feed_id) = id {
            url.query_pairs_mut()
                .append_pair("id", &feed_id.get().to_string());
        }
        let req = self.http.get_url(url);
        self.http.execute_json(req).await
    }

    /// Retrieve a single RSS feed by ID (`GET /v1/api/rss/getfeeds?id=...`).
    ///
    /// TorBox documents this endpoint as returning an array even when `id` is supplied.
    #[tracing::instrument(skip(self))]
    pub async fn get(&self, id: RssFeedId) -> Result<Option<RssFeed>> {
        let list = self.list(Some(id)).await?;
        Ok(list.into_iter().find(|f| f.id == id))
    }

    /// Retrieve items downloaded or found by a specific RSS feed (`GET /v1/api/rss/getfeeditems`).
    #[tracing::instrument(skip(self))]
    pub async fn items(&self, rss_feed_id: RssFeedId) -> Result<Vec<RssFeedItem>> {
        let mut url = self.http.url("rss/getfeeditems")?;
        url.query_pairs_mut()
            .append_pair("rss_feed_id", &rss_feed_id.get().to_string());
        let req = self.http.get_url(url);
        self.http.execute_json(req).await
    }
}
