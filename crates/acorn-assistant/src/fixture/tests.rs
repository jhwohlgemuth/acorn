use super::*;
use crate::{
    contract::{ChatReply, Provenance, ProviderKind},
    tests::{example, examples, matches_schema, request},
};
use serde_json::{to_value, Value};

fn answer(request: &ChatRequest) -> Option<Answer> {
    match Outcome::from(request) {
        | Outcome::Answer { answer, .. } => Some(answer),
        | Outcome::Fail | Outcome::Hang => None,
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
fn test_replies_match_the_contract_examples() {
    let unshared = |message: &str| ChatRequest {
        source: None,
        ..request(message)
    };
    let expected = examples("ChatReply");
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
        | Outcome::Fail | Outcome::Hang => None,
    };
    assert_eq!(delay("fixture:slow"), Some(Duration::from_secs(5)));
    assert_eq!(delay("fixture:general"), Some(Duration::ZERO));
    assert_eq!(Outcome::from(&request("fixture:provider-error")), Outcome::Fail);
    assert_eq!(Outcome::from(&request("fixture:timeout")), Outcome::Hang);
}
