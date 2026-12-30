use super::*;
use crate::session::Selection;
use serde_json::json;

fn workspace() -> Workspace {
    let files = ["2026-12-29/converted.yaml", "2026-12-29/index.json", "project/index.json"]
        .map(|path| SuppliedFile {
            path: path.into(),
            content: "{}".into(),
        })
        .into();
    let mut loaded = Workspace::default().replace(Selection { files, skipped: 0 });
    loaded.selected = Some("2026-12-29/index.json".into());
    loaded.validations.insert("2026-12-29/index.json".into(), json!({"valid": true}));
    loaded.names.insert("project".into(), "Field work".into());
    loaded
}

#[test]
fn test_deleting_a_file_clears_only_what_belongs_to_it() {
    let before = workspace();
    let next = before.without_file("2026-12-29/index.json");
    assert_eq!(next.files.len(), 2);
    assert_eq!(next.selected, None);
    assert!(next.validations.is_empty());
    assert_eq!(next.names, before.names);
    let other = before.without_file("2026-12-29/converted.yaml");
    assert_eq!(other.selected, before.selected);
    assert_eq!(other.validations, before.validations);
    assert!(before.without_file("project/index.json").names.is_empty(), "an empty source has no name");
}
#[test]
fn test_name_parts_split_off_only_the_last_extension() {
    assert_eq!(name_parts("a.b/site.v2.json"), ("site.v2", ".json"));
    assert_eq!(name_parts("2026-12-29/.acorn.yaml"), (".acorn", ".yaml"));
    assert_eq!(name_parts("LICENSE"), ("LICENSE", ""));
}
#[test]
fn test_renaming_a_file_keeps_its_type() {
    for (typed, expected) in [
        ("site", "site.json"),
        ("site.json", "site.json"),
        ("site.JSON", "site.json"),
        ("site.v2", "site.v2.json"),
        ("site.yaml", "site.yaml.json"),
        ("photo.png", "photo.png.json"),
    ] {
        let (next, path) = workspace().with_renamed_file("project/index.json", typed).unwrap();
        assert_eq!(path, format!("project/{expected}"), "{typed}");
        assert!(next.files.iter().any(|file| file.path == path));
    }
}
#[test]
fn test_renaming_a_file_moves_its_selection_and_validation() {
    let (next, path) = workspace().with_renamed_file("2026-12-29/index.json", " site ").unwrap();
    assert_eq!(path, "2026-12-29/site.json");
    assert_eq!(next.files.len(), 3);
    assert_eq!(next.selected.as_deref(), Some("2026-12-29/site.json"));
    assert_eq!(next.validations.keys().collect::<Vec<_>>(), ["2026-12-29/site.json"]);
    let (only, _) = workspace().with_renamed_file("project/index.json", "record").unwrap();
    assert_eq!(
        only.source_name("project"),
        "Field work",
        "renaming the only file keeps its source's name"
    );
}
#[test]
fn test_renaming_refuses_names_that_lose_a_file() {
    let loaded = workspace();
    let taken = loaded.with_file(SuppliedFile {
        path: "2026-12-29/site.json".into(),
        content: "{}".into(),
    });
    assert!(taken.unwrap().with_renamed_file("2026-12-29/index.json", "site").is_err(), "taken");
    for name in ["", "  ", ".json", "a/b", "..\\b", "."] {
        assert!(loaded.with_renamed_file("2026-12-29/index.json", name).is_err(), "{name:?}");
    }
    let long = "a".repeat(FILE_NAME_LIMIT.saturating_add(1));
    assert!(loaded.with_renamed_file("2026-12-29/index.json", &long).is_err());
    assert!(loaded.with_renamed_file("gone.json", "here").is_err());
    assert_eq!(
        loaded.with_renamed_file("2026-12-29/index.json", "index").unwrap().0,
        loaded,
        "keeping the name changes nothing"
    );
}
