use super::*;

#[test]
fn test_effect_review_never_writes_until_apply_and_refuses_stale_targets() {
    let temporary = tempfile::tempdir().unwrap();
    let root = temporary.path().canonicalize().unwrap();
    let script = root.join("selected.rhai");
    let manifest = root.join("manifest.json");
    let input = root.join("input.json");
    let content = include_str!("../../../../../tests/fixtures/exec/link-summary.rhai");
    fs::write(&script, content).unwrap();
    fs::write(&input, r#"{"title":"Reviewed"}"#).unwrap();
    fs::write(&manifest,json!({"version":"1.0.0","scripts":[{"version":"0.2.0","id":"fixture","digest":content.digest(),"hooks":["link"],"capabilities":{"write":{"maxBytes":1024,"maxFiles":1,"roots":{"output":root}}}}]}).to_string()).unwrap();
    let inspection = inspect(&script, &manifest, &input, &root, Hook::Link).unwrap();
    assert!(!root.join("activity-summary.txt").exists());
    let proposals = evaluate(&script, &manifest, &input, &root, Hook::Link, &inspection, false).unwrap();
    assert!(!root.join("activity-summary.txt").exists());
    fs::write(root.join("activity-summary.txt"), "Concurrent edit").unwrap();
    assert!(apply(&proposals).is_err());
    assert_eq!(fs::read_to_string(root.join("activity-summary.txt")).unwrap(), "Concurrent edit");
    fs::remove_file(root.join("activity-summary.txt")).unwrap();
    assert_eq!(apply(&proposals).unwrap().get("written"), Some(&json!(1)));
    assert_eq!(fs::read_to_string(root.join("activity-summary.txt")).unwrap(), "Reviewed");
    assert!(apply(&proposals).is_err());
}
