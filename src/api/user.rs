use serde::Serialize;

use crate::auth::SessionToken;
use crate::error::Result;
use crate::http::HttpClient;
use crate::models::user::{
    DeviceAuthStartResponse, DeviceTokenResponse, RefreshTokenResponse, UserProfile, UserSettings,
    UserStats, UserStatsOptions, UserSubscription, UserTransaction,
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
        let mut url = self.http.url("user/me")?;
        if include_settings {
            url.query_pairs_mut().append_pair("settings", "true");
        }
        let req = self.http.get_url(url);
        self.http.execute_json(req).await
    }

    /// Retrieve detailed user usage statistics (`GET /v1/api/user/stats`).
    #[tracing::instrument(skip(self))]
    pub async fn stats(&self, opts: UserStatsOptions<'_>) -> Result<UserStats> {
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
                .append_pair("bandwidth_grouping", grouping);
        }
        let req = self.http.get_url(url);
        self.http.execute_json(req).await
    }

    /// Refresh a session token (`POST /v1/api/user/refreshtoken`).
    #[tracing::instrument(skip(self, session_token))]
    pub async fn refresh_token(
        &self,
        session_token: &SessionToken,
    ) -> Result<RefreshTokenResponse> {
        #[derive(Serialize)]
        struct RefreshReq<'a> {
            session_token: &'a str,
        }

        let req = self.http.post("user/refreshtoken")?.json(&RefreshReq {
            session_token: session_token.as_str(),
        });
        self.http.execute_json(req).await
    }

    /// Add a referral code to the user account (`POST /v1/api/user/addreferral`).
    #[tracing::instrument(skip(self))]
    pub async fn add_referral(&self, referral_code: &str) -> Result<()> {
        #[derive(Serialize)]
        struct ReferralReq<'a> {
            referral_code: &'a str,
        }

        let req = self
            .http
            .post("user/addreferral")?
            .json(&ReferralReq { referral_code });
        self.http.execute_empty(req).await
    }

    /// Request an account confirmation code (`GET /v1/api/user/getconfirmation`).
    #[tracing::instrument(skip(self))]
    pub async fn get_confirmation(&self) -> Result<()> {
        let req = self.http.get("user/getconfirmation")?;
        self.http.execute_empty(req).await
    }

    /// Retrieve referral details and invited users list (`GET /v1/api/user/referraldata`).
    #[tracing::instrument(skip(self))]
    pub async fn referral_data(&self) -> Result<serde_json::Value> {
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

    /// Update user settings (`POST /v1/api/user/editsettings`).
    #[tracing::instrument(skip(self))]
    pub async fn edit_settings(&self, settings: UserSettings) -> Result<()> {
        let req = self.http.post("user/editsettings")?.json(&settings);
        self.http.execute_empty(req).await
    }

    /// Delete user account (`DELETE /v1/api/user/deleteme`).
    #[tracing::instrument(skip(self, session_token))]
    pub async fn delete_account(
        &self,
        session_token: &SessionToken,
        confirmation_code: u32,
    ) -> Result<()> {
        #[derive(Serialize)]
        struct DeleteMeReq<'a> {
            session_token: &'a str,
            confirmation_code: u32,
        }

        let req = self.http.delete("user/deleteme")?.json(&DeleteMeReq {
            session_token: session_token.as_str(),
            confirmation_code,
        });
        self.http.execute_empty(req).await
    }

    /// Initiate OAuth Device Authorization flow (`POST /v1/api/user/device/start`).
    #[tracing::instrument(skip(self))]
    pub async fn device_auth_start(&self, client_id: &str) -> Result<DeviceAuthStartResponse> {
        #[derive(Serialize)]
        struct DeviceStartReq<'a> {
            client_id: &'a str,
        }

        let req = self
            .http
            .post("user/device/start")?
            .json(&DeviceStartReq { client_id });
        self.http.execute_json(req).await
    }

    /// Poll or exchange Device Code for Access Token (`POST /v1/api/user/device/token`).
    #[tracing::instrument(skip(self))]
    pub async fn device_auth_token(
        &self,
        client_id: &str,
        device_code: &str,
    ) -> Result<DeviceTokenResponse> {
        #[derive(Serialize)]
        struct DeviceTokenReq<'a> {
            client_id: &'a str,
            device_code: &'a str,
        }

        let req = self.http.post("user/device/token")?.json(&DeviceTokenReq {
            client_id,
            device_code,
        });
        self.http.execute_json(req).await
    }
}
