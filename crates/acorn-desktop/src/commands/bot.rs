//! One explicit, window-owned observation stream; credentials never cross IPC.
use crate::credentials::{self, Kind, NativeStore, Scope};
use acorn_host::http::{HttpClient, HttpPolicy};
use alloc::sync::Arc;
use core::time::Duration;
use reqwest::{
    header::{HeaderMap, HeaderValue, AUTHORIZATION},
    Method,
};
use secrecy::ExposeSecret;
use serde::Deserialize;
use serde_json::{json, Value};
use std::{
    sync::Mutex,
    time::{SystemTime, UNIX_EPOCH},
};
use tauri::State;
use url::Url;

#[derive(Deserialize)]
#[serde(tag = "kind", rename_all = "lowercase", deny_unknown_fields)]
pub(crate) enum Request {
    Connect { origin: String, profile: String, consent: bool },
    Status,
    Disconnect,
}
#[derive(Clone, Default)]
pub(crate) struct BotState(Arc<Mutex<Connection>>);
#[derive(Default)]
struct Connection {
    generation: u64,
    status: Value,
    worker: Option<tauri::async_runtime::JoinHandle<()>>,
}
impl BotState {
    fn publish(&self, generation: u64, snapshot: Option<Value>, message: &str, active: bool) {
        if let Ok(mut connection) = self.0.lock() {
            if connection.generation == generation {
                if let Some(status) = connection.status.as_object_mut() {
                    status.insert("active".into(), json!(active));
                    status.insert("message".into(), json!(message));
                    if let Some(snapshot) = snapshot {
                        status.insert("snapshot".into(), snapshot);
                        status.insert(
                            "received_at".into(),
                            json!(SystemTime::now()
                                .duration_since(UNIX_EPOCH)
                                .map(|elapsed| elapsed.as_millis())
                                .unwrap_or(0)),
                        );
                    }
                }
            }
        }
    }
    pub(crate) fn stop(&self) -> Result<Value, String> {
        self.0.lock().map_err(|_| "Bot connection state unavailable".to_string()).map(|mut connection| {
            if let Some(worker) = connection.worker.take() {worker.abort();}
            connection.generation = connection.generation.saturating_add(1);
            connection.status = json!({"active":false,"message":"Disconnected. Reconnect to obtain a fresh snapshot.","snapshot":connection.status.get("snapshot"),"received_at":connection.status.get("received_at"),"origin":connection.status.get("origin")});
            connection.status.clone()
        })
    }
}
fn consume(buffer: &mut Vec<u8>, mut publish: impl FnMut(Value)) -> Result<(), String> {
    loop {
        let boundary = buffer
            .windows(2)
            .position(|bytes| bytes == b"\n\n")
            .map(|position| (position, 2))
            .or_else(|| buffer.windows(4).position(|bytes| bytes == b"\r\n\r\n").map(|position| (position, 4)));
        match boundary {
            | Some((end, separator)) if end <= 16 * 1024 => {
                let frame = buffer.drain(..end.saturating_add(separator)).collect::<Vec<_>>();
                let parsed = core::str::from_utf8(&frame)
                    .map_err(|_| "Bot stream contains invalid text".to_string())
                    .and_then(|text| {
                        if text.lines().any(|line| line.trim_end() == "event: state") {
                            let data = text
                                .lines()
                                .filter_map(|line| line.strip_prefix("data:").map(str::trim_start))
                                .collect::<Vec<_>>()
                                .join("\n");
                            snapshot(&data).map(Some)
                        } else {
                            Ok(None)
                        }
                    });
                match parsed {
                    | Ok(Some(value)) => publish(value),
                    | Ok(None) => {}
                    | Err(error) => break Err(error),
                }
            }
            | Some(_) => break Err("Bot state exceeds the 16 KiB event limit".into()),
            | None if buffer.len() > 16 * 1024 => break Err("Bot event exceeds the 16 KiB limit".into()),
            | None => break Ok(()),
        }
    }
}
#[tauri::command]
pub(crate) async fn control_bot(state: State<'_, BotState>, request: Request) -> Result<Value, String> {
    match request {
        | Request::Disconnect => state.stop(),
        | Request::Status => state
            .0
            .lock()
            .map(|connection| connection.status.clone())
            .map_err(|_| "Bot state unavailable".into()),
        | Request::Connect {
            origin: value,
            profile,
            consent,
        } => {
            let target = if consent {
                origin(&value)
            } else {
                Err("Confirm connecting to this bot origin".into())
            };
            match target {
                | Ok(origin) => {
                    let scope = Scope {
                        kind: Kind::Endpoint,
                        origin: origin.clone(),
                        profile,
                    };
                    let secret = tauri::async_runtime::spawn_blocking(move || credentials::load(&NativeStore, scope))
                        .await
                        .map_err(|_| "Credential worker stopped".to_string())
                        .and_then(core::convert::identity);
                    secret.and_then(|secret| state.stop().map(|_| secret)).and_then(|secret| {
                        state.0.lock().map_err(|_| "Bot state unavailable".to_string()).map(|mut connection| {
                            let generation = connection.generation;
                            connection.status = json!({"active":true,"origin":origin,"message":"Connecting…","snapshot":null,"received_at":null});
                            let worker_state = state.inner().clone();
                            connection.worker = Some(tauri::async_runtime::spawn(async move {
                                let result = observe(origin, secret, worker_state.clone(), generation).await;
                                worker_state.publish(
                                    generation,
                                    None,
                                    result
                                        .as_ref()
                                        .err()
                                        .map(String::as_str)
                                        .unwrap_or("Stream ended. Reconnect for a fresh snapshot."),
                                    false,
                                );
                            }));
                            connection.status.clone()
                        })
                    })
                }
                | Err(error) => Err(error),
            }
        }
    }
}
fn is_loopback(url: &Url) -> bool {
    url.host_str().is_some_and(|host| matches!(host, "localhost" | "127.0.0.1" | "[::1]"))
}
async fn observe(origin: String, secret: secrecy::SecretString, state: BotState, generation: u64) -> Result<(), String> {
    let client = HttpClient::new(policy(&origin)).map_err(|_| "Cannot initialize bot observation transport".to_string());
    let headers = HeaderValue::from_str(&format!("Bearer {}", secret.expose_secret()))
        .map_err(|_| "Saved credential cannot be used as a bearer".to_string())
        .map(|mut token| {
            token.set_sensitive(true);
            let mut headers = HeaderMap::new();
            headers.insert(AUTHORIZATION, token);
            headers
        });
    match client.and_then(|client| headers.map(|headers| (client, headers))) {
        | Ok((client, headers)) => {
            let response = client.request_with_headers(Method::GET, &format!("{origin}/events"), headers).await;
            let event_stream = response.as_ref().is_ok_and(|response| {
                response.status().is_success()
                    && response
                        .headers()
                        .get("content-type")
                        .and_then(|value| value.to_str().ok())
                        .is_some_and(|value| value.starts_with("text/event-stream"))
            });
            match response {
                | Ok(response) if response.status().as_u16() == 401 => {
                    Err("Bot rejected the saved observation credential. Update it and reconnect.".into())
                }
                | Ok(response) if !response.status().is_success() => Err("Bot refused observation. Verify access and stream availability.".into()),
                | Ok(mut response) if event_stream => {
                    let mut buffer = Vec::new();
                    loop {
                        match tokio::time::timeout(Duration::from_secs(45), response.chunk()).await {
                            | Ok(Ok(Some(chunk))) if buffer.len().saturating_add(chunk.len()) <= 64 * 1024 => {
                                buffer.extend_from_slice(&chunk);
                                let result = consume(&mut buffer, |value| state.publish(generation, Some(value), "Connected", true));
                                if let Err(error) = result {
                                    break Err(error);
                                }
                            }
                            | Ok(Ok(None)) => break Ok(()),
                            | Ok(Ok(Some(_))) => break Err("Bot stream exceeded the 64 KiB buffer limit".into()),
                            | _ => break Err("Bot stream stopped or became stale. Reconnect for a fresh snapshot.".into()),
                        }
                    }
                }
                | Ok(_) => Err("Bot did not return an event stream".into()),
                | Err(_) => Err("Bot connection failed or timed out. Verify the origin and network.".into()),
            }
        }
        | Err(error) => Err(error),
    }
}
fn origin(value: &str) -> Result<String, String> {
    Url::parse(value)
        .map_err(|_| "Enter an HTTPS bot origin, or HTTP loopback origin".to_string())
        .and_then(|url| {
            let invalid_bot_origin = value.len() > 2048
                || url.origin().ascii_serialization() != value
                || !(url.scheme() == "https" || (url.scheme() == "http" && is_loopback(&url)));
            if invalid_bot_origin {
                Err("Use only the exact HTTPS origin or HTTP loopback origin, without a path, query or credentials".into())
            } else {
                Ok(value.into())
            }
        })
}
/// A bot on this computer is reached directly, so its bearer credential never goes to a proxy.
fn policy(origin: &str) -> HttpPolicy {
    let policy = HttpPolicy::default().with_max_redirects(0).with_timeout(Duration::from_secs(900));
    if Url::parse(origin).is_ok_and(|url| is_loopback(&url)) {
        policy.without_proxy()
    } else {
        policy
    }
}
fn snapshot(text: &str) -> Result<Value, String> {
    serde_json::from_str::<Value>(text).map_err(|_| "Bot returned invalid state JSON".to_string()).and_then(|value| {
        let after = value.get("after").and_then(Value::as_str).filter(|value|value.len()<=128);
        let poll = value.get("poll_count").and_then(Value::as_u64);
        let processed = value.get("processed_count").and_then(Value::as_u64);
        let webhook = value.get("webhook");
        match (after, poll, processed, webhook) {
            | (Some(after), Some(poll), Some(processed), Some(webhook)) if webhook.get("ready").is_some_and(Value::is_boolean) && webhook.get("accepting").is_some_and(Value::is_boolean) && webhook.get("active_claims").and_then(Value::as_u64).is_some() => {
                Ok(json!({"after":after,"poll_count":poll,"processed_count":processed,"last_error":value.get("last_error").filter(|value|!value.is_null()).map(|_|"Bot operation failed; inspect bot logs"),"webhook":{"ready":webhook.get("ready"),"accepting":webhook.get("accepting"),"active_claims":webhook.get("active_claims")}}))
            },
            | _ => Err("Bot state does not match the supported observation contract".into()),
        }
    })
}

#[cfg(test)]
mod tests;
