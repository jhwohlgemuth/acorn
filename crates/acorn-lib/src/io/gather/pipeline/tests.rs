use super::*;
use crate::io::database::CandidateAction;
use crate::io::gather::fetch::Destinations;
use crate::io::gather::inference::InferenceCapability;
use crate::io::standard_project_folder;
use crate::test::server::TestServer;
use alloc::sync::Arc;
use async_trait::async_trait;
use axum::http::{header, StatusCode};
use axum::response::IntoResponse;
use axum::routing::get;
use axum::Router;
use core::future::pending;
use core::sync::atomic::{AtomicUsize, Ordering};
use core::time::Duration;
use serde_json::json;
use std::env::temp_dir;
use std::fs::remove_file;

const PAGE: &str = "<!doctype html><title>Site</title><script>var hidden = 1;</script><h1>Soil carbon mapping</h1>\
    <ul><li>Collect cores</li><li>Publish maps</li></ul><p class=long>This heading is far longer than the schema allows for a title</p>";

#[derive(Clone)]
enum Answer {
    Fail,
    Propose(Value),
}
struct Fake {
    answer: Answer,
    calls: Arc<AtomicUsize>,
}
#[async_trait]
impl InferenceTransport for Fake {
    async fn send(&self, request: String) -> Result<String, Report> {
        self.calls.fetch_add(1, Ordering::SeqCst);
        let request = InferenceRequest::parse(&request).unwrap();
        match &self.answer {
            | Answer::Fail => Err(eyre!("secret upstream detail")),
            | Answer::Propose(proposals) => Ok(json!({
                "proposals": proposals,
                "provider": request.provider,
                "requestFingerprint": request.fingerprint(),
                "version": INFERENCE_CONTRACT_VERSION,
            })
            .to_string()),
        }
    }
}
fn assistant(answer: Answer) -> (Assistant<Fake>, Arc<AtomicUsize>) {
    let calls = Arc::new(AtomicUsize::new(0));
    let identity = ProviderIdentity {
        model: "fixture-model".to_owned(),
        provider: "fixture".to_owned(),
        revision: None,
    };
    let capability = InferenceCapability {
        fields: Field::ALL.into_iter().collect(),
        max_content_bytes: 4096,
    };
    let transport = Fake {
        answer,
        calls: Arc::clone(&calls),
    };
    let parameters = InferenceParameters {
        max_output_tokens: 512,
        seed: None,
        temperature_milli: 0,
    };
    let limits = InferenceLimits {
        max_response_bytes: 4096,
        timeout_millis: 1000,
    };
    (
        Assistant::new(ProviderAdapter::new(identity, capability, transport), parameters, limits),
        calls,
    )
}
fn pipeline(mappings: &[&str], required: &[Field]) -> Pipeline {
    let requests = SelectorRequest::parse_all(mappings).unwrap().into_iter().map(|request| {
        if required.contains(&request.field()) {
            request.with_requirement(Requirement::Required)
        } else {
            request
        }
    });
    let policy = FetchPolicy {
        destinations: Destinations::AllowPrivate,
        max_retries: 0,
        timeout: Duration::from_secs(2),
        ..FetchPolicy::default()
    };
    Pipeline::new(requests.collect(), policy).unwrap()
}
async fn run(pipeline: &Pipeline, path: &str) -> Page {
    let server = server().await;
    let pages = pipeline.run(&[format!("{}{path}", server.base_url)], false).await.unwrap();
    pages.into_iter().next().unwrap()
}
async fn server() -> TestServer {
    let html = |body: &'static str| ([(header::CONTENT_TYPE, "text/html"), (header::ETAG, "\"v1\"")], body).into_response();
    let router = Router::new()
        .route("/page", get(move || async move { html(PAGE) }))
        .route("/other", get(move || async move { html("<h1>Second page</h1>") }))
        .route("/missing", get(|| async { StatusCode::NOT_FOUND }));
    TestServer::start(router).await.unwrap()
}

#[tokio::test]
async fn test_accepted_proposal_fills_only_the_missing_field_and_keeps_its_source() {
    let pipeline = pipeline(&["title=h1", "sections.mission=.absent"], &[Field::Title, Field::Mission]);
    let page = run(&pipeline, "/page").await;
    let (assistant, calls) = assistant(Answer::Propose(json!([
        {"path": "sections.mission", "values": ["  Map soil\n carbon stocks "]}
    ])));
    let page = assistant.resolve(page, pending()).await;
    let extraction = page.extraction().as_ref().unwrap();
    assert_eq!(calls.load(Ordering::SeqCst), 1);
    assert_eq!(
        extraction.data(),
        json!({"sections": {"mission": "Map soil carbon stocks"}, "title": "Soil carbon mapping"})
    );
    assert!(extraction.unresolved().is_empty());
    let (title, mission) = (extraction.fields().first().unwrap(), extraction.fields().last().unwrap());
    assert_eq!(title.values().first().unwrap().origin(), &Origin::Selector { match_index: 0 });
    let attribution = match mission.values().first().unwrap().origin() {
        | Origin::Inference(attribution) => Some(attribution),
        | Origin::Selector { .. } => None,
    };
    let attribution = attribution.expect("mission came from inference");
    assert_eq!(attribution.provider.model, "fixture-model");
    assert_eq!(attribution.prompt, PromptRevision::current());
    assert_eq!((attribution.parameters.max_output_tokens, attribution.limits.timeout_millis), (512, 1000));
    assert_eq!((attribution.request_fingerprint.len(), attribution.response_fingerprint.len()), (64, 64));
    assert!(!attribution.cached);
}
#[tokio::test]
async fn test_cache_key_covers_every_input_except_retrieval_time() {
    let pipeline = pipeline(&["title=.absent"], &[Field::Title]);
    let page = run(&pipeline, "/page").await;
    let extraction = page.extraction().as_ref().unwrap();
    let (assistant, _) = assistant(Answer::Fail);
    let request = assistant.request(extraction, &extraction.unresolved(), page.document().body());
    let later = InferenceRequest {
        source: SourceProvenance {
            retrieved_at: "2030-01-01T00:00:00Z".parse().unwrap(),
            ..request.source.clone()
        },
        ..request.clone()
    };
    assert_eq!(request.cache_key(), later.cache_key());
    assert_ne!(request.fingerprint(), later.fingerprint());
    let altered = |change: fn(&mut InferenceRequest)| {
        let mut copy = request.clone();
        change(&mut copy);
        copy.cache_key()
    };
    let keys = [
        altered(|request| request.content.push('x')),
        altered(|request| request.fields.clear()),
        altered(|request| request.limits.timeout_millis = 9),
        altered(|request| request.parameters.temperature_milli = 9),
        altered(|request| request.prompt.revision.push('x')),
        altered(|request| request.provider.model.push('x')),
        altered(|request| request.source.content_sha256 = "b".repeat(64)),
        altered(|request| request.source.final_uri.push('x')),
    ];
    assert!(keys.iter().all(|key| *key != request.cache_key()));
}
#[tokio::test]
async fn test_cached_answer_is_replayed_for_an_unchanged_page_only() {
    let pipeline = pipeline(&["sections.mission=.absent"], &[Field::Mission]);
    let server = server().await;
    let (assistant, calls) = assistant(Answer::Propose(json!([
        {"path": "sections.mission", "values": ["Map soil carbon stocks"]}
    ])));
    let mut cached = Vec::new();
    for path in ["/page", "/page", "/other"] {
        let pages = pipeline.run(&[format!("{}{path}", server.base_url)], false).await.unwrap();
        let page = assistant.resolve(pages.into_iter().next().unwrap(), pending()).await;
        let extraction = page.extraction().as_ref().unwrap().clone();
        let value = extraction.fields().first().unwrap().values().first().unwrap().clone();
        cached.push(matches!(value.origin(), Origin::Inference(attribution) if attribution.cached));
    }
    assert_eq!(cached, [false, true, false]);
    assert_eq!(calls.load(Ordering::SeqCst), 2);
}
#[tokio::test]
async fn test_complete_or_failed_pages_never_call_the_provider() {
    let complete = pipeline(&["title=h1", "subtitle=.absent"], &[Field::Title]);
    let invalid = pipeline(&["title=.long", "sections.mission=.absent"], &[Field::Title, Field::Mission]);
    let ambiguous = pipeline(&["title=li", "sections.mission=.absent"], &[Field::Mission]);
    let (assistant, calls) = assistant(Answer::Propose(json!([])));
    for (pipeline, succeeds) in [(complete, true), (invalid, false), (ambiguous, false)] {
        let page = assistant.resolve(run(&pipeline, "/page").await, pending()).await;
        assert_eq!(page.extraction().is_ok(), succeeds);
    }
    assert_eq!(calls.load(Ordering::SeqCst), 0);
}
#[tokio::test]
async fn test_persistence_stores_complete_extracted_pages_only() {
    let path = standard_project_folder("gather-pipeline-test", Some(temp_dir())).with_extension("db");
    let database = Database::<Table>::from_path(Some(path.clone()));
    let selectors = pipeline(&["title=h1", "sections.approach=li"], &[Field::Title]);
    let server = server().await;
    let sources = [format!("{}/page", server.base_url), format!("{}/page#again", server.base_url)];
    let pages = selectors.run(&sources, false).await.unwrap();
    let found = pages.first().unwrap().extraction().as_ref().unwrap();
    let repeated = pages.last().unwrap().extraction().as_ref().unwrap();
    assert_ne!(found.source().retrieved_at, repeated.source().retrieved_at);
    let stored = found.persist(&database).unwrap().unwrap();
    let replayed = Extraction {
        source: PageSource {
            entity_tag: None,
            retrieved_at: repeated.source().retrieved_at,
            ..found.source().clone()
        },
        ..found.clone()
    };
    let replayed = replayed.persist(&database).unwrap().unwrap();
    assert_eq!((stored.action, replayed.action), (CandidateAction::Created, CandidateAction::Unchanged));
    assert_eq!(stored.iid, replayed.iid);
    assert_eq!(repeated.persist(&database).unwrap().unwrap().iid, stored.iid);
    let row = database.research_activity_by_iid(stored.iid.as_deref().unwrap()).unwrap().unwrap();
    assert!(row.identity_keys_json.unwrap().contains(&format!("page:{}", found.source().final_uri)));
    assert_eq!(serde_json::from_str::<Value>(&row.rad_json.unwrap()).unwrap(), found.data());
    let missing = pipeline(&["title=h1", "sections.mission=.absent"], &[Field::Mission]);
    let (assistant, _) = assistant(Answer::Propose(json!([
        {"path": "sections.mission", "values": ["Map soil carbon stocks"]}
    ])));
    let page = run(&missing, "/page").await;
    assert!(page.extraction().as_ref().unwrap().persist(&database).unwrap().is_none());
    let page = assistant.resolve(page, pending()).await;
    assert!(page.extraction().as_ref().unwrap().unresolved().is_empty());
    assert!(page.extraction().as_ref().unwrap().persist(&database).unwrap().is_none());
    let _ = remove_file(path);
}
#[tokio::test]
async fn test_rejected_and_unavailable_answers_leave_extracted_values_unchanged() {
    let pipeline = pipeline(&["title=h1", "sections.mission=.absent"], &[Field::Mission]);
    let answers = [
        (Answer::Fail, Some("Gather inference provider failed"), 0),
        (Answer::Propose(json!([{"path": "sections.mission", "values": ["short"]}])), None, 1),
        (
            Answer::Propose(json!([{"path": "sections.mission", "values": ["Map soil\u{1b}[2J carbon"]}])),
            None,
            1,
        ),
        (Answer::Propose(json!([{"path": "sections.mission", "values": [" \n"]}])), None, 1),
        (
            Answer::Propose(json!([{"path": "title", "values": ["Replacement title"]}])),
            Some("Gather inference response was rejected"),
            0,
        ),
    ];
    for (answer, error, rejected) in answers {
        let page = run(&pipeline, "/page").await;
        let before = page.extraction().as_ref().unwrap().clone();
        let page = assistant(answer).0.resolve(page, pending()).await;
        let after = page.extraction().as_ref().unwrap();
        let outcome = after.inference().unwrap();
        assert_eq!((after.fields(), after.data()), (before.fields(), before.data()));
        assert_eq!(after.unresolved(), [Field::Mission]);
        assert_eq!((outcome.error.as_deref(), outcome.rejected.len()), (error, rejected));
        let report = serde_json::to_string(after).unwrap();
        assert!(["secret", "short", "2J", "Replacement"].iter().all(|text| !report.contains(text)));
    }
}
#[tokio::test]
async fn test_run_is_ordered_and_transport_failures_reject_the_run() {
    let pipeline = pipeline(&["title=h1"], &[]);
    let server = server().await;
    let url = |path: &str| format!("{}{path}", server.base_url);
    let pages = pipeline.run(&[url("/other"), url("/page")], false).await.unwrap();
    let titles = pages.iter().map(|page| page.extraction().as_ref().unwrap().data()).collect::<Vec<_>>();
    assert_eq!(titles, [json!({"title": "Second page"}), json!({"title": "Soil carbon mapping"})]);
    assert!(pipeline.run(&[url("/page"), url("/missing")], false).await.is_err());
    assert!(pipeline.run(&[url("/page")], true).await.unwrap_err().to_string().contains("offline"));
    let public = Pipeline::new(SelectorRequest::parse_all(&["title=h1"]).unwrap(), FetchPolicy::default()).unwrap();
    assert!(public.run(&[url("/page")], false).await.unwrap_err().to_string().contains("non-public"));
}
#[tokio::test]
async fn test_serialized_extraction_reports_source_values_and_unresolved_fields() {
    let page = run(&pipeline(&["title=h1", "sections.mission=.absent"], &[Field::Mission]), "/page").await;
    let extraction = page.extraction().as_ref().unwrap();
    let record = serde_json::to_value(extraction).unwrap();
    assert_eq!(record.pointer("/data"), Some(&json!({"title": "Soil carbon mapping"})));
    assert_eq!(record.pointer("/fields/0/path"), Some(&json!("title")));
    assert_eq!(record.pointer("/fields/0/values/0/origin/method"), Some(&json!("selector")));
    assert_eq!(record.pointer("/source/entity_tag"), Some(&json!("\"v1\"")));
    assert_eq!(record.pointer("/unresolved"), Some(&json!(["sections.mission"])));
    assert!(record.get("inference").is_none());
    assert_eq!(
        extraction.rows().iter().map(|row| row.get(2).unwrap().as_str()).collect::<Vec<_>>(),
        ["extracted", "unresolved"]
    );
    assert!(!readable_text(PAGE).contains("hidden"));
}
