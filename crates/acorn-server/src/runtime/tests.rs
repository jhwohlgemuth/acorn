use super::*;
use acorn_service::{MethodName, OperationDefinition, OperationEffects};
use serde_json::{json, Value};
use tokio::sync::{oneshot, Notify};

fn config(address: core::net::SocketAddr) -> ServerConfig {
    ServerConfig::resolve_with_token(
        crate::ServerArgs {
            disable_grpc: true,
            json_rpc_bind: Some(address),
            ..crate::ServerArgs::default()
        },
        "injected-secret",
    )
    .expect("server configuration")
}
fn free_address() -> core::net::SocketAddr {
    let listener = TcpListener::bind("127.0.0.1:0").expect("ephemeral listener");
    listener.local_addr().expect("ephemeral address")
}
async fn wait_for_ready(client: &reqwest::Client, address: core::net::SocketAddr) {
    let url = format!("http://{address}/readyz");
    tokio::time::timeout(core::time::Duration::from_secs(2), async {
        loop {
            if client.get(&url).send().await.is_ok_and(|response| response.status().is_success()) {
                break;
            }
            tokio::time::sleep(core::time::Duration::from_millis(10)).await;
        }
    })
    .await
    .expect("server readiness deadline");
}

#[tokio::test]
async fn test_external_shutdown_drains_inflight_request() {
    let address = free_address();
    let entered = Arc::new(Notify::new());
    let release = Arc::new(Notify::new());
    let definition =
        OperationDefinition::new::<Value, Value>(MethodName::from(["test", "wait"]), OperationEffects::default()).expect("operation definition");
    let registry = OperationRegistry::default()
        .register_definition(definition, {
            let entered = Arc::clone(&entered);
            let release = Arc::clone(&release);
            move |input: Value, _| {
                let entered = Arc::clone(&entered);
                let release = Arc::clone(&release);
                async move {
                    entered.notify_one();
                    release.notified().await;
                    Ok(input)
                }
            }
        })
        .expect("wait operation");
    let (stop, stopped) = oneshot::channel::<()>();
    let mut server = tokio::spawn(serve_with_registry(config(address), registry, async move {
        stopped.await.map_err(Into::into)
    }));
    let client = reqwest::Client::new();
    wait_for_ready(&client, address).await;
    let request = tokio::spawn(async move {
        client
            .post(format!("http://{address}/rpc"))
            .bearer_auth("injected-secret")
            .header("content-type", "application/json")
            .body(json!({"jsonrpc":"2.0","id":1,"method":"acorn.test.wait","params":{}}).to_string())
            .send()
            .await
    });
    entered.notified().await;
    stop.send(()).expect("shutdown receiver");
    assert!(tokio::time::timeout(core::time::Duration::from_millis(50), &mut server).await.is_err());
    release.notify_one();
    assert!(request.await.expect("request task").expect("drained request").status().is_success());
    server.await.expect("server task").expect("graceful drain");
}
#[tokio::test]
async fn test_injected_operation_and_external_shutdown() {
    let address = free_address();
    let definition =
        OperationDefinition::new::<Value, Value>(MethodName::from(["test", "echo"]), OperationEffects::default()).expect("operation definition");
    let registry = OperationRegistry::default()
        .register_definition(definition, |input: Value, _| async move { Ok(input) })
        .expect("injected operation");
    let (stop, stopped) = oneshot::channel::<()>();
    let server = tokio::spawn(serve_with_registry(config(address), registry, async move {
        stopped.await.map_err(Into::into)
    }));
    let client = reqwest::Client::new();
    wait_for_ready(&client, address).await;
    let response = client
        .post(format!("http://{address}/rpc"))
        .bearer_auth("injected-secret")
        .header("content-type", "application/json")
        .body(json!({"jsonrpc":"2.0","id":1,"method":"acorn.test.echo","params":{"value":"injected"}}).to_string())
        .send()
        .await
        .expect("injected request");
    assert!(response.status().is_success());
    let result: Value = serde_json::from_str(&response.text().await.expect("response body")).expect("injected result");
    assert_eq!(result.get("result"), Some(&json!({"value":"injected"})));
    stop.send(()).expect("shutdown receiver");
    tokio::time::timeout(core::time::Duration::from_secs(2), server)
        .await
        .expect("server shutdown deadline")
        .expect("server task")
        .expect("graceful shutdown");
}
#[tokio::test]
async fn test_listener_bind_failure_is_reported() {
    let occupied = TcpListener::bind("127.0.0.1:0").expect("occupied listener");
    let address = occupied.local_addr().expect("occupied address");
    let result = serve_with_registry(config(address), OperationRegistry::default(), core::future::pending()).await;
    assert!(result.is_err(), "occupied listener must fail");
}
#[cfg(unix)]
#[test]
fn test_live_local_socket_is_not_replaced() {
    let directory = tempfile::tempdir_in(std::env::var_os("HOME").expect("home directory")).expect("socket fixture");
    let data = directory.path().join("daemon");
    crate::local::prepare_private_dir(&data).expect("private socket directory");
    let socket = crate::local::socket_path(&data, 19477);
    let active = std::os::unix::net::UnixListener::bind(&socket).expect("active socket");
    let error = bind_local_socket(socket.clone()).err().expect("second listener must fail");
    assert_eq!(error.kind(), io::ErrorKind::AddrInUse);
    assert!(socket.exists());
    drop(active);
}
#[cfg(unix)]
#[tokio::test]
async fn test_local_socket_recovers_stale_path_and_handles_authenticated_call() {
    use std::os::unix::fs::PermissionsExt;
    let directory = tempfile::tempdir_in(std::env::var_os("HOME").expect("home directory")).expect("socket fixture");
    let data = directory.path().join("daemon");
    crate::local::prepare_private_dir(&data).expect("private socket directory");
    let address = free_address();
    let socket = crate::local::socket_path(&data, address.port());
    drop(std::os::unix::net::UnixListener::bind(&socket).expect("stale socket"));
    let definition =
        OperationDefinition::new::<Value, Value>(MethodName::from(["test", "echo"]), OperationEffects::default()).expect("operation definition");
    let registry = OperationRegistry::default()
        .register_definition(definition, |input: Value, _| async move { Ok(input) })
        .expect("injected operation");
    let (stop, stopped) = oneshot::channel::<()>();
    let server = tokio::spawn(serve_with_registry_on_unix(config(address), registry, socket.clone(), async move {
        stopped.await.map_err(Into::into)
    }));
    wait_for_ready(&reqwest::Client::new(), address).await;
    let client = crate::client::JsonRpcClient::new_unix_socket(&socket, "injected-secret", core::time::Duration::from_secs(2), Memory::mb(1))
        .expect("local client");
    let response = client
        .call::<_, Value>("acorn.test.echo", &json!({"value":"local"}))
        .await
        .expect("local call");
    assert_eq!(response, json!({"value":"local"}));
    let mode = fs::symlink_metadata(&socket).expect("bound socket").permissions().mode();
    assert_eq!(mode & 0o077, 0);
    stop.send(()).expect("shutdown receiver");
    server.await.expect("server task").expect("graceful shutdown");
    assert!(!socket.exists());
}
#[tokio::test]
async fn test_offline_registry_rejects_network_operations() {
    let address = free_address();
    let definition = OperationDefinition::new::<Value, Value>(
        MethodName::from(["test", "network"]),
        OperationEffects {
            network_read: true,
            ..OperationEffects::default()
        },
    )
    .expect("definition");
    let registry = OperationRegistry::default()
        .register_definition(definition, |input: Value, _| async move { Ok(input) })
        .expect("registry");
    let (stop, stopped) = oneshot::channel::<()>();
    let mut configuration = config(address);
    configuration.offline = true;
    let server = tokio::spawn(serve_with_registry(
        configuration,
        registry,
        async move { stopped.await.map_err(Into::into) },
    ));
    let client = reqwest::Client::new();
    wait_for_ready(&client, address).await;
    let response: Value = client
        .post(format!("http://{address}/rpc"))
        .bearer_auth("injected-secret")
        .json(&json!({"jsonrpc":"2.0","id":1,"method":"acorn.test.network","params":{}}))
        .send()
        .await
        .expect("response")
        .json()
        .await
        .expect("JSON response");
    assert!(response.get("error").is_some());
    assert!(response.get("result").is_none());
    stop.send(()).expect("shutdown");
    server.await.expect("task").expect("shutdown result");
}
/// A squatted control pipe must not stop the daemon: TCP JSON-RPC keeps serving and shuts down cleanly.
#[cfg(windows)]
#[tokio::test]
async fn test_squatted_pipe_leaves_tcp_serving() {
    let address = free_address();
    let pipe = format!(r"\\.\pipe\acorn-runtime-test-{}", std::process::id());
    let account = crate::pipe::current_account().expect("current account");
    let _squatter = crate::pipe::OwnerPipeListener::bind(&pipe, &account, "someone-else").expect("squatting pipe");
    let (stop, stopped) = oneshot::channel::<()>();
    let server = tokio::spawn(serve_with_registry_on_pipe(
        config(address),
        OperationRegistry::default(),
        pipe,
        async move { stopped.await.map_err(Into::into) },
    ));
    let client = reqwest::Client::new();
    wait_for_ready(&client, address).await;
    stop.send(()).expect("shutdown receiver");
    tokio::time::timeout(core::time::Duration::from_secs(2), server)
        .await
        .expect("server shutdown deadline")
        .expect("server task")
        .expect("graceful shutdown");
}
