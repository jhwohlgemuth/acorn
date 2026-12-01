use super::*;
use crate::io::database::{backend::Connection, schema::Table, Database};
use serde_json::json;

#[test]
fn test_review_is_read_only_and_admission_refuses_stale_state() {
    let root = tempfile::tempdir().unwrap();
    let path = root.path().join("candidates.db");
    drop(Connection::open(&path).unwrap());
    let draft = ResearchActivityCandidate::new(json!({"title":"Draft"}), vec!["doi:10.1234/fixture".into()], vec![]);
    let before = std::fs::read(&path).unwrap();
    let review = execute(&path, draft.clone(), None).unwrap();
    assert_eq!(std::fs::read(&path).unwrap(), before);
    assert_eq!(review.get("action"), Some(&json!("created")));
    let result = execute(&path, draft.clone(), Some(&review)).unwrap();
    assert_eq!(result.get("action"), Some(&json!("created")));
    assert!(execute(&path, draft.clone(), Some(&review)).is_err());
    let fresh = execute(&path, draft.clone(), None).unwrap();
    assert_eq!(fresh.get("action"), Some(&json!("unchanged")));
    let database = Database::<Table>::from_path(Some(&path));
    database
        .create_or_enrich(ResearchActivityCandidate::new(
            json!({"description":"Changed"}),
            draft.identity_keys.clone(),
            vec![],
        ))
        .unwrap();
    assert!(execute(&path, draft, Some(&fresh)).is_err());
}
