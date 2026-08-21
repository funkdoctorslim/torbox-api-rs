use serde::Serialize;

use crate::error::Result;
use crate::http::HttpClient;
use crate::models::queued::{ListQueuedOptions, QueuedAction, QueuedControlTarget, QueuedItem};

/// Namespace for Queued Download operations.
pub struct Queued<'a> {
    pub(crate) http: &'a HttpClient,
}

impl<'a> Queued<'a> {
    pub(crate) fn new(http: &'a HttpClient) -> Self {
        Self { http }
    }

    /// Retrieve items currently in the download queue (`GET /v1/api/queued/getqueued`).
    #[tracing::instrument(skip(self))]
    pub async fn list(&self, opts: ListQueuedOptions) -> Result<Vec<QueuedItem>> {
        let mut url = self.http.url("queued/getqueued")?;
        {
            let mut pairs = url.query_pairs_mut();
            if let Some(id) = opts.id {
                pairs.append_pair("id", &id.get().to_string());
            }
            if let Some(item_type) = opts.item_type {
                pairs.append_pair("type", item_type.as_str());
            }
            if let Some(bypass) = opts.bypass_cache {
                pairs.append_pair("bypass_cache", &bypass.to_string());
            }
            if let Some(offset) = opts.offset {
                pairs.append_pair("offset", &offset.to_string());
            }
            if let Some(limit) = opts.limit {
                pairs.append_pair("limit", &limit.to_string());
            }
        }

        let req = self.http.get_url(url);
        self.http.execute_json(req).await
    }

    /// Control queued download items (e.g. start or delete) (`POST /v1/api/queued/controlqueued`).
    #[tracing::instrument(skip(self))]
    pub async fn control(&self, target: QueuedControlTarget, action: QueuedAction) -> Result<()> {
        #[derive(Serialize)]
        struct ControlReq {
            #[serde(skip_serializing_if = "Option::is_none")]
            queued_id: Option<u64>,
            operation: QueuedAction,
            #[serde(skip_serializing_if = "Option::is_none")]
            all: Option<bool>,
        }

        let (queued_id, all) = match target {
            QueuedControlTarget::Id(id) => (Some(id.get()), None),
            QueuedControlTarget::All => (None, Some(true)),
        };

        let req = self.http.post("queued/controlqueued")?.json(&ControlReq {
            queued_id,
            operation: action,
            all,
        });
        self.http.execute_empty(req).await
    }
}
