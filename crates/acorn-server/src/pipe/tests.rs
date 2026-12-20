use super::*;
use crate::client::{JsonRpcClient, JsonRpcClientError};
use acorn_service::Memory;
use axum::http::{HeaderMap, StatusCode};
use axum::routing::post;
use axum::{Json, Router};
use core::sync::atomic::{AtomicU32, Ordering};
use serde_json::{json, Value};
use tokio::io::{AsyncReadExt, AsyncWriteExt};

static NEXT_PIPE: AtomicU32 = AtomicU32::new(0);
fn client(pipe: &str, token: &str) -> JsonRpcClient {
    JsonRpcClient::new_windows_pipe(pipe, token, Duration::from_secs(5), Memory::mb(1)).expect("pipe client")
}
/// Serve a JSON-RPC stub that answers `{"ok": true}` to the bearer `secret` and 401 to anything else.
fn serve_stub(listener: OwnerPipeListener) {
    let router = Router::new().route(
        "/rpc",
        post(|headers: HeaderMap, Json(request): Json<Value>| async move {
            let authorized = headers.get("authorization").and_then(|value| value.to_str().ok()) == Some("Bearer secret");
            match authorized {
                | false => Err(StatusCode::UNAUTHORIZED),
                | true => Ok(Json(json!({"jsonrpc": "2.0", "id": request.get("id"), "result": {"ok": true}}))),
            }
        }),
    );
    tokio::spawn(async move { axum::serve(listener, router).await });
}
/// A pipe name no other test or process uses.
fn unique_pipe() -> String {
    let sequence = NEXT_PIPE.fetch_add(1, Ordering::Relaxed);
    format!(r"\\.\pipe\acorn-server-test-{}-{sequence}", std::process::id())
}

#[tokio::test]
async fn test_bind_refuses_a_pipe_that_already_exists() {
    let pipe = unique_pipe();
    let account = current_account().expect("current account");
    let _first = OwnerPipeListener::bind(&pipe, &account, "secret").expect("first instance");
    assert!(
        OwnerPipeListener::bind(&pipe, &account, "secret").is_err(),
        "a squatted pipe name must not be shared"
    );
}
#[tokio::test]
async fn test_client_calls_through_verified_pipe() {
    let pipe = unique_pipe();
    serve_stub(OwnerPipeListener::bind(&pipe, &current_account().expect("current account"), "secret").expect("listener"));
    let result: Value = client(&pipe, "secret").call("acorn.test", &json!({})).await.expect("pipe call");
    assert_eq!(result, json!({"ok": true}));
}
#[tokio::test]
async fn test_client_fails_closed_without_a_server() {
    let error = client(&unique_pipe(), "secret")
        .call::<_, Value>("acorn.test", &json!({}))
        .await
        .expect_err("no server");
    assert!(matches!(error, JsonRpcClientError::LocalTransport(_)), "{error}");
    assert!(error.to_string().contains("no daemon is serving local control"), "{error}");
}
#[tokio::test]
async fn test_client_with_a_stale_token_stops_at_the_proof() {
    let pipe = unique_pipe();
    serve_stub(OwnerPipeListener::bind(&pipe, &current_account().expect("current account"), "secret").expect("listener"));
    let error = client(&pipe, "stale")
        .call::<_, Value>("acorn.test", &json!({}))
        .await
        .expect_err("stale token");
    assert!(error.to_string().contains("did not prove it holds the daemon token"), "{error}");
}
#[tokio::test]
async fn test_connect_refuses_server_without_the_token_before_writing_it() {
    let pipe = unique_pipe();
    let listener = OwnerPipeListener::bind(&pipe, &current_account().expect("current account"), "secret").expect("listener");
    let impostor = tokio::spawn(async move {
        let mut stream = listener.inner.accept().await.expect("raw accept");
        let mut nonce = [0_u8; NONCE_BYTES];
        stream.read_exact(&mut nonce).await.expect("nonce");
        stream.write_all(proof("guessed", &nonce).as_ref()).await.expect("forged proof");
        let mut rest = Vec::new();
        let _ = stream.read_to_end(&mut rest).await;
        rest
    });
    let error = connect_verified(&pipe, "secret").await.expect_err("impostor");
    assert_eq!(error.kind(), io::ErrorKind::PermissionDenied, "{error}");
    drop(error);
    assert!(
        impostor.await.expect("impostor task").is_empty(),
        "only the nonce may reach an unproven server"
    );
}
#[tokio::test]
async fn test_connect_times_out_when_server_never_answers() {
    let pipe = unique_pipe();
    let listener = OwnerPipeListener::bind(&pipe, &current_account().expect("current account"), "secret").expect("listener");
    let silent = tokio::spawn(async move {
        let stream = listener.inner.accept().await.expect("raw accept");
        tokio::time::sleep(HANDSHAKE_TIMEOUT + Duration::from_secs(1)).await;
        drop(stream);
    });
    let error = connect_verified(&pipe, "secret").await.expect_err("silent server");
    assert_eq!(error.kind(), io::ErrorKind::TimedOut, "{error}");
    silent.abort();
}
#[tokio::test]
async fn test_pipe_carries_owner_only_dacl() {
    let pipe = unique_pipe();
    let account = current_account().expect("current account");
    let _listener = OwnerPipeListener::bind(&pipe, &account, "secret").expect("listener");
    let short = pipe.trim_start_matches(r"\\.\pipe\");
    let script = format!(
        "$c = [System.IO.Pipes.NamedPipeClientStream]::new('.', '{short}', 'InOut'); $c.Connect(5000); \
         $c.GetAccessControl().GetSecurityDescriptorSddlForm('Access'); $c.Dispose()"
    );
    let output = std::process::Command::new("powershell.exe")
        .args(["-NoProfile", "-NonInteractive", "-Command", &script])
        .output()
        .expect("read pipe ACL");
    let sddl = String::from_utf8_lossy(&output.stdout);
    let dacl = sddl.trim().split("D:").nth(1).unwrap_or_default();
    assert!(dacl.starts_with('P'), "protected DACL: {sddl}");
    let entries = dacl.matches("(A;").count();
    assert_eq!(entries, 2, "only the account and SYSTEM: {sddl}");
    assert!(dacl.contains(&format!(";;;{account})")) && dacl.contains(";;;SY)"), "{sddl}");
}
#[test]
fn test_pipe_name_includes_account_and_port() {
    assert_eq!(pipe_name("S-1-5-21-9", 47613), r"\\.\pipe\acornd-S-1-5-21-9-rpc-47613");
}
#[test]
fn test_process_account_reads_current_and_rejects_missing_process() {
    assert!(current_account().expect("current account").starts_with("S-1-5-"));
    assert_eq!(
        process_account(u32::MAX).expect_err("missing process").kind(),
        io::ErrorKind::PermissionDenied
    );
}
#[test]
fn test_proof_binds_token_and_nonce() {
    let tag = proof("secret", &[7; NONCE_BYTES]);
    assert!(verify_proof("secret", &[7; NONCE_BYTES], tag.as_ref()).is_ok());
    assert!(verify_proof("other", &[7; NONCE_BYTES], tag.as_ref()).is_err());
    assert!(verify_proof("secret", &[8; NONCE_BYTES], tag.as_ref()).is_err());
    assert_eq!(tag.as_ref().len(), PROOF_BYTES);
}
#[test]
fn test_sddl_admits_only_account_and_system() {
    assert_eq!(sddl("S-1-5-21-9"), "D:P(A;;GA;;;S-1-5-21-9)(A;;GA;;;SY)");
    assert!(security_descriptor("S-1-5-21-9").is_ok());
    assert!(security_descriptor("bad\0sid").is_err());
}
