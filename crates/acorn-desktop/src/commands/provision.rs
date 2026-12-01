//! Native destination authority for explicitly requested integration bundles.
use super::ChatState;
use crate::credentials::{self, Kind, NativeStore, Scope};
use acorn_cmd::CancellationToken;
use acorn_host::command::provision;
use secrecy::ExposeSecret;
use serde_json::Value;
use tauri::{Manager, State};

pub(crate) mod bot;

#[tauri::command]
pub(crate) async fn provision_runner(
    app: tauri::AppHandle,
    state: State<'_, ChatState>,
    request: provision::runner::Request,
    preview: bool,
) -> Result<Value, String> {
    if preview {
        request.preview()
    } else {
        let prepared = request.validate().and_then(|_| {
            if !request.consent {
                Err("Review and authorize the displayed runner plan".into())
            } else {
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
                            Ok(token)
                        }
                    })
            }
        });
        match prepared {
            | Ok(cancellation) => {
                let result = match app.path().resource_dir() {
                    | Ok(directory) => tauri::async_runtime::spawn_blocking(move || {
                        credentials::load(
                            &NativeStore,
                            Scope {
                                kind: Kind::Gitlab,
                                origin: request.origin.clone(),
                                profile: request.profile.clone(),
                            },
                        )
                        .and_then(|secret| {
                            let companion = directory.join("companion").join(if cfg!(windows) { "acorn.exe" } else { "acorn" });
                            provision::runner::run(
                                &companion,
                                option_env!("ACORN_COMPANION_SHA256").unwrap_or(""),
                                &request,
                                secret.expose_secret(),
                                cancellation,
                            )
                        })
                    })
                    .await
                    .map_err(|_| "Runner setup worker stopped; inspect GitLab and Docker before retrying".to_string())
                    .and_then(core::convert::identity),
                    | Err(_) => Err("Cannot locate the bundled companion".into()),
                };
                if let Ok(mut active) = state.0.lock() {
                    *active = None;
                }
                result
            }
            | Err(why) => Err(why),
        }
    }
}
#[tauri::command]
pub(crate) async fn save_mcp_bundle(app: tauri::AppHandle, state: State<'_, ChatState>, consent: bool) -> Result<Option<Value>, String> {
    let prepared = if consent {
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
                    Ok(token)
                }
            })
    } else {
        Err("Review the bundle manifest and confirm packaging the companion".into())
    };
    match prepared {
        | Ok(token) => {
            let selected = rfd::AsyncFileDialog::new()
                .set_title("Save platform-specific ACORN MCP bundle")
                .set_file_name("acorn.mcpb")
                .add_filter("MCP bundle", &["mcpb"])
                .save_file()
                .await;
            let result = match selected {
                | None => Ok(None),
                | Some(file) => match app.path().resource_dir() {
                    | Ok(directory) => tauri::async_runtime::spawn_blocking(move || {
                        let companion = directory.join("companion").join(if cfg!(windows) { "acorn.exe" } else { "acorn" });
                        provision::save_mcp_bundle(&companion, option_env!("ACORN_COMPANION_SHA256").unwrap_or(""), file.path(), token).map(Some)
                    })
                    .await
                    .map_err(|_| "Bundle worker stopped".to_string())
                    .and_then(core::convert::identity),
                    | Err(_) => Err("Cannot locate the bundled companion".into()),
                },
            };
            if let Ok(mut active) = state.0.lock() {
                *active = None;
            }
            result
        }
        | Err(why) => Err(why),
    }
}
