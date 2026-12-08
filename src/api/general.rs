use crate::error::Result;
use crate::http::HttpClient;
use crate::models::general::{
    ChangelogEntry, ChangelogOptions, SpeedtestFile, SpeedtestOptions, Stats, ThirtyDayStats,
};

/// Namespace for General API operations.
pub struct General<'a> {
    pub(crate) http: &'a HttpClient,
}

impl<'a> General<'a> {
    pub(crate) fn new(http: &'a HttpClient) -> Self {
        Self { http }
    }

    /// Retrieve real-time server operational statistics (`GET /v1/api/stats`).
    #[tracing::instrument(skip(self))]
    pub async fn stats(&self) -> Result<Stats> {
        let req = self.http.get("stats")?;
        self.http.execute_json(req).await
    }

    /// Retrieve API operational up-status from the root endpoint (`GET /`).
    #[tracing::instrument(skip(self))]
    pub async fn status(&self) -> Result<()> {
        let req = self.http.get("/")?;
        self.http.execute_empty(req).await
    }

    /// Retrieve 30-day historical platform statistics (`GET /v1/api/stats/30days`).
    #[tracing::instrument(skip(self))]
    pub async fn thirty_day_stats(&self) -> Result<ThirtyDayStats> {
        let req = self.http.get("stats/30days")?;
        self.http.execute_json(req).await
    }

    /// Retrieve recent service changelogs as structured JSON (`GET /v1/api/changelogs/json`).
    #[tracing::instrument(skip(self))]
    pub async fn changelogs_json(&self) -> Result<Vec<ChangelogEntry>> {
        self.changelogs_json_with(ChangelogOptions::new()).await
    }

    /// Retrieve a page of the JSON changelog feed (`GET /v1/api/changelogs/json`).
    #[tracing::instrument(skip(self))]
    pub async fn changelogs_json_with(
        &self,
        opts: ChangelogOptions,
    ) -> Result<Vec<ChangelogEntry>> {
        let mut url = self.http.url("changelogs/json")?;
        opts.append_to(&mut url);
        let req = self.http.get_url(url);
        self.http.execute_json(req).await
    }

    /// Alias for [`changelogs_json`](Self::changelogs_json).
    pub async fn changelogs(&self) -> Result<Vec<ChangelogEntry>> {
        self.changelogs_json().await
    }

    /// Retrieve recent service changelogs as an RSS XML feed (`GET /v1/api/changelogs/rss`).
    #[tracing::instrument(skip(self))]
    pub async fn changelogs_rss(&self) -> Result<String> {
        self.changelogs_rss_with(ChangelogOptions::new()).await
    }

    /// Retrieve a page of the RSS changelog feed (`GET /v1/api/changelogs/rss`).
    #[tracing::instrument(skip(self))]
    pub async fn changelogs_rss_with(&self, opts: ChangelogOptions) -> Result<String> {
        let mut url = self.http.url("changelogs/rss")?;
        opts.append_to(&mut url);
        let req = self.http.get_url(url);
        self.http.execute_text(req).await
    }

    /// Retrieve test files and available regions for speed testing (`GET /v1/api/speedtest`).
    #[tracing::instrument(skip(self))]
    pub async fn speedtest(&self, opts: SpeedtestOptions<'_>) -> Result<Vec<SpeedtestFile>> {
        let mut url = self.http.url("speedtest")?;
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
