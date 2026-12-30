use super::*;
use serde_json::json;

#[test]
fn test_draft_copy_preserves_sources_and_selects_new_content() {
    let initial = Workspace::default()
        .with_local_file(
            SuppliedFile {
                path: "discovered-project/index.json".into(),
                content: "{\"title\":\"Original\"}".into(),
            },
            "2026-12-29",
        )
        .unwrap();
    let next = initial
        .with_local_file(
            SuppliedFile {
                path: "discovered-project/index.json".into(),
                content: "{\"title\":\"Draft\"}".into(),
            },
            "2026-12-29",
        )
        .unwrap();
    assert_eq!(next.files.len(), 2);
    assert_eq!(next.content(), "{\"title\":\"Draft\"}");
    assert!(initial.files.iter().all(|file| next.files.contains(file)));
    assert_eq!(initial.selected.as_deref(), Some("2026-12-29/discovered-project/index.json"));
    assert_eq!(next.selected.as_deref(), Some("2026-12-29/discovered-project-2/index.json"));
}
#[test]
fn test_draft_extraction_uses_only_known_report_envelopes() {
    let draft = json!({"data":{"title":"Draft"},"identities":["doi:10.1234/example"],"provenance":[]});
    for report in [
        json!({"drafts":[draft]}),
        json!({"report":{"drafts":[draft]}}),
        json!({"report":{"report":{"drafts":[draft]}}}),
    ] {
        assert_eq!(drafts(&report), vec![draft.clone()]);
    }
    assert!(drafts(&json!({"metadata":{"drafts":[draft]}})).is_empty());
    assert!(drafts(&json!({"drafts":[{"data":{},"identities":[],"provenance":[]}]})).is_empty());
}
