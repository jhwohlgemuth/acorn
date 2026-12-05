use super::*;
use crate::prelude::{format, String, ToString};
use proptest::prelude::*;

fn rendered(value: &str) -> String {
    Untrusted::<&str>::new(value).terminal().to_string()
}
proptest! {
    #[test]
    fn test_terminal_output_has_no_removable_characters(value in any::<String>()) {
        let output = rendered(&value);
        prop_assert!(!output.chars().any(is_removed));
    }
}
#[test]
fn test_as_unreviewed_borrows_value() {
    let value: Untrusted = Untrusted::new("text");
    #[expect(clippy::disallowed_methods, reason = "test observes the audited accessor")]
    let borrowed = value.as_unreviewed();
    assert_eq!(borrowed, "text");
}
#[test]
fn test_debug_labels_value() {
    assert_eq!(format!("{:?}", Untrusted::<&str>::new("a\u{1b}b")), "Untrusted(\"a\\u{1b}b\")");
}
#[test]
fn test_deserialize_marks_value_untrusted() {
    let value: Untrusted = serde_json::from_str("\"text\"").expect("deserialize untrusted text");
    assert_eq!(value, Untrusted::new("text"));
}
#[test]
fn test_into_unreviewed_releases_value() {
    #[expect(clippy::disallowed_methods, reason = "test observes the audited accessor")]
    let value = Untrusted::<String>::new("text").into_unreviewed();
    assert_eq!(value, "text");
}
#[test]
fn test_map_keeps_label() {
    let mapped: Untrusted<usize> = Untrusted::<&str>::new("four").map(str::len);
    assert_eq!(mapped, Untrusted::new(4_usize));
}
#[test]
fn test_new_accepts_str_and_string() {
    let borrowed: Untrusted = Untrusted::new("text");
    let owned: Untrusted = Untrusted::new(String::from("text"));
    assert_eq!(borrowed, owned);
}
#[test]
fn test_ordering_retains_the_label_and_inner_order() {
    let first: Untrusted = Untrusted::new("alpha");
    let second: Untrusted = Untrusted::new("beta");
    assert!(first < second);
    assert_eq!(first.cmp(&Untrusted::new("alpha")), core::cmp::Ordering::Equal);
}
#[test]
fn test_satisfies_inspects_without_release() {
    let value: Untrusted = Untrusted::new("  ");
    assert!(value.satisfies(|text| text.trim().is_empty()));
    assert!(!value.satisfies(|text| text.contains('x')));
}
#[test]
fn test_schema_is_transparent() {
    assert_eq!(schemars::schema_for!(Untrusted), schemars::schema_for!(String));
    assert_eq!(schemars::schema_for!(Untrusted<u8>), schemars::schema_for!(u8));
}
#[test]
fn test_serialize_is_transparent() {
    let json = serde_json::to_string(&Untrusted::<&str>::new("text")).expect("serialize untrusted text");
    assert_eq!(json, "\"text\"");
}
#[test]
fn test_terminal_drops_bidi_controls() {
    assert_eq!(rendered("a\u{202E}b\u{2066}c\u{2069}"), "abc");
}
#[test]
fn test_terminal_drops_c1_sequences() {
    assert_eq!(rendered("a\u{9b}31mb\u{9d}0;title\u{9c}c\u{85}d"), "abcd");
}
#[test]
fn test_terminal_drops_carriage_return_and_bell() {
    assert_eq!(rendered("fake\rreal\u{7}\u{8}"), "fakereal");
}
#[test]
fn test_terminal_drops_csi_and_bel_terminated_osc() {
    assert_eq!(rendered("\u{1b}[2J\u{1b}]0;x\u{7}ok"), "ok");
}
#[test]
fn test_terminal_drops_dcs_and_apc_strings() {
    assert_eq!(rendered("a\u{1b}Pq#0\u{1b}\\b\u{1b}_payload\u{1b}\\c"), "abc");
}
#[test]
fn test_terminal_drops_st_terminated_hyperlink() {
    assert_eq!(rendered("\u{1b}]8;;https://example.invalid\u{1b}\\link\u{1b}]8;;\u{1b}\\"), "link");
}
#[test]
fn test_terminal_drops_two_character_and_intermediate_escapes() {
    assert_eq!(rendered("a\u{1b}cb\u{1b}(Bc\u{1b}\u{1b}[0md"), "abcd");
}
#[test]
fn test_terminal_drops_unterminated_sequences() {
    assert_eq!(rendered("ok\u{1b}]0;never closed"), "ok");
    assert_eq!(rendered("ok\u{1b}[12"), "ok");
}
#[test]
fn test_terminal_keeps_layout_and_unicode_text() {
    assert_eq!(rendered("line one\n\tcafé — 研究 🌰"), "line one\n\tcafé — 研究 🌰");
}
#[test]
fn test_terminal_resumes_text_after_interrupted_escape() {
    assert_eq!(rendered("a\u{1b}éb\u{1b}[1;é"), "aébé");
}
#[test]
fn test_verify_releases_through_gate() {
    let parsed = Untrusted::<&str>::new("42").verify(str::parse::<u8>);
    assert_eq!(parsed, Ok(42));
    assert!(Untrusted::<&str>::new("x").verify(str::parse::<u8>).is_err());
}
