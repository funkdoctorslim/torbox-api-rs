use crate::error::Result;
use crate::http::HttpClient;
use crate::models::vendors::{
    RegisterVendorRequest, RegisterVendorUserRequest, UpdateVendorAccountRequest, VendorAccount,
    VendorUser,
};

/// Namespace for Vendor operations.
pub struct Vendors<'a> {
    pub(crate) http: &'a HttpClient,
}

impl<'a> Vendors<'a> {
    pub(crate) fn new(http: &'a HttpClient) -> Self {
        Self { http }
    }

    /// Retrieve the authenticated vendor's account information (`GET /v1/api/vendors/account`).
    #[tracing::instrument(skip(self))]
    pub async fn get_account(&self) -> Result<VendorAccount> {
        let req = self.http.get("vendors/account")?;
        self.http.execute_json(req).await
    }

    /// Retrieve a vendor user account by auth ID (`GET /v1/api/vendors/getaccount`).
    #[tracing::instrument(skip(self))]
    pub async fn get_user_account(&self, user_auth_id: &str) -> Result<VendorUser> {
        let mut url = self.http.url("vendors/getaccount")?;
        url.query_pairs_mut()
            .append_pair("user_auth_id", user_auth_id);
        let req = self.http.get_url(url);
        self.http.execute_json(req).await
    }

    /// Retrieve all vendor user accounts (`GET /v1/api/vendors/getaccounts`).
    #[tracing::instrument(skip(self))]
    pub async fn list_accounts(&self) -> Result<Vec<VendorUser>> {
        let req = self.http.get("vendors/getaccounts")?;
        self.http.execute_json(req).await
    }

    /// Refresh vendor users (`PATCH /v1/api/vendors/refresh`).
    #[tracing::instrument(skip(self))]
    pub async fn refresh(&self) -> Result<()> {
        let req = self.http.patch("vendors/refresh")?;
        self.http.execute_empty(req).await
    }

    /// Register a new vendor (`POST /v1/api/vendors/register`).
    ///
    /// Encoded as `application/x-www-form-urlencoded` per TorBox API contract.
    #[tracing::instrument(skip(self))]
    pub async fn register(&self, req: RegisterVendorRequest) -> Result<()> {
        let form = [
            ("vendor_name", req.vendor_name),
            ("vendor_url", req.vendor_url),
        ];
        let http_req = self.http.post("vendors/register")?.form(&form);
        self.http.execute_empty(http_req).await
    }

    /// Register a new user under the vendor (`POST /v1/api/vendors/registeruser`).
    ///
    /// Encoded as `application/x-www-form-urlencoded` per TorBox API contract.
    #[tracing::instrument(skip(self))]
    pub async fn register_user(&self, req: RegisterVendorUserRequest) -> Result<()> {
        let form = [("user_email", req.user_email)];
        let http_req = self.http.post("vendors/registeruser")?.form(&form);
        self.http.execute_empty(http_req).await
    }

    /// Remove/release a user from the vendor (`DELETE /v1/api/vendors/removeuser`).
    #[tracing::instrument(skip(self))]
    pub async fn remove_user(&self, user_auth_id: &str) -> Result<()> {
        let mut url = self.http.url("vendors/removeuser")?;
        url.query_pairs_mut()
            .append_pair("user_auth_id", user_auth_id);
        let req = self.http.delete_url(url);
        self.http.execute_empty(req).await
    }

    /// Update vendor account information (`PUT /v1/api/vendors/updateaccount`).
    ///
    /// Encoded as `application/x-www-form-urlencoded` per TorBox API contract.
    #[tracing::instrument(skip(self))]
    pub async fn update_account(&self, req: UpdateVendorAccountRequest) -> Result<()> {
        let mut form = Vec::new();
        let name_str;
        if let Some(name) = req.vendor_name {
            name_str = name;
            form.push(("vendor_name", name_str));
        }
        let url_str;
        if let Some(url) = req.vendor_url {
            url_str = url;
            form.push(("vendor_url", url_str));
        }

        let http_req = self.http.put("vendors/updateaccount")?.form(&form);
        self.http.execute_empty(http_req).await
    }
}
