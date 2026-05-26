use crate::client::TorBoxClient;
use crate::error::{TorBoxError, Result};
use crate::models::ApiResponse;
use crate::models::api_types::*;

/// Namespace for User operations.
pub struct User<'a> {
    client: &'a TorBoxClient,
}

impl<'a> User<'a> {
    pub(crate) fn new(client: &'a TorBoxClient) -> Self {
        Self { client }
    }

    /// Refresh API Token
    #[tracing::instrument(skip(self))]
    pub async fn refresh_api_token(&self, payload: Refreshtokenschema) -> Result<serde_json::Value> {
        let url = self.client.base_url().join("user/refreshtoken")?;
        let mut req = self.client.reqwest_client().post(url);
        req = req.json(&payload);
        let response = req.send().await?;
        let status = response.status();
        let body: ApiResponse<serde_json::Value> = response.json().await?;
        if !body.success {
            return Err(TorBoxError::Api {
                status: status.as_u16(),
                message: body.error_message(),
            });
        }
        Ok(body.data.unwrap_or_else(|| {
            panic!("Missing data payload but request succeeded")
        }))
    }

    /// Get User Data
    #[tracing::instrument(skip(self))]
    pub async fn get_user_data(&self) -> Result<serde_json::Value> {
        let url = self.client.base_url().join("user/me")?;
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
            message: "Missing data payload".to_string()
        })
    }

    /// Add Referral To Account
    #[tracing::instrument(skip(self))]
    pub async fn add_referral_to_account(&self, payload: Option<serde_json::Value>) -> Result<serde_json::Value> {
        let url = self.client.base_url().join("user/addreferral")?;
        let mut req = self.client.reqwest_client().post(url);
        if let Some(p) = payload { req = req.json(&p); }
        let response = req.send().await?;
        let status = response.status();
        let body: ApiResponse<serde_json::Value> = response.json().await?;
        if !body.success {
            return Err(TorBoxError::Api {
                status: status.as_u16(),
                message: body.error_message(),
            });
        }
        Ok(body.data.unwrap_or_else(|| {
            panic!("Missing data payload but request succeeded")
        }))
    }

    /// Get Confirmation Code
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
            message: "Missing data payload".to_string()
        })
    }

    /// Start Device Code Authorization Process
    #[tracing::instrument(skip(self))]
    pub async fn start_device_code_authorization_process(&self) -> Result<serde_json::Value> {
        let url = self.client.base_url().join("user/auth/device/start")?;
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
            message: "Missing data payload".to_string()
        })
    }

    /// Get Token From Device Code Process
    #[tracing::instrument(skip(self))]
    pub async fn get_token_from_device_code_process(&self, payload: Devicetokenschema) -> Result<serde_json::Value> {
        let url = self.client.base_url().join("user/auth/device/token")?;
        let mut req = self.client.reqwest_client().post(url);
        req = req.json(&payload);
        let response = req.send().await?;
        let status = response.status();
        let body: ApiResponse<serde_json::Value> = response.json().await?;
        if !body.success {
            return Err(TorBoxError::Api {
                status: status.as_u16(),
                message: body.error_message(),
            });
        }
        Ok(body.data.unwrap_or_else(|| {
            panic!("Missing data payload but request succeeded")
        }))
    }

    /// Get Referral Data
    #[tracing::instrument(skip(self))]
    pub async fn get_referral_data(&self) -> Result<serde_json::Value> {
        let url = self.client.base_url().join("user/referraldata")?;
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
            message: "Missing data payload".to_string()
        })
    }

    /// Get Subscriptions
    #[tracing::instrument(skip(self))]
    pub async fn get_subscriptions(&self) -> Result<serde_json::Value> {
        let url = self.client.base_url().join("user/subscriptions")?;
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
            message: "Missing data payload".to_string()
        })
    }

    /// Get Transactions
    #[tracing::instrument(skip(self))]
    pub async fn get_transactions(&self) -> Result<serde_json::Value> {
        let url = self.client.base_url().join("user/transactions")?;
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
            message: "Missing data payload".to_string()
        })
    }

    /// Get Transaction PDF
    #[tracing::instrument(skip(self))]
    pub async fn get_transaction_pdf(&self) -> Result<serde_json::Value> {
        let url = self.client.base_url().join("user/transaction/pdf")?;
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
            message: "Missing data payload".to_string()
        })
    }

    /// Edit User Settings
    #[tracing::instrument(skip(self))]
    pub async fn edit_user_settings(&self, payload: Basesettingsmodel) -> Result<serde_json::Value> {
        let url = self.client.base_url().join("user/settings/editsettings")?;
        let mut req = self.client.reqwest_client().put(url);
        req = req.json(&payload);
        let response = req.send().await?;
        let status = response.status();
        let body: ApiResponse<serde_json::Value> = response.json().await?;
        if !body.success {
            return Err(TorBoxError::Api {
                status: status.as_u16(),
                message: body.error_message(),
            });
        }
        Ok(body.data.unwrap_or_else(|| {
            panic!("Missing data payload but request succeeded")
        }))
    }

    /// Get User Search Engines
    #[tracing::instrument(skip(self))]
    pub async fn get_user_search_engines(&self) -> Result<serde_json::Value> {
        let url = self.client.base_url().join("user/settings/searchengines")?;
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
            message: "Missing data payload".to_string()
        })
    }

    /// Control Search Engine
    #[tracing::instrument(skip(self))]
    pub async fn control_search_engine(&self, payload: Controlsearchengine) -> Result<serde_json::Value> {
        let url = self.client.base_url().join("user/settings/controlsearchengines")?;
        let mut req = self.client.reqwest_client().post(url);
        req = req.json(&payload);
        let response = req.send().await?;
        let status = response.status();
        let body: ApiResponse<serde_json::Value> = response.json().await?;
        if !body.success {
            return Err(TorBoxError::Api {
                status: status.as_u16(),
                message: body.error_message(),
            });
        }
        Ok(body.data.unwrap_or_else(|| {
            panic!("Missing data payload but request succeeded")
        }))
    }

    /// Edit Search Engine
    #[tracing::instrument(skip(self))]
    pub async fn edit_search_engine(&self, payload: Searchengineeditmodel) -> Result<serde_json::Value> {
        let url = self.client.base_url().join("user/settings/modifysearchengines")?;
        let mut req = self.client.reqwest_client().post(url);
        req = req.json(&payload);
        let response = req.send().await?;
        let status = response.status();
        let body: ApiResponse<serde_json::Value> = response.json().await?;
        if !body.success {
            return Err(TorBoxError::Api {
                status: status.as_u16(),
                message: body.error_message(),
            });
        }
        Ok(body.data.unwrap_or_else(|| {
            panic!("Missing data payload but request succeeded")
        }))
    }

    /// Add Search Engine
    #[tracing::instrument(skip(self))]
    pub async fn add_search_engine(&self, payload: Searchenginemodel) -> Result<serde_json::Value> {
        let url = self.client.base_url().join("user/settings/addsearchengines")?;
        let mut req = self.client.reqwest_client().put(url);
        req = req.json(&payload);
        let response = req.send().await?;
        let status = response.status();
        let body: ApiResponse<serde_json::Value> = response.json().await?;
        if !body.success {
            return Err(TorBoxError::Api {
                status: status.as_u16(),
                message: body.error_message(),
            });
        }
        Ok(body.data.unwrap_or_else(|| {
            panic!("Missing data payload but request succeeded")
        }))
    }

    /// Get User Stats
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
        body.data.ok_or_else(|| TorBoxError::Api {
            status: status.as_u16(),
            message: "Missing data payload".to_string()
        })
    }
}
