use super::*;

#[test]
fn test_hook_manifest_accepts_only_effectless_authorizations() {
    for scripts in [
        json!({"capabilities":{}}),
        json!([{"capabilities":{"mutation":false,"read":null}}]),
        json!({"id":"plain"}),
    ] {
        assert!(validate_check_manifest(&json!({"scripts":scripts}).to_string()).is_ok());
    }
    for capabilities in [
        json!({"mutation":true}),
        json!({"read":{"roots":{"data":"/tmp"}}}),
        json!({"write":{}}),
        json!({"network":{}}),
        json!({"futureCapability":true}),
        Value::Null,
    ] {
        assert!(validate_check_manifest(&json!({"scripts":{"capabilities":capabilities}}).to_string()).is_err());
    }
    assert!(validate_check_manifest(r#"{"scripts":[]}"#).is_err());
    assert!(validate_check_manifest(r#"{"scripts":[{}, {"capabilities":{"mutation":true}}]}"#).is_err());
}
#[test]
fn test_hook_requires_explicit_consent_and_bounded_input() {
    let request = ExtensionRequest::HookCheck {
        consent: false,
        input: "{}".into(),
        input_format: MimeType::Json,
        manifest: r#"{"scripts":{}}"#.into(),
        script: "fn check(ctx) { [] }".into(),
    };
    assert!(request.validate().is_err());
    let oversized = ExtensionRequest::HookCheck {
        consent: true,
        input: "x".repeat(2 * 1024 * 1024 + 1),
        input_format: MimeType::Text,
        manifest: r#"{"scripts":{}}"#.into(),
        script: "fn check(ctx) { [] }".into(),
    };
    assert!(oversized.validate().is_err());
}
