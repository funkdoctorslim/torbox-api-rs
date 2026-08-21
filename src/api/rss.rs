use crate::client::TorBoxClient;
use crate::error::{TorBoxError, Result};
use crate::models::{ApiResponse, rss::*};
use serde::Serialize;
use typed_builder::TypedBuilder;

/// Request payload for adding an RSS feed.
#[derive(Debug, Clone, Serialize, TypedBuilder)]
pub struct AddRssFeedRequest {
    pub url: String,
    pub name: String,
    #[builder(default, setter(into, strip_option))]
    pub do_regex: Option<String>,
    #[builder(default, setter(into, strip_option))]
    pub dont_regex: Option<String>,
    #[builder(default, setter(strip_option))]
    pub dont_older_than: Option<i64>,
    #[builder(default, setter(strip_option))]
    pub pass_check: Option<bool>,
    #[builder(default, setter(strip_option))]
    pub scan_interval: Option<i64>,
    #[builder(default, setter(into, strip_option))]
    pub rss_type: Option<String>,
    #[builder(default, setter(strip_option))]
    pub torrent_seeding: Option<i64>,
}

/// Request payload for modifying an RSS feed.
#[derive(Debug, Clone, Serialize, TypedBuilder)]
pub struct ModifyRssFeedRequest {
    pub rss_id: u64,
    #[builder(default, setter(into, strip_option))]
    pub url: Option<String>,
    #[builder(default, setter(into, strip_option))]
    pub name: Option<String>,
    #[builder(default, setter(into, strip_option))]
    pub do_regex: Option<String>,
    #[builder(default, setter(into, strip_option))]
    pub dont_regex: Option<String>,
}

/// Namespace for RSS operations.
pub struct Rss<'a> {
    client: &'a TorBoxClient,
}

impl<'a> Rss<'a> {
    pub(crate) fn new(client: &'a TorBoxClient) -> Self {
        Self { client }
    }

    /// Add RSS Feed.
    #[tracing::instrument(skip(self, req))]
    pub async fn add_rss_feed(&self, req: AddRssFeedRequest) -> Result<RssFeed> {
        let url = self.client.base_url().join("rss/addrss")?;
        let response = self.client.reqwest_client().post(url).json(&req).send().await?;
        let status = response.status();
        let body: ApiResponse<RssFeed> = response.json().await?;
        if !body.success {
            return Err(TorBoxError::Api {
                status: status.as_u16(),
                message: body.error_message(),
            });
        }
        body.data.ok_or_else(|| TorBoxError::Api {
            status: status.as_u16(),
            message: "Missing RSS feed payload".to_string(),
        })
    }

    /// Control RSS Feed (pause, resume, delete).
    #[tracing::instrument(skip(self))]
    pub async fn control_rss_feed(&self, rss_id: u64, operation: &str) -> Result<()> {
        let url = self.client.base_url().join("rss/controlrss")?;
        #[derive(Serialize)]
        struct ControlReq<'a> {
            rss_id: u64,
            operation: &'a str,
        }
        let response = self.client.reqwest_client().post(url).json(&ControlReq { rss_id, operation }).send().await?;
        let status = response.status();
        let body: ApiResponse<serde_json::Value> = response.json().await?;
        if !body.success {
            return Err(TorBoxError::Api {
                status: status.as_u16(),
                message: body.error_message(),
            });
        }
        Ok(())
    }

    /// Modify RSS Feed.
    #[tracing::instrument(skip(self, req))]
    pub async fn modify_rss_feed(&self, req: ModifyRssFeedRequest) -> Result<()> {
        let url = self.client.base_url().join("rss/modifyrss")?;
        let response = self.client.reqwest_client().post(url).json(&req).send().await?;
        let status = response.status();
        let body: ApiResponse<serde_json::Value> = response.json().await?;
        if !body.success {
            return Err(TorBoxError::Api {
                status: status.as_u16(),
                message: body.error_message(),
            });
        }
        Ok(())
    }

    /// Get all RSS Feeds.
    #[tracing::instrument(skip(self))]
    pub async fn get_feeds(&self) -> Result<Vec<RssFeed>> {
        let url = self.client.base_url().join("rss/getfeeds")?;
        let response = self.client.reqwest_client().get(url).send().await?;
        let status = response.status();
        let body: ApiResponse<Vec<RssFeed>> = response.json().await?;
        if !body.success {
            return Err(TorBoxError::Api {
                status: status.as_u16(),
                message: body.error_message(),
            });
        }
        Ok(body.data.unwrap_or_default())
    }

    /// Get RSS Feed Items.
    #[tracing::instrument(skip(self))]
    pub async fn get_feed_items(&self, rss_id: u64) -> Result<Vec<RssFeedItem>> {
        let mut url = self.client.base_url().join("rss/getfeeditems")?;
        url.query_pairs_mut().append_pair("rss_id", &rss_id.to_string());
        let response = self.client.reqwest_client().get(url).send().await?;
        let status = response.status();
        let body: ApiResponse<Vec<RssFeedItem>> = response.json().await?;
        if !body.success {
            return Err(TorBoxError::Api {
                status: status.as_u16(),
                message: body.error_message(),
            });
        }
        Ok(body.data.unwrap_or_default())
    }
}
