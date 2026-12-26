use super::*;
use crate::tests::{at, example, examples, matches_schema, parse, replace, request};
use alloc::{string::ToString, vec};
use serde_json::json;

fn answer(cards: Vec<Card>, references: &[usize]) -> Answer {
    Answer {
        cards,
        grounding: Grounding::General,
        references: references.iter().map(|&diagnostic| Reference { diagnostic }).collect(),
        text: "x".to_string(),
    }
}
fn proposal(id: &str, diagnostic: Option<usize>) -> Card {
    Card::Proposal(Proposal {
        diagnostic,
        edits: vec![],
        fingerprint: String::new(),
        id: id.to_string(),
        summary: "s".to_string(),
    })
}
fn turns(role: &str, text: &str, count: usize) -> Value {
    json!({"message": "hi", "turns": vec![json!({"role": role, "text": text}); count]})
}

#[test]
fn test_answer_fits_bounds_indexes_and_identifiers() {
    let request = request("why?");
    let finding = |diagnostic| Card::Finding(Reference { diagnostic });
    let valid = [
        answer(vec![], &[]),
        answer(vec![finding(0), proposal("a", Some(0)), proposal("b", None)], &[0]),
        answer(vec![finding(0); MAX_CARDS], &[0; MAX_REFERENCES]),
    ];
    let invalid = [
        answer(vec![], &[1]),
        answer(vec![finding(1)], &[]),
        answer(vec![proposal("a", Some(1))], &[]),
        answer(vec![proposal("a", None), proposal("a", None)], &[]),
        answer(vec![finding(0); MAX_CARDS + 1], &[]),
        answer(vec![], &[0; MAX_REFERENCES + 1]),
        Answer {
            grounding: Grounding::Diagnostic,
            ..answer(vec![], &[])
        },
        Answer {
            text: String::new(),
            ..answer(vec![], &[])
        },
        Answer {
            text: "é".repeat(REPLY_TEXT + 1),
            ..answer(vec![], &[])
        },
    ];
    valid.iter().for_each(|answer| assert!(answer.fits(&request), "{answer:?}"));
    invalid.iter().for_each(|answer| assert!(!answer.fits(&request), "{answer:?}"));
}
#[test]
fn test_error_replies_match_the_schema() {
    let codes = [
        (ErrorCode::Unauthenticated, 401, None),
        (ErrorCode::OriginForbidden, 403, None),
        (ErrorCode::NotFound, 404, None),
        (ErrorCode::MethodNotAllowed, 405, None),
        (ErrorCode::PayloadTooLarge, 413, None),
        (ErrorCode::UnsupportedMediaType, 415, None),
        (ErrorCode::InvalidRequest, 422, None),
        (ErrorCode::Busy, 429, Some(5)),
        (ErrorCode::RateLimited, 429, Some(60)),
        (ErrorCode::ProviderFailed, 502, None),
        (ErrorCode::Timeout, 504, None),
    ];
    codes.into_iter().for_each(|(error, status, retry_after)| {
        let body = serde_json::to_value(ErrorReply { error, retry_after }).expect("reply");
        assert_eq!(error.status(), status, "{error}");
        assert!(matches_schema("Error", &body), "{body}");
    });
}
#[test]
fn test_formats_are_the_names_in_the_schema_and_no_others() {
    let sent = |format: &str| {
        let mut request = example("ChatRequest", 1);
        replace(&mut request, "/source/format", json!(format));
        request
    };
    ["json", "jsonc", "markdown", "other", "yaml", "zon"].into_iter().for_each(|format| {
        let parsed = parse(&sent(format)).expect(format);
        assert_eq!(serde_json::to_value(parsed).expect("request"), sent(format));
        assert!(matches_schema("ChatRequest", &sent(format)), "{format}");
    });
    ["JSON", "a.json", "md", "pdf", "toml", "unknown", "yml", "zonf", ""]
        .into_iter()
        .for_each(|format| {
            assert_eq!(parse(&sent(format)), None, "{format}");
            assert!(!matches_schema("ChatRequest", &sent(format)), "{format}");
        });
}
#[test]
fn test_requests_at_the_limits_parse() {
    let valid = [
        json!({"message": "x".repeat(QUESTION_LIMIT), "turns": []}),
        json!({"message": "é".repeat(QUESTION_LIMIT / 2), "turns": []}),
        turns("assistant", "a", MAX_TURNS),
        turns("assistant", &"a".repeat(REPLY_TEXT), 1),
        turns("user", &"a".repeat(QUESTION_LIMIT), 2),
    ];
    valid
        .iter()
        .enumerate()
        .for_each(|(index, value)| assert!(parse(value).is_some(), "case {index}"));
}
#[test]
fn test_requests_beyond_the_contract_are_refused() {
    let example = example("ChatRequest", 1);
    let changed = |pointer: &str, value: Value| {
        let mut request = example.clone();
        *request.pointer_mut(pointer).expect("field") = value;
        request
    };
    let added = |pointer: &str, name: &str, value: Value| {
        let mut request = example.clone();
        request.pointer_mut(pointer).expect("object")[name] = value;
        request
    };
    let removed = |pointer: &str, name: &str| {
        let mut request = example.clone();
        request.pointer_mut(pointer).and_then(Value::as_object_mut).expect("object").remove(name);
        request
    };
    let diagnostic = at(&example, "/source/validation/diagnostics/0").clone();
    let validation = |count: usize, sent: usize| json!({"valid": false, "truncated": false, "diagnostic_count": count, "diagnostics": vec![diagnostic.clone(); sent]});
    let finding = "/source/validation/diagnostics/0";
    let invalid = [
        added("", "tools", json!([])),
        added("/source", "path", json!("/etc/passwd")),
        added(finding, "params", json!({})),
        changed("/message", json!("   ")),
        changed("/message", json!("x".repeat(QUESTION_LIMIT + 1))),
        changed("/message", json!("é".repeat(QUESTION_LIMIT / 2 + 1))),
        changed("/source", Value::Null),
        changed("/source/content", json!("x".repeat(SOURCE_BYTES))),
        changed("/source/fingerprint", json!("sha256:ABC")),
        changed("/source/format", json!("xml")),
        changed("/source/label", json!("")),
        changed("/source/label", json!("x".repeat(MAX_LABEL + 1))),
        changed("/source/validation", Value::Null),
        changed("/source/validation", validation(MAX_DIAGNOSTICS + 1, MAX_DIAGNOSTICS + 1)),
        changed("/source/validation", validation(1, 2)),
        changed("/source/validation/diagnostic_count", json!(MAX_SAFE_INTEGER + 1)),
        changed("/source/validation/diagnostics/0/code", json!("x".repeat(MAX_CODE + 1))),
        changed("/source/validation/diagnostics/0/message", json!("")),
        changed("/source/validation/diagnostics/0/message", json!("x".repeat(MAX_MESSAGE + 1))),
        changed("/source/validation/diagnostics/0/path", json!("x".repeat(MAX_PATH + 1))),
        removed("", "turns"),
        removed(finding, "code"),
        removed(finding, "path"),
        turns("system", "a", 1),
        turns("user", "a", MAX_TURNS + 1),
        turns("user", "", 1),
        turns("user", &"x".repeat(QUESTION_LIMIT + 1), 1),
        turns("user", &"x".repeat(QUESTION_LIMIT), 3),
        json!(["hi", []]),
        json!({"message": "hi", "turns": [["user", "a"]]}),
    ];
    invalid
        .iter()
        .enumerate()
        .for_each(|(index, value)| assert_eq!(parse(value), None, "case {index}"));
    assert_eq!(ChatRequest::parse(b"{\"message\":"), None);
}
#[test]
fn test_schema_request_examples_parse_unchanged() {
    let requests = examples("ChatRequest");
    assert_eq!(requests.len(), 2);
    requests.iter().for_each(|value| {
        let parsed = parse(value).expect("example parses");
        assert_eq!(&serde_json::to_value(parsed).expect("request"), value);
    });
}
#[test]
fn test_session_bodies_match_the_schema() {
    let reply = SessionReply {
        expires_in: 1800,
        service: ServiceDescription {
            data_handling: "Deterministic test replies. Nothing leaves the service and nothing is stored.".to_string(),
            provenance: Provenance {
                model: "fixture-1".to_string(),
                provider: ProviderKind::Fixture,
            },
        },
        session: "q3V8n2xYk0bR7tL1mP4sW9cD6fH5jG8aZ2eU0iO3yTw".to_string(),
    };
    assert_eq!(serde_json::to_value(reply).expect("reply"), example("SessionReply", 0));
    assert!(SessionRequest::parse(b" {} ").is_some());
    ["", "[]", "null", "{\"extra\":1}"]
        .into_iter()
        .for_each(|body| assert_eq!(SessionRequest::parse(body.as_bytes()), None, "{body}"));
}
