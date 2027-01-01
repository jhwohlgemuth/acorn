use super::parts;
use acorn_web::util::constants::abbreviation::{ACORN, ASPECT};

#[test]
fn test_parts_keep_the_whole_text() {
    let text = "ACORN's ASPECT scores, saved by ACORN 🌱";
    assert_eq!(parts(text).into_iter().map(|(part, _)| part).collect::<String>(), text);
    assert_eq!(parts("Nothing to mark"), [("Nothing to mark", None)]);
    assert!(parts("").is_empty());
}
#[test]
fn test_parts_leave_names_inside_longer_words() {
    let text = "Set ACORN_TOKEN, not ACORNS or MYACORN";
    assert_eq!(parts(text), [(text, None)]);
}
#[test]
fn test_parts_mark_each_name() {
    assert_eq!(
        parts("ASPECT in ACORN's panel"),
        [("ASPECT", Some(ASPECT)), (" in ", None), ("ACORN", Some(ACORN)), ("'s panel", None)]
    );
}
