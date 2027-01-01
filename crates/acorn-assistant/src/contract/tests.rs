use super::{profile::ProfileKind, *};
use crate::{
    tests::{at, example, examples, matches_schema, parse, profile as apps, replace, request, schema, workspace},
    util::constants::contract::profile::MAX_PROFILE_NAME,
};
use alloc::{string::ToString, vec};
use serde_json::json;
use strum::IntoEnumIterator;

fn answer(cards: Vec<Card>, references: &[usize]) -> Answer {
    Answer {
        actions: vec![],
        cards,
        grounding: Grounding::General,
        references: references.iter().map(|&diagnostic| Reference { diagnostic }).collect(),
        refused: vec![],
        text: "x".to_string(),
    }
}
/// A request body without a file, capabilities or steps.
fn asked(message: &str, turns: Value) -> Value {
    json!({"message": message, "turns": turns, "capabilities": [], "steps": []})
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
    asked("hi", json!(vec![json!({"role": role, "text": text}); count]))
}

#[test]
fn test_actions_are_read_only_for_offered_capabilities() {
    let offered = workspace("Open the graph", json!([]));
    let item = |name: &str, input: Value| json!({"name": name, "input": input});
    let good = item("open_page", json!({"page": "graph"}));
    let items = json!([
        good,
        item("delete_everything", json!({})),
        item("open_page", json!("graph")),
        item("save_file", json!({"path": "a.json"})),
        item("open_page", json!({"page": "x".repeat(MAX_ACTION_BYTES)})),
        {"name": "open_page"},
        {"name": 1, "input": {}},
        "open_page",
        {"name": "read_file", "input": {}, "command": "rm -rf /"},
    ]);
    let read = |items: &Value, request: &ChatRequest| serde_json::to_value(Action::from_model(items, request)).expect("actions");
    let refused = |name: &str, reason: &str| json!({"name": name, "reason": reason});
    let refusals = json!([
        refused("delete_everything", "not_offered"),
        refused("open_page", "malformed"),
        refused("save_file", "not_offered"),
        refused("open_page", "too_large"),
        refused("open_page", "malformed"),
        refused("unnamed", "malformed"),
        refused("unnamed", "malformed"),
    ]);
    assert_eq!(read(&items, &offered), json!([[good, item("read_file", json!({}))], refusals]));
    let (nothing, reasons) = Action::from_model(&items, &request("Open the graph"));
    assert!(nothing.is_empty(), "The request offers nothing");
    assert_eq!(reasons.len(), MAX_ACTIONS);
    assert_eq!(read(&json!({"name": "open_page"}), &offered), json!([[], []]));
    let many = read(&json!(vec![good.clone(); MAX_ACTIONS + 1]), &offered);
    assert_eq!(many, json!([vec![good; MAX_ACTIONS], [refused("open_page", "too_many")]]));
}
#[test]
fn test_answer_fits_actions_without_text() {
    let offered = workspace("Open the graph", json!([]));
    let (actions, _) = Action::from_model(&json!([{"name": "open_page", "input": {}}]), &offered);
    let acting = |text: &str, actions: &[Action]| Answer {
        actions: actions.to_vec(),
        text: text.to_string(),
        ..Answer::default()
    };
    assert!(acting("", &actions).fits(&offered));
    assert!(!acting("", &[]).fits(&offered));
    let refusing = |count: usize| Answer {
        refused: vec![Refusal::new("open_page", RefusalReason::TooLarge); count],
        ..Answer::default()
    };
    assert!(refusing(1).fits(&offered));
    assert!(!refusing(MAX_ACTIONS + 1).fits(&offered));
    assert!(!acting("x", &actions).fits(&request("Open the graph")));
    assert!(!acting("x", &vec![actions.first().expect("action").clone(); MAX_ACTIONS + 1]).fits(&offered));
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
fn test_answer_reports_name_every_broken_limit() {
    let broken = Answer {
        grounding: Grounding::Diagnostic,
        text: String::new(),
        ..answer(vec![proposal("a", None), proposal("a", None)], &[])
    };
    let report = broken.validate().expect_err("broken answer");
    let paths = report.iter().map(|issue| issue.path.as_str()).collect::<Vec<_>>();
    assert_eq!(paths, ["cards", "references", "text"]);
}
#[test]
fn test_capabilities_with_unknown_names_are_left_out() {
    let known = example("ChatRequest", 2);
    let mut newer = known.clone();
    let listed = newer.pointer_mut("/capabilities").and_then(Value::as_array_mut).expect("capabilities");
    listed.push(json!({"name": "from_a_newer_page", "description": "New.", "input": {}}));
    assert_eq!(parse(&newer), parse(&known));
    assert!(parse(&known).is_some_and(|request| !request.capabilities.is_empty()));
}
#[test]
fn test_capability_names_are_the_ones_in_the_schema() {
    let names = CapabilityName::iter().map(|name| json!(name)).collect::<Vec<_>>();
    assert_eq!(&json!(names), at(&schema(), "/$defs/CapabilityName/enum"));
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
fn test_refusals_keep_a_short_plain_name() {
    let name = |given: &str| Refusal::new(given, RefusalReason::NotOffered).name;
    assert_eq!(name("run <b>shell</b>\n"), "runbshellb");
    assert_eq!(name(" "), "unnamed");
    assert_eq!(name(&"x".repeat(100)).len(), MAX_NAME);
}
#[test]
fn test_requests_at_the_limits_parse() {
    let valid = [
        asked(&"x".repeat(QUESTION_LIMIT), json!([])),
        asked(&"é".repeat(QUESTION_LIMIT / 2), json!([])),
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
        removed("", "capabilities"),
        removed("", "steps"),
        removed("", "turns"),
        removed(finding, "code"),
        removed(finding, "path"),
        turns("system", "a", 1),
        turns("user", "a", MAX_TURNS + 1),
        turns("user", "", 1),
        turns("user", &"x".repeat(QUESTION_LIMIT + 1), 1),
        turns("user", &"x".repeat(QUESTION_LIMIT), 3),
        json!(["hi", []]),
        asked("hi", json!([["user", "a"]])),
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
    assert_eq!(requests.len(), 4);
    requests.iter().for_each(|value| {
        assert!(matches_schema("ChatRequest", value), "{value}");
        let parsed = parse(value).expect("example parses");
        assert_eq!(&serde_json::to_value(parsed).expect("request"), value);
    });
}
#[test]
fn test_session_bodies_match_the_schema() {
    let reply = SessionReply {
        expires_in: 1800,
        profile: None,
        service: ServiceDescription {
            data_handling: "Deterministic test replies. Nothing leaves the service and nothing is stored.".to_string(),
            provenance: Provenance {
                model: "fixture-1".to_string(),
                provider: ProviderKind::Fixture,
            },
        },
        session: "q3V8n2xYk0bR7tL1mP4sW9cD6fH5jG8aZ2eU0iO3yTw".to_string(),
    };
    assert_eq!(serde_json::to_value(&reply).expect("reply"), example("SessionReply", 0));
    let opened = SessionReply {
        profile: Some(ProfileDescription {
            name: "papers".to_string(),
            title: "Paper helper".to_string(),
            ..apps::profile(ProfileKind::Research)
        }),
        ..reply
    };
    assert_eq!(serde_json::to_value(opened).expect("reply"), apps::example("SessionReply", 0));
    assert!(apps::matches_schema("SessionReply", &apps::example("SessionReply", 0)));
    assert_eq!(SessionRequest::parse(b" {} "), Some(SessionRequest { profile: None }));
    ["", "[]", "null", "{\"extra\":1}"]
        .into_iter()
        .for_each(|body| assert_eq!(SessionRequest::parse(body.as_bytes()), None, "{body}"));
}
#[test]
fn test_session_requests_name_one_profile() {
    let parsed = |body: &str| SessionRequest::parse(body.as_bytes()).and_then(|request| request.profile);
    let named = |name: &str| json!({ "profile": name }).to_string();
    let longest = "a".repeat(MAX_PROFILE_NAME);
    ["papers", "a", "long-tasks-2", &longest].into_iter().for_each(|name| {
        assert_eq!(parsed(&named(name)).as_deref(), Some(name));
        assert!(apps::matches_schema("SessionRequest", &json!({ "profile": name })), "{name}");
    });
    let longer = "a".repeat(MAX_PROFILE_NAME + 1);
    ["", "Papers", "2a", "-a", "a_b", "a b", "é", &longer].into_iter().for_each(|name| {
        assert_eq!(parsed(&named(name)), None, "{name}");
        assert!(!apps::matches_schema("SessionRequest", &json!({ "profile": name })), "{name}");
    });
    ["", "[\"papers\"]", "{\"profile\":null}", "{\"profile\":\"papers\",\"model\":\"m\"}"]
        .into_iter()
        .for_each(|body| assert_eq!(parsed(body), None, "{body}"));
}
#[test]
fn test_workspace_requests_at_the_limits_parse() {
    let example = example("ChatRequest", 2);
    let changed = |pointer: &str, value: Value| {
        let mut request = example.clone();
        replace(&mut request, pointer, value);
        request
    };
    let capability = |name: CapabilityName, description: usize| json!({"name": name, "description": "é".repeat(description), "input": {}});
    let capabilities = CapabilityName::iter().map(|name| capability(name, 1)).collect::<Vec<_>>();
    let step = |output: usize| json!({"name": "read_file", "input": {}, "ok": true, "output": "x".repeat(output)});
    let steps = |count: usize, output: usize| json!(vec![step(output); count]);
    let valid = [
        changed("/capabilities", json!(capabilities)),
        changed("/capabilities", json!([capability(CapabilityName::OpenPage, MAX_DESCRIPTION)])),
        changed("/context", json!("é".repeat(CONTEXT_BYTES / 2))),
        changed("/steps", steps(1, STEP_OUTPUT)),
        changed("/steps", steps(MAX_STEPS, 1)),
    ];
    valid
        .iter()
        .enumerate()
        .for_each(|(index, value)| assert!(parse(value).is_some(), "case {index}"));
    let (one, two) = (capability(CapabilityName::OpenPage, 1), capability(CapabilityName::OpenPage, 2));
    let large = json!({"name": "open_page", "description": "a", "input": {"title": "x".repeat(CAPABILITIES_BYTES)}});
    let invalid = [
        changed("/capabilities", json!([one, two])),
        changed("/capabilities", json!([capability(CapabilityName::OpenPage, 0)])),
        changed("/capabilities", json!([capability(CapabilityName::OpenPage, MAX_DESCRIPTION + 1)])),
        changed("/capabilities", json!([large])),
        changed("/capabilities/0/input", json!([])),
        changed("/capabilities/0/name", json!(1)),
        changed("/context", json!("")),
        changed("/context", json!("é".repeat(CONTEXT_BYTES / 2) + "x")),
        changed("/context", Value::Null),
        changed("/message", json!(" ")),
        changed("/steps", steps(1, STEP_OUTPUT + 1)),
        changed("/steps", steps(4, STEP_OUTPUT)),
        changed("/steps", steps(MAX_STEPS + 1, 1)),
        changed("/steps", json!([{"name": "open_page", "input": {}, "ok": "yes", "output": ""}])),
        changed(
            "/steps",
            json!([{"name": "open_page", "input": {}, "ok": true, "output": "", "path": "/etc"}]),
        ),
        changed("/steps", json!([{"name": "", "input": {}, "ok": true, "output": ""}])),
        changed(
            "/steps",
            json!([{"name": "x".repeat(MAX_NAME + 1), "input": {}, "ok": true, "output": ""}]),
        ),
        json!({"message": "hi", "turns": []}),
    ];
    invalid
        .iter()
        .enumerate()
        .for_each(|(index, value)| assert_eq!(parse(value), None, "case {index}"));
}
