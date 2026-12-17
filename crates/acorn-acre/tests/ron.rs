//! RON parsing is optional and matches the JSON document when enabled.
#![allow(clippy::expect_used)]
#[cfg(feature = "alloc")]
use acorn_acre::AcreConfiguration;
#[cfg(feature = "alloc")]
use acorn_core::util::MimeType;

#[cfg(feature = "ron")]
#[test]
fn test_ron_parse_matches_equivalent_json() {
    let json = AcreConfiguration::parse(include_str!("../../../tests/fixtures/config/ron/equivalent.json"), MimeType::Json).expect("JSON fixture");
    let ron = AcreConfiguration::parse(include_str!("../../../tests/fixtures/config/ron/equivalent.ron"), MimeType::Ron).expect("RON fixture");
    assert_eq!(
        serde_json::to_value(ron).expect("RON value"),
        serde_json::to_value(json).expect("JSON value")
    );
}
#[cfg(all(feature = "alloc", not(feature = "ron")))]
#[test]
fn test_ron_without_feature_is_unsupported() {
    let error = AcreConfiguration::parse(r#"{"members": "scientist@example.org"}"#, MimeType::Ron).expect_err("RON needs the feature");
    let message = error.message();
    assert!(message.contains("ron feature"), "unexpected error: {message}");
}
