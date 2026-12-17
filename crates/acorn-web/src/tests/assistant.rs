use super::{fingerprint, format_of, SharedDiagnostic, SharedSource, DIAGNOSTIC_LIMIT, SOURCE_LIMIT};
use acorn_web::session::SuppliedFile;
use serde_json::{json, Value};

fn diagnostic(index: usize) -> Value {
    json!({"category":"schema","code":"type","kind":"validation","message":format!("finding {index}"),"params":{"secret":"no"},"path":"title","severity":"error"})
}
fn file(path: &str, content: &str) -> SuppliedFile {
    SuppliedFile {
        path: path.into(),
        content: content.into(),
    }
}
#[test]
fn test_assistant_changed_content_changes_fingerprint() {
    let before = SharedSource::project(&file("a.json", "{\"title\": 1}"), None).unwrap();
    let after = SharedSource::project(&file("a.json", "{\"title\": 2}"), None).unwrap();
    assert_ne!(before, after);
    assert_eq!(before.label, after.label);
    assert_ne!(before.fingerprint, after.fingerprint);
}
#[test]
fn test_assistant_diagnostics_are_capped_and_counted() {
    let diagnostics = (0..60).map(diagnostic).collect::<Vec<_>>();
    let source = SharedSource::project(&file("a.json", "{}"), Some(&json!({"valid":false,"diagnostics":diagnostics}))).unwrap();
    let validation = source.validation.unwrap();
    assert_eq!(validation.diagnostics.len(), DIAGNOSTIC_LIMIT);
    assert_eq!(validation.diagnostic_count, 60);
    assert!(validation.truncated);
    assert!(!validation.valid);
}
#[test]
fn test_assistant_diagnostics_drop_params_and_unknown_values() {
    let shared = SharedDiagnostic::from_value(&diagnostic(0)).unwrap();
    let text = serde_json::to_string(&shared).unwrap();
    assert!(!text.contains("params") && !text.contains("secret"));
    assert!(SharedDiagnostic::from_value(&json!({"category":"made-up","kind":"validation","severity":"error","message":"x"})).is_none());
    assert!(SharedDiagnostic::from_value(&json!({"category":"schema","kind":"validation","severity":"discovered","message":"x"})).is_none());
}
#[test]
fn test_assistant_fingerprint_matches_contract_example() {
    assert_eq!(
        fingerprint("{\"title\": 1}"),
        "sha256:3ada00bfed3a9aad4a1de0a885392a2e53c37169f4b03690d3f6dcff97b42470"
    );
}
#[test]
fn test_assistant_formats_follow_extensions() {
    let formats = ["a.json", "a.JSONC", "a.yml", "a.yaml", "README.md", "a.zon", "a.toml", "noext"].map(format_of);
    assert_eq!(formats, ["json", "jsonc", "yaml", "yaml", "markdown", "zon", "other", "other"]);
}
#[test]
fn test_assistant_long_label_keeps_its_end() {
    let path = format!("{}/a.json", "d".repeat(300));
    let source = SharedSource::project(&file(&path, "{}"), None).unwrap();
    assert_eq!(source.label.chars().count(), 256);
    assert!(source.label.ends_with("d/a.json"));
}
#[test]
fn test_assistant_oversized_content_is_refused() {
    assert!(SharedSource::project(&file("big.json", &"x".repeat(SOURCE_LIMIT)), None).is_err());
}
#[test]
fn test_assistant_source_fits_budget_with_diagnostics() {
    let content = "x".repeat(SOURCE_LIMIT - 2_000);
    let diagnostics = (0..50).map(diagnostic).collect::<Vec<_>>();
    let source = SharedSource::project(&file("a.json", &content), Some(&json!({"valid":false,"diagnostics":diagnostics}))).unwrap();
    let validation = source.validation.clone().unwrap();
    assert!(source.size() <= SOURCE_LIMIT);
    assert!(validation.truncated);
    assert!(!validation.diagnostics.is_empty() && validation.diagnostics.len() < 50);
    assert_eq!(validation.diagnostic_count, 50);
}
#[test]
fn test_assistant_stale_validation_is_not_shared() {
    let stale = json!({"valid":true,"stale":true,"diagnostics":[]});
    assert!(SharedSource::project(&file("a.json", "{}"), Some(&stale)).unwrap().validation.is_none());
    let fresh = json!({"valid":true,"diagnostics":[]});
    let validation = SharedSource::project(&file("a.json", "{}"), Some(&fresh)).unwrap().validation.unwrap();
    assert!(validation.valid && !validation.truncated && validation.diagnostic_count == 0);
}
#[test]
fn test_assistant_wire_shape_matches_contract() {
    let source = SharedSource::project(
        &file("activities/a.json", "{\"title\": 1}"),
        Some(&json!({"valid":false,"diagnostics":[diagnostic(0)]})),
    )
    .unwrap();
    let value = serde_json::to_value(&source).unwrap();
    let keys = value.as_object().unwrap().keys().cloned().collect::<Vec<_>>();
    assert_eq!(keys, ["content", "fingerprint", "format", "label", "validation"]);
    assert_eq!(
        value.pointer("/validation/diagnostics/0"),
        Some(&json!({"category":"schema","code":"type","kind":"validation","message":"finding 0","path":"title","severity":"error"}))
    );
}
