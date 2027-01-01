use super::*;
use crate::{
    contract::{Grounding, Reference},
    tests::{parse, request},
};
use acorn_core::util::MimeType;
use serde_json::json;

fn edit(expected: &str, replacement: &str) -> Edit {
    Edit {
        expected: expected.to_string(),
        replacement: replacement.to_string(),
    }
}
fn proposal(edits: Vec<Edit>) -> Proposal {
    Proposal {
        diagnostic: None,
        edits,
        fingerprint: request("x").source.expect("source").fingerprint,
        id: "p".to_string(),
        summary: "s".to_string(),
    }
}

#[test]
fn test_apply_edits_in_order_when_each_expected_text_occurs_once() {
    let apply = |content: &str, edits: Vec<Edit>| proposal(edits).apply(content);
    let numbers = r#"{"a": 1, "b": 1}"#;
    assert_eq!(apply(numbers, vec![edit("\"a\": 1", "\"a\": 2")]).as_deref(), Some(r#"{"a": 2, "b": 1}"#));
    assert_eq!(apply("abc", vec![edit("a", "x"), edit("xb", "y")]).as_deref(), Some("yc"));
    assert_eq!(apply("abc", vec![edit("a", "$&$&")]).as_deref(), Some("$&$&bc"));
    assert_eq!(apply(numbers, vec![edit("1", "2")]), None);
    assert_eq!(apply("abc", vec![edit("x", "y")]), None);
    assert_eq!(apply("abc", vec![edit("a", "x"), edit("a", "y")]), None);
}
#[test]
fn test_from_model_keeps_only_summary_finding_and_edits() {
    let request = request("fix it");
    let good = json!([{"expected": "\"title\": 1", "replacement": "\"title\": \"1\""}]);
    let reply = json!({"proposals": [
        {"summary": "Bad.", "edits": [{"expected": "nowhere", "replacement": "x"}]},
        {"summary": "Quote it.", "diagnostic": 0, "path": "/etc/passwd", "command": "rm -rf /", "edits": good},
        {"summary": "Unknown finding.", "diagnostic": 9, "edits": good},
        {"summary": "No edits.", "edits": []},
        {"summary": "One too many.", "edits": good}
    ]});
    let cards = serde_json::to_value(Proposal::from_model(&reply, &request)).expect("proposals");
    let fingerprint = request.source.as_ref().expect("source").fingerprint.as_str();
    assert_eq!(
        cards,
        json!([
            {"id": "proposal-2", "summary": "Quote it.", "fingerprint": fingerprint, "diagnostic": 0, "edits": good},
            {"id": "proposal-3", "summary": "Unknown finding.", "fingerprint": fingerprint, "edits": good}
        ])
    );
}
#[test]
fn test_from_model_refuses_malformed_proposals() {
    let request = request("fix it");
    let (expected, replacement) = ("\"title\": 1", "\"title\": \"1\"");
    let valid = json!({"expected": expected, "replacement": replacement});
    let count = |proposal: Value| Proposal::from_model(&json!({"proposals": [proposal]}), &request).len();
    assert_eq!(count(json!({"summary": "x", "edits": [valid]})), 1);
    let malformed = [
        json!({"edits": [valid]}),
        json!({"summary": "", "edits": [valid]}),
        json!({"summary": "x".repeat(MAX_SUMMARY + 1), "edits": [valid]}),
        json!({"summary": "x", "edits": valid}),
        json!({"summary": "x", "edits": [valid, {"expected": expected}]}),
        json!({"summary": "x", "edits": [{"expected": expected, "replacement": "x".repeat(MAX_EDIT_TEXT + 1)}]}),
        json!({"summary": "x", "edits": [{"expected": "", "replacement": "x"}]}),
        json!("text"),
    ];
    malformed
        .into_iter()
        .for_each(|proposal| assert_eq!(count(proposal.clone()), 0, "{proposal}"));
    let mut edits = vec![json!({"expected": "{", "replacement": "{ "}); 1];
    edits.extend(
        (0..MAX_EDITS)
            .map(|index| json!({"expected": "{ ".to_string() + &" ".repeat(index), "replacement": "{ ".to_string() + &" ".repeat(index + 1)})),
    );
    let largest: Vec<&Value> = edits.iter().take(MAX_EDITS).collect();
    assert_eq!(count(json!({"summary": "x", "edits": largest})), 1);
    assert_eq!(count(json!({"summary": "x", "edits": edits})), 0);
    let unshared = parse(&json!({"message": "x", "turns": [], "capabilities": [], "steps": []})).expect("request");
    assert_eq!(
        Proposal::from_model(&json!({"proposals": [{"summary": "x", "edits": [valid]}]}), &unshared),
        []
    );
}
#[test]
fn test_proposals_that_do_not_apply_are_dropped() {
    let shared = request("fix it");
    let kept = |proposal: Proposal, request: &ChatRequest| {
        let answer = Answer {
            refused: vec![],
            actions: vec![],
            cards: vec![Card::Finding(Reference { diagnostic: 0 }), Card::Proposal(proposal)],
            grounding: Grounding::General,
            references: vec![],
            text: "x".to_string(),
        };
        answer.with_applicable_proposals(request).cards.len() == 2
    };
    let good = || proposal(vec![edit("\"title\": 1", "\"title\": \"1\"")]);
    assert!(kept(good(), &shared));
    let stale = Proposal {
        fingerprint: format!("sha256:{}", "0".repeat(64)),
        ..good()
    };
    assert!(!kept(stale, &shared));
    assert!(!kept(proposal(vec![edit("missing", "x")]), &shared));
    assert!(!kept(proposal(vec![edit("\"title\": 1", "\"title\": 1")]), &shared));
    let mut other = shared.clone();
    other.source.as_mut().expect("source").format = MimeType::Toml;
    assert!(!kept(good(), &other));
    assert!(!kept(good(), &ChatRequest { source: None, ..shared }));
}
