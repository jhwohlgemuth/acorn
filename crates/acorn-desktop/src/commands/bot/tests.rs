use super::*;
use std::{
    io::{Read, Write},
    net::TcpListener,
    thread,
    time::Instant,
};

fn http_response(status: &str, headers: &str, body: &str) -> String {
    format!(
        "HTTP/1.1 {status}\r\nConnection: close\r\nContent-Length: {}\r\n{headers}\r\n{body}",
        body.len()
    )
}
fn transport_response(response: String) -> (String, thread::JoinHandle<String>) {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    listener.set_nonblocking(true).unwrap();
    let address = format!("http://{}", listener.local_addr().unwrap());
    let worker = thread::spawn(move || {
        let deadline = Instant::now().checked_add(Duration::from_secs(10)).unwrap();
        let mut stream = loop {
            match listener.accept() {
                | Ok((stream, _)) => break Ok(stream),
                | Err(error) if error.kind() == std::io::ErrorKind::WouldBlock && Instant::now() < deadline => {
                    thread::sleep(Duration::from_millis(10));
                }
                | Err(error) => break Err(error),
            }
        }
        .unwrap();
        // Windows and macOS pass the listener's non-blocking mode on, and a read would then fail before the request arrives.
        stream.set_nonblocking(false).unwrap();
        stream.set_read_timeout(Some(Duration::from_secs(5))).unwrap();
        stream.set_write_timeout(Some(Duration::from_secs(5))).unwrap();
        let mut request = Vec::new();
        let mut chunk = [0; 1024];
        while !request.windows(4).any(|bytes| bytes == b"\r\n\r\n") && request.len() <= 8192 {
            let count = stream.read(&mut chunk).unwrap();
            assert_ne!(count, 0);
            request.extend_from_slice(chunk.get(..count).unwrap());
        }
        stream.write_all(response.as_bytes()).unwrap();
        String::from_utf8(request).unwrap()
    });
    (address, worker)
}

#[test]
fn test_bot_disconnect_aborts_worker_and_refuses_old_generation_updates() {
    let state = BotState::default();
    state.0.lock().unwrap().status = json!({"snapshot":{"poll_count":3},"received_at":1,"origin":"https://bot.internal"});
    let worker = tauri::async_runtime::spawn(core::future::pending::<()>());
    state.0.lock().unwrap().worker = Some(worker);
    let disconnected = state.stop().unwrap();
    assert_eq!(disconnected.get("active").and_then(Value::as_bool), Some(false));
    assert_eq!(disconnected.pointer("/snapshot/poll_count").and_then(Value::as_u64), Some(3));
    state.publish(0, Some(json!({"poll_count":999})), "Connected", true);
    let connection = state.0.lock().unwrap();
    assert!(connection.worker.is_none());
    assert_eq!(connection.status, disconnected);
}
#[test]
fn test_bot_origin_refuses_credential_redirect_and_path_authority() {
    for value in [
        "http://remote.example",
        "https://user:password@example.org",
        "https://example.org/events",
        "https://example.org?token=x",
        "https://example.org/",
    ] {
        assert!(origin(value).is_err());
    }
    assert!(origin("https://example.org").is_ok());
    assert!(origin("http://127.0.0.1:3000").is_ok());
}
#[test]
fn test_bot_stream_handles_split_frames_and_discards_untrusted_details() {
    let state = json!({"after":"2026-11-30T00:00:00Z","poll_count":2,"processed_count":3,"last_error":"secret-in-error","webhook":{"ready":true,"accepting":true,"active_claims":1},"extra_secret":"private"});
    let mut buffer = format!("event: state\r\ndata: {state}\r\n").into_bytes();
    let mut seen = Vec::new();
    assert!(consume(&mut buffer, |value| seen.push(value)).is_ok());
    assert!(seen.is_empty());
    buffer.extend_from_slice(b"\r\n: heartbeat\n\n");
    assert!(consume(&mut buffer, |value| seen.push(value)).is_ok());
    assert_eq!(seen.len(), 1);
    assert!(!serde_json::to_string(&seen).unwrap().contains("secret-in-error"));
    assert!(!serde_json::to_string(&seen).unwrap().contains("extra_secret"));
    buffer = vec![b'x'; 16 * 1024 + 1];
    assert!(consume(&mut buffer, |_| {}).is_err());
}
#[test]
fn test_bot_transport_reads_authenticated_snapshot_without_exposing_details() {
    let body = "event: state\ndata: {\"after\":\"2026-11-30T00:00:00Z\",\"poll_count\":2,\"processed_count\":3,\"last_error\":\"fixture-secret\",\"webhook\":{\"ready\":true,\"accepting\":true,\"active_claims\":1}}\n\n";
    let (address, worker) = transport_response(http_response("200 OK", "Content-Type: text/event-stream\r\n", body));
    let state = BotState::default();
    state.0.lock().unwrap().status = json!({});
    let runtime = tokio::runtime::Builder::new_current_thread().enable_all().build().unwrap();
    runtime.block_on(observe(address, "fixture-secret".into(), state.clone(), 0)).unwrap();
    let request = worker.join().unwrap();
    assert!(request.starts_with("GET /events HTTP/1.1\r\n"));
    assert!(request.to_lowercase().contains("authorization: bearer fixture-secret\r\n"));
    let connection = state.0.lock().unwrap();
    assert_eq!(connection.status.pointer("/snapshot/processed_count").and_then(Value::as_u64), Some(3));
    assert!(connection.status.get("received_at").and_then(Value::as_u64).is_some());
    assert!(!connection.status.to_string().contains("fixture-secret"));
}
#[test]
fn test_bot_transport_refuses_redirect_credentials_content_and_oversized_events() {
    let runtime = tokio::runtime::Builder::new_current_thread().enable_all().build().unwrap();
    for (response, expected) in [
        (
            http_response("401 Unauthorized", "", "fixture-secret"),
            "rejected the saved observation credential",
        ),
        (
            http_response("302 Found", "Location: http://127.0.0.1:1/stolen\r\n", "fixture-secret"),
            "connection failed or timed out",
        ),
        (
            http_response("200 OK", "Content-Type: application/json\r\n", "fixture-secret"),
            "did not return an event stream",
        ),
        (
            http_response("200 OK", "Content-Type: text/event-stream\r\n", &"x".repeat(16 * 1024 + 1)),
            "16 KiB",
        ),
        (
            http_response("200 OK", "Content-Type: text/event-stream\r\n", "event: state\ndata: fixture-secret\n\n"),
            "invalid state JSON",
        ),
    ] {
        let (address, worker) = transport_response(response);
        let error = runtime
            .block_on(observe(address, "fixture-secret".into(), BotState::default(), 0))
            .unwrap_err();
        worker.join().unwrap();
        assert!(error.contains(expected), "{error}");
        assert!(!error.contains("fixture-secret"));
    }
}
#[test]
fn test_only_loopback_bots_bypass_the_proxy() {
    for origin in ["http://localhost:8787", "http://127.0.0.1:8787", "https://[::1]:8787"] {
        assert!(!policy(origin).uses_proxy(), "{origin}");
    }
    for origin in ["https://bot.example.org", "https://localhost.example.org"] {
        assert!(policy(origin).uses_proxy(), "{origin}");
    }
}
