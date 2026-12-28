use super::context::unvalidated_selection;
use super::display::{apply_edits, EditView, Grounding, ProposalView, ReplyView};
use super::{
    chat_body, fingerprint, format_of, service_origin, shared_diagnostic, ChatOutcome, Service, SharedSource, DIAGNOSTIC_LIMIT, SOURCE_LIMIT,
};
use acorn_web::session::SuppliedFile;
use acorn_web::session::{Selection, Workspace};
use serde_json::{json, Value};

fn diagnostic(index: usize) -> Value {
    json!({"category":"schema","code":"type","kind":"validation","message":format!("finding {index}"),"params":{"secret":"no"},"path":"title","severity":"error"})
}
fn fixture_service() -> Service {
    Service {
        data_handling: "Nothing stored.".into(),
        model: "fixture-1".into(),
        origin: "http://127.0.0.1:8787".into(),
        provider: "fixture".into(),
        session: "q3V8n2xYk0bR7tL1mP4sW9cD6fH5jG8aZ2eU0iO3yTw".into(),
    }
}
fn file(path: &str, content: &str) -> SuppliedFile {
    SuppliedFile {
        path: path.into(),
        content: content.into(),
    }
}
#[test]
fn test_assistant_chat_body_keeps_newest_turns_within_limits() {
    let turns = (0..30)
        .map(|index| json!({"role": if index % 2 == 0 { "user" } else { "Oakley" }, "text": format!("turn {index}")}))
        .collect::<Vec<_>>();
    let body = chat_body("hello", &turns, None);
    let sent = body.get("turns").and_then(Value::as_array).unwrap();
    assert_eq!(sent.len(), 18);
    assert_eq!(sent.last(), Some(&json!({"role":"assistant","text":"turn 29"})));
    assert!(body.get("source").is_none());
    let large = (0..6).map(|_| json!({"role":"Oakley","text":"x".repeat(8_000)})).collect::<Vec<_>>();
    let bounded = chat_body("hello", &large, None);
    assert!(serde_json::to_vec(bounded.get("turns").unwrap()).unwrap().len() <= 24 * 1024);
    assert_eq!(bounded.get("turns").and_then(Value::as_array).map(Vec::len), Some(3));
}
#[test]
fn test_assistant_chat_outcomes_map_errors() {
    let service = fixture_service();
    assert_eq!(
        ChatOutcome::from_reply(401, &json!({"error":"unauthenticated"}), None, &service),
        ChatOutcome::Expired
    );
    let busy = ChatOutcome::from_reply(429, &json!({"error":"busy","retry_after":5}), None, &service);
    assert_eq!(busy, ChatOutcome::Failed("Oakley is still answering. Try again in 5 seconds.".into()));
    assert!(matches!(
        ChatOutcome::from_reply(413, &json!({"error":"payload_too_large"}), None, &service),
        ChatOutcome::Failed(_)
    ));
    assert!(matches!(
        ChatOutcome::from_reply(504, &json!({"error":"timeout"}), None, &service),
        ChatOutcome::Failed(_)
    ));
}
#[test]
fn test_assistant_chat_reply_checks_provenance_and_indexes() {
    let service = fixture_service();
    let reply = |provider: &str, references: Value| json!({"text":"x","provenance":{"provider":provider,"model":"fixture-1"},"grounding":"diagnostic","references":references,"cards":[]});
    let sent = SharedSource::project(&file("a.json", "{}"), Some(&json!({"valid":false,"diagnostics":[diagnostic(0)]}))).unwrap();
    assert!(matches!(
        ChatOutcome::from_reply(200, &reply("fixture", json!([{"diagnostic":0}])), Some(&sent), &service),
        ChatOutcome::Reply(_)
    ));
    assert_eq!(
        ChatOutcome::from_reply(200, &reply("openai-compatible", json!([{"diagnostic":0}])), Some(&sent), &service),
        ChatOutcome::ServiceChanged
    );
    assert!(matches!(
        ChatOutcome::from_reply(200, &reply("fixture", json!([{"diagnostic":1}])), Some(&sent), &service),
        ChatOutcome::Failed(_)
    ));
    assert!(matches!(
        ChatOutcome::from_reply(200, &reply("fixture", json!([{"diagnostic":0}])), None, &service),
        ChatOutcome::Failed(_)
    ));
    assert!(matches!(
        ChatOutcome::from_reply(200, &reply("fixture", json!([])), Some(&sent), &service),
        ChatOutcome::Failed(_)
    ));
}
#[test]
fn test_assistant_changed_content_changes_fingerprint() {
    let before = SharedSource::project(&file("a.json", "{\"title\": 1}"), None).unwrap();
    let after = SharedSource::project(&file("a.json", "{\"title\": 2}"), None).unwrap();
    assert_ne!(before, after);
    assert_eq!(before.label, after.label);
    assert_ne!(before.fingerprint, after.fingerprint);
}
#[test]
fn test_assistant_diagnostics_are_capped_and_counted() {
    let diagnostics = (0..60).map(diagnostic).collect::<Vec<_>>();
    let source = SharedSource::project(&file("a.json", "{}"), Some(&json!({"valid":false,"diagnostics":diagnostics}))).unwrap();
    let validation = source.validation.unwrap();
    assert_eq!(validation.diagnostics.len(), DIAGNOSTIC_LIMIT);
    assert_eq!(validation.diagnostic_count, 60);
    assert!(validation.truncated);
    assert!(!validation.valid);
}
#[test]
fn test_assistant_diagnostics_drop_params_and_unknown_values() {
    let shared = shared_diagnostic(&diagnostic(0)).unwrap();
    let text = serde_json::to_string(&shared).unwrap();
    assert!(!text.contains("params") && !text.contains("secret"));
    assert!(shared_diagnostic(&json!({"category":"made-up","kind":"validation","severity":"error","message":"x"})).is_none());
    assert!(shared_diagnostic(&json!({"category":"schema","kind":"validation","severity":"discovered","message":"x"})).is_none());
}
#[test]
fn test_assistant_fingerprint_matches_contract_example() {
    assert_eq!(
        fingerprint("{\"title\": 1}"),
        "sha256:3ada00bfed3a9aad4a1de0a885392a2e53c37169f4b03690d3f6dcff97b42470"
    );
}
#[test]
fn test_assistant_formats_follow_extensions() {
    let formats = ["a.json", "a.JSONC", "a.yml", "a.yaml", "README.md", "a.zonf", "a.zon", "a.toml", "noext"].map(format_of);
    assert_eq!(formats, ["json", "jsonc", "yaml", "yaml", "markdown", "zon", "other", "other", "other"]);
}
#[test]
fn test_assistant_long_label_keeps_its_end() {
    let path = format!("{}/a.json", "d".repeat(300));
    let source = SharedSource::project(&file(&path, "{}"), None).unwrap();
    assert_eq!(source.label.chars().count(), 256);
    assert!(source.label.ends_with("d/a.json"));
}
#[test]
fn test_assistant_oversized_content_is_refused() {
    assert!(SharedSource::project(&file("big.json", &"x".repeat(SOURCE_LIMIT)), None).is_err());
}
#[test]
fn test_assistant_source_fits_budget_with_diagnostics() {
    let content = "x".repeat(SOURCE_LIMIT - 2_000);
    let diagnostics = (0..50).map(diagnostic).collect::<Vec<_>>();
    let source = SharedSource::project(&file("a.json", &content), Some(&json!({"valid":false,"diagnostics":diagnostics}))).unwrap();
    let validation = source.validation.clone().unwrap();
    assert!(source.size() <= SOURCE_LIMIT);
    assert!(validation.truncated);
    assert!(!validation.diagnostics.is_empty() && validation.diagnostics.len() < 50);
    assert_eq!(validation.diagnostic_count, 50);
}
#[test]
fn test_assistant_stale_validation_is_not_shared() {
    let stale = json!({"valid":true,"stale":true,"diagnostics":[]});
    assert!(SharedSource::project(&file("a.json", "{}"), Some(&stale)).unwrap().validation.is_none());
    let fresh = json!({"valid":true,"diagnostics":[]});
    let validation = SharedSource::project(&file("a.json", "{}"), Some(&fresh)).unwrap().validation.unwrap();
    assert!(validation.valid && !validation.truncated && validation.diagnostic_count == 0);
}
#[test]
fn test_assistant_wire_shape_matches_contract() {
    let source = SharedSource::project(
        &file("activities/a.json", "{\"title\": 1}"),
        Some(&json!({"valid":false,"diagnostics":[diagnostic(0)]})),
    )
    .unwrap();
    let value = serde_json::to_value(&source).unwrap();
    let keys = value.as_object().unwrap().keys().cloned().collect::<Vec<_>>();
    assert_eq!(keys, ["content", "fingerprint", "format", "label", "validation"]);
    assert_eq!(
        value.pointer("/validation/diagnostics/0"),
        Some(&json!({"category":"schema","code":"type","kind":"validation","message":"finding 0","path":"title","severity":"error"}))
    );
}
#[test]
fn test_assistant_service_origin_is_exact() {
    assert_eq!(
        service_origin("https://assistant.example.org/").as_deref(),
        Some("https://assistant.example.org")
    );
    assert_eq!(service_origin("http://127.0.0.1:8787").as_deref(), Some("http://127.0.0.1:8787"));
    assert_eq!(service_origin("http://[::1]:8787").as_deref(), Some("http://[::1]:8787"));
    for bad in [
        "http://example.org",
        "https://example.org/v1",
        "https://user@example.org",
        "ftp://example.org",
        "https://",
        "example.org",
        "https://a.org?x=1",
    ] {
        assert_eq!(service_origin(bad), None, "{bad}");
    }
}
#[test]
fn test_assistant_session_reply_is_checked() {
    let body = json!({"session":"q3V8n2xYk0bR7tL1mP4sW9cD6fH5jG8aZ2eU0iO3yTw","expires_in":1800,"service":{"provider":"fixture","model":"fixture-1","data_handling":"Nothing stored."}});
    assert_eq!(Service::from_reply("http://127.0.0.1:8787", 201, &body), Ok(fixture_service()));
    let mut agent = body.clone();
    agent
        .pointer_mut("/service/provider")
        .into_iter()
        .for_each(|provider| *provider = json!("acp"));
    let connected = Service::from_reply("http://127.0.0.1:8787", 201, &agent);
    assert_eq!(connected.map(|service| service.provider).as_deref(), Ok("acp"));
    assert!(Service::from_reply("http://127.0.0.1:8787", 201, &json!({"session":"short","service":{}})).is_err());
    assert_eq!(
        Service::from_reply("http://127.0.0.1:8787", 401, &json!({"error":"unauthenticated"})),
        Err("The access bearer was refused.".into())
    );
}
#[test]
fn test_display_finding_cards_use_the_browser_copy() {
    let sent = SharedSource::project(
        &file("a.json", "{\"title\": 1}"),
        Some(&json!({"valid":false,"diagnostics":[diagnostic(0), diagnostic(1)]})),
    )
    .unwrap();
    let body = json!({"text":"See finding 2.","provenance":{},"grounding":"diagnostic","references":[{"diagnostic":1}],"cards":[{"kind":"finding","diagnostic":1}]});
    let view = ReplyView::from_body(&body, Some(&sent)).unwrap();
    assert_eq!(
        view.findings.first().map(|finding| (finding.index, finding.diagnostic.message.as_str())),
        Some((1, "finding 1"))
    );
    assert_eq!(view.grounding, Grounding::Diagnostic);
    assert_eq!(view.label(), "Based on finding 2 of the shared file");
}
#[test]
fn test_display_proposals_are_explanation_only_when_stale() {
    let sent = SharedSource::project(
        &file("a.json", "{\"title\": 1}"),
        Some(&json!({"valid":false,"diagnostics":[diagnostic(0)]})),
    )
    .unwrap();
    let card = |fingerprint: &str| json!({"kind":"proposal","id":"p-1","summary":"Make the title a string.","fingerprint":fingerprint,"diagnostic":0,"edits":[{"expected":"\"title\": 1","replacement":"\"title\": \"1\""}]});
    let body = |card: Value| json!({"text":"x","provenance":{},"grounding":"general","references":[],"cards":[card]});
    let current = ReplyView::from_body(&body(card(&sent.fingerprint)), Some(&sent)).unwrap();
    assert!(current.proposals.first().is_some_and(|proposal| proposal.current));
    let stale = ReplyView::from_body(&body(card(&fingerprint("other"))), Some(&sent)).unwrap();
    assert!(stale.proposals.first().is_some_and(|proposal| !proposal.current));
    let other = SharedSource::project(
        &file("a.txt", "{\"title\": 1}"),
        Some(&json!({"valid":false,"diagnostics":[diagnostic(0)]})),
    )
    .unwrap();
    let explanation = ReplyView::from_body(&body(card(&other.fingerprint)), Some(&other)).unwrap();
    assert!(
        explanation.proposals.first().is_some_and(|proposal| !proposal.current),
        "format other is explanation only"
    );
}
#[test]
fn test_display_rejects_malformed_unknown_and_oversized_fields() {
    let sent = SharedSource::project(&file("a.json", "{}"), Some(&json!({"valid":false,"diagnostics":[diagnostic(0)]}))).unwrap();
    let base = json!({"text":"x","provenance":{},"grounding":"general","references":[],"cards":[]});
    let with = |key: &str, value: Value| {
        let mut body = base.clone();
        body.as_object_mut().unwrap().insert(key.into(), value);
        body
    };
    let proposal = json!({"kind":"proposal","id":"p","summary":"s","fingerprint":sent.fingerprint,"edits":[{"expected":"a","replacement":"b"}]});
    let altered = |key: &str, value: Value| {
        let mut card = proposal.clone();
        card.as_object_mut().unwrap().insert(key.into(), value);
        with("cards", json!([card]))
    };
    let invalid = [
        with("html", json!("<b>x</b>")),
        with("text", json!("")),
        with("text", json!("x".repeat(16_385))),
        with("grounding", json!("diagnostic")),
        with("grounding", json!("invented")),
        with("references", json!([{"diagnostic":0,"note":"x"}])),
        with("references", json!([{"diagnostic":5}])),
        with("cards", json!([{"kind":"command","run":"rm -rf"}])),
        with("cards", json!([{"kind":"finding","diagnostic":0,"url":"https://example.org"}])),
        with("cards", json!(vec![json!({"kind":"finding","diagnostic":0}); 9])),
        with("cards", json!([proposal.clone(), proposal.clone()])),
        altered("summary", json!("s".repeat(513))),
        altered("id", json!("has space")),
        altered("fingerprint", json!("sha256:XYZ")),
        altered("edits", json!([])),
        altered("edits", json!([{"expected":"","replacement":"b"}])),
        altered("edits", json!([{"expected":"a".repeat(4097),"replacement":"b"}])),
        altered("diagnostic", json!(3)),
        altered("path", json!("/etc/passwd")),
    ];
    for (index, body) in invalid.iter().enumerate() {
        assert!(ReplyView::from_body(body, Some(&sent)).is_err(), "case {index}");
    }
    assert!(ReplyView::from_body(&with("cards", json!([proposal])), Some(&sent)).is_ok());
}
#[test]
fn test_display_text_is_kept_verbatim_for_escaped_rendering() {
    let body = json!({"text":"<img src=x onerror=alert(1)> **bold**","provenance":{},"grounding":"unsupported","references":[],"cards":[]});
    let view = ReplyView::from_body(&body, None).unwrap();
    assert_eq!(view.text, "<img src=x onerror=alert(1)> **bold**");
    assert_eq!(view.label(), "Oakley does not handle this request");
}
#[test]
fn test_context_keeps_a_current_validation() {
    let workspace = Workspace::default().replace(Selection {
        files: vec![file("a.json", "{}"), file("notes.md", "# Notes")],
        skipped: 0,
    });
    let validated = Workspace {
        selected: Some("a.json".into()),
        ..workspace.with_validation("a.json", "{}", json!({"valid":true,"diagnostics":[]}))
    };
    assert_eq!(unvalidated_selection(&validated), None);
    let edited = validated.with_stale_validation("a.json");
    assert_eq!(
        unvalidated_selection(&edited),
        Some(file("a.json", "{}")),
        "an edited file has no current validation"
    );
    let markdown = Workspace {
        selected: Some("notes.md".into()),
        ..workspace.clone()
    };
    assert_eq!(unvalidated_selection(&markdown), None);
    assert_eq!(unvalidated_selection(&Workspace::default()), None);
}
#[test]
fn test_display_proposal_edits_must_apply_once_and_change_text() {
    let sent = SharedSource::project(&file("a.json", "{\"a\": 1, \"b\": 1}"), None).unwrap();
    let body = |expected: &str, replacement: &str| json!({"text":"x","provenance":{},"grounding":"general","references":[],"cards":[{"kind":"proposal","id":"p","summary":"s","fingerprint":sent.fingerprint,"edits":[{"expected":expected,"replacement":replacement}]}]});
    let current = |expected: &str, replacement: &str| {
        ReplyView::from_body(&body(expected, replacement), Some(&sent))
            .unwrap()
            .proposals
            .first()
            .is_some_and(|proposal| proposal.current)
    };
    assert!(current("\"a\": 1", "\"a\": 2"));
    assert!(!current("1", "2"));
    assert!(!current("\"c\"", "\"d\""));
    assert!(!current("\"a\": 1", "\"a\": 1"));
    let edits = [EditView {
        expected: "a".into(),
        replacement: "$0".into(),
    }];
    assert_eq!(apply_edits("abc", &edits).as_deref(), Some("$0bc"));
}
#[test]
fn test_display_proposal_subject_names_the_message() {
    let proposal = ProposalView {
        current: true,
        finding: None,
        edits: vec![],
        fingerprint: String::new(),
        id: "fixture-title-string".into(),
        summary: "s".into(),
    };
    assert_eq!(proposal.subject(0), "change fixture-title-string in message 1");
    assert_ne!(proposal.subject(3), proposal.subject(5), "the same proposal in two replies has two names");
}
