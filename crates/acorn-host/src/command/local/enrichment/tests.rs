use super::*;
use alloc::sync::Arc;
use axum::{http::HeaderMap, routing::post, Json, Router};
use std::sync::Mutex;

const EVIDENCE: &str = "The team maps river levels to warn towns about floods.";
const MISSION: &str = "maps river levels to warn towns about floods";
const SOURCE: &str = include_str!("../../../../../../tests/fixtures/report/baseline/watershed-sensing/index.json");

/// A request for a loopback model that needs no lookup, for an activity without a mission.
fn assisted(origin: &str) -> Request {
    let mut activity = ResearchActivity::decode(SOURCE, &MimeType::Json).unwrap();
    activity.meta.pid.clear();
    activity.meta.related = None;
    activity.sections.iter_mut().for_each(|sections| sections.mission.clear());
    Request {
        assistant: Some(Assistant {
            endpoint: Endpoint {
                origin: origin.into(),
                model: "fixture-model".into(),
                mode: EndpointMode::ChatCompletions,
                offline: true,
            },
            evidence: EVIDENCE.into(),
            profile: None,
        }),
        consent: true,
        content: activity.encode(&MimeType::Json).unwrap(),
        format: MimeType::Json,
        openalex_profile: None,
        orcid_profile: None,
        providers: vec![Provider::CiteAs],
    }
}

#[test]
fn test_assistant_needs_evidence_and_a_credential_outside_loopback() {
    let mut request = assisted("http://127.0.0.1:11434");
    assert!(request.validate().is_ok());
    assert!(request.profiles().is_empty());
    let arrange = |change: &dyn Fn(&mut Assistant)| {
        let mut request = assisted("http://127.0.0.1:11434");
        request.assistant.iter_mut().for_each(change);
        request.validate()
    };
    assert!(arrange(&|assistant| assistant.evidence = "  ".into()).is_err());
    assert!(arrange(&|assistant| assistant.evidence = "é".repeat(MAX_CONTENT_BYTES / 2 + 1)).is_err());
    assert!(arrange(&|assistant| assistant.endpoint.model.clear()).is_err());
    assert!(arrange(&|assistant| assistant.endpoint.origin = "http://models.example".into()).is_err());
    let remote = |assistant: &mut Assistant| {
        assistant.endpoint.offline = false;
        assistant.endpoint.origin = "https://models.example".into();
    };
    assert!(arrange(&remote).unwrap_err().contains("saved credential"));
    request.assistant.iter_mut().for_each(|assistant| {
        remote(assistant);
        assistant.profile = Some("research".into());
    });
    assert!(request.validate().is_ok());
    assert_eq!(request.profiles(), vec![("https://models.example", "OPENAI_API_KEY", "research")]);
    assert!(request.check_credentials(&[]).is_err());
    assert!(request.check_credentials(&[("OPENAI_API_KEY", "synthetic-token")]).is_ok());
}
#[test]
fn test_enrichment_refuses_unapproved_or_authenticated_lookups_before_execution() {
    let mut request = Request {
        assistant: None,
        consent: false,
        content: SOURCE.into(),
        format: MimeType::Json,
        providers: vec![Provider::Ror],
        openalex_profile: None,
        orcid_profile: None,
    };
    assert!(request.validate().is_err());
    request.consent = true;
    assert!(request.validate().is_ok());
    request.providers = vec![Provider::OpenAlex];
    assert!(request.validate().is_err());
    request.openalex_profile = Some("research".into());
    assert!(request.validate().is_ok());
    assert_eq!(request.profiles(), vec![("https://api.openalex.org", "OPENALEX_API_KEY", "research")]);
    assert!(run_with_credentials(
        Path::new("missing"),
        "",
        &request,
        &[("ORCID_API_TOKEN", "wrong-provider")],
        CancellationToken::new()
    )
    .unwrap_err()
    .contains("exact selected protected credentials"));
    request.providers.clear();
    assert!(request.validate().is_err());
}
#[test]
fn test_failed_run_needs_a_failed_lookup_to_explain_it() {
    let directory = TempDir::create("acorn-enrichment-test").unwrap();
    let request = assisted("http://127.0.0.1:11434");
    let staged = request.stage(directory.path()).unwrap();
    assert!(staged.read(true).is_err());
    let write = |failures: Value| {
        let review = json!([{"report": {"steps": [{"capability": "ror", "failures": failures}]}, "source": "input.json"}]);
        fs::write(&staged.report, review.to_string()).unwrap();
    };
    write(json!([]));
    assert!(staged.read(true).is_ok());
    assert!(staged.read(false).is_err());
    write(json!(["service is down"]));
    let (content, review) = staged.read(false).unwrap();
    assert_eq!(content, request.content);
    assert_eq!(review.pointer("/report/steps/0/failures/0"), Some(&json!("service is down")));
}
#[test]
fn test_preview_hides_private_paths_and_credentials() {
    let directory = TempDir::create("acorn-enrichment-test").unwrap();
    let request = assisted("http://127.0.0.1:11434");
    let folder = directory.path().display().to_string();
    let preview = |content: &str| Preview {
        content: content.into(),
        diagnostics: format!("read {folder} with synthetic-token"),
        review: json!({"report": {"steps": [{"failures": [format!("{folder} refused synthetic-token")]}]}, "source": folder}),
    };
    let credentials = [("OPENAI_API_KEY", "synthetic-token")];
    let reply = preview(&request.content).into_reply(&request, directory.path(), &credentials).unwrap();
    assert_eq!(reply.get("changed"), Some(&json!(false)));
    assert_eq!(reply.get("diagnostics"), Some(&json!("read <snapshot> with [REDACTED]")));
    assert!(reply.pointer("/review/source").is_none());
    assert_eq!(
        reply.pointer("/review/report/steps/0/failures/0"),
        Some(&json!("[REDACTED] refused [REDACTED]"))
    );
    let leaking = request.content.replacen("\"title\": \"", "\"title\": \"synthetic-token ", 1);
    assert_ne!(leaking, request.content);
    let withheld = preview(&leaking).into_reply(&request, directory.path(), &credentials);
    assert!(withheld.unwrap_err().contains("withheld"));
    assert!(preview("{").into_reply(&request, directory.path(), &[]).is_err());
}
#[test]
#[ignore = "requires ACORN_DESKTOP_TEST_COMPANION; CiteAs fixture has no identifiers and makes no provider request"]
fn test_real_empty_lookup_preserves_original_and_returns_reviewable_copy() {
    let companion = std::path::PathBuf::from(std::env::var_os("ACORN_DESKTOP_TEST_COMPANION").unwrap());
    let digest = crate::fs::file_checksum(&companion, None).unwrap().checksum_value;
    let mut activity = ResearchActivity::decode(SOURCE, &MimeType::Json).unwrap();
    activity.meta.pid.clear();
    activity.meta.related = None;
    let content = activity.encode(&MimeType::Json).unwrap();
    let request = Request {
        assistant: None,
        consent: true,
        content: content.clone(),
        format: MimeType::Json,
        providers: vec![Provider::CiteAs],
        openalex_profile: None,
        orcid_profile: None,
    };
    let result = run_with_credentials(&companion, &digest, &request, &[], CancellationToken::new()).unwrap();
    assert_eq!(request.content, content);
    let prepared = ResearchActivity::decode(result.get("content").unwrap().as_str().unwrap(), &MimeType::Json).unwrap();
    assert_eq!(prepared.title, activity.title);
    assert!(prepared.meta.pid.is_empty());
    assert!(!result.to_string().contains("acorn-enrichment"));
}
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
#[ignore = "requires ACORN_DESKTOP_TEST_COMPANION; contacts only a loopback fixture"]
async fn test_real_model_proposals_stay_outside_the_copy() {
    let requests = Arc::new(Mutex::new(Vec::<(HeaderMap, Value)>::new()));
    let received = Arc::clone(&requests);
    let proposal = json!({"path": "sections.mission", "values": [MISSION], "evidence": EVIDENCE});
    let answer = json!({"proposals": [proposal], "refusal": null}).to_string();
    let chat = move |headers: HeaderMap, Json(body): Json<Value>| async move {
        received.lock().unwrap().push((headers, body));
        Json(
            json!({"id": "fixture", "model": "fixture-model", "choices": [{"finish_reason": "stop", "message": {"content": answer, "refusal": null}}]}),
        )
    };
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let origin = format!("http://{}", listener.local_addr().unwrap());
    let router = Router::new().route("/v1/chat/completions", post(chat));
    let server = tokio::spawn(async move { axum::serve(listener, router).await });
    let companion = PathBuf::from(std::env::var_os("ACORN_DESKTOP_TEST_COMPANION").unwrap());
    let digest = crate::fs::file_checksum(&companion, None).unwrap().checksum_value;
    let run = |request: &Request| run_with_credentials(&companion, &digest, request, &[], CancellationToken::new()).unwrap();
    let answered = run(&assisted(&origin));
    server.abort();
    let unavailable = run(&assisted("http://127.0.0.1:9"));
    let shown = |reply: &Value, path: &str| reply.pointer(path).cloned();
    assert_eq!(shown(&answered, "/review/assistance/answered/proposals/0/values/0"), Some(json!(MISSION)));
    assert!(shown(&unavailable, "/review/assistance/unavailable").is_some());
    assert_eq!(shown(&answered, "/content"), shown(&unavailable, "/content"));
    assert!(!shown(&answered, "/content").unwrap().to_string().contains(MISSION));
    let sent = requests.lock().unwrap();
    assert_eq!(sent.len(), 1);
    let text = sent.first().unwrap().1.to_string();
    assert!(text.contains(EVIDENCE) && !text.contains("acorn-enrichment"));
}
