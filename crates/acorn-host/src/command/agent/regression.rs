//! Real companion exercised against isolated endpoint fixtures and an opt-in local Needle model.
use super::*;
use crate::fs::file_checksum;
use alloc::sync::Arc;
use axum::{
    extract::State,
    http::{HeaderMap, StatusCode, Uri},
    Json, Router,
};
use core::sync::atomic::{AtomicUsize, Ordering};
use serde_json::json;
use std::{path::PathBuf, sync::Mutex, time::Instant};

#[derive(Clone, Default)]
struct Fixture {
    mode: Arc<AtomicUsize>,
    requests: Arc<Mutex<Vec<(String, String, Value)>>>,
    cancellation: Arc<Mutex<Option<CancellationToken>>>,
}
async fn respond(State(fixture): State<Fixture>, uri: Uri, headers: HeaderMap, Json(body): Json<Value>) -> (StatusCode, Json<Value>) {
    fixture.requests.lock().unwrap().push((
        uri.path().into(),
        headers.get("authorization").and_then(|value| value.to_str().ok()).unwrap_or("").into(),
        body,
    ));
    let response = match fixture.mode.load(Ordering::SeqCst) {
        | 1 => {
            json!({"id":"fixture-response","model":"fixture-model","status":"completed","output":[{"type":"message","content":[{"type":"output_text","text":"endpoint reply"}]}]})
        }
        | 2 => {
            json!({"id":"fixture-refusal","model":"fixture-model","choices":[{"finish_reason":"content_filter","message":{"content":null,"refusal":"request refused"}}]})
        }
        | 3 => json!({"malformed":true}),
        | 4 => {
            fixture.cancellation.lock().unwrap().as_ref().unwrap().cancel();
            json!({"cancelled":true})
        }
        | _ => {
            json!({"id":"fixture-chat","model":"fixture-model","choices":[{"finish_reason":"stop","message":{"content":"endpoint reply","refusal":null}}]})
        }
    };
    (StatusCode::OK, Json(response))
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
#[ignore = "requires ACORN_DESKTOP_TEST_COMPANION; contacts only a loopback fixture"]
async fn test_real_endpoint_chat_responses_refusal_and_cancel() {
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let origin = format!("http://{}", listener.local_addr().unwrap());
    let fixture = Fixture::default();
    let router = Router::new().fallback(respond).with_state(fixture.clone());
    let server = tokio::spawn(async move { axum::serve(listener, router).await });
    let _guard = super::super::tests::FIXTURE_LOCK.lock().unwrap();
    let companion = PathBuf::from(std::env::var_os("ACORN_DESKTOP_TEST_COMPANION").unwrap());
    let digest = file_checksum(&companion, None).unwrap().checksum_value;
    let context = json!({"message":"Explain this synthetic fixture","findings":"","turns":[],"target":null,"omitted":false});
    for index in 0..5 {
        fixture.mode.store(index, Ordering::SeqCst);
        let cancellation = CancellationToken::new();
        *fixture.cancellation.lock().unwrap() = Some(cancellation.clone());
        let endpoint = Endpoint {
            origin: origin.clone(),
            model: "fixture-model".into(),
            mode: if index == 1 {
                EndpointMode::Responses
            } else {
                EndpointMode::ChatCompletions
            },
            offline: true,
        };
        let started = Instant::now();
        let response = ask_endpoint(&companion, &digest, &endpoint, Some("synthetic-endpoint-token"), &context, cancellation);
        match index {
            | 0 | 1 => {
                let reply = response.unwrap();
                assert_eq!(reply.get("text").unwrap(), "endpoint reply");
                assert_eq!(reply.get("provenance").unwrap().get("backend").unwrap(), "openai");
            }
            | 2 => assert_eq!(response.unwrap().get("finish_reason").unwrap(), "refusal"),
            | _ => assert!(response.is_err()),
        }
        assert!(started.elapsed() < core::time::Duration::from_secs(15));
    }
    server.abort();
    let requests = fixture.requests.lock().unwrap();
    assert_eq!(requests.len(), 5);
    for (path, auth, body) in requests.iter() {
        assert!(matches!(path.as_str(), "/v1/chat/completions" | "/v1/responses"), "{path}");
        assert_eq!(auth, "Bearer synthetic-endpoint-token");
        assert_eq!(body.get("model").unwrap(), "fixture-model");
        assert!(!body.to_string().contains("synthetic-endpoint-token"));
    }
}
#[test]
#[ignore = "requires ACORN_DESKTOP_TEST_COMPANION and ACORN_DESKTOP_TEST_NEEDLE_MODEL; runs only a local model"]
fn test_real_needle_preview_never_executes_handlers() {
    let _guard = super::super::tests::FIXTURE_LOCK.lock().unwrap();
    let companion = PathBuf::from(std::env::var_os("ACORN_DESKTOP_TEST_COMPANION").expect("explicit test companion"));
    let model = PathBuf::from(std::env::var_os("ACORN_DESKTOP_TEST_NEEDLE_MODEL").expect("explicit local ModelKit"));
    let digest = file_checksum(&companion, None).unwrap().checksum_value;
    for prompt in ["Return the ACORN version", "Do not delete or change any local files"] {
        let result = preview_route(&companion, &digest, &model, prompt, CancellationToken::new()).expect("local Needle preview");
        assert_eq!(result.get("finish_reason").unwrap(), "preview");
        assert_eq!(
            result.get("provenance").unwrap(),
            &json!({"backend":"needle","preview":true,"offline":true})
        );
        let route: Value = serde_json::from_str(result.get("text").unwrap().as_str().unwrap()).unwrap();
        assert_eq!(route.pointer("/response/success").unwrap(), true, "{route}");
        assert!(route.pointer("/response/error").unwrap().is_null(), "{route}");
        assert!(
            [
                "invalid-input",
                "needs-input",
                "permission-required",
                "proposed",
                "unavailable",
                "withheld"
            ]
            .contains(&route.get("outcome").unwrap().as_str().unwrap()),
            "{route}"
        );
        if let Some(execution) = route.get("execution") {
            assert!(execution.get("content").unwrap().is_null(), "{route}");
            assert_eq!(execution.get("effects_may_have_occurred").unwrap(), false, "{route}");
        }
    }
}
