//! Exact remote-document capture and offline discovery with native-only GitLab credentials.
use super::ChatState;
use crate::credentials::{self, Kind, NativeStore, Scope};
use acorn_cmd::CancellationToken;
use acorn_host::command::{local::remote, verify};
use secrecy::ExposeSecret;
use serde_json::Value;
use tauri::{Manager, State};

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
                                | Ok(bytes) => tauri::async_runtime::spawn_blocking(move || {
                                    remote::gather(&companion, option_env!("ACORN_COMPANION_SHA256").unwrap_or(""), &request, &bytes, token)
                                })
                                .await
                                .map_err(|_| "Document discovery stopped; no report was saved".to_string())
                                .and_then(core::convert::identity),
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
