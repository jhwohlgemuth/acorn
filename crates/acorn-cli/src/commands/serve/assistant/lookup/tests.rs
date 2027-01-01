use super::*;
use serde_json::from_value;

#[test]
fn test_candidates_keep_what_identifies_them() {
    let person =
        json!({"orcid-id": "0000-0002-1825-0097", "given-names": "Josiah", "family-names": "Carberry", "institution-name": ["Brown University"]});
    let found = json!({"@num-found": 1, "@xmlns:expanded-search": "x", "expanded-result": [person]});
    let expected = json!({"name": "Josiah Carberry", "orcid": "0000-0002-1825-0097", "organizations": ["Brown University"]});
    assert_eq!(people(&from_value(found).unwrap()), json!({"candidates": [expected], "total": 1}));
    let project = osti::Project {
        software_title: "Solver".to_string(),
        doi: Some("10.11578/dc.1".to_string()),
        ..osti::Project::default()
    };
    let response = osti::SearchResponse {
        has_more: true,
        offset: 0,
        project_total: 9,
        results: osti::SearchResults::Projects(vec![project; MAX_CANDIDATES + 1]),
    };
    let listed = software(&response);
    assert_eq!(listed.get("candidates").and_then(Value::as_array).map(Vec::len), Some(MAX_CANDIDATES));
    assert_eq!(listed.pointer("/total"), Some(&json!(9)));
    assert_eq!(listed.pointer("/candidates/0/doi"), Some(&json!("10.11578/dc.1")));
}
#[test]
fn test_phrases_cannot_leave_their_quotes() {
    assert_eq!(phrase("Oak Ridge"), "\"Oak Ridge\"");
    assert_eq!(phrase("x\" OR email:\"a\\"), "\"x  OR email: a\"");
}
