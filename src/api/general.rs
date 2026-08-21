use crate::error::Result;
use crate::http::HttpClient;
use crate::models::general::{
    ChangelogEntry, SpeedtestFile, SpeedtestOptions, Stats, ThirtyDayStats,
};

/// Namespace for General API operations.
pub struct General<'a> {
    pub(crate) http: &'a HttpClient,
}

impl<'a> General<'a> {
    pub(crate) fn new(http: &'a HttpClient) -> Self {
        Self { http }
    }

    /// Retrieve real-time server operational statistics (`GET /v1/api/general/stats`).
    #[tracing::instrument(skip(self))]
    pub async fn stats(&self) -> Result<Stats> {
        let req = self.http.get("general/stats")?;
        self.http.execute_json(req).await
    }

    /// Retrieve current server health status (`GET /v1/api/general/status`).
    #[tracing::instrument(skip(self))]
    pub async fn status(&self) -> Result<serde_json::Value> {
        let req = self.http.get("general/status")?;
        self.http.execute_json(req).await
    }

    /// Retrieve 30-day historical bandwidth and traffic statistics (`GET /v1/api/general/30days`).
    #[tracing::instrument(skip(self))]
    pub async fn thirty_day_stats(&self) -> Result<ThirtyDayStats> {
        let req = self.http.get("general/30days")?;
        self.http.execute_json(req).await
    }

    /// Retrieve recent service changelog updates (`GET /v1/api/general/changelogs`).
    #[tracing::instrument(skip(self))]
    pub async fn changelogs(&self) -> Result<Vec<ChangelogEntry>> {
        let req = self.http.get("general/changelogs")?;
        self.http.execute_json(req).await
    }

    /// Retrieve test files and available servers for speed testing (`GET /v1/api/general/speedtest`).
    #[tracing::instrument(skip(self))]
    pub async fn speedtest(&self, opts: SpeedtestOptions<'_>) -> Result<Vec<SpeedtestFile>> {
        let mut url = self.http.url("general/speedtest")?;
        if let Some(user_ip) = opts.user_ip {
            url.query_pairs_mut().append_pair("user_ip", user_ip);
        }
        if let Some(region) = opts.region {
            url.query_pairs_mut().append_pair("region", region);
        }
        if let Some(test_length) = opts.test_length {
            url.query_pairs_mut()
                .append_pair("test_length", test_length);
        }
        let req = self.http.get_url(url);
        self.http.execute_json(req).await
    }
}
