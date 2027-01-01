use super::*;
use crate::{
    contract::profile::ProfileKind,
    tests::{
        at,
        profile::{matches_schema, profile},
    },
};
use alloc::string::ToString;
use serde_json::json;

const NOTES: &str = "Corrosion  slowed\n\tin sample A.\r\nÉtude n°5 – “größer” Ergebnisse.\nSee 10.1234/abcd.";
/// Read `reply` for a task about two documents, and check that it keeps the contract.
fn read(task: &str, reply: &Value) -> Option<Value> {
    let documents = json!([{"label": "a", "text": NOTES}, {"label": "b", "text": "Sample B failed."}]);
    let body = json!({"message": "Read.", "turns": [], "task": task, "documents": documents});
    let papers = profile(ProfileKind::Research);
    let request = ChatRequest::parse(body.to_string().as_bytes(), &papers).expect("request");
    Answer::from_research(reply, &request).map(|answer| {
        assert!(answer.fits(&request, &papers), "{answer:?}");
        let value = serde_json::to_value(answer).expect("answer");
        let mut whole = value.as_object().cloned().expect("object");
        whole.insert("provenance".to_string(), json!({"provider": "fixture", "model": "m"}));
        assert!(matches_schema("ChatReply", &Value::from(whole)), "{value}");
        value
    })
}
fn cited(citations: &Value) -> Value {
    let answer = read("answer", &json!({"text": "x", "citations": citations})).expect("answer");
    at(&answer, "/citations").clone()
}
fn quote(document: usize, quote: &str) -> Value {
    json!({"document": document, "quote": quote})
}

#[test]
fn test_citations_are_kept_once_and_bounded() {
    let twice = json!([quote(0, "in sample"), quote(0, "in\nsample"), quote(0, "in sample")]);
    assert_eq!(cited(&twice), json!([quote(0, "in sample")]));
    let letters = NOTES.split_whitespace().collect::<Vec<_>>().join(" ");
    let parts = (0..10).flat_map(|start| (start + 1..=letters.len()).filter_map(|end| letters.get(start..end)).collect::<Vec<_>>());
    let many = parts.filter(|text| text.trim() == *text).map(|text| quote(0, text));
    let kept = cited(&many.collect());
    assert_eq!(kept.as_array().map(Vec::len), Some(MAX_CITATIONS));
    let text = "é".repeat(MAX_QUOTE + 1);
    let passages = Passages::new(&text);
    assert!(passages.find(&"é".repeat(MAX_QUOTE)).is_some());
    assert!(passages.find(&text).is_none());
    let spaced = format!("a{}b", " ".repeat(MAX_QUOTE));
    assert_eq!(Passages::new(&spaced).find("a b"), None, "The document's own text must fit as well");
}
#[test]
fn test_every_item_allowed_keeps_its_quotes() {
    let text = (0..MAX_CITATIONS).map(|index| format!("Line {index}.\n")).collect::<String>();
    let body = json!({"message": "Read.", "turns": [], "task": "claims", "documents": [{"label": "a", "text": text}]});
    let papers = profile(ProfileKind::Research);
    let request = ChatRequest::parse(body.to_string().as_bytes(), &papers).expect("request");
    let items = |count: usize| {
        let quotes = |item: usize| (0..MAX_ITEM_CITATIONS).map(move |index| quote(0, &format!("Line {}.", item * MAX_ITEM_CITATIONS + index)));
        let item = |index: usize| json!({"kind": "factual", "text": "x", "citations": quotes(index % MAX_ITEMS).collect::<Vec<_>>()});
        json!({"text": "x", "items": (0..count).map(item).collect::<Vec<_>>()})
    };
    let read = |count: usize| serde_json::to_value(Answer::from_research(&items(count), &request)).expect("answer");
    let full = read(MAX_ITEMS);
    assert_eq!(at(&full, "/items").as_array().map(Vec::len), Some(MAX_ITEMS));
    assert_eq!(at(&full, "/citations").as_array().map(Vec::len), Some(MAX_CITATIONS));
    assert_eq!(at(&full, &format!("/items/{}/citations/3", MAX_ITEMS - 1)), MAX_CITATIONS - 1);
    assert_eq!(at(&full, "/omitted"), 0);
    assert_eq!(at(&read(MAX_ITEMS + 2), "/omitted"), 2);
}
#[test]
fn test_items_need_evidence_of_their_own() {
    let item = |kind: &str, text: &str, citations: Value| json!({"kind": kind, "text": text, "citations": citations});
    let citations = json!([
        quote(0, "Invented."),
        quote(0, "in sample A."),
        quote(1, "Sample B failed."),
        quote(0, "See 10.1234/abcd.")
    ]);
    let items = |task: &str, items: Value| {
        let answer = read(task, &json!({"text": "x", "citations": citations, "items": items})).expect("answer");
        at(&answer, "/items").clone()
    };
    let claims = json!([
        item("factual", " Slowed in A. ", json!([0, 1, 1, 9, "2", 2])),
        item("causal", "No evidence", json!([0])),
        item("causal", "No citations", json!([])),
        item("title", "Not a claim", json!([1])),
        item("guess", "Unknown kind", json!([1])),
        item("normative", "", json!([1])),
        item("normative", &"x".repeat(MAX_ITEM_TEXT + 1), json!([1])),
        {"kind": "factual", "text": "No list"},
        "factual",
    ]);
    assert_eq!(items("claims", claims), json!([item("factual", "Slowed in A.", json!([0, 1]))]));
    let metadata = json!([
        item("identifier", "10.1234/abcd", json!([1, 3])),
        item("identifier", "10.1234/abcd", json!([1])),
        item("identifier", "10.1234/ABCD", json!([3])),
        item("keyword", "corrosion", json!([1])),
    ]);
    let check = json!({"valid": true, "scheme": "DOI", "value": "10.1234/abcd"});
    let identifier = json!({"kind": "identifier", "text": "10.1234/abcd", "citations": [0, 2], "check": check});
    assert_eq!(items("metadata", metadata), json!([identifier, item("keyword", "corrosion", json!([0]))]));
    let many = json!(vec![item("factual", "x", json!([1])); MAX_ITEMS + 1]);
    assert_eq!(items("claims", many).as_array().map(Vec::len), Some(MAX_ITEMS));
    let crowded = json!((1..=6).map(|end| quote(0, NOTES.get(..end).unwrap_or_default())).collect::<Vec<_>>());
    let reply = json!({"text": "x", "citations": crowded, "items": [item("factual", "x", json!([5, 4, 3, 2, 1]))]});
    let kept = read("claims", &reply).expect("answer");
    assert_eq!(at(&kept, "/items/0/citations"), &json!([5, 4, 3, 2]));
    assert_eq!(items("claims", json!("none")), json!([]), "A task that lists items always has the list");
    let gaps = read("gaps", &json!({"text": "x", "items": [item("factual", "x", json!([1]))]})).expect("answer");
    assert_eq!(
        gaps,
        json!({"text": "x", "citations": [], "identifiers": [], "tools": []}),
        "Other tasks have none"
    );
}
#[test]
fn test_items_can_carry_their_own_quotes() {
    let item = |text: &str, citations: Value| json!({"kind": "factual", "text": text, "citations": citations});
    let items = json!([
        item("A", json!([quote(0, "in sample A.")])),
        item("B", json!([quote(1, "Sample B failed."), quote(0, "in  sample A."), 0])),
        item("Invented", json!([quote(0, "Sample C melted.")])),
        item("Wrong document", json!([quote(0, "Sample B failed.")])),
        item("Not in the reply's own list", json!([1]))
    ]);
    let expected = json!({
        "text": "x",
        "citations": [quote(1, "Sample B"), quote(0, "in sample A."), quote(1, "Sample B failed.")],
        "items": [item("A", json!([1])), item("B", json!([2, 1, 0]))],
        "omitted": 3,
        "identifiers": [],
        "tools": []
    });
    let reply = json!({"text": "x", "citations": [quote(1, "Sample B")], "items": items});
    assert_eq!(read("claims", &reply), Some(expected));
    let alone = json!({"text": "x", "items": items});
    assert_eq!(
        read("gaps", &alone),
        Some(json!({"text": "x", "citations": [], "identifiers": [], "tools": []})),
        "Other tasks have no items to quote for"
    );
}
#[test]
fn test_quotes_are_the_words_of_the_document_they_name() {
    assert_eq!(
        cited(&json!([quote(0, "corrosion slowed"), quote(0, " Corrosion slowed in  sample A. ")])),
        json!([quote(0, "Corrosion  slowed\n\tin sample A.")]),
        "White space is free and letters are not"
    );
    assert_eq!(
        cited(&json!([quote(0, "“größer” Ergebnisse.")])),
        json!([quote(0, "“größer” Ergebnisse.")])
    );
    assert_eq!(cited(&json!([quote(0, "A. Étude n°5")])), json!([quote(0, "A.\r\nÉtude n°5")]));
    let refused = json!([
        quote(0, "Sample B failed."),
        quote(1, "in sample A."),
        quote(2, "Sample B failed."),
        quote(0, "Corrosion stopped"),
        quote(0, ""),
        quote(0, " \n"),
        {"document": -1, "quote": "See"},
        {"document": "0", "quote": "See"},
        {"document": 0.5, "quote": "See"},
        {"document": 0, "quote": 1},
        {"quote": "See"},
        "See",
    ]);
    assert_eq!(cited(&refused), json!([]));
    assert_eq!(cited(&json!({"document": 0, "quote": "See"})), json!([]));
}
#[test]
fn test_replies_need_text() {
    ["claims", "answer"].into_iter().for_each(|task| {
        assert_eq!(read(task, &json!({"citations": []})), None);
        assert_eq!(read(task, &json!({"text": " ", "citations": []})), None);
        assert_eq!(read(task, &json!({"text": 1})), None);
    });
    let long = read("answer", &json!({"text": "é".repeat(REPLY_TEXT + 1)})).expect("answer");
    assert_eq!(at(&long, "/text").as_str().map(|text| text.chars().count()), Some(REPLY_TEXT));
}
