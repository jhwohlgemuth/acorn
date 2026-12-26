use super::*;
use alloc::sync::Arc;
use axum::{extract::State, http::HeaderMap, response::Redirect, routing::post, Json, Router};
use serde_json::json;
use std::{sync::Mutex, time::Instant};
use tokio::net::TcpListener;

const BEARER: &str = "0123456789abcdef0123456789abcdef";
type Seen = Arc<Mutex<Vec<(HeaderMap, Value)>>>;
/// Address `body` to `origin` on `path`, with a valid bearer.
fn request(origin: &str, path: &str, body: &Value) -> ServiceRequest {
    serde_json::from_value(json!({"bearer": BEARER, "body": body, "offline": false, "origin": origin, "path": path})).unwrap()
}
/// Serve `router` on a free loopback port and return its origin.
async fn serve(router: Router) -> String {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let origin = format!("http://{}", listener.local_addr().unwrap());
    tokio::spawn(async move { axum::serve(listener, router).await });
    origin
}

#[tokio::test]
async fn test_cancelling_stops_a_waiting_request() {
    let waits = post(|| async { tokio::time::sleep(Duration::from_secs(60)).await });
    let origin = serve(Router::new().route("/v1/chat", waits)).await;
    let cancellation = CancellationToken::new();
    let started = Instant::now();
    let cancel = cancellation.clone();
    tokio::spawn(async move {
        tokio::time::sleep(Duration::from_millis(200)).await;
        cancel.cancel();
    });
    let result = request(&origin, "/v1/chat", &json!({})).send(cancellation).await;
    assert_eq!(result, Err(ServiceError::Cancelled));
    assert!(started.elapsed() < Duration::from_secs(10));
}
#[test]
fn test_offline_reaches_only_this_computer() {
    let refused = |origin: &str| {
        let mut request = request(origin, "/v1/sessions", &json!({}));
        request.offline = true;
        request.prepare().err()
    };
    assert_eq!(refused("https://assistant.example.org"), Some(ServiceError::Offline));
    assert_eq!(refused("http://127.0.0.1:8787"), None);
}
#[tokio::test]
async fn test_only_contract_requests_are_sent() {
    let refused = |bearer: &str, body: Value, origin: &str| {
        let request =
            serde_json::from_value::<ServiceRequest>(json!({"bearer": bearer, "body": body, "offline": false, "origin": origin, "path": "/v1/chat"}));
        request.unwrap().prepare().err()
    };
    assert_eq!(refused(BEARER, json!({}), "https://assistant.example.org"), None);
    let large = json!("a".repeat(LIMIT));
    for (bearer, body, origin) in [
        (BEARER, json!({}), "http://assistant.example.org"),
        (BEARER, json!({}), "https://user:secret@assistant.example.org"),
        (BEARER, json!({}), "https://assistant.example.org/v1/other?x="),
        (BEARER, json!({}), "file:///etc/passwd"),
        (BEARER, large, "https://assistant.example.org"),
        ("short", json!({}), "https://assistant.example.org"),
        (
            "0123456789abcdef0123456789abcdef\r\nx-injected: 1",
            json!({}),
            "https://assistant.example.org",
        ),
    ] {
        assert_eq!(refused(bearer, body, origin), Some(ServiceError::Invalid), "{origin}");
    }
    let other = json!({"bearer": BEARER, "body": {}, "offline": false, "origin": "https://assistant.example.org", "path": "/v1/models"});
    assert!(serde_json::from_value::<ServiceRequest>(other).is_err(), "no other path");
}
#[tokio::test]
async fn test_redirects_oversized_replies_and_outages_are_unavailable() {
    let router = Router::new()
        .route("/v1/chat", post(|| async { "a".repeat(LIMIT + 1) }))
        .route("/v1/sessions", post(|| async { Redirect::temporary("/v1/chat") }));
    let origin = serve(router).await;
    let closed = TcpListener::bind("127.0.0.1:0").await.unwrap().local_addr().unwrap();
    for (origin, path) in [
        (origin.as_str(), "/v1/chat"),
        (origin.as_str(), "/v1/sessions"),
        (format!("http://{closed}").as_str(), "/v1/chat"),
    ] {
        let result = request(origin, path, &json!({})).send(CancellationToken::new()).await;
        assert_eq!(result, Err(ServiceError::Unavailable), "{path}");
    }
}
#[tokio::test]
async fn test_replies_and_refusals_reach_the_page() {
    let seen = Seen::default();
    let chat = post(|State(seen): State<Seen>, headers: HeaderMap, Json(body): Json<Value>| async move {
        seen.lock().unwrap().push((headers, body));
        Json(json!({"answer": 1}))
    });
    let refusal = post(|| async { (axum::http::StatusCode::UNAUTHORIZED, "not json") });
    let router = Router::new()
        .route("/v1/chat", chat)
        .route("/v1/sessions", refusal)
        .with_state(Arc::clone(&seen));
    let origin = serve(router).await;
    let reply = request(&origin, "/v1/chat", &json!({"message": "hello"}))
        .send(CancellationToken::new())
        .await;
    let expected = ServiceReply {
        body: json!({"answer": 1}),
        status: 200,
    };
    assert_eq!(reply, Ok(expected));
    let (headers, body) = seen.lock().unwrap().pop().unwrap();
    assert_eq!(headers.get(AUTHORIZATION).unwrap(), format!("Bearer {BEARER}").as_str());
    assert!(!headers.contains_key("origin"), "the service allows a request without an origin");
    assert_eq!(body, json!({"message": "hello"}));
    let refused = request(&origin, "/v1/sessions", &json!({})).send(CancellationToken::new()).await.unwrap();
    assert_eq!((refused.status, refused.body), (401, Value::Null));
}
