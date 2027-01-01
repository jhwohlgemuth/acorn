use super::Notes;
use acorn_schema::util::constants::workspace::storage::{NOTE_COUNT, NOTE_LIMIT};

fn noted(texts: &[&str]) -> Notes {
    texts.iter().fold(Notes::default(), |notes, text| {
        notes.added(text, "2026-12-30".into()).map(|(next, _)| next).unwrap()
    })
}

#[test]
fn test_added_note_is_refused_when_blank_long_known_or_one_too_many() {
    let notes = noted(&["known"]);
    let refused = |text: &str| notes.added(text, String::new()).is_err();
    assert!(refused("  "));
    assert!(refused(&"x".repeat(NOTE_LIMIT + 1)));
    assert!(refused(" known "));
    assert!(!refused(&"é".repeat(NOTE_LIMIT)));
    let texts = (0..NOTE_COUNT).map(|number| number.to_string()).collect::<Vec<_>>();
    let full = noted(&texts.iter().map(String::as_str).collect::<Vec<_>>());
    assert!(full.added("another", String::new()).is_err());
    assert_eq!(full.iter().count(), NOTE_COUNT);
}
#[test]
fn test_added_note_is_trimmed_and_numbered_after_the_highest() {
    let notes = noted(&["one", "two", "three"]).without(2);
    let (next, id) = notes.added("  four ", "2026-12-31".into()).unwrap();
    assert_eq!(id, 4);
    let texts = next.iter().map(|note| (note.id, note.text.as_str())).collect::<Vec<_>>();
    assert_eq!(texts, [(1, "one"), (3, "three"), (4, "four")]);
}
#[test]
fn test_saved_notes_are_read_back() {
    let notes = noted(&["Prefers short answers", "Reviews the “tide” project"]);
    assert_eq!(Notes::parse(&notes.to_json()), notes);
}
#[test]
fn test_unreadable_notes_are_left_out() {
    assert_eq!(Notes::parse("{"), Notes::default());
    assert_eq!(Notes::parse(r#"[{"id":1,"saved":"","text":" "}]"#), Notes::default());
}
