use super::super::localhost::{self, Client};
use crate::io::http::HttpResponseError;
use std::io::{Read, Write};
use std::net::TcpListener;
use std::thread;

fn one_response(body: Vec<u8>) -> (String, thread::JoinHandle<()>) {
    one_response_with("200 OK", body)
}
fn one_response_with(status: &str, body: Vec<u8>) -> (String, thread::JoinHandle<()>) {
    let listener = TcpListener::bind("127.0.0.1:0").expect("listener");
    let endpoint = format!("http://{}", listener.local_addr().expect("address"));
    let status = status.to_string();
    let server = thread::spawn(move || {
        let (mut stream, _) = listener.accept().expect("accept");
        let mut request = [0_u8; 4096];
        let _ = stream.read(&mut request);
        let headers = format!(
            "HTTP/1.1 {status}\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
            body.len()
        );
        stream.write_all(headers.as_bytes()).expect("headers");
        stream.write_all(&body).expect("body");
    });
    (endpoint, server)
}

#[test]
fn test_accepts_only_explicit_loopback_http_endpoints() {
    assert!(Client::new("http://127.0.0.1:8080").is_ok());
    assert!(Client::new("http://localhost:8080").is_ok());
    assert!(Client::new("http://[::1]:8080").is_ok());
    assert!(Client::new("http://localhost").is_err());
    assert!(Client::new("https://localhost:8080").is_err());
    assert!(Client::new("http://example.com:8080").is_err());
}
#[test]
fn test_allocates_an_ephemeral_port() {
    assert_ne!(localhost::available_port().expect("port"), 0);
}
#[test]
fn test_bounded_decoder_rejects_large_responses() {
    assert!(localhost::decode::<serde_json::Value>(br#"{}"#.to_vec(), 2).is_ok());
    assert!(localhost::decode::<serde_json::Value>(br#"{}"#.to_vec(), 1).is_err());
}
#[tokio::test]
async fn test_posts_json_to_loopback_and_decodes_response() {
    let (endpoint, server) = one_response(br#"{"ok":true}"#.to_vec());
    let response = Client::new(endpoint)
        .expect("client")
        .post_json::<_, serde_json::Value>("/complete", &serde_json::json!({ "input": "hello" }))
        .await
        .expect("response");
    server.join().expect("server");
    assert_eq!(response.get("ok").and_then(serde_json::Value::as_bool), Some(true));
}
#[tokio::test]
async fn test_rejects_streamed_response_above_limit() {
    let (endpoint, server) = one_response(br#"{"value":"too large"}"#.to_vec());
    let client = Client::new(endpoint).expect("client").with_max_response_bytes(4);
    let input = serde_json::json!({});
    assert!(client.post_json::<_, serde_json::Value>("/complete", &input).await.is_err());
    server.join().expect("server");
}
#[tokio::test]
async fn test_reports_error_status_and_detail_without_credentials() {
    let body = br#"{"message":"model failed","token":"hidden-token","trace":"a long trace"}"#.to_vec();
    let (endpoint, server) = one_response_with("500 Internal Server Error", body);
    let client = Client::new(endpoint).expect("client").with_max_response_bytes(60);
    let why = client
        .post_json::<_, serde_json::Value>("/complete", &serde_json::json!({}))
        .await
        .expect_err("server error");
    server.join().expect("server");
    assert_eq!(why.downcast_ref::<HttpResponseError>().map(HttpResponseError::status_code), Some(500));
    assert!(why.to_string().contains("HTTP 500"), "{why}");
    assert!(why.to_string().contains("model failed"), "{why}");
    assert!(!format!("{why:?}").contains("hidden-token"), "{why:?}");
}
