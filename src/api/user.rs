use serde::Serialize;

use crate::auth::{ApiKey, SessionToken};
use crate::error::Result;
use crate::http::HttpClient;
use crate::models::user::{
    DeviceAuthStartResponse, DeviceTokenResponse, ReferralData, UserProfile, UserProfileOptions,
    UserSettings, UserStats, UserStatsOptions, UserSubscription, UserTransaction,
};

/// Namespace for User and Account operations.
pub struct User<'a> {
    pub(crate) http: &'a HttpClient,
}

impl<'a> User<'a> {
    pub(crate) fn new(http: &'a HttpClient) -> Self {
        Self { http }
    }

    /// Retrieve profile information for the authenticated user (`GET /v1/api/user/me`).
    #[tracing::instrument(skip(self))]
    pub async fn me(&self, include_settings: bool) -> Result<UserProfile> {
        self.me_with(UserProfileOptions::new().settings(include_settings))
            .await
    }

    /// Retrieve profile information with extra optional sections
    /// (`GET /v1/api/user/me`).
    #[tracing::instrument(skip(self))]
    pub async fn me_with(&self, opts: UserProfileOptions) -> Result<UserProfile> {
        let mut url = self.http.url("user/me")?;
        opts.append_to(&mut url);
        let req = self.http.get_url(url);
        self.http.execute_json(req).await
    }

    /// Retrieve detailed user usage statistics (`GET /v1/api/user/stats`).
    #[tracing::instrument(skip(self))]
    pub async fn stats(&self, opts: UserStatsOptions) -> Result<UserStats> {
        let mut url = self.http.url("user/stats")?;
        if let Some(general) = opts.general {
            url.query_pairs_mut()
                .append_pair("general", &general.to_string());
        }
        if let Some(bandwidth) = opts.bandwidth {
            url.query_pairs_mut()
                .append_pair("bandwidth", &bandwidth.to_string());
        }
        if let Some(grouping) = opts.bandwidth_grouping {
            url.query_pairs_mut()
                .append_pair("bandwidth_grouping", grouping.as_str());
        }
        let req = self.http.get_url(url);
        self.http.execute_json(req).await
    }

    /// Refresh the user's API token using a website session token (`POST /v1/api/user/refreshtoken`).
    #[tracing::instrument(skip(self, session_token))]
    pub async fn refresh_token(&self, session_token: &SessionToken) -> Result<ApiKey> {
        #[derive(Serialize)]
        struct RefreshReq<'a> {
            session_token: &'a str,
        }

        let req = self.http.post("user/refreshtoken")?.json(&RefreshReq {
            session_token: session_token.as_str(),
        });
        let key_str: String = self.http.execute_json(req).await?;
        Ok(ApiKey::new(key_str))
    }

    /// Add a referral code to the user account (`POST /v1/api/user/addreferral?referral=...`).
    #[tracing::instrument(skip(self))]
    pub async fn add_referral(&self, referral: &str) -> Result<()> {
        let mut url = self.http.url("user/addreferral")?;
        url.query_pairs_mut().append_pair("referral", referral);
        let req = self.http.post_url(url);
        self.http.execute_empty(req).await
    }

    /// Request an email account confirmation code (`GET /v1/api/user/getconfirmation`).
    #[tracing::instrument(skip(self))]
    pub async fn get_confirmation(&self) -> Result<()> {
        let req = self.http.get("user/getconfirmation")?;
        self.http.execute_empty(req).await
    }

    /// Retrieve referral details and referral performance (`GET /v1/api/user/referraldata`).
    #[tracing::instrument(skip(self))]
    pub async fn referral_data(&self) -> Result<ReferralData> {
        let req = self.http.get("user/referraldata")?;
        self.http.execute_json(req).await
    }

    /// Retrieve current and past user subscriptions (`GET /v1/api/user/subscriptions`).
    #[tracing::instrument(skip(self))]
    pub async fn subscriptions(&self) -> Result<Vec<UserSubscription>> {
        let req = self.http.get("user/subscriptions")?;
        self.http.execute_json(req).await
    }

    /// Retrieve payment and billing transactions (`GET /v1/api/user/transactions`).
    #[tracing::instrument(skip(self))]
    pub async fn transactions(&self) -> Result<Vec<UserTransaction>> {
        let req = self.http.get("user/transactions")?;
        self.http.execute_json(req).await
    }

    /// Download an invoice PDF for a specific transaction (`GET /v1/api/user/transaction/pdf`).
    #[tracing::instrument(skip(self))]
    pub async fn transaction_pdf(&self, transaction_id: &str) -> Result<Vec<u8>> {
        let mut url = self.http.url("user/transaction/pdf")?;
        url.query_pairs_mut()
            .append_pair("transaction_id", transaction_id);
        let req = self.http.get_url(url);
        self.http.execute_bytes(req).await
    }

    /// Update user settings (`PUT /v1/api/user/settings/editsettings`).
    #[tracing::instrument(skip(self, settings))]
    pub async fn edit_settings(&self, settings: UserSettings) -> Result<()> {
        let req = self.http.put("user/settings/editsettings")?.json(&settings);
        self.http.execute_empty(req).await
    }

    /// Delete user account (`DELETE /v1/api/user/deleteme`).
    #[tracing::instrument(skip(self, session_token))]
    pub async fn delete_account(
        &self,
        session_token: &SessionToken,
        confirmation_code: u64,
    ) -> Result<()> {
        #[derive(Serialize)]
        struct DeleteMeReq<'a> {
            session_token: &'a str,
            confirmation_code: u64,
        }

        let req = self.http.delete("user/deleteme")?.json(&DeleteMeReq {
            session_token: session_token.as_str(),
            confirmation_code,
        });
        self.http.execute_empty(req).await
    }

    /// Initiate OAuth Device Authorization flow (`GET /v1/api/user/auth/device/start`).
    #[tracing::instrument(skip(self))]
    pub async fn device_auth_start(&self, app: Option<&str>) -> Result<DeviceAuthStartResponse> {
        let mut url = self.http.url("user/auth/device/start")?;
        if let Some(app_name) = app {
            url.query_pairs_mut().append_pair("app", app_name);
        }
        let req = self.http.get_url(url);
        self.http.execute_json(req).await
    }

    /// Poll or exchange Device Code for Access Token (`POST /v1/api/user/auth/device/token`).
    #[tracing::instrument(skip(self, device_code))]
    pub async fn device_auth_token(&self, device_code: &str) -> Result<DeviceTokenResponse> {
        #[derive(Serialize)]
        struct DeviceTokenReq<'a> {
            device_code: &'a str,
        }

        let req = self
            .http
            .post("user/auth/device/token")?
            .json(&DeviceTokenReq { device_code });
        self.http.execute_json(req).await
    }
}
