use torbox_api_rs::TorBoxClient;
use torbox_api_rs::auth::{ApiKey, SessionToken};

#[test]
fn test_api_key_secret_safety() {
    let secret = "super_secret_api_token_12345";
    let key = ApiKey::new(secret);

    // Debug representation MUST NOT leak the secret
    let debug_str = format!("{key:?}");
    assert!(!debug_str.contains(secret));
    assert_eq!(debug_str, "ApiKey([REDACTED])");

    // Display representation MUST NOT leak the secret
    let display_str = format!("{key}");
    assert!(!display_str.contains(secret));
    assert_eq!(display_str, "ApiKey([REDACTED])");

    // as_str provides raw secret explicitly when needed
    assert_eq!(key.as_str(), secret);
}

#[test]
fn test_session_token_secret_safety() {
    let secret = "session_token_xyz_987654";
    let token = SessionToken::new(secret);

    let debug_str = format!("{token:?}");
    assert!(!debug_str.contains(secret));
    assert_eq!(debug_str, "SessionToken([REDACTED])");

    let display_str = format!("{token}");
    assert!(!display_str.contains(secret));
    assert_eq!(display_str, "SessionToken([REDACTED])");

    assert_eq!(token.as_str(), secret);
}

#[test]
fn test_client_debug_redaction() {
    let secret = "very_confidential_key";
    let client = TorBoxClient::new(secret).expect("client creation succeeds");

    let debug_str = format!("{client:?}");
    assert!(!debug_str.contains(secret));
    assert!(debug_str.contains("[REDACTED]"));
}
