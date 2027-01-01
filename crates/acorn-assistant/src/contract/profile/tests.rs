use super::*;
use crate::{
    contract::{ErrorCode, ErrorReply},
    tests::{at, profile, replace},
};
use alloc::{string::ToString, vec};
use serde_json::json;

fn citation(quote: &str) -> Citation {
    Citation {
        document: 0,
        quote: quote.to_string(),
    }
}
fn document(text: &str) -> Value {
    json!({"label": "a.txt", "text": text})
}
fn parse(value: &Value, kind: ProfileKind) -> Option<ChatRequest> {
    ChatRequest::parse(value.to_string().as_bytes(), &profile::profile(kind))
}
/// A request body for a research task.
fn research(task: &str, documents: Value) -> Value {
    json!({"message": "Read this.", "turns": [], "task": task, "documents": documents})
}

#[test]
fn test_answers_fit_only_their_kind_of_profile() {
    let (general, papers) = (profile::profile(ProfileKind::General), profile::profile(ProfileKind::Research));
    let asked = |index: usize, kind: ProfileKind| parse(&profile::example("ChatRequest", index), kind).expect("example");
    let text = Answer::Text { text: "x".to_string() };
    let data = Answer::Data {
        data: json!({"sample": "A"}),
    };
    let cited = Answer::Research {
        citations: vec![],
        identifiers: vec![],
        items: None,
        omitted: None,
        text: "x".to_string(),
        tools: vec![],
    };
    let (plain, structured) = (asked(0, ProfileKind::General), asked(2, ProfileKind::General));
    let (answering, claiming) = (asked(3, ProfileKind::Research), asked(4, ProfileKind::Research));
    assert!(text.fits(&plain, &general) && data.fits(&structured, &general) && cited.fits(&answering, &papers));
    assert!(!text.fits(&structured, &general) && !data.fits(&plain, &general));
    assert!(!text.fits(&answering, &papers) && !cited.fits(&plain, &general));
    assert!(!cited.fits(&claiming, &papers), "claims always lists items, even none");
    let sized = |length: usize| Answer::Data {
        data: json!("x".repeat(length)),
    };
    assert!(sized(general.data_bytes - 2).fits(&structured, &general));
    assert!(!sized(general.data_bytes - 1).fits(&structured, &general));
    let raised = ProfileDescription {
        data_bytes: 524_288,
        ..general
    };
    assert!(sized(524_286).fits(&structured, &raised) && !sized(524_287).fits(&structured, &raised));
}
#[test]
fn test_bodies_match_the_schema() {
    let codes = [
        (ErrorCode::UnknownProfile, 422),
        (ErrorCode::OutputInvalid, 502),
        (ErrorCode::OutputTruncated, 502),
    ];
    codes.into_iter().for_each(|(error, status)| {
        let body = serde_json::to_value(ErrorReply { error, retry_after: None }).expect("reply");
        assert_eq!(error.status(), status, "{error}");
        assert!(profile::matches_schema("Error", &body), "{body}");
    });
    profile::examples("ChatReply")
        .iter()
        .for_each(|value| assert!(profile::matches_schema("ChatReply", value), "{value}"));
}
#[test]
fn test_citations_and_items_keep_every_limit() {
    let papers = profile::profile(ProfileKind::Research);
    let long = "é".repeat(MAX_QUOTE + 1);
    let asked = |task: &str| parse(&research(task, json!([document(&format!("10.1/a {long}"))])), ProfileKind::Research).expect("request");
    let (claims, metadata) = (asked("claims"), asked("metadata"));
    let fits = |request: &ChatRequest, citations: Vec<Citation>, items: Vec<Item>| {
        let text = "x".to_string();
        Answer::Research {
            citations,
            identifiers: vec![],
            items: Some(items),
            omitted: Some(0),
            text,
            tools: vec![],
        }
        .fits(request, &papers)
    };
    let item = |kind: ItemKind, text: &str, citations: Vec<usize>| Item {
        check: None,
        citations,
        kind,
        text: text.to_string(),
    };
    let claim = |citations: Vec<usize>| item(ItemKind::Causal, "c", citations);
    let quote = || citation("10.1/a");
    assert!(fits(&claims, vec![quote(); MAX_CITATIONS], vec![claim(vec![0, 1, 2, 31]); MAX_ITEMS]));
    assert!(!fits(&claims, vec![quote(); MAX_CITATIONS + 1], vec![]));
    assert!(!fits(&claims, vec![quote()], vec![claim(vec![0]); MAX_ITEMS + 1]));
    assert!(!fits(&claims, vec![quote()], vec![claim(vec![0; MAX_ITEM_CITATIONS + 1])]));
    assert!(!fits(&claims, vec![quote()], vec![claim(vec![])]), "an item needs evidence");
    assert!(!fits(&claims, vec![quote()], vec![claim(vec![1])]), "the citation must exist");
    assert!(!fits(&claims, vec![citation("invented")], vec![]));
    assert!(!fits(&claims, vec![Citation { document: 1, ..quote() }], vec![]));
    assert!(fits(&claims, vec![citation(&"é".repeat(MAX_QUOTE))], vec![]));
    assert!(!fits(&claims, vec![citation(&long)], vec![]));
    assert!(fits(
        &claims,
        vec![quote()],
        vec![item(ItemKind::Factual, &"é".repeat(MAX_ITEM_TEXT), vec![0])]
    ));
    assert!(!fits(
        &claims,
        vec![quote()],
        vec![item(ItemKind::Factual, &"é".repeat(MAX_ITEM_TEXT + 1), vec![0])]
    ));
    assert!(
        !fits(&claims, vec![quote()], vec![item(ItemKind::Title, "t", vec![0])]),
        "metadata is not a claim"
    );
    assert!(fits(&metadata, vec![quote()], vec![item(ItemKind::Identifier, "10.1/a", vec![0])]));
    assert!(!fits(&metadata, vec![quote()], vec![item(ItemKind::Identifier, "10.1/b", vec![0])]));
}
#[test]
fn test_item_kinds_are_the_ones_in_the_schema_and_have_one_task() {
    let names = at(&profile::schema(), "/$defs/Item/properties/kind/enum").clone();
    let kinds: Vec<ItemKind> = serde_json::from_value(names.clone()).expect("every kind is known");
    assert_eq!(json!(kinds), names);
    assert_eq!(kinds.iter().filter(|kind| Task::Claims.accepts(**kind)).count(), 5);
    assert_eq!(kinds.iter().filter(|kind| Task::Metadata.accepts(**kind)).count(), 8);
    let others = [Task::Answer, Task::Gaps, Task::Summarize];
    assert!(others
        .iter()
        .all(|task| !task.has_items() && !kinds.iter().any(|kind| task.accepts(*kind))));
}
#[test]
fn test_message_limit_follows_the_profile() {
    let sent = |message: String| json!({"message": message, "turns": []}).to_string();
    let general = profile::profile(ProfileKind::General);
    let raised = ProfileDescription {
        message_bytes: 2_097_152,
        ..general.clone()
    };
    let is_accepted = |message: String, profile: &ProfileDescription| ChatRequest::parse(sent(message).as_bytes(), profile).is_some();
    assert!(is_accepted("é".repeat(4096), &general));
    assert!(!is_accepted("é".repeat(4096) + "x", &general));
    assert!(is_accepted("x".repeat(2_097_152), &raised));
    assert!(!is_accepted("x".repeat(2_097_153), &raised));
}
#[test]
fn test_requests_at_the_limits_parse() {
    let turns =
        |role: &str, text: usize, count: usize| json!({"message": "hi", "turns": vec![json!({"role": role, "text": "a".repeat(text)}); count]});
    let documents = |documents: Value| json!({"message": "hi", "turns": [], "documents": documents});
    let overhead = json!([document("")]).to_string().len();
    let schema = |length: usize| json!({"message": "hi", "turns": [], "output": {"schema": {"title": "x".repeat(length)}}});
    let empty = json!({"schema": {"title": ""}}).to_string().len();
    let valid = [
        turns("assistant", 1, MAX_TURNS),
        turns("assistant", REPLY_TEXT, 1),
        turns("user", 8192, 2),
        documents(json!(vec![document("a"); MAX_DOCUMENTS])),
        documents(json!([document(&"x".repeat(DOCUMENTS_BYTES - overhead))])),
        documents(json!([{"label": "é".repeat(MAX_LABEL), "text": "a"}])),
        schema(SCHEMA_BYTES - empty),
    ];
    let invalid = [
        turns("assistant", 1, MAX_TURNS + 1),
        turns("assistant", REPLY_TEXT + 1, 1),
        turns("user", 8193, 1),
        turns("user", 8192, 3),
        turns("system", 1, 1),
        documents(json!(vec![document("a"); MAX_DOCUMENTS + 1])),
        documents(json!([document(&"x".repeat(DOCUMENTS_BYTES - overhead + 1))])),
        documents(json!([{"label": "é".repeat(MAX_LABEL + 1), "text": "a"}])),
        documents(json!([{"label": "", "text": "a"}])),
        documents(json!([document(" \n")])),
        documents(json!([])),
        schema(SCHEMA_BYTES - empty + 1),
    ];
    let is_accepted = |value: &Value| parse(value, ProfileKind::General).is_some();
    valid
        .iter()
        .enumerate()
        .for_each(|(index, value)| assert!(is_accepted(value), "valid {index}"));
    invalid
        .iter()
        .enumerate()
        .for_each(|(index, value)| assert!(!is_accepted(value), "invalid {index}"));
}
#[test]
fn test_requests_refuse_null_unknown_and_wrong_kind_fields() {
    let changed = |name: &str, value: Value| {
        let fields = [("message", json!("hi")), ("turns", json!([])), (name, value)];
        fields.into_iter().map(|(name, value)| (name.to_string(), value)).collect::<Value>()
    };
    let both = [
        changed("documents", Value::Null),
        changed("output", Value::Null),
        changed("task", Value::Null),
        changed("source", json!({})),
        changed("capabilities", json!([])),
        changed("message", json!(" ")),
        changed("message", Value::Null),
        changed("documents", json!([{"label": "a", "text": "a", "url": "https://example.org"}])),
        changed("documents", json!([["a", "a"]])),
        changed("output", json!({"schema": true})),
        changed("output", json!({"schema": {}, "strict": true})),
        changed("task", json!("translate")),
        json!({"message": "hi"}),
        json!(["hi", []]),
    ];
    both.iter().enumerate().for_each(|(index, value)| {
        assert_eq!(parse(value, ProfileKind::General), None, "general {index}");
        assert_eq!(parse(value, ProfileKind::Research), None, "research {index}");
    });
    let (task, output) = (changed("task", json!("answer")), changed("output", json!({"schema": {}})));
    assert!(parse(&task, ProfileKind::Research).is_some() && parse(&task, ProfileKind::General).is_none());
    assert!(parse(&output, ProfileKind::General).is_some() && parse(&output, ProfileKind::Research).is_none());
    ["summarize", "gaps", "claims", "metadata"].into_iter().for_each(|name| {
        assert_eq!(
            parse(&changed("task", json!(name)), ProfileKind::Research),
            None,
            "{name} needs a document"
        );
        assert!(parse(&research(name, json!([document("a")])), ProfileKind::Research).is_some(), "{name}");
    });
    assert_eq!(ChatRequest::parse(b"{\"message\":", &profile::profile(ProfileKind::General)), None);
}
#[test]
fn test_schema_request_examples_parse_unchanged() {
    let requests = profile::examples("ChatRequest");
    assert_eq!(requests.len(), profile::examples("ChatReply").len());
    requests.iter().enumerate().for_each(|(index, value)| {
        let kind = if index < 3 { ProfileKind::General } else { ProfileKind::Research };
        assert!(profile::matches_schema("ChatRequest", value), "{value}");
        let parsed = parse(value, kind).expect("example parses");
        assert_eq!(&serde_json::to_value(parsed).expect("request"), value);
    });
    let mut undocumented = profile::example("ChatRequest", 4);
    assert!(undocumented.as_object_mut().expect("object").remove("documents").is_some());
    assert!(!profile::matches_schema("ChatRequest", &undocumented));
    let mut wrong = profile::example("ChatRequest", 1);
    replace(&mut wrong, "/documents/0/text", json!(" "));
    assert!(!profile::matches_schema("ChatRequest", &wrong));
}
