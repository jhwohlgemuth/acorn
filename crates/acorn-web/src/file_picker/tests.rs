use super::{PickerEvent, WorkBefore};
use acorn_web::session::{Selection, SuppliedFile, Workspace};
use alloc::collections::BTreeSet;
use serde_json::json;

fn file(path: &str, content: &str) -> SuppliedFile {
    SuppliedFile {
        path: path.into(),
        content: content.into(),
    }
}
fn texts(typed: &[&str]) -> BTreeSet<String> {
    typed.iter().map(|text| (*text).to_owned()).collect()
}
fn workspace(files: Vec<SuppliedFile>) -> Workspace {
    Workspace::default().replace(Selection { files, skipped: 0 })
}

#[test]
fn test_late_bucket_files_are_not_new_work() {
    let mut loaded = workspace(vec![file("notes.md", "# Notes\n")]);
    let source = json!({"kind": "github", "host": "api.github.com", "project": "owner/project", "path": "", "revision": "abc"});
    let bucket = serde_json::from_value(json!({"source": source, "reference": "main"})).unwrap();
    loaded.buckets.insert("bucket".into(), bucket);
    let before = WorkBefore::new(&loaded, texts(&[]));
    loaded.files.push(file("bucket/index.json", "{}"));
    assert!(!before.is_overtaken(&loaded, &texts(&[])));
    loaded.files.push(file("buckets.md", "# Mine\n"));
    assert!(before.is_overtaken(&loaded, &texts(&[])));
}
#[test]
fn test_new_text_is_kept() {
    let loaded = workspace(vec![file("notes.md", "# Notes\n")]);
    // Text that was there when the files were chosen is replaced, as a load always did.
    let before = WorkBefore::new(&loaded, texts(&["# Draft\n"]));
    assert!(!before.is_overtaken(&loaded, &texts(&["# Draft\n"])));
    assert!(!before.is_overtaken(&loaded, &texts(&[])));
    assert!(before.is_overtaken(&loaded, &texts(&["# Draft\nMore\n"])));
}
#[test]
fn test_picker_events_match_the_browser_messages() {
    let reading = serde_json::from_value::<PickerEvent>(json!("reading")).unwrap();
    assert_eq!(reading, PickerEvent::Reading);
    let read = serde_json::from_value::<PickerEvent>(json!({"read": {"files": [], "skipped": 1}})).unwrap();
    assert!(matches!(read, PickerEvent::Read(_)));
}
#[test]
fn test_saved_edits_and_added_files_are_kept() {
    let before = WorkBefore::new(&workspace(vec![file("notes.md", "# Notes\n")]), texts(&[]));
    assert!(before.is_overtaken(&workspace(vec![file("notes.md", "# Edited\n")]), &texts(&[])));
    let added = workspace(vec![file("notes.md", "# Notes\n"), file("two.md", "# Two\n")]);
    assert!(before.is_overtaken(&added, &texts(&[])));
}
#[test]
fn test_showing_or_removing_files_is_not_new_work() {
    let mut loaded = workspace(vec![file("notes.md", "# Notes\n"), file("two.md", "# Two\n")]);
    let before = WorkBefore::new(&loaded, texts(&[]));
    loaded.selected = Some("two.md".into());
    assert!(!before.is_overtaken(&loaded, &texts(&[])));
    loaded.files.retain(|file| file.path == "two.md");
    assert!(!before.is_overtaken(&loaded, &texts(&[])));
}
