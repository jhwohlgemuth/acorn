#![allow(clippy::expect_used, clippy::unwrap_used)]
use super::*;
use alloc::{string::ToString, vec::Vec};

#[test]
fn test_schema_version_defaults_to_2_0_0() {
    assert_eq!(AcreSchemaVersion::default(), AcreSchemaVersion::V2_0_0);
}
#[test]
fn test_schema_version_rejects_unsupported_versions() {
    let message = eserde::json::from_str::<AcreSchemaVersion>(r#""v2.0.0""#)
        .expect_err("unsupported version")
        .into_iter()
        .map(|error| error.to_string())
        .collect::<Vec<_>>()
        .join("\n");
    assert!(message.contains("unknown variant `v2.0.0`"), "{message}");
    assert!(serde_json::from_str::<AcreSchemaVersion>(r#""1.0.0""#).is_err());
}
#[test]
fn test_schema_version_serializes_as_dotted_string() {
    assert_eq!(serde_json::to_string(&AcreSchemaVersion::V2_0_0).unwrap(), r#""2.0.0""#);
    assert_eq!(
        serde_json::from_str::<AcreSchemaVersion>(r#""2.0.0""#).unwrap(),
        AcreSchemaVersion::V2_0_0
    );
}
