use crate::error::{Result, TorBoxError};
use crate::http::HttpClient;
use crate::models::notifications::Notification;

/// Namespace for Notifications operations.
pub struct Notifications<'a> {
    pub(crate) http: &'a HttpClient,
}

impl<'a> Notifications<'a> {
    pub(crate) fn new(http: &'a HttpClient) -> Self {
        Self { http }
    }

    /// Retrieve all notifications for the authenticated user (`GET /v1/api/notifications/mynotifications`).
    #[tracing::instrument(skip(self))]
    pub async fn list(&self) -> Result<Vec<Notification>> {
        self.list_with(false).await
    }

    /// Retrieve all notifications, optionally bypassing the server-side cache
    /// (`GET /v1/api/notifications/mynotifications`).
    #[tracing::instrument(skip(self))]
    pub async fn list_with(&self, bypass_cache: bool) -> Result<Vec<Notification>> {
        let mut url = self.http.url("notifications/mynotifications")?;
        if bypass_cache {
            url.query_pairs_mut().append_pair("bypass_cache", "true");
        }
        let req = self.http.get_url(url);
        self.http.execute_json(req).await
    }

    /// Clear all notifications for the user (`POST /v1/api/notifications/clear`).
    #[tracing::instrument(skip(self))]
    pub async fn clear_all(&self) -> Result<()> {
        let req = self.http.post("notifications/clear")?;
        self.http.execute_empty(req).await
    }

    /// Clear a single notification by its ID (`POST /v1/api/notifications/clear/{id}`).
    #[tracing::instrument(skip(self))]
    pub async fn clear_one(&self, notification_id: &str) -> Result<()> {
        let path = format!("notifications/clear/{notification_id}");
        let req = self.http.post(&path)?;
        self.http.execute_empty(req).await
    }

    /// Send a test notification to verify notification delivery (`POST /v1/api/notifications/test`).
    #[tracing::instrument(skip(self))]
    pub async fn send_test(&self) -> Result<()> {
        let req = self.http.post("notifications/test")?;
        self.http.execute_empty(req).await
    }

    /// Retrieve the user's notification feed as RSS XML (`GET /v1/api/notifications/rss`).
    #[tracing::instrument(skip(self))]
    pub async fn feed_rss(&self) -> Result<String> {
        let token = self.http.api_key().ok_or_else(|| {
            TorBoxError::Config("API key is required to fetch notification RSS feed".to_string())
        })?;

        let mut url = self.http.url("notifications/rss")?;
        url.query_pairs_mut().append_pair("token", token.as_str());
        let req = self.http.get_url(url);
        self.http.execute_text(req).await
    }
}
