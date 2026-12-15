use crate::label::Label;

#[test]
fn test_label_parse_accepts_canonical_and_legacy_tags() {
    assert_eq!(Label::parse("os:windows").map(|label| label.name), Some("Windows"));
    assert_eq!(Label::parse("  Mac OS ").map(|label| label.id), Some("macos"));
    assert_eq!(Label::parse("platform:RHEL").map(|label| label.name), Some("Red Hat"));
    assert_eq!(
        Label::parse("os:ios").map(|label| label.logo),
        Label::parse("darwin").map(|label| label.logo)
    );
    assert!(Label::parse("os:plan9").is_none());
    assert!(Label::parse("routes").is_none());
    assert_eq!(Label::key("ubuntu"), "ubuntu");
    assert_eq!(Label::key("media"), "");
}
