use crate::tabs::{active_name, neighbor, tab_id, TabItem};
use dioxus::prelude::Key;

fn items() -> Vec<TabItem> {
    ["preview", "source", "checks"]
        .into_iter()
        .map(|name| TabItem::new(name, name, None))
        .collect()
}
#[test]
fn test_active_name_defaults_to_first_tab() {
    assert_eq!(active_name(&items(), ""), "preview");
    assert_eq!(active_name(&items(), "missing"), "preview");
    assert_eq!(active_name(&[], "missing"), "");
}
#[test]
fn test_active_name_keeps_known_selection() {
    assert_eq!(active_name(&items(), "checks"), "checks");
}
#[test]
fn test_neighbor_ignores_other_keys_and_empty_lists() {
    assert_eq!(neighbor(&items(), "preview", &Key::Enter), None);
    assert_eq!(neighbor(&[], "preview", &Key::ArrowRight), None);
}
#[test]
fn test_neighbor_jumps_to_first_and_last() {
    assert_eq!(neighbor(&items(), "source", &Key::Home).as_deref(), Some("preview"));
    assert_eq!(neighbor(&items(), "source", &Key::End).as_deref(), Some("checks"));
}
#[test]
fn test_neighbor_wraps_arrow_navigation() {
    assert_eq!(neighbor(&items(), "checks", &Key::ArrowRight).as_deref(), Some("preview"));
    assert_eq!(neighbor(&items(), "preview", &Key::ArrowLeft).as_deref(), Some("checks"));
    assert_eq!(neighbor(&items(), "preview", &Key::ArrowRight).as_deref(), Some("source"));
}
#[test]
fn test_tab_id_combines_prefix_and_name() {
    assert_eq!(tab_id("details", "source"), "details-tab-source");
}
