use super::document;

#[test]
fn test_document_links_only_package_files() {
    let html = document("light");
    assert!(html.contains(r#"href="../../tokens/tokens.css""#));
    assert!(html.contains(r#"href="../html/styles.css""#));
    assert!(html.contains("../../assets/themes/light/app-icon.svg"));
    assert!(!html.contains("://"));
}
#[test]
fn test_document_sets_theme_and_accessible_structure() {
    let light = document("light");
    let dark = document("dark");
    assert!(light.contains(r#"data-theme="light""#));
    assert!(!dark.contains("data-theme="));
    for needle in [
        r#"aria-current="page""#,
        r#"role="status""#,
        r#"scope="col""#,
        r#"aria-pressed="true""#,
        r#"aria-label="Density""#,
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
