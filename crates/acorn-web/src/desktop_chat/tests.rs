use super::initially_hidden;

#[test]
fn test_desktop_saved_hidden_choice_wins() {
    assert!(initially_hidden(Some(true), true));
}
#[test]
fn test_desktop_shows_oakley_by_default() {
    assert!(!initially_hidden(None, true));
}
#[test]
fn test_web_hides_oakley_by_default() {
    assert!(initially_hidden(None, false));
}
#[test]
fn test_web_saved_shown_choice_wins() {
    assert!(!initially_hidden(Some(false), false));
}
