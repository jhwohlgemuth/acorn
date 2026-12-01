//! Native model selection and offline configuration staging.
use super::ChatState;
use acorn_cmd::CancellationToken;
use acorn_host::command::model::{self, metadata, Target};
use serde_json::Value;
use std::sync::Mutex;
use tauri::{Manager, State};

pub(crate) mod setup;

#[derive(Default)]
pub(crate) struct MetadataState(Mutex<Option<metadata::Request>>);
#[tauri::command]
pub(crate) async fn model_metadata(
    app: tauri::AppHandle,
    state: State<'_, ChatState>,
    metadata_state: State<'_, MetadataState>,
    request: metadata::Request,
    import: bool,
    consent: bool,
) -> Result<Value, String> {
    let prepared = request.validate().and_then(|()| {
        if !consent {
            Err("Confirm this metadata request".into())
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
            let reviewed = metadata_state
                .0
                .lock()
                .map_err(|_| "Metadata preview state unavailable".to_string())
                .and_then(|mut selected| {
                    if import && selected.as_ref() != Some(&request) {
                        Err("Preview this exact repository and revision before importing".into())
                    } else {
                        *selected = None;
                        Ok(())
                    }
                });
            let captured = request.clone();
            let result = match reviewed {
                | Ok(()) => match app.path().resource_dir() {
                    | Ok(directory) => tauri::async_runtime::spawn_blocking(move || {
                        let companion = directory.join("companion").join(if cfg!(windows) { "acorn.exe" } else { "acorn" });
                        metadata::run(
                            &companion,
                            option_env!("ACORN_COMPANION_SHA256").unwrap_or(""),
                            &request,
                            import,
                            true,
                            cancellation,
                        )
                    })
                    .await
                    .map_err(|_| "Metadata worker stopped".to_string())
                    .and_then(core::convert::identity),
                    | Err(_) => Err("Cannot locate bundled companion".into()),
                },
                | Err(why) => Err(why),
            };
            if !import && result.is_ok() {
                if let Ok(mut selected) = metadata_state.0.lock() {
                    *selected = Some(captured);
                }
            }
            if let Ok(mut active) = state.0.lock() {
                *active = None;
            }
            result
        }
        | Err(why) => Err(why),
    }
}
#[tauri::command]
pub(crate) async fn prepare_model_config(app: tauri::AppHandle, state: State<'_, ChatState>, target: Target) -> Result<Option<Value>, String> {
    let prepared = state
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
        });
    match prepared {
        | Ok(token) => {
            let selection = rfd::AsyncFileDialog::new()
                .set_title("Select existing GGUF models for configuration")
                .add_filter("GGUF model", &["gguf"])
                .pick_files()
                .await;
            let result = match selection {
                | None => Ok(None),
                | Some(files) => match app.path().resource_dir() {
                    | Ok(directory) => tauri::async_runtime::spawn_blocking(move || {
                        let companion = directory.join("companion").join(if cfg!(windows) { "acorn.exe" } else { "acorn" });
                        let paths = files.iter().map(|file| file.path().to_path_buf()).collect::<Vec<_>>();
                        model::prepare_existing(
                            &companion,
                            option_env!("ACORN_COMPANION_SHA256").unwrap_or(""),
                            target,
                            &paths,
                            None,
                            token,
                        )
                        .map(Some)
                    })
                    .await
                    .map_err(|_| "Model configuration worker stopped".to_string())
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
