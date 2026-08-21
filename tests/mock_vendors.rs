use mockito::Server;
use torbox_api_rs::TorBoxClient;
use torbox_api_rs::models::vendors::{
    RegisterVendorRequest, RegisterVendorUserRequest, UpdateVendorAccountRequest,
};

#[tokio::test]
async fn test_vendors_urlencoded_endpoints() {
    let mut server = Server::new_async().await;
    let url = format!("{}/v1/api/", server.url());

    let mock_reg_vendor = server
        .mock("POST", "/v1/api/vendors/register")
        .match_header("content-type", "application/x-www-form-urlencoded")
        .match_body(mockito::Matcher::Regex("vendor_name=".to_string()))
        .with_status(200)
        .with_header("content-type", "application/json")
        .with_body(r#"{"success":true,"detail":"Vendor registered"}"#)
        .create_async()
        .await;

    let mock_reg_user = server
        .mock("POST", "/v1/api/vendors/registeruser")
        .match_header("content-type", "application/x-www-form-urlencoded")
        .match_body(mockito::Matcher::Regex("user_email=".to_string()))
        .with_status(200)
        .with_header("content-type", "application/json")
        .with_body(r#"{"success":true,"detail":"User registered"}"#)
        .create_async()
        .await;

    let mock_update = server
        .mock("PUT", "/v1/api/vendors/updateaccount")
        .match_header("content-type", "application/x-www-form-urlencoded")
        .match_body(mockito::Matcher::Regex("vendor_name=".to_string()))
        .with_status(200)
        .with_header("content-type", "application/json")
        .with_body(r#"{"success":true,"detail":"Vendor updated"}"#)
        .create_async()
        .await;

    let client = TorBoxClient::builder()
        .api_key("test_key")
        .base_url(url.as_str())
        .unwrap()
        .build()
        .unwrap();

    let reg_v = RegisterVendorRequest::new("My Vendor", "https://vendor.example.com");
    client.vendors().register(reg_v).await.unwrap();

    let reg_u = RegisterVendorUserRequest::new("user@example.com");
    client.vendors().register_user(reg_u).await.unwrap();

    let upd = UpdateVendorAccountRequest::new().vendor_name("New Name");
    client.vendors().update_account(upd).await.unwrap();

    mock_reg_vendor.assert_async().await;
    mock_reg_user.assert_async().await;
    mock_update.assert_async().await;
}
