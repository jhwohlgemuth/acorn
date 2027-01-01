use super::*;
use crate::{
    contract::{profile::ChatRequest as AppRequest, ChatReply, Provenance, ProviderKind},
    tests::{
        at, example, examples, matches_schema,
        profile::{self, profile},
        request, workspace,
    },
};
use serde_json::{json, to_value, Value};

fn answer(request: &ChatRequest) -> Option<Answer> {
    match Outcome::from(request) {
        | Outcome::Answer { answer, .. } => Some(answer),
        | Outcome::CutOff | Outcome::Fail | Outcome::Hang => None,
    }
}
fn edits(content: &str) -> Option<Edit> {
    let mut request = request("fixture:proposal");
    request.source.as_mut().expect("source").content = content.to_string();
    answer(&request).and_then(|answer| {
        answer.cards.into_iter().find_map(|card| match card {
            | Card::Finding(_) => None,
            | Card::Proposal(proposal) => proposal.edits.into_iter().next(),
        })
    })
}
fn reply(request: &ChatRequest) -> Value {
    let reply = answer(request).map(|answer| ChatReply {
        answer,
        provenance: Provenance {
            model: "fixture-1".to_string(),
            provider: ProviderKind::Fixture,
        },
    });
    to_value(reply).expect("reply")
}

#[test]
fn test_profile_replies_need_checking() {
    let papers = profile(ProfileKind::Research);
    let body = profile::example("ChatRequest", 5).to_string();
    let request = AppRequest::parse(body.as_bytes(), &papers).expect("request");
    let answered = match request.fixture(papers.kind, true) {
        | Outcome::Answer { answer, .. } => Some(answer),
        | Outcome::CutOff | Outcome::Fail | Outcome::Hang => None,
    };
    let written = serde_json::from_str::<Value>(&answered.expect("answer")).expect("JSON");
    assert_eq!(at(&written, "/citations/0/quote"), INVENTED);
    assert_eq!(at(&written, "/items").as_array().map(Vec::len), Some(4), "Two of them lack evidence");
}
#[test]
fn test_replies_match_the_contract_examples() {
    let unshared = |message: &str| ChatRequest {
        source: None,
        ..request(message)
    };
    let expected = examples("ChatReply").into_iter().take(4).collect::<Vec<_>>();
    let replies = [
        reply(&unshared("fixture:general What is RAD?")),
        reply(&request("  fixture:finding Why is this file invalid?")),
        reply(&request("fixture:proposal fix it")),
        reply(&unshared("tell me a joke")),
    ];
    assert_eq!(replies.as_slice(), expected.as_slice());
    replies.iter().for_each(|reply| assert!(matches_schema("ChatReply", reply), "{reply}"));
    ["fixture:finding", "fixture:proposal", "fixture:", "Say fixture:general"]
        .into_iter()
        .for_each(|message| assert_eq!(reply(&unshared(message)), example("ChatReply", 3), "{message}"));
}
#[test]
fn test_title_revision_needs_a_plain_string() {
    let revised = |content: &str| edits(content).map(|edit| (edit.expected, edit.replacement));
    let edit = |expected: &str, replacement: &str| Some((expected.to_string(), replacement.to_string()));
    assert_eq!(
        revised("{\n  \"title\": \"Alpha\"\n}"),
        edit("\"title\": \"Alpha\"", "\"title\": \"Alpha (reviewed)\"")
    );
    assert_eq!(
        revised("{\"title\":2,\"sub\":{\"title\":\n\"Beta\"}}"),
        edit("\"title\":\n\"Beta\"", "\"title\": \"Beta (reviewed)\"")
    );
    let long = |length: usize| format!("{{\"title\": \"{}\"}}", "é".repeat(length));
    assert!(revised(&long(MAX_TITLE)).is_some());
    [
        long(MAX_TITLE + 1),
        "{\"title\": \"\"}".to_string(),
        "{\"title\": \"a\\\"b\"}".to_string(),
        "{\"title\": \"a".to_string(),
        "{\"name\": \"a\"}".to_string(),
    ]
    .iter()
    .for_each(|content| assert_eq!(revised(content), None, "{content}"));
}
#[test]
fn test_waits_and_failures_are_returned_as_data() {
    let delay = |message: &str| match Outcome::from(&request(message)) {
        | Outcome::Answer { delay, .. } => Some(delay),
        | Outcome::CutOff | Outcome::Fail | Outcome::Hang => None,
    };
    assert_eq!(delay("fixture:slow"), Some(Duration::from_secs(5)));
    assert_eq!(delay("fixture:general"), Some(Duration::ZERO));
    assert_eq!(Outcome::from(&request("fixture:provider-error")), Outcome::Fail);
    assert_eq!(Outcome::from(&request("fixture:timeout")), Outcome::Hang);
}
#[test]
fn test_workspace_commands_act_echo_and_format() {
    let text = |request: &ChatRequest| answer(request).map(|answer| answer.text).unwrap_or_default();
    let actions = r#"fixture:actions [{"name":"open_page","input":{"page":"graph"}}]"#;
    assert_eq!(reply(&workspace(actions, json!([]))), example("ChatReply", 4));
    let step = |name: &str, ok: bool| json!({"name": name, "input": {}, "ok": ok, "output": "x"});
    let ran = json!([step("open_page", true), step("read_file", false)]);
    assert_eq!(reply(&workspace(actions, ran)), example("ChatReply", 5));
    let context = workspace("fixture:context", json!([])).context.expect("context");
    let echoed = text(&workspace("fixture:context", json!([])));
    assert_eq!(echoed, format!("Fixture context of {} bytes: {context}", context.len()));
    let formatted = text(&workspace("fixture:markdown", json!([])));
    ["## ", "- ", "```json\n", "```mermaid\n", "```pikchr\n"]
        .into_iter()
        .for_each(|mark| assert!(formatted.contains(mark), "{mark}"));
    examples("ChatReply")
        .iter()
        .for_each(|reply| assert!(matches_schema("ChatReply", reply), "{reply}"));
}
#[test]
fn test_workspace_commands_need_what_they_use() {
    let unsupported = example("ChatReply", 3);
    ["fixture:actions", "fixture:actions {"]
        .into_iter()
        .for_each(|message| assert_eq!(reply(&workspace(message, json!([]))), unsupported, "{message}"));
    assert_eq!(reply(&request("fixture:context")), unsupported);
    let unoffered = "fixture:actions [{\"name\":\"open_page\",\"input\":{}}]";
    assert_eq!(reply(&request(unoffered)), example("ChatReply", 6));
}
