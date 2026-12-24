//! Exact remote-document capture: public files for the page, and offline discovery with native-only GitLab credentials.
use super::ChatState;
use crate::credentials::{self, Kind, NativeStore, Scope};
use acorn_cmd::CancellationToken;
use acorn_host::command::{local::remote, verify};
use secrecy::ExposeSecret;
use serde_json::Value;
use std::sync::Mutex;
use tauri::{Manager, State};

#[derive(Default)]
struct Fetches {
    active: Option<(u64, CancellationToken)>,
    /// The last fetch cancelled while it was not running, in case its start is still on the way.
    cancelled: Option<u64>,
}
/// The page's current file fetch, by the random number the page gave it.
#[derive(Default)]
pub(crate) struct FetchState(Mutex<Fetches>);
impl FetchState {
    /// Cancel the numbered fetch, even if it has not started yet, leaving any other fetch running.
    pub(super) fn cancel(&self, id: u64) {
        if let Ok(mut fetches) = self.0.lock() {
            match &fetches.active {
                | Some((current, token)) if *current == id => token.cancel(),
                | _ => fetches.cancelled = Some(id),
            }
        }
    }
    /// Forget the numbered fetch once it settles.
    pub(super) fn finish(&self, id: u64) {
        if let Ok(mut fetches) = self.0.lock() {
            fetches.active.take_if(|(current, _)| *current == id);
        }
    }
    /// Make this the current fetch and cancel the one it replaces, unless this one is already cancelled.
    pub(super) fn start(&self, id: u64) -> Result<CancellationToken, String> {
        self.0
            .lock()
            .map_err(|_| "File fetch state is unavailable".to_string())
            .and_then(|mut fetches| {
                if fetches.cancelled == Some(id) {
                    Err("Remote document fetch cancelled".into())
                } else {
                    let token = CancellationToken::new();
                    if let Some((_, previous)) = fetches.active.replace((id, token.clone())) {
                        previous.cancel();
                    }
                    Ok(token)
                }
            })
    }
}
#[tauri::command]
pub(crate) fn cancel_fetch(state: State<'_, FetchState>, id: u64) {
    state.cancel(id);
}
/// Fetch one public HTTPS file the user entered, without credentials or redirects.
#[tauri::command]
pub(crate) async fn fetch_file(state: State<'_, FetchState>, id: u64, url: String) -> Result<Value, String> {
    let request = remote::Request {
        consent: true,
        format: remote::Format::Txt,
        offline: false,
        profile: None,
        url,
    };
    match state.start(id) {
        | Ok(token) => {
            let result = remote::capture(&request, None, token).await.map(|document| document.encoded());
            state.finish(id);
            result
        }
        | Err(why) => Err(why),
    }
}
#[tauri::command]
pub(crate) async fn gather_remote(app: tauri::AppHandle, state: State<'_, ChatState>, request: remote::Request) -> Result<Value, String> {
    let claimed = request.validate().and_then(|origin| {
        state
            .0
            .lock()
            .map_err(|_| "Operation state unavailable".to_string())
            .and_then(|mut active| {
                if active.is_some() {
                    Err("Another native operation is already running".into())
                } else {
                    let token = CancellationToken::new();
                    *active = Some(token.clone());
                    Ok((origin, token))
                }
            })
    });
    match claimed {
        | Ok((origin, token)) => {
            let result = match app.path().resource_dir() {
                | Ok(directory) => {
                    let companion = directory.join("companion").join(if cfg!(windows) { "acorn.exe" } else { "acorn" });
                    let cancellation = token.clone();
                    let profile = request.profile.clone();
                    let prepared = tauri::async_runtime::spawn_blocking(move || {
                        verify(&companion, option_env!("ACORN_COMPANION_SHA256").unwrap_or(""), cancellation)
                            .and_then(|_| match profile {
                                | Some(profile) => credentials::load(
                                    &NativeStore,
                                    Scope {
                                        kind: Kind::Gitlab,
                                        origin,
                                        profile,
                                    },
                                )
                                .map(Some),
                                | None => Ok(None),
                            })
                            .map(|secret| (companion, secret))
                    })
                    .await
                    .map_err(|_| "Cannot prepare remote discovery".to_string())
                    .and_then(core::convert::identity);
                    match prepared {
                        | Ok((companion, secret)) => {
                            match remote::capture(&request, secret.as_ref().map(ExposeSecret::expose_secret), token.clone()).await {
                                | Ok(document) => {
                                    let digest = option_env!("ACORN_COMPANION_SHA256").unwrap_or("");
                                    let gathering = move || remote::gather(&companion, digest, &request, &document.bytes, token);
                                    tauri::async_runtime::spawn_blocking(gathering)
                                        .await
                                        .map_err(|_| "Document discovery stopped; no report was saved".to_string())
                                        .and_then(core::convert::identity)
                                }
                                | Err(why) => Err(why),
                            }
                        }
                        | Err(why) => Err(why),
                    }
                }
                | Err(_) => Err("Cannot locate bundled companion".into()),
            };
            if let Ok(mut active) = state.0.lock() {
                *active = None;
            }
            result
        }
        | Err(why) => Err(why),
    }
}
