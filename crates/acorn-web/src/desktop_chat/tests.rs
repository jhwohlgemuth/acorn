use super::{connections, initially_hidden, uses_service};

#[test]
fn test_desktop_adds_the_service_to_its_own_connections() {
    let values = |native| connections(native).into_iter().map(|(value, _, _)| value).collect::<Vec<_>>();
    assert_eq!(values(true), ["acp", "endpoint", "needle", "service"]);
    assert_eq!(values(false), ["browser", "acp", "endpoint", "needle"]);
    assert_eq!(
        values(true).into_iter().filter(|value| uses_service(true, value)).collect::<Vec<_>>(),
        ["service"]
    );
    assert!(values(false).into_iter().all(|value| uses_service(false, value)));
}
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
