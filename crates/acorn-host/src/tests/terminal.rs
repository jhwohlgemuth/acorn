use crate::terminal::{escape_controls, Label};

#[cfg(not(feature = "terminal"))]
#[test]
fn plain_labels_do_not_require_color_support() {
    assert_eq!(Label::fail(), " ✗ FAIL ");
    assert_eq!(Label::pass(), "✅ SUCCESS");
    assert_eq!(Label::rejected(), format!("{}REJECTED ", Label::STOP_SIGN));
    assert_eq!(Label::using(), "USING");
}
#[cfg(feature = "terminal")]
#[test]
fn styled_labels_preserve_their_text() {
    assert!(Label::fail().contains("FAIL"));
    assert!(Label::pass().contains("SUCCESS"));
    assert!(Label::rejected().contains(Label::STOP_SIGN));
    assert!(Label::using().contains("USING"));
}
#[test]
fn test_escape_controls_keeps_layout_and_printable_text() {
    let text = "--- a/☃\n+\\ tab\there\r\n é\n";
    assert_eq!(escape_controls(text), text);
}
#[test]
fn test_escape_controls_shows_every_terminal_control() {
    assert_eq!(escape_controls("\u{1b}[2J\0\u{7}\u{7f}\u{9b}m"), r"\u{1b}[2J\u{0}\u{7}\u{7f}\u{9b}m");
    assert_eq!(escape_controls("over\rwrite\r"), r"over\rwrite\r");
    assert_eq!(escape_controls("\u{202e}txt\u{2069}"), r"\u{202e}txt\u{2069}");
}
