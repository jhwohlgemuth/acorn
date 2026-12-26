use super::Draft;
use crate::assistant::display::{EditView, ProposalView};
use crate::assistant::SharedSource;
use acorn_web::session::{SuppliedFile, Workspace};

fn proposal(source: &SharedSource, expected: &str, replacement: &str, current: bool) -> ProposalView {
    ProposalView {
        current,
        finding: None,
        edits: vec![EditView {
            expected: expected.into(),
            replacement: replacement.into(),
        }],
        fingerprint: source.fingerprint.clone(),
        id: "p".into(),
        summary: "s".into(),
    }
}
fn source(content: &str) -> SharedSource {
    let file = SuppliedFile {
        path: "projects/a.json".into(),
        content: content.into(),
    };
    SharedSource::project(&file, None).unwrap()
}

#[test]
fn test_review_accepted_proposals_build_one_draft() {
    let shared = source("{\"title\": \"A\", \"status\": \"x\"}");
    let first = Draft::accept(None, &shared, "1:p", &proposal(&shared, "\"A\"", "\"B\"", true)).unwrap();
    let second = Draft::accept(Some(&first), &shared, "2:p", &proposal(&shared, "\"x\"", "\"y\"", true)).unwrap();
    assert_eq!(second.content, "{\"title\": \"B\", \"status\": \"y\"}");
    assert_eq!(second.accepted, ["1:p", "2:p"]);
    assert_eq!(second.file_name(), "a.json");
    assert_eq!(shared.content, "{\"title\": \"A\", \"status\": \"x\"}", "the shared source is unchanged");
}
#[test]
fn test_review_draft_outlives_its_conversation() {
    let shared = source("{\"title\": \"A\", \"status\": \"x\"}");
    let first = Draft::accept(None, &shared, "1:p", &proposal(&shared, "\"A\"", "\"B\"", true))
        .unwrap()
        .detached();
    assert_eq!(first.accepted.len(), 1);
    let next = Draft::accept(Some(&first), &shared, "1:p", &proposal(&shared, "\"x\"", "\"y\"", true)).unwrap();
    assert_eq!(
        next.content, "{\"title\": \"B\", \"status\": \"y\"}",
        "a later conversation reuses the number"
    );
    assert_eq!(next.accepted.len(), 2);
}
#[test]
fn test_review_rejects_repeated_stale_and_unapplicable_proposals() {
    let shared = source("{\"title\": \"A\"}");
    let draft = Draft::accept(None, &shared, "1:p", &proposal(&shared, "\"A\"", "\"B\"", true)).unwrap();
    assert!(
        Draft::accept(Some(&draft), &shared, "1:p", &proposal(&shared, "\"B\"", "\"C\"", true)).is_err(),
        "accepting twice"
    );
    assert!(
        Draft::accept(None, &shared, "1:p", &proposal(&shared, "\"A\"", "\"B\"", false)).is_err(),
        "not current"
    );
    assert!(
        Draft::accept(Some(&draft), &shared, "2:p", &proposal(&shared, "\"A\"", "\"C\"", true)).is_err(),
        "no longer in the draft"
    );
    assert!(draft.is_stale(Some(&source("{\"title\": \"Z\"}").fingerprint)));
    assert!(draft.is_stale(None));
    assert!(!draft.is_stale(Some(&shared.fingerprint)));
    let edited = source("{\"title\": \"A\", \"x\": 1}");
    assert!(
        Draft::accept(None, &edited, "3:p", &proposal(&shared, "\"A\"", "\"Q\"", true)).is_err(),
        "made for another file"
    );
    let restarted = Draft::accept(Some(&draft), &edited, "3:p", &proposal(&edited, "\"A\"", "\"Q\"", true)).unwrap();
    assert_eq!(restarted.accepted, ["3:p"], "a draft of another version is not reused");
}
#[test]
fn test_review_saved_draft_finds_a_file_with_a_shortened_label() {
    let file = SuppliedFile {
        path: format!("{}/a.json", "folder/".repeat(50)),
        content: "{\"title\": \"A\"}".into(),
    };
    let shared = SharedSource::project(&file, None).unwrap();
    assert!(shared.label.len() < file.path.len());
    let draft = Draft::accept(None, &shared, "1:p", &proposal(&shared, "\"A\"", "\"B\"", true)).unwrap();
    let workspace = Workspace {
        files: vec![file.clone()],
        ..Workspace::default()
    };
    assert_eq!(draft.replaced_in(&workspace).map(|(_, saved)| saved.path), Some(file.path));
}
#[test]
fn test_review_saved_draft_replaces_only_its_original() {
    let shared = source("{\"title\": \"A\"}");
    let draft = Draft::accept(None, &shared, "1:p", &proposal(&shared, "\"A\"", "\"B\"", true)).unwrap();
    let workspace = |content: &str| {
        let file = |path: &str, content: &str| SuppliedFile {
            path: path.into(),
            content: content.into(),
        };
        let selected = "projects/a.json".to_owned();
        Workspace {
            files: vec![file("copy/projects/a.json", "{\"title\": \"A\"}"), file(&selected, content)],
            selected: Some(selected.clone()),
            validations: [(selected, serde_json::json!({"valid": true}))].into(),
            ..Workspace::default()
        }
    };
    let (next, file) = draft.replaced_in(&workspace(&shared.content)).unwrap();
    assert_eq!(next.selected_file(), Some(&file));
    assert_eq!(&*file.content, draft.content);
    assert_eq!(
        next.files.first().map(|file| &*file.content),
        Some(shared.content.as_str()),
        "another file with the same text stays"
    );
    let stale = serde_json::json!({"valid": true, "stale": true});
    assert_eq!(next.validations.get(&file.path), Some(&stale), "the earlier validation no longer applies");
    assert!(draft.replaced_in(&workspace("{\"title\": \"C\"}")).is_none(), "the file changed");
}
#[test]
fn test_review_status_reports_revalidation() {
    let shared = source("{}");
    let draft = Draft::accept(None, &shared, "1:p", &proposal(&shared, "{}", "{ }", true)).unwrap();
    assert_eq!(draft.status(), "Draft not revalidated in this format");
}
