use super::*;
use serde_json::json;

#[test]
fn test_notice_accepts_only_a_known_avatar_and_text() {
    let parse = |value| serde_json::from_value::<NoticeRequest>(value);
    assert!(parse(json!({"avatar":"smooth","text":"Your answer is ready."}))
        .unwrap()
        .validate()
        .is_ok());
    assert!(parse(json!({"avatar":"C:\\picture.png","text":"Ready"})).is_err());
    assert!(parse(json!({"avatar":"pixel","text":"Ready","title":"System"})).is_err());
}
#[test]
fn test_notice_pictures_are_png_files_with_their_own_names() {
    [Avatar::Pixel, Avatar::Smooth].into_iter().for_each(|avatar| {
        assert!(avatar.picture().starts_with(b"\x89PNG"));
    });
    assert_ne!(Avatar::Pixel.file_name(), Avatar::Smooth.file_name());
}
#[test]
fn test_notice_text_is_short_and_plain() {
    let is_valid = |text: String| {
        NoticeRequest {
            avatar: Avatar::Smooth,
            text,
        }
        .validate()
        .is_ok()
    };
    assert!(is_valid("a".repeat(TEXT_LIMIT)));
    [
        " ".to_string(),
        "a".repeat(TEXT_LIMIT + 1),
        "<b>Ready</b>".into(),
        "A & B".into(),
        "Two\nlines".into(),
    ]
    .into_iter()
    .for_each(|text| assert!(!is_valid(text.clone()), "{text}"));
}
