use super::*;
use serde_json::json;

fn endpoint(origin: &str) -> Endpoint {
    Endpoint {
        origin: origin.into(),
        model: "fixture-model".into(),
        mode: EndpointMode::ChatCompletions,
        offline: false,
    }
}

#[test]
fn test_endpoint_origins_are_exact_and_canonical() {
    let canonical = |value: &str| exact_origin(value).map(|origin| origin.to_string());
    [
        ("https://Models.Example.org:443/", "https://models.example.org"),
        ("https://models.example.org:8443", "https://models.example.org:8443"),
        ("http://localhost:11434/", "http://localhost:11434"),
        ("http://[::1]:11434", "http://[::1]:11434"),
    ]
    .into_iter()
    .for_each(|(value, expected)| assert_eq!(canonical(value).as_deref(), Ok(expected)));
    [
        "",
        "localhost:11434",
        "https://",
        "https://models.example.org#fragment",
        "https://models.example.org:99999",
        "http://localhost.example.org",
        "http://127.0.0.1@models.example.org",
        "http://localhost\\@models.example.org",
        " https://models.example.org",
    ]
    .into_iter()
    .for_each(|value| assert!(canonical(value).is_err(), "{value}"));
}
#[test]
fn test_endpoint_policy_before_process_creation() {
    for origin in [
        "http://remote.invalid",
        "https://user:secret@remote.invalid",
        "https://remote.invalid/path",
        "https://remote.invalid?key=value",
        "file:///tmp/model",
    ] {
        assert!(endpoint(origin).validate().is_err(), "{origin}");
    }
    let mut remote = endpoint("https://remote.invalid");
    assert!(
        ask_endpoint(Path::new("missing"), "", &remote, None, &json!({}), CancellationToken::new())
            .unwrap_err()
            .contains("saved credential")
    );
    remote.offline = true;
    assert!(remote.validate().unwrap_err().contains("Offline"));
    let mut local = endpoint("http://127.0.0.1:11434");
    local.offline = true;
    assert!(local.validate().is_ok());
}
#[cfg(unix)]
#[test]
fn test_endpoint_scoped_environment_and_redaction() {
    let body = concat!("if [ \"$1\" = --version ]; then echo 'acorn-cli ", env!("CARGO_PKG_VERSION"), "'; exit; fi\n[ \"$OPENAI_API_KEY\" = synthetic-endpoint-secret ] || exit 8\n[ -z \"${ANTHROPIC_API_KEY-}\" ] || exit 9\n[ -f .env ] || exit 10\nprintf '%s' '{\"result\":{\"text\":\"synthetic-endpoint-secret reply\",\"provenance\":{\"secret\":\"synthetic-endpoint-secret\"}}}'");
    let (_guard, _directory, companion, digest) = super::super::tests::fixture(body);
    let result = ask_endpoint(
        &companion,
        &digest,
        &endpoint("https://example.invalid"),
        Some("synthetic-endpoint-secret"),
        &json!({"message":"fixture"}),
        CancellationToken::new(),
    )
    .unwrap();
    assert!(!result.to_string().contains("synthetic-endpoint-secret"));
    assert_eq!(result.get("text").unwrap(), "[REDACTED] reply");
}
#[cfg(unix)]
#[test]
fn test_needle_preview_is_offline_inert_and_isolated() {
    let body = concat!("if [ \"$1\" = --version ]; then echo 'acorn-cli ", env!("CARGO_PKG_VERSION"), "'; exit; fi\n[ \"$1 $2 $3 $4 $5 $6 $7 $8\" = '--offline --no-local-database --no-clear-cache --quiet infer --route --route-preview --custom-location' ] || exit 8\n[ -d \"$9\" ] || exit 9\nshift 9\n[ \"$1\" = -- ] || exit 10\n[ \"$2\" = '--apply $(touch forbidden)' ] || exit 11\n[ -z \"${OPENAI_API_KEY-}\" ] || exit 12\n[ -f .env ] && [ ! -s .env ] || exit 13\n[ \"$(cat .acorn.json)\" = '{}' ] || exit 14\nprintf '{\"preview\":true,\"temporary\":\"%s\"}' \"$PWD\"");
    let (_guard, directory, companion, digest) = super::super::tests::fixture(body);
    let result = preview_route(
        &companion,
        &digest,
        directory.path(),
        "--apply $(touch forbidden)",
        CancellationToken::new(),
    )
    .unwrap();
    let route: Value = serde_json::from_str(result.get("text").unwrap().as_str().unwrap()).unwrap();
    assert_eq!(route.get("preview").unwrap(), true);
    assert_eq!(result.get("finish_reason").unwrap(), "preview");
    assert!(!Path::new(route.get("temporary").unwrap().as_str().unwrap()).exists());
    assert!(!directory.path().join("forbidden").exists());
}
#[test]
fn test_needle_preview_rejects_invalid_input_before_launch() {
    for prompt in [String::new(), " ".into(), "x".repeat(8193), "bad\0prompt".into()] {
        assert!(
            preview_route(Path::new("missing"), "", Path::new("missing"), &prompt, CancellationToken::new())
                .unwrap_err()
                .contains("prompt")
        );
    }
    assert!(
        preview_route(Path::new("missing"), "", Path::new("missing"), "explain", CancellationToken::new())
            .unwrap_err()
            .contains("directory")
    );
}
