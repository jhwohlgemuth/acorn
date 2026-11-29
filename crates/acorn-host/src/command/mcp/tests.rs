//! Real pinned companion exercised against an isolated MCP HTTP server.
use super::*;
use crate::fs::file_checksum;
use alloc::sync::Arc;
use axum::{
    extract::State,
    http::{HeaderMap, StatusCode},
    response::{IntoResponse, Response},
    routing::post,
    Json, Router,
};
use core::sync::atomic::{AtomicUsize, Ordering};
use std::{path::PathBuf, sync::Mutex, time::Instant};

#[derive(Clone, Default)]
struct Fixture {
    requests: Arc<AtomicUsize>,
    mode: Arc<AtomicUsize>,
    cancellation: Arc<Mutex<Option<CancellationToken>>>,
}
fn configuration(url: &str) -> Configuration {
    Configuration::parse(&json!({"mcp":{"fixture":{"transport":{"type":"streamable-http","url":url,"bearer_token_env":"IGNORED_NATIVE_NAME"},"allowed":{"echo":{"effects":[],"timeout":2,"max_output":"64KB"},"write":{"effects":["mutation"]}}}}}).to_string()).unwrap()
}
async fn respond(State(fixture): State<Fixture>, headers: HeaderMap, Json(request): Json<Value>) -> Response {
    fixture.requests.fetch_add(1, Ordering::SeqCst);
    if headers.get("authorization").and_then(|value| value.to_str().ok()) != Some("Bearer synthetic-mcp-token") {
        StatusCode::UNAUTHORIZED.into_response()
    } else {
        let id = request.get("id").cloned().unwrap_or(Value::Null);
        match request.get("method").and_then(Value::as_str) {
            Some("initialize") => {
                if fixture.mode.load(Ordering::SeqCst) == 3 { fixture.cancellation.lock().unwrap().as_ref().unwrap().cancel(); }
                Json(json!({"jsonrpc":"2.0","id":id,"result":{"protocolVersion":request.pointer("/params/protocolVersion"),"capabilities":{"tools":{}},"serverInfo":{"name":"fixture","version":"1"}}})).into_response()
            },
            Some("notifications/initialized" | "notifications/cancelled") => StatusCode::ACCEPTED.into_response(),
            Some("tools/list") if fixture.mode.load(Ordering::SeqCst) == 1 => (StatusCode::OK, "malformed JSON").into_response(),
            Some("tools/list") => Json(json!({"jsonrpc":"2.0","id":id,"result":{"tools":[{"name":"echo","description":"Fixture echo","inputSchema":{"type":"object"}},{"name":"write","description":"Denied mutation","inputSchema":{"type":"object"}},{"name":"hidden","inputSchema":{"type":"object"}}]}})).into_response(),
            Some("tools/call") => {
                if fixture.mode.load(Ordering::SeqCst) == 4 {
                    tokio::time::sleep(Duration::from_secs(3)).await;
                }
                assert_eq!(request.pointer("/params/name").unwrap(), "echo");
                assert_eq!(request.pointer("/params/arguments/query").unwrap(), "fixture");
                Json(json!({"jsonrpc":"2.0","id":id,"result":{"content":[{"type":"text","text":"synthetic-mcp-token fixture reply"}],"isError":fixture.mode.load(Ordering::SeqCst) == 2}})).into_response()
            },
            _ => StatusCode::BAD_REQUEST.into_response(),
        }
    }
}

#[test]
fn test_configuration_and_mutation_policy() {
    assert!(Configuration::parse("{}").is_err());
    assert!(Configuration::parse(&"x".repeat(256 * 1024 + 1)).is_err());
    assert!(
        Configuration::parse(r#"{"mcp":{"unsafe":{"transport":{"type":"child-process","command":"./relative"},"allowed":{"echo":{}}}}}"#).is_err()
    );
    let configuration = configuration("http://localhost:1234/mcp");
    assert_eq!(configuration.origin("fixture").unwrap().as_deref(), Some("http://localhost:1234"));
    assert!(configuration
        .prepared(&Operation::List { server: "missing".into() }, false, None)
        .is_err());
    assert!(configuration
        .prepared(&Operation::List { server: "fixture".into() }, true, None)
        .unwrap_err()
        .contains("offline"));
    assert!(configuration
        .prepared(
            &Operation::Call {
                server: "fixture".into(),
                tool: "write".into(),
                arguments: json!({})
            },
            false,
            None
        )
        .unwrap_err()
        .contains("Mutating"));
    assert!(configuration
        .prepared(
            &Operation::Call {
                server: "fixture".into(),
                tool: "hidden".into(),
                arguments: json!({})
            },
            false,
            None
        )
        .unwrap_err()
        .contains("allowlisted"));
    assert!(configuration
        .prepared(
            &Operation::Call {
                server: "fixture".into(),
                tool: "echo".into(),
                arguments: json!("not an object")
            },
            false,
            None
        )
        .is_err());
}
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
#[ignore = "requires ACORN_DESKTOP_TEST_COMPANION; contacts only a loopback fixture"]
async fn test_real_mcp_list_call_policy_and_cancel() {
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let configuration = configuration(&format!("http://{}/mcp", listener.local_addr().unwrap()));
    let fixture = Fixture::default();
    let router = Router::new().route("/mcp", post(respond)).with_state(fixture.clone());
    let server = tokio::spawn(async move { axum::serve(listener, router).await });
    let _guard = super::super::tests::FIXTURE_LOCK.lock().unwrap();
    let companion = PathBuf::from(std::env::var_os("ACORN_DESKTOP_TEST_COMPANION").unwrap());
    let digest = file_checksum(&companion, None).unwrap().checksum_value;
    let list = Operation::List { server: "fixture".into() };
    let tools = run(
        &companion,
        &digest,
        &configuration,
        &list,
        false,
        Some("synthetic-mcp-token"),
        CancellationToken::new(),
    )
    .unwrap();
    assert_eq!(tools.as_array().unwrap().len(), 1, "{tools}");
    assert_eq!(tools.as_array().unwrap().first().unwrap().get("name").unwrap(), "echo");
    let call = Operation::Call {
        server: "fixture".into(),
        tool: "echo".into(),
        arguments: json!({"query":"fixture"}),
    };
    let reply = run(
        &companion,
        &digest,
        &configuration,
        &call,
        false,
        Some("synthetic-mcp-token"),
        CancellationToken::new(),
    )
    .unwrap();
    assert!(reply.to_string().contains("[REDACTED] fixture reply"));
    assert!(!reply.to_string().contains("synthetic-mcp-token"));
    let before = fixture.requests.load(Ordering::SeqCst);
    assert!(run(&companion, &digest, &configuration, &list, true, None, CancellationToken::new())
        .unwrap_err()
        .contains("offline"));
    let denied = Operation::Call {
        server: "fixture".into(),
        tool: "write".into(),
        arguments: json!({}),
    };
    assert!(run(&companion, &digest, &configuration, &denied, false, None, CancellationToken::new())
        .unwrap_err()
        .contains("Mutating"));
    assert_eq!(fixture.requests.load(Ordering::SeqCst), before);
    for mode in 1..5 {
        fixture.mode.store(mode, Ordering::SeqCst);
        let token = CancellationToken::new();
        *fixture.cancellation.lock().unwrap() = Some(token.clone());
        let started = Instant::now();
        assert!(run(
            &companion,
            &digest,
            &configuration,
            if matches!(mode, 2 | 4) { &call } else { &list },
            false,
            Some("synthetic-mcp-token"),
            token
        )
        .is_err());
        assert!(started.elapsed() < Duration::from_secs(15));
    }
    server.abort();
}
#[cfg(unix)]
#[test]
#[ignore = "requires ACORN_DESKTOP_TEST_COMPANION and /usr/bin/python3; starts only a synthetic local process"]
fn test_real_mcp_local_process_offline() {
    let _guard = super::super::tests::FIXTURE_LOCK.lock().unwrap();
    let directory = TempDir::create("mcp-process-test").unwrap();
    let script = directory.path().join("fixture.py");
    fs::write(
        &script,
        r#"import json, sys
for line in sys.stdin:
    request = json.loads(line)
    method = request.get('method')
    if method == 'initialize':
        result = {'protocolVersion':request['params']['protocolVersion'],'capabilities':{'tools':{}},'serverInfo':{'name':'fixture','version':'1'}}
    elif method == 'tools/list':
        result = {'tools':[{'name':'echo','inputSchema':{'type':'object'}}]}
    elif method == 'tools/call':
        result = {'content':[{'type':'text','text':'local fixture reply'}],'structuredContent':request['params']['arguments'],'isError':False}
    else:
        continue
    print(json.dumps({'jsonrpc':'2.0','id':request['id'],'result':result}), flush=True)
"#,
    )
    .unwrap();
    let configuration = Configuration::parse(&json!({"mcp":{"fixture":{"transport":{"type":"child-process","command":"/usr/bin/python3","args":[script]},"allowed":{"echo":{"timeout":2,"max_output":"64KB"}}}}}).to_string()).unwrap();
    let companion = PathBuf::from(std::env::var_os("ACORN_DESKTOP_TEST_COMPANION").unwrap());
    let digest = file_checksum(&companion, None).unwrap().checksum_value;
    let result = run(
        &companion,
        &digest,
        &configuration,
        &Operation::Call {
            server: "fixture".into(),
            tool: "echo".into(),
            arguments: json!({"query":"offline"}),
        },
        true,
        None,
        CancellationToken::new(),
    )
    .unwrap();
    assert_eq!(result.pointer("/structuredContent/query").unwrap(), "offline");
}
