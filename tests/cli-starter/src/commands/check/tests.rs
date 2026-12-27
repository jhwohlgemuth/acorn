use super::*;

#[test]
fn test_check_lists_empty_fields() {
    let findings = Note::parse(r#"{"title": " ", "body": "text"}"#).unwrap().check();
    assert_eq!(findings.problems, ["title is empty"]);
}
#[test]
fn test_parse_reports_every_error() {
    let message = Note::parse(r#"{"title": 1, "body": 2}"#).unwrap_err().to_string();
    assert_eq!(message.matches("invalid type").count(), 2, "{message}");
}
#[test]
fn test_parse_rejects_unknown_fields() {
    assert!(Note::parse(r#"{"title": "a", "body": "b", "extra": 1}"#).is_err());
}
