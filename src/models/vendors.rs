use serde::{Deserialize, Serialize};

/// Represents a registered vendor account.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VendorAccount {
    pub id: u64,
    pub vendor_name: String,
    pub vendor_url: String,
    #[serde(default)]
    pub created_at: Option<String>,
    #[serde(default)]
    pub updated_at: Option<String>,
}

/// Represents a vendor user.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VendorUser {
    pub id: u64,
    pub user_email: String,
    #[serde(default)]
    pub vendor_id: Option<u64>,
    #[serde(default)]
    pub created_at: Option<String>,
}

/// Request to register a vendor.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VendorRegisterRequest {
    pub vendor_name: String,
    pub vendor_url: String,
}

/// Request to update a vendor account.
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct VendorUpdateAccountRequest {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub vendor_name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub vendor_url: Option<String>,
}

/// Request to register a user under a vendor.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VendorRegisterUserRequest {
    pub user_email: String,
}
