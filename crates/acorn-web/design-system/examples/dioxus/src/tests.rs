use super::{document, ACTIVITIES};

#[test]
fn test_activity_search_ignores_case_and_reads_status() {
    let found = |query: &str| ACTIVITIES.iter().filter(|activity| activity.matches(query)).count();
    assert_eq!(found(" RIVER "), 1);
    assert_eq!(found("active"), 1);
    assert_eq!(found(""), ACTIVITIES.len());
    assert_eq!(found("zzz"), 0);
}
#[test]
fn test_document_links_only_package_files() {
    let html = document("light", None);
    assert!(html.contains(r#"href="../../tokens/tokens.css""#));
    assert!(html.contains(r#"href="../html/styles.css""#));
    assert!(html.contains("../../assets/themes/light/app-icon.svg"));
    assert!(!html.contains("://"));
}
#[test]
fn test_document_opens_drawer_over_inert_page() {
    let closed = document("dark", None);
    let open = document("dark", Some(1));
    assert!(!closed.contains(r#"role="dialog""#) && !closed.contains("inert"));
    for needle in [
        r#"aria-modal="true""#,
        r#"aria-labelledby="drawer-heading""#,
        r#"role="tablist""#,
        r#"aria-selected="true""#,
        r#"role="tabpanel""#,
        "Records water level",
    ] {
        assert!(open.contains(needle), "{needle}");
    }
    assert_eq!(open.matches("inert").count(), 3);
}
#[test]
fn test_document_sets_theme_and_accessible_structure() {
    let light = document("light", None);
    let dark = document("dark", None);
    assert!(light.contains(r#"data-theme="light""#));
    assert!(!dark.contains("data-theme="));
    for needle in [
        r#"aria-current="page""#,
        r#"role="status""#,
        r#"scope="col""#,
        r#"aria-pressed="true""#,
        r#"aria-label="Density""#,
        r#"class="portfolio" data-layout="tiles""#,
        r#"type="search""#,
    ] {
        assert!(light.contains(needle), "{needle}");
    }
}
#[test]
fn test_manifest_imports_no_acorn_crate() {
    let manifest = include_str!("../Cargo.toml");
    let dependencies = manifest.split("[dependencies]").nth(1).unwrap_or_default();
    assert!(!dependencies.contains("acorn"));
}
