//! Documents that are not valid ACRE fail in the portable parser.
#![allow(clippy::expect_used)]
use acorn_acre::AcreConfiguration;
use acorn_core::util::MimeType;
use acorn_schema::validation::Validate;

#[test]
fn test_unknown_bucket_reference_fails_validation() {
    let document = AcreConfiguration::parse(
        r#"{"folders":{"id":"pilot","bucket":"missing","path":"pilot/index.json"}}"#,
        MimeType::Json,
    )
    .expect("folder parses");
    assert!(document.validate().is_err());
}
#[test]
fn test_unknown_field_is_rejected() {
    let parsed = AcreConfiguration::parse(r#"{"schemaVersion":"2.0.0","notAField":true}"#, MimeType::Json);
    assert!(parsed.is_err());
}
#[test]
fn test_unsupported_schema_version_is_rejected() {
    let parsed = AcreConfiguration::parse(r#"{"schemaVersion":"1.0.0"}"#, MimeType::Json);
    assert!(parsed.is_err());
}
