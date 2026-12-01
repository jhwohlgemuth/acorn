use super::*;

#[test]
fn test_callback_credentials_require_exact_https_origin() {
    assert!(validate_url("https://callback.example/hook?sig=secret", "https://callback.example").is_ok());
    for url in [
        "https://other.example/hook",
        "http://callback.example/hook",
        "https://user@callback.example/hook",
        "https://callback.example/hook#secret",
    ] {
        assert!(validate_url(url, "https://callback.example").is_err());
    }
}
