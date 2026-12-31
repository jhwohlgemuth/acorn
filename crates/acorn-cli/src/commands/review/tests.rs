//! Local model server and document for enrichment tests.
use alloc::sync::Arc;
use axum::{routing::post, Json, Router};
use serde_json::{json, Value};
use std::sync::Mutex;

pub(crate) const EVIDENCE: &str = "The team maps river levels to warn towns about floods.";
pub(crate) const MISSION: &str = "maps river levels to warn towns about floods";
/// Serve a model that always gives this answer, and record what it receives.
pub(crate) async fn model(answer: Value) -> (String, Arc<Mutex<Vec<Value>>>) {
    let requests = Arc::new(Mutex::new(Vec::new()));
    let received = Arc::clone(&requests);
    let content = answer.to_string();
    let chat = move |Json(body): Json<Value>| async move {
        received.lock().unwrap().push(body);
        Json(json!({
            "id": "answer",
            "model": "fixture-model",
            "choices": [{"finish_reason": "stop", "message": {"content": content, "refusal": null}}],
            "usage": {"prompt_tokens": 1, "completion_tokens": 1}
        }))
    };
    let router = Router::new().route("/v1/chat/completions", post(chat));
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let address = listener.local_addr().unwrap();
    tokio::spawn(async move { axum::serve(listener, router).await.unwrap() });
    (format!("http://{address}"), requests)
}
