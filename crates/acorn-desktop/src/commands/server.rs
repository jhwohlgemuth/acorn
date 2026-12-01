//! Window-owned protocol process lifecycle; credentials stay native.
use crate::credentials::{self, Kind, NativeStore, Scope};
use acorn_cmd::CancellationToken;
use acorn_host::command::server::{self, Protocol};
use alloc::sync::Arc;
use secrecy::ExposeSecret;
use serde::Deserialize;
use serde_json::{json, Value};
use std::{
    path::PathBuf,
    sync::Mutex,
    thread::{self, JoinHandle},
};
use tauri::{Manager, State};

#[derive(Deserialize)]
#[serde(tag = "kind", rename_all = "lowercase", deny_unknown_fields)]
pub(crate) enum Request {
    Start {
        consent: bool,
        port: u16,
        profile: String,
        protocol: Protocol,
    },
    Status,
    Stop,
}
#[derive(Default)]
pub(crate) struct ServerState(Mutex<Option<Session>>);
struct Session {
    cancellation: CancellationToken,
    outcome: Arc<Mutex<Option<Result<(), String>>>>,
    port: u16,
    protocol: Protocol,
    worker: JoinHandle<()>,
}
impl Drop for ServerState {
    fn drop(&mut self) {
        let _ = self.stop();
    }
}
impl ServerState {
    fn start(&self, companion: PathBuf, port: u16, profile: String, protocol: Protocol) -> Result<Value, String> {
        self.0.lock().map_err(|_| "Server state unavailable".to_string()).and_then(|mut session| {
            if session.as_ref().is_some_and(|session| !session.worker.is_finished()) {
                Err("Stop the current server before starting another".into())
            } else {
                if let Some(previous) = session.take() { let _ = previous.worker.join(); }
                credentials::load(&NativeStore, Scope { kind: Kind::Endpoint, origin: format!("http://127.0.0.1:{port}"), profile })
                    .and_then(|secret| {
                        let cancellation = CancellationToken::new();
                        let token = cancellation.clone();
                        let outcome = Arc::new(Mutex::new(None));
                        let completed = Arc::clone(&outcome);
                        thread::Builder::new().name("acorn-protocol-server".into()).spawn(move || {
                            let result = server::run(&companion, option_env!("ACORN_COMPANION_SHA256").unwrap_or(""), protocol, port, secret.expose_secret(), token);
                            if let Ok(mut outcome) = completed.lock() { *outcome = Some(result); }
                        }).map_err(|_| "Cannot start server worker".to_string()).map(|worker| {
                            *session = Some(Session { cancellation, outcome, port, protocol, worker });
                            json!({"active":true,"protocol":protocol,"address":format!("127.0.0.1:{port}"),"message":"Starting server. Refresh status to check for startup failure."})
                        })
                    })
            }
        })
    }
    fn status(&self) -> Result<Value, String> {
        self.0
            .lock()
            .map_err(|_| "Server state unavailable".to_string())
            .and_then(|session| match session.as_ref() {
                | None => Ok(json!({"active":false,"message":"No desktop-owned server is running."})),
                | Some(session) => session
                    .outcome
                    .lock()
                    .map_err(|_| "Server status unavailable".to_string())
                    .map(|outcome| {
                        let active = outcome.is_none() && !session.worker.is_finished();
                        let message = match outcome.as_ref() {
                            | Some(Ok(())) => "Server process exited.",
                            | None if active => "Server worker is active. Listener readiness has not been probed.",
                            | None => "Server worker stopped unexpectedly.",
                            | Some(Err(message)) => message.as_str(),
                        };
                        json!({"active":active,"protocol":session.protocol,"address":format!("127.0.0.1:{}",session.port),"message":message})
                    }),
            })
    }
    pub(crate) fn stop(&self) -> Result<Value, String> {
        self.0
            .lock()
            .map_err(|_| "Server state unavailable".to_string())
            .and_then(|mut session| match session.take() {
                | None => Ok(json!({"active":false,"message":"No desktop-owned server is running."})),
                | Some(session) => {
                    session.cancellation.cancel();
                    session
                        .worker
                        .join()
                        .map_err(|_| "Server worker stopped unexpectedly".to_string())
                        .and_then(|()| {
                            session
                                .outcome
                                .lock()
                                .map_err(|_| "Server outcome unavailable".to_string())
                                .and_then(|outcome| outcome.clone().unwrap_or_else(|| Err("Server exit could not be confirmed".into())))
                        })
                        .map(|()| json!({"active":false,"message":"Server stopped and its process group reaped."}))
                }
            })
    }
}
#[tauri::command]
pub(crate) async fn control_server(app: tauri::AppHandle, request: Request) -> Result<Value, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let state: State<'_, ServerState> = app.state();
        match request {
            | Request::Start { consent: false, .. } => Err("Confirm the local listener and credential scope before starting".into()),
            | Request::Start { port, .. } if port < 1024 => Err("Choose a port from 1024–65535".into()),
            | Request::Start { port, profile, protocol, .. } => app
                .path()
                .resource_dir()
                .map_err(|_| "Cannot locate bundled companion".to_string())
                .and_then(|directory| {
                    state.start(
                        directory.join("companion").join(if cfg!(windows) { "acorn.exe" } else { "acorn" }),
                        port,
                        profile,
                        protocol,
                    )
                }),
            | Request::Status => state.status(),
            | Request::Stop => state.stop(),
        }
    })
    .await
    .map_err(|_| "Server control worker stopped".to_string())
    .and_then(core::convert::identity)
}

#[cfg(test)]
mod tests;
