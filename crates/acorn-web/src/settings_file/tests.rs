use super::*;
use crate::dashboard::TileLayout;
use crate::planning::bookmarks::{ActivityBookmark, Bookmark, BookmarkList, Bookmarkable};
use acorn_schema::browser_storage::STORED_VALUES;

fn check(key: &str, raw: &str) -> bool {
    STORED_VALUES.iter().any(|stored| stored.key == key && stored.check(raw).is_ok())
}
/// Whether the storage rules allow `bookmarks` as the app saves them.
fn is_allowed<T: Bookmarkable>(bookmarks: &[T]) -> bool {
    let saved = bookmarks
        .iter()
        .fold(BookmarkList::default(), |saved, bookmark: &T| saved.toggled(bookmark.clone()));
    saved.iter().len() == bookmarks.len() && check(T::STORAGE, &saved.to_json())
}
#[test]
fn test_settings_file_explains_why_it_cannot_be_imported() {
    let file = "{\"format\":\"acorn.settings\",\"version\":1,\"appearance\":{\"theme\":\"neon\"}}";
    let error = imported_settings(file).err().unwrap_or_default();
    assert!(
        error.contains("“theme” under “appearance”") && error.ends_with("Your settings are unchanged."),
        "{error}"
    );
    let other = imported_settings("{}").err();
    assert_eq!(other.as_deref(), Some("This is not an ACORN settings file. Your settings are unchanged."));
}
#[test]
fn test_storage_rules_agree_with_the_dashboard() {
    [
        "",
        "{\"schema\":1,\"pages\":{\"portfolio\":{}}}",
        "{\"schema\":2,\"pages\":[]}",
        "{\"schema\":2,\"pages\":{\"portfolio\":{\"tiles\":\"corrupt\"}}}",
        "{\"schema\":3,\"pages\":{\"portfolio\":{\"tiles\":[]}}}",
        &TileLayout::default().to_saved(),
    ]
    .into_iter()
    .for_each(|raw| assert_eq!(check("acorn.v1.layout.dashboard", raw), TileLayout::from_saved(raw).is_some(), "{raw}"));
}
#[test]
fn test_storage_rules_allow_saved_bookmarks() {
    assert!(is_allowed(&[Bookmark::plan("plan"), Bookmark::phase("plan", "A-01")]));
    assert!(is_allowed(&[ActivityBookmark::new("bucket/index.json")]));
}
