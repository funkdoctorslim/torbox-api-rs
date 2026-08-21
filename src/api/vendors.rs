use crate::client::TorBoxClient;
use crate::error::{TorBoxError, Result};
use crate::models::{ApiResponse, vendors::*};

/// Namespace for Vendor operations.
pub struct Vendors<'a> {
    client: &'a TorBoxClient,
}

impl<'a> Vendors<'a> {
    pub(crate) fn new(client: &'a TorBoxClient) -> Self {
        Self { client }
    }

    /// Register a new Vendor account.
    #[tracing::instrument(skip(self, req))]
    pub async fn register(&self, req: VendorRegisterRequest) -> Result<VendorAccount> {
        let url = self.client.base_url().join("vendors/register")?;
        let response = self.client.reqwest_client()
            .post(url)
            .json(&req)
            .send()
            .await?;

        let status = response.status();
        let body: ApiResponse<VendorAccount> = response.json().await?;

        if !body.success {
            return Err(TorBoxError::Api {
                status: status.as_u16(),
                message: body.error_message(),
            });
        }

        body.data.ok_or_else(|| TorBoxError::Api {
            status: status.as_u16(),
            message: "API reported success but returned no vendor account data".to_string(),
        })
    }

    /// Get current Vendor Account details.
    #[tracing::instrument(skip(self))]
    pub async fn get_account(&self) -> Result<VendorAccount> {
        let url = self.client.base_url().join("vendors/account")?;
        let response = self.client.reqwest_client()
            .get(url)
            .send()
            .await?;

        let status = response.status();
        let body: ApiResponse<VendorAccount> = response.json().await?;

        if !body.success {
            return Err(TorBoxError::Api {
                status: status.as_u16(),
                message: body.error_message(),
            });
        }

        body.data.ok_or_else(|| TorBoxError::Api {
            status: status.as_u16(),
            message: "API reported success but returned no vendor account data".to_string(),
        })
    }

    /// Update Vendor Account details.
    #[tracing::instrument(skip(self, req))]
    pub async fn update_account(&self, req: VendorUpdateAccountRequest) -> Result<VendorAccount> {
        let url = self.client.base_url().join("vendors/updateaccount")?;
        let response = self.client.reqwest_client()
            .put(url)
            .json(&req)
            .send()
            .await?;

        let status = response.status();
        let body: ApiResponse<VendorAccount> = response.json().await?;

        if !body.success {
            return Err(TorBoxError::Api {
                status: status.as_u16(),
                message: body.error_message(),
            });
        }

        body.data.ok_or_else(|| TorBoxError::Api {
            status: status.as_u16(),
            message: "API reported success but returned no vendor account data".to_string(),
        })
    }

    /// Get all Vendor accounts.
    #[tracing::instrument(skip(self))]
    pub async fn get_accounts(&self) -> Result<Vec<VendorAccount>> {
        let url = self.client.base_url().join("vendors/getaccounts")?;
        let response = self.client.reqwest_client()
            .get(url)
            .send()
            .await?;

        let status = response.status();
        let body: ApiResponse<Vec<VendorAccount>> = response.json().await?;

        if !body.success {
            return Err(TorBoxError::Api {
                status: status.as_u16(),
                message: body.error_message(),
            });
        }

        Ok(body.data.unwrap_or_default())
    }

    /// Get User Vendor Account.
    #[tracing::instrument(skip(self))]
    pub async fn get_user_vendor_account(&self) -> Result<VendorAccount> {
        let url = self.client.base_url().join("vendors/getaccount")?;
        let response = self.client.reqwest_client()
            .get(url)
            .send()
            .await?;

        let status = response.status();
        let body: ApiResponse<VendorAccount> = response.json().await?;

        if !body.success {
            return Err(TorBoxError::Api {
                status: status.as_u16(),
                message: body.error_message(),
            });
        }

        body.data.ok_or_else(|| TorBoxError::Api {
            status: status.as_u16(),
            message: "API reported success but returned no vendor account data".to_string(),
        })
    }

    /// Register a new user under a vendor.
    #[tracing::instrument(skip(self, req))]
    pub async fn register_user(&self, req: VendorRegisterUserRequest) -> Result<VendorUser> {
        let url = self.client.base_url().join("vendors/registeruser")?;
        let response = self.client.reqwest_client()
            .post(url)
            .json(&req)
            .send()
            .await?;

        let status = response.status();
        let body: ApiResponse<VendorUser> = response.json().await?;

        if !body.success {
            return Err(TorBoxError::Api {
                status: status.as_u16(),
                message: body.error_message(),
            });
        }

        body.data.ok_or_else(|| TorBoxError::Api {
            status: status.as_u16(),
            message: "API reported success but returned no vendor user data".to_string(),
        })
    }

    /// Delete a user under a vendor.
    #[tracing::instrument(skip(self, user_email))]
    pub async fn delete_user(&self, user_email: &str) -> Result<()> {
        let mut url = self.client.base_url().join("vendors/removeuser")?;
        url.query_pairs_mut().append_pair("user_email", user_email);

        let response = self.client.reqwest_client()
            .delete(url)
            .send()
            .await?;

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

    /// Refresh vendor users.
    #[tracing::instrument(skip(self))]
    pub async fn refresh_users(&self) -> Result<()> {
        let url = self.client.base_url().join("vendors/refresh")?;
        let response = self.client.reqwest_client()
            .patch(url)
            .send()
            .await?;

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
}
