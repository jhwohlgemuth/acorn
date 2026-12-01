use super::*;

fn request() -> Request {
    Request {
        consent: true,
        format: Format::Txt,
        offline: false,
        profile: None,
        url: "https://example.org/document.txt".into(),
    }
}

#[tokio::test]
async fn test_offline_and_cancelled_capture_refuse_before_fetch() {
    let offline = Request { offline: true, ..request() };
    assert!(capture(&offline, None, CancellationToken::new()).await.unwrap_err().contains("offline"));
    let denied = Request { consent: false, ..request() };
    assert!(capture(&denied, None, CancellationToken::new()).await.is_err());
    let token = CancellationToken::new();
    token.cancel();
    assert!(capture(&request(), None, token).await.unwrap_err().contains("cancelled"));
}
#[test]
#[ignore = "requires ACORN_DESKTOP_TEST_COMPANION; offline captured-byte fixture"]
fn test_real_companion_discovers_identifiers_without_remote_fetch() {
    let companion = std::path::PathBuf::from(std::env::var_os("ACORN_DESKTOP_TEST_COMPANION").unwrap());
    let digest = crate::fs::file_checksum(&companion, None).unwrap().checksum_value;
    let result = gather(
        &companion,
        &digest,
        &request(),
        b"See doi:10.1000/182 for details.",
        CancellationToken::new(),
    )
    .unwrap();
    assert_eq!(result.get("source").and_then(Value::as_str), Some("https://example.org/document.txt"));
    assert!(result.get("report").unwrap().to_string().contains("10.1000/182"));
    assert_eq!(
        result.pointer("/report/report/drafts/0/data/meta/doi/0").and_then(Value::as_str),
        Some("10.1000/182")
    );
    assert!(!result.to_string().contains("acorn-remote-gather"));
}
#[test]
fn test_source_consent_and_credentials_are_exact() {
    assert!(request().validate().is_ok());
    assert!(Request { consent: false, ..request() }.validate().is_err());
    assert!(Request { offline: true, ..request() }.validate().is_err());
    for url in [
        "file:///etc/passwd",
        "http://example.org",
        "https://user:secret@example.org",
        "https://example.org/#fragment",
    ] {
        assert!(Request {
            url: url.into(),
            ..request()
        }
        .validate()
        .is_err());
    }
    assert!(headers(&request(), Some("secret")).is_err());
    let private = Request {
        profile: Some("default".into()),
        ..request()
    };
    assert!(headers(&private, None).is_err());
    assert!(headers(&private, Some("fixture-secret"))
        .unwrap()
        .get("private-token")
        .unwrap()
        .is_sensitive());
}
