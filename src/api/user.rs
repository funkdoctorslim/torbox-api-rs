use crate::client::TorBoxClient;
use crate::error::{TorBoxError, Result};
use crate::models::{ApiResponse, user::*};
use serde::Serialize;
use typed_builder::TypedBuilder;

/// Request payload for refreshing API token.
#[derive(Debug, Clone, Serialize)]
pub struct RefreshTokenPayload {
    pub refresh_token: String,
}

/// Request payload for adding search engine.
#[derive(Debug, Clone, Serialize, TypedBuilder)]
pub struct AddSearchEngineRequest {
    pub name: String,
    pub url: String,
    pub search_url: String,
}

/// Request payload for controlling search engine.
#[derive(Debug, Clone, Serialize)]
pub struct ControlSearchEngineRequest {
    pub engine_id: u64,
    pub operation: String,
}

/// Namespace for User operations.
pub struct User<'a> {
    client: &'a TorBoxClient,
}

impl<'a> User<'a> {
    pub(crate) fn new(client: &'a TorBoxClient) -> Self {
        Self { client }
    }

    /// Refresh API Token.
    #[tracing::instrument(skip(self))]
    pub async fn refresh_api_token(&self, refresh_token: &str) -> Result<serde_json::Value> {
        let url = self.client.base_url().join("user/refreshtoken")?;
        let payload = RefreshTokenPayload { refresh_token: refresh_token.to_string() };
        let response = self.client.reqwest_client().post(url).json(&payload).send().await?;
        let status = response.status();
        let body: ApiResponse<serde_json::Value> = response.json().await?;
        if !body.success {
            return Err(TorBoxError::Api {
                status: status.as_u16(),
                message: body.error_message(),
            });
        }
        Ok(body.data.unwrap_or(serde_json::Value::Null))
    }

    /// Get User Data.
    #[tracing::instrument(skip(self))]
    pub async fn get_user_data(&self) -> Result<UserData> {
        let url = self.client.base_url().join("user/me")?;
        let response = self.client.reqwest_client().get(url).send().await?;
        let status = response.status();
        let body: ApiResponse<UserData> = response.json().await?;
        if !body.success {
            return Err(TorBoxError::Api {
                status: status.as_u16(),
                message: body.error_message(),
            });
        }
        body.data.ok_or_else(|| TorBoxError::Api {
            status: status.as_u16(),
            message: "Missing user data payload".to_string(),
        })
    }

    /// Add Referral To Account.
    #[tracing::instrument(skip(self))]
    pub async fn add_referral_to_account(&self, referral_code: &str) -> Result<()> {
        let url = self.client.base_url().join("user/addreferral")?;
        #[derive(Serialize)]
        struct ReferralReq<'a> { referral_code: &'a str }

        let response = self.client.reqwest_client().post(url).json(&ReferralReq { referral_code }).send().await?;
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

    /// Get Confirmation Code.
    #[tracing::instrument(skip(self))]
    pub async fn get_confirmation_code(&self) -> Result<serde_json::Value> {
        let url = self.client.base_url().join("user/getconfirmation")?;
        let response = self.client.reqwest_client().get(url).send().await?;
        let status = response.status();
        let body: ApiResponse<serde_json::Value> = response.json().await?;
        if !body.success {
            return Err(TorBoxError::Api {
                status: status.as_u16(),
                message: body.error_message(),
            });
        }
        body.data.ok_or_else(|| TorBoxError::Api {
            status: status.as_u16(),
            message: "Missing confirmation code payload".to_string(),
        })
    }

    /// Start Device Code Authorization Process.
    #[tracing::instrument(skip(self))]
    pub async fn start_device_code_authorization_process(&self) -> Result<DeviceCodeResponse> {
        let url = self.client.base_url().join("user/auth/device/start")?;
        let response = self.client.reqwest_client().get(url).send().await?;
        let status = response.status();
        let body: ApiResponse<DeviceCodeResponse> = response.json().await?;
        if !body.success {
            return Err(TorBoxError::Api {
                status: status.as_u16(),
                message: body.error_message(),
            });
        }
        body.data.ok_or_else(|| TorBoxError::Api {
            status: status.as_u16(),
            message: "Missing device code payload".to_string(),
        })
    }

    /// Get Token From Device Code.
    #[tracing::instrument(skip(self))]
    pub async fn get_token_from_device_code(&self, device_code: &str) -> Result<DeviceTokenResponse> {
        let url = self.client.base_url().join("user/auth/device/token")?;
        #[derive(Serialize)]
        struct TokenReq<'a> { device_code: &'a str }

        let response = self.client.reqwest_client().post(url).json(&TokenReq { device_code }).send().await?;
        let status = response.status();
        let body: ApiResponse<DeviceTokenResponse> = response.json().await?;
        if !body.success {
            return Err(TorBoxError::Api {
                status: status.as_u16(),
                message: body.error_message(),
            });
        }
        body.data.ok_or_else(|| TorBoxError::Api {
            status: status.as_u16(),
            message: "Missing device token payload".to_string(),
        })
    }

    /// Delete User Account.
    #[tracing::instrument(skip(self))]
    pub async fn delete_account(&self) -> Result<()> {
        let url = self.client.base_url().join("user/deleteme")?;
        let response = self.client.reqwest_client().delete(url).send().await?;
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

    /// Get Referral Data.
    #[tracing::instrument(skip(self))]
    pub async fn get_referral_data(&self) -> Result<ReferralData> {
        let url = self.client.base_url().join("user/referraldata")?;
        let response = self.client.reqwest_client().get(url).send().await?;
        let status = response.status();
        let body: ApiResponse<ReferralData> = response.json().await?;
        if !body.success {
            return Err(TorBoxError::Api {
                status: status.as_u16(),
                message: body.error_message(),
            });
        }
        body.data.ok_or_else(|| TorBoxError::Api {
            status: status.as_u16(),
            message: "Missing referral data payload".to_string(),
        })
    }

    /// Get Subscriptions.
    #[tracing::instrument(skip(self))]
    pub async fn get_subscriptions(&self) -> Result<Vec<UserSubscription>> {
        let url = self.client.base_url().join("user/subscriptions")?;
        let response = self.client.reqwest_client().get(url).send().await?;
        let status = response.status();
        let body: ApiResponse<Vec<UserSubscription>> = response.json().await?;
        if !body.success {
            return Err(TorBoxError::Api {
                status: status.as_u16(),
                message: body.error_message(),
            });
        }
        Ok(body.data.unwrap_or_default())
    }

    /// Get Transactions.
    #[tracing::instrument(skip(self))]
    pub async fn get_transactions(&self) -> Result<Vec<UserTransaction>> {
        let url = self.client.base_url().join("user/transactions")?;
        let response = self.client.reqwest_client().get(url).send().await?;
        let status = response.status();
        let body: ApiResponse<Vec<UserTransaction>> = response.json().await?;
        if !body.success {
            return Err(TorBoxError::Api {
                status: status.as_u16(),
                message: body.error_message(),
            });
        }
        Ok(body.data.unwrap_or_default())
    }

    /// Get Transaction PDF.
    #[tracing::instrument(skip(self))]
    pub async fn get_transaction_pdf(&self, transaction_id: &str) -> Result<Vec<u8>> {
        let mut url = self.client.base_url().join("user/transaction/pdf")?;
        url.query_pairs_mut().append_pair("transaction_id", transaction_id);
        let response = self.client.reqwest_client().get(url).send().await?;
        let status = response.status();
        if !status.is_success() {
            return Err(TorBoxError::Api {
                status: status.as_u16(),
                message: format!("HTTP error {}", status),
            });
        }
        let bytes = response.bytes().await?;
        Ok(bytes.to_vec())
    }

    /// Add Search Engine.
    #[tracing::instrument(skip(self, req))]
    pub async fn add_search_engine(&self, req: AddSearchEngineRequest) -> Result<()> {
        let url = self.client.base_url().join("user/settings/addsearchengines")?;
        let response = self.client.reqwest_client().put(url).json(&req).send().await?;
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

    /// Get Search Engines.
    #[tracing::instrument(skip(self))]
    pub async fn get_search_engines(&self) -> Result<Vec<SearchEngine>> {
        let url = self.client.base_url().join("user/settings/searchengines")?;
        let response = self.client.reqwest_client().get(url).send().await?;
        let status = response.status();
        let body: ApiResponse<Vec<SearchEngine>> = response.json().await?;
        if !body.success {
            return Err(TorBoxError::Api {
                status: status.as_u16(),
                message: body.error_message(),
            });
        }
        Ok(body.data.unwrap_or_default())
    }

    /// Edit General Settings.
    #[tracing::instrument(skip(self, settings))]
    pub async fn edit_settings(&self, settings: BaseSettings) -> Result<()> {
        let url = self.client.base_url().join("user/settings/editsettings")?;
        let response = self.client.reqwest_client().put(url).json(&settings).send().await?;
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

    /// Get User Stats.
    #[tracing::instrument(skip(self))]
    pub async fn get_user_stats(&self) -> Result<serde_json::Value> {
        let url = self.client.base_url().join("user/stats")?;
        let response = self.client.reqwest_client().get(url).send().await?;
        let status = response.status();
        let body: ApiResponse<serde_json::Value> = response.json().await?;
        if !body.success {
            return Err(TorBoxError::Api {
                status: status.as_u16(),
                message: body.error_message(),
            });
        }
        Ok(body.data.unwrap_or(serde_json::Value::Null))
    }
}
