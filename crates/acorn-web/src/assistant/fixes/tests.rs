use super::{FileFixes, Hunk};
use crate::assistant::display::{EditView, ProposalView};
use crate::assistant::fingerprint;
use acorn_core::Untrusted;
use serde_json::{json, Value};

/// The texts that the marks cover, or nothing for a mark without an end. Every marked text is on one line here.
fn covered(text: &str, marks: &[Value]) -> Vec<Option<String>> {
    let number = |mark: &Value, name: &str| mark.get(name).and_then(Value::as_u64).and_then(|value| usize::try_from(value).ok());
    let lines = text.lines().collect::<Vec<_>>();
    let cover = |mark: &Value| {
        let (from, to) = (number(mark, "character").unwrap(), number(mark, "endCharacter"));
        let line = lines.get(number(mark, "line").unwrap().saturating_sub(1)).copied().unwrap_or_default();
        to.map(|to| line.chars().skip(from.saturating_sub(1)).take(to.saturating_sub(from)).collect())
    };
    marks.iter().map(cover).collect()
}
fn messages(marks: &[Value]) -> Vec<&str> {
    marks.iter().filter_map(|mark| mark.get("message").and_then(Value::as_str)).collect()
}
fn proposal(text: &str, edits: &[(&str, &str)]) -> ProposalView {
    let edit = |(expected, replacement): &(&str, &str)| EditView {
        expected: (*expected).to_owned(),
        replacement: (*replacement).to_owned(),
    };
    ProposalView {
        current: true,
        edits: edits.iter().map(edit).collect(),
        finding: None,
        fingerprint: fingerprint(text),
        id: "fix-1".into(),
        label: "a.json".into(),
        summary: Untrusted::new("Use the official name"),
    }
}

#[test]
fn test_fixes_changed_marks_the_line_where_text_was_removed() {
    let (before, after) = ("one\ntwo\nthree\n", "one\nthree\n");
    let fixes = FileFixes::changed("a.md", before, after);
    assert_eq!(covered(after, &fixes.marks), [Some("three".to_owned())]);
    assert_eq!(messages(&fixes.marks), ["Removed “two”"]);
    let emptied = FileFixes::changed("a.md", "one", "");
    assert_eq!(covered("", &emptied.marks), [None], "an empty line still has a place");
}
#[test]
fn test_fixes_changed_marks_the_new_text() {
    let before = "{\n  \"title\": \"Old 🌳 name\",\n  \"year\": 1\n}\n";
    let after = "{\n  \"title\": \"New 🌳 name\",\n  \"year\": 1\n}\n";
    let fixes = FileFixes::changed("a.json", before, after);
    assert_eq!(covered(after, &fixes.marks), [Some("New".to_owned())]);
    assert_eq!(messages(&fixes.marks), ["Replaced “Old”"]);
    let end = FileFixes::changed("a.json", "say 🌳 old", "say 🌳 new");
    assert_eq!(
        covered("say 🌳 new", &end.marks),
        [Some("new".to_owned())],
        "characters are counted, not bytes"
    );
}
#[test]
fn test_fixes_compared_shows_the_line_around_an_addition() {
    let compared = |before: &str, after: &str| Hunk::between(before, after).first().unwrap().compared(before, after);
    let pair = |before: &str, after: &str| (before.to_owned(), after.to_owned());
    assert_eq!(
        compared("{\n  \"n\": [1, 1]\n}", "{\n  \"n\": [1, 1, 1]\n}"),
        pair("\"n\": [1, 1]", "\"n\": [1, 1, 1]")
    );
    assert_eq!(compared("one two", "one six"), pair("two", "six"), "a replacement is clear on its own");
    assert_eq!(compared("one\ntwo\n", "one\n"), pair("two\n", ""), "whole lines stay whole lines");
}
#[test]
fn test_fixes_marks_belong_to_one_text_of_one_file() {
    let text = "{\"title\": 1}";
    let all = [FileFixes::proposed("a.json", text, "0:fix-1", &proposal(text, &[("1", "\"ACORN\"")])).unwrap()];
    assert_eq!(FileFixes::marks_in(&all, Some("a.json"), text).len(), 1);
    assert!(FileFixes::marks_in(&all, Some("a.json"), "{\"title\": 2}").is_empty());
    assert!(FileFixes::marks_in(&all, Some("b.json"), text).is_empty());
    assert!(FileFixes::marks_in(&all, None, text).is_empty());
}
#[test]
fn test_fixes_narrowed_keeps_whole_words_and_both_ends_apart() {
    let narrowed = |before: &str, after: &str| {
        let hunks = Hunk::between(before, after);
        let text = |hunk: &Hunk| (before[hunk.before.clone()].to_owned(), after[hunk.after.clone()].to_owned());
        hunks.iter().map(text).collect::<Vec<_>>()
    };
    let pair = |before: &str, after: &str| vec![(before.to_owned(), after.to_owned())];
    assert_eq!(narrowed("\"10.1/ab\"", "\"10.1/cb\""), pair("10.1/ab", "10.1/cb"));
    assert_eq!(narrowed("[1, 1]", "[1, 1, 1]"), pair("", ", 1"));
    assert_eq!(narrowed("word", "words"), pair("word", "words"));
    assert_eq!(narrowed("é", "è"), pair("é", "è"));
    assert!(narrowed("same", "same").is_empty());
}
#[test]
fn test_fixes_proposed_marks_each_place_and_says_what_it_would_do() {
    let lines = [
        "{",
        r#"  "title": "ACRN","#,
        r#"  "kind": "tol","#,
        r#"  "open": 1,"#,
        r#"  "draft": true,"#,
        r#"  "last": 1,"#,
        r#"  "year": 2"#,
        "}",
    ];
    let joined = lines.join("\r\n");
    let text = joined.as_str();
    let edits = [
        ("ACRN", "ACORN"),
        ("tol", "tool"),
        ("  \"draft\": true,\r\n", ""),
        ("\"year\": 2", "\"year\": 2,\r\n  \"doi\": \"10.1\""),
    ];
    let fixes = FileFixes::proposed("a.json", text, "3:fix-1", &proposal(text, &edits)).unwrap();
    let marked = covered(text, &fixes.marks).into_iter().flatten().collect::<Vec<_>>();
    let expected = ["ACRN", "tol", "\"draft\": true", "\"year\": 2"];
    assert_eq!(marked, expected, "neighboring lines stay apart, and an addition marks its line");
    let expected = [
        "Replace with “ACORN”: Use the official name",
        "Replace with “tool”: Use the official name",
        "Remove “\"draft\": true”: Use the official name",
        "Add “\"doi\": \"10.1\"”: Use the official name",
    ];
    assert_eq!(messages(&fixes.marks), expected);
    assert!(
        fixes.marks.iter().all(|mark| mark.get("fix") == Some(&json!("3:fix-1"))),
        "one decision covers every place"
    );
    assert!(fixes.marks.iter().all(|mark| mark.get("severity") == Some(&json!("proposed"))));
    let missing = proposal(text, &[("absent", "x")]);
    assert_eq!(FileFixes::proposed("a.json", text, "0:fix-1", &missing), None);
}
#[test]
fn test_fixes_quote_is_cut_and_has_no_control_characters() {
    let text = "a";
    let long = format!("\u{1b}[31m{}", "x".repeat(400));
    let fixes = FileFixes::proposed("a.md", text, "0:fix-1", &proposal(text, &[("a", &long)])).unwrap();
    let message = messages(&fixes.marks).first().copied().unwrap_or_default().to_owned();
    assert!(message.contains("x…”") && !message.contains('\u{1b}'));
    assert!(message.chars().count() < 200);
    let whole = fixes.marks.first().and_then(|mark| mark.get("after")).and_then(Value::as_str).unwrap();
    assert!(whole.ends_with(&"x".repeat(400)), "the popup can show all of it before anyone accepts");
    assert!(!whole.contains('\u{1b}'));
}
