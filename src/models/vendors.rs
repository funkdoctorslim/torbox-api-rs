use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// Represents a registered vendor account.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct VendorAccount {
    pub id: Option<u64>,
    pub vendor_name: Option<String>,
    pub vendor_url: Option<String>,
    pub created_at: Option<String>,
    pub updated_at: Option<String>,
    #[serde(flatten)]
    pub extra: BTreeMap<String, serde_json::Value>,
}

/// Represents a user managed under a vendor account.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct VendorUser {
    pub id: Option<u64>,
    pub user_email: Option<String>,
    pub vendor_id: Option<u64>,
    pub auth_id: Option<String>,
    pub created_at: Option<String>,
    #[serde(flatten)]
    pub extra: BTreeMap<String, serde_json::Value>,
}

/// Request to register a new vendor.
#[derive(Debug, Clone)]
pub struct RegisterVendorRequest {
    pub vendor_name: String,
    pub vendor_url: String,
}

impl RegisterVendorRequest {
    pub fn new(vendor_name: impl Into<String>, vendor_url: impl Into<String>) -> Self {
        Self {
            vendor_name: vendor_name.into(),
            vendor_url: vendor_url.into(),
        }
    }
}

/// Request to register a new user under a vendor.
#[derive(Debug, Clone)]
pub struct RegisterVendorUserRequest {
    pub user_email: String,
}

impl RegisterVendorUserRequest {
    pub fn new(user_email: impl Into<String>) -> Self {
        Self {
            user_email: user_email.into(),
        }
    }
}

/// Request to update a vendor account.
#[derive(Debug, Clone, Default)]
pub struct UpdateVendorAccountRequest {
    pub vendor_name: Option<String>,
    pub vendor_url: Option<String>,
}

impl UpdateVendorAccountRequest {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn vendor_name(mut self, name: impl Into<String>) -> Self {
        self.vendor_name = Some(name.into());
        self
    }

    pub fn vendor_url(mut self, url: impl Into<String>) -> Self {
        self.vendor_url = Some(url.into());
        self
    }
}
