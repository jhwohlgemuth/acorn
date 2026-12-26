use super::*;
use crate::cli::{Arguments, Commands};
use acorn::io::gather::fetch::Destinations;
use acorn::io::gather::pipeline::Origin;
use alloc::sync::Arc;
use axum::{
    response::Html,
    routing::{get, post},
    Json, Router,
};
use clap::Parser;
use serde_json::{json, Value};
use std::sync::Mutex;

const MISSING: &str = "sections.mission=.absent";

type Requests = Arc<Mutex<Vec<Value>>>;

fn arguments(options: &[&str]) -> Result<ScrapeArgs, String> {
    let command = ["acorn", "gather"].into_iter().chain(options.iter().copied());
    match Arguments::try_parse_from(command).map_err(|why| why.to_string()).map(|cli| cli.command) {
        | Ok(Some(Commands::Gather(arguments))) => Ok(arguments.scrape),
        | Ok(_) => Err("expected the gather command".to_owned()),
        | Err(why) => Err(why),
    }
}
/// Compile like the command does, but allow the local test server.
fn scrape(options: &[&str]) -> Scrape {
    let arguments = arguments(options).unwrap();
    let policy = FetchPolicy {
        destinations: Destinations::AllowPrivate,
        ..FetchPolicy::default()
    };
    Scrape {
        assistant: arguments.assistant(false).unwrap(),
        pipeline: Pipeline::new(arguments.requests().unwrap(), policy).unwrap(),
    }
}
/// Serve two pages and an endpoint that proposes one mission.
async fn server() -> (String, Requests) {
    let requests = Requests::default();
    let received = Arc::clone(&requests);
    let answer = json!({"proposals": [{"path": "sections.mission", "values": ["Map soil carbon stocks"]}], "refusal": null}).to_string();
    let chat = move |Json(body): Json<Value>| async move {
        received.lock().unwrap().push(body);
        Json(json!({
            "id": "answer",
            "model": "fixture-model",
            "choices": [{"finish_reason": "stop", "message": {"content": answer, "refusal": null}}],
            "usage": {"prompt_tokens": 1, "completion_tokens": 1}
        }))
    };
    let router = Router::new()
        .route("/first", get(|| async { Html("<h1>First page</h1><p>doi:10.1234/first</p>") }))
        .route("/second", get(|| async { Html("<h1>Second page</h1>") }))
        .route("/v1/chat/completions", post(chat));
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let address = listener.local_addr().unwrap();
    tokio::spawn(async move { axum::serve(listener, router).await.unwrap() });
    (format!("http://{address}"), requests)
}

#[test]
fn test_arguments_are_rejected_before_any_request() {
    let page = "https://example.org/page";
    for (options, message) in [
        (vec!["--selector", "title=h1", page], "--scrape"),
        (vec!["--scrape", page], "--selector"),
        (vec!["--scrape", "--selector", "title=h1", "--raw", page], "cannot be used with"),
        (vec!["--scrape", "--selector", "title=h1", "--text", "note", page], "cannot be used with"),
        (vec!["--scrape", "--selector", "title=h1", "--require", "unknown", page], "--require"),
        (vec!["--scrape", "--selector", "title=h1", "--inference", "ollama", page], "--require"),
        (vec!["--scrape", "--selector", "title=h1", "--model", "fixture", page], "--inference"),
    ] {
        assert!(arguments(&options).unwrap_err().contains(message), "{options:?}");
    }
    for (options, message) in [
        (vec!["--selector", "title=h1["], "selector"),
        (vec!["--selector", "unknown=h1"], "field"),
        (vec!["--selector", "title=h1", "--selector", "title=h2"], "distinct"),
        (vec!["--selector", "title=h1", "--require", "subtitle"], "subtitle needs a --selector"),
        (
            vec!["--selector", "title=h1", "--attribute", "subtitle=content"],
            "subtitle needs a --selector",
        ),
        (
            vec!["--selector", "title=h1", "--attribute", "title=a", "--attribute", "title=b"],
            "one --attribute",
        ),
        (vec!["--selector", "title=h1", "--attribute", "title"], "FIELD=NAME"),
        (
            vec![
                "--selector",
                "title=h1",
                "--require",
                "title",
                "--inference",
                "ollama",
                "--model",
                "fixture",
                "--timeout",
                "11m",
            ],
            "10 minutes",
        ),
    ] {
        let options = ["--scrape", page].into_iter().chain(options).collect::<Vec<_>>();
        let failure = Scrape::from_args(&arguments(&options).unwrap(), false).unwrap_err().to_string();
        assert!(failure.to_lowercase().contains(&message.to_lowercase()), "{options:?}: {failure}");
    }
    assert!(Scrape::from_args(&arguments(&["--text", "note"]).unwrap(), false).unwrap().is_none());
}
#[tokio::test]
async fn test_inference_fills_required_fields_only_when_requested() {
    let (base, requests) = server().await;
    let sources = [format!("{base}/first")];
    let selectors = [
        "--scrape",
        "--selector",
        "title=h1",
        "--selector",
        MISSING,
        "--require",
        "sections.mission",
    ];
    let (values, extractions) = scrape(&selectors).load(&sources, false).await.unwrap();
    let failure = values.iter().find_map(|value| value.as_ref().err()).unwrap().to_string();
    assert!(failure.contains("required field sections.mission was not found"), "{failure}");
    assert!(extractions.first().unwrap().inference().is_none());
    assert!(requests.lock().unwrap().is_empty());
    let provider = [
        "--inference",
        "ollama",
        "--model",
        "fixture-model",
        "--endpoint-mode",
        "chat-completions",
        "--base-url",
        base.as_str(),
    ];
    let options = selectors.into_iter().chain(provider).collect::<Vec<_>>();
    let (values, extractions) = scrape(&options).load(&sources, false).await.unwrap();
    assert!(values.iter().all(Result::is_ok), "{values:?}");
    let mission = &extractions.first().unwrap().fields().last().unwrap();
    let value = mission.values().first().unwrap();
    assert_eq!(value.text(), "Map soil carbon stocks");
    assert!(matches!(value.origin(), Origin::Inference(attribution) if attribution.provider.provider == "ollama"));
    let bodies = requests.lock().unwrap();
    assert_eq!(bodies.len(), 1);
    let sent = bodies.first().unwrap();
    assert_eq!((sent.get("temperature"), sent.get("max_tokens")), (Some(&json!(0.0)), Some(&json!(8192))));
}
#[tokio::test]
async fn test_pages_keep_input_order_and_supply_documents_for_discovery() {
    let (base, _) = server().await;
    let scrape = scrape(&["--scrape", "--selector", "title=h1"]);
    let (values, extractions) = scrape.load(&[format!("{base}/second"), format!("{base}/first")], false).await.unwrap();
    let titles = extractions.iter().map(Extraction::data).collect::<Vec<_>>();
    assert_eq!(titles, [json!({"title": "Second page"}), json!({"title": "First page"})]);
    let documents = values.into_iter().map(Result::unwrap).collect::<Vec<_>>();
    let last = documents.last().unwrap();
    assert_eq!(last.source, format!("{base}/first"));
    assert!(last.content.contains("10.1234/first"));
}
