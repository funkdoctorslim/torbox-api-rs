use mockito::Server;
use torbox_api_rs::client::TorBoxClient;
use torbox_api_rs::models::vendors::*;

async fn setup_client(server: &Server) -> TorBoxClient {
    let base_url = format!("{}/", server.url());
    TorBoxClient::builder()
        .api_key("fake_key")
        .base_url(url::Url::parse(&base_url).unwrap())
        .build()
        .unwrap()
}

#[tokio::test]
async fn test_register_vendor() {
    let mut server = Server::new_async().await;

    let mock = server.mock("POST", "/vendors/register")
        .with_status(200)
        .with_header("content-type", "application/json")
        .with_body(r#"{
            "success": true,
            "error": null,
            "detail": "Vendor registered",
            "data": {
                "id": 1,
                "vendor_name": "TestVendor",
                "vendor_url": "https://testvendor.com"
            }
        }"#)
        .create_async().await;

    let client = setup_client(&server).await;
    let req = VendorRegisterRequest {
        vendor_name: "TestVendor".to_string(),
        vendor_url: "https://testvendor.com".to_string(),
    };
    let vendor = client.vendors().register(req).await.unwrap();

    mock.assert_async().await;
    assert_eq!(vendor.id, 1);
    assert_eq!(vendor.vendor_name, "TestVendor");
}

#[tokio::test]
async fn test_get_vendor_account() {
    let mut server = Server::new_async().await;

    let mock = server.mock("GET", "/vendors/account")
        .with_status(200)
        .with_header("content-type", "application/json")
        .with_body(r#"{
            "success": true,
            "error": null,
            "detail": "Vendor account retrieved",
            "data": {
                "id": 1,
                "vendor_name": "TestVendor",
                "vendor_url": "https://testvendor.com"
            }
        }"#)
        .create_async().await;

    let client = setup_client(&server).await;
    let acc = client.vendors().get_account().await.unwrap();

    mock.assert_async().await;
    assert_eq!(acc.id, 1);
}
