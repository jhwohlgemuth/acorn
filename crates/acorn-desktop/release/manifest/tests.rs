use super::*;
use serde_json::{json, Value};

fn published() -> Value {
    let mut value: Value = serde_json::from_str(include_str!("../manifest.json")).unwrap();
    let row = value
        .get_mut("channels")
        .unwrap()
        .as_array_mut()
        .unwrap()
        .iter_mut()
        .find(|row| row.get("channel").and_then(Value::as_str) == Some("homebrew"))
        .unwrap();
    row["state"] = json!("available");
    row["artifacts"] = json!([{"architecture":"aarch64","companion_sha256":"a".repeat(64),"daemon_sha256":"f".repeat(64),"frontend_sha256":"b".repeat(64),"revision":"c".repeat(40),"sha256":"d".repeat(64),"signed_and_notarized":true,"skill_sha256":"e".repeat(64),"url":format!("{REGISTRY}/1.2.3/acorn-desktop-1.2.3-macos-aarch64.dmg"),"version":"1.2.3"}]);
    value
}

#[test]
fn test_pending_catalog_and_verified_artifact() {
    assert!(parse(include_str!("../manifest.json"), "1.2.3").is_ok());
    assert!(parse(&published().to_string(), "1.2.3").is_ok());
    assert!(parse(&published().to_string(), "2.0.0").is_err());
    let mut catalog = published();
    catalog
        .get_mut("channels")
        .unwrap()
        .as_array_mut()
        .unwrap()
        .iter_mut()
        .find_map(|row| row.get_mut("artifacts").unwrap().as_array_mut().unwrap().first_mut())
        .unwrap()
        .as_object_mut()
        .unwrap()
        .insert("skills_sha256".into(), json!("9".repeat(64)));
    assert!(parse(&catalog.to_string(), "1.2.3").is_ok());
}
#[test]
fn test_rejects_missing_digests_mutable_urls_and_unsigned_macos() {
    for (field, replacement) in [
        ("daemon_sha256", json!("")),
        ("skill_sha256", json!("")),
        ("skills_sha256", json!("not-a-digest")),
        ("url", json!(format!("{ORIGIN}/latest.dmg"))),
        ("signed_and_notarized", json!(false)),
        ("architecture", json!("x86_64")),
    ] {
        let mut value = published();
        let artifact = value
            .get_mut("channels")
            .unwrap()
            .as_array_mut()
            .unwrap()
            .iter_mut()
            .find_map(|row| row.get_mut("artifacts").unwrap().as_array_mut().unwrap().first_mut())
            .unwrap();
        artifact[field] = replacement;
        assert!(parse(&value.to_string(), "1.2.3").is_err());
    }
}
