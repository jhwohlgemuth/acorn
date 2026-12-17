use super::Draft;
use crate::assistant::display::{EditView, ProposalView};
use crate::assistant::SharedSource;
use acorn_web::session::SuppliedFile;

fn source(content: &str) -> SharedSource {
    let file = SuppliedFile {
        path: "projects/a.json".into(),
        content: content.into(),
    };
    SharedSource::project(&file, None).unwrap()
}
fn proposal(expected: &str, replacement: &str, current: bool) -> ProposalView {
    ProposalView {
        current,
        finding: None,
        edits: vec![EditView {
            expected: expected.into(),
            replacement: replacement.into(),
        }],
        id: "p".into(),
        summary: "s".into(),
    }
}
#[test]
fn test_review_accepted_proposals_build_one_draft() {
    let shared = source("{\"title\": \"A\", \"status\": \"x\"}");
    let first = Draft::accept(None, &shared, "1:p", &proposal("\"A\"", "\"B\"", true)).unwrap();
    let second = Draft::accept(Some(&first), &shared, "2:p", &proposal("\"x\"", "\"y\"", true)).unwrap();
    assert_eq!(second.content, "{\"title\": \"B\", \"status\": \"y\"}");
    assert_eq!(second.accepted, ["1:p", "2:p"]);
    assert_eq!(second.file_name(), "a.json");
    assert_eq!(shared.content, "{\"title\": \"A\", \"status\": \"x\"}", "the shared source is unchanged");
}
#[test]
fn test_review_rejects_repeated_stale_and_unapplicable_proposals() {
    let shared = source("{\"title\": \"A\"}");
    let draft = Draft::accept(None, &shared, "1:p", &proposal("\"A\"", "\"B\"", true)).unwrap();
    assert!(
        Draft::accept(Some(&draft), &shared, "1:p", &proposal("\"B\"", "\"C\"", true)).is_err(),
        "accepting twice"
    );
    assert!(
        Draft::accept(None, &shared, "1:p", &proposal("\"A\"", "\"B\"", false)).is_err(),
        "not current"
    );
    assert!(
        Draft::accept(Some(&draft), &shared, "2:p", &proposal("\"A\"", "\"C\"", true)).is_err(),
        "no longer in the draft"
    );
    assert!(draft.is_stale(Some(&source("{\"title\": \"Z\"}").fingerprint)));
    assert!(draft.is_stale(None));
    assert!(!draft.is_stale(Some(&shared.fingerprint)));
    let edited = source("{\"title\": \"A\", \"x\": 1}");
    let restarted = Draft::accept(Some(&draft), &edited, "3:p", &proposal("\"A\"", "\"Q\"", true)).unwrap();
    assert_eq!(restarted.accepted, ["3:p"], "a draft of another version is not reused");
}
#[test]
fn test_review_status_reports_revalidation() {
    let shared = source("{}");
    let draft = Draft::accept(None, &shared, "1:p", &proposal("{}", "{ }", true)).unwrap();
    assert_eq!(draft.status(), "Draft not revalidated in this format");
}
