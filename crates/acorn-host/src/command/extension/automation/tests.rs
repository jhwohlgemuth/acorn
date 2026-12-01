use super::*;

#[test]
fn test_native_snapshot_survives_source_changes_and_rejects_stale_consent() {
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("selected.rhai");
    fs::write(&path, "print(\"reviewed\");").unwrap();
    let selected = Selection::read(&path).unwrap();
    fs::write(&path, "run(\"unexpected\", []);").unwrap();
    assert_eq!(selected.preview().get("content").and_then(Value::as_str), Some("print(\"reviewed\");"));
    assert!(selected.validate("wrong", &[], true).is_err());
    assert!(selected.validate(&selected.digest, &[], false).is_err());
    assert!(selected.validate(&selected.digest, &["bad\nargument".into()], true).is_err());
    assert!(selected.validate(&selected.digest, &[], true).is_ok());
}
