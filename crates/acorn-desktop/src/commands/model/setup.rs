//! Native selection and one-use authority for reviewed client configuration updates.
use super::super::ChatState;
use acorn_cmd::CancellationToken;
use acorn_host::command::model::{review::Prepared, Target};
use serde::Deserialize;
use serde_json::Value;
use std::sync::Mutex;
use tauri::{Manager, State};

/// Exact reviewed model setup action; paths and proposed replacement remain native.
#[derive(Deserialize)]
#[serde(tag = "action", rename_all = "lowercase", deny_unknown_fields)]
pub(crate) enum Request {
    Apply { review: String, consent: bool },
    Discard,
    Preview { target: Target },
}
/// At most one native-retained settings replacement.
#[derive(Default)]
pub(crate) struct SetupState(Mutex<Option<Prepared>>);
/// Preview or apply an exact native-selected configuration merge without starting inference.
#[tauri::command]
pub(crate) async fn review_model_config(
    app: tauri::AppHandle,
    active: State<'_, ChatState>,
    state: State<'_, SetupState>,
    request: Request,
) -> Result<Option<Value>, String> {
    let ready = active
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
    match ready {
        | Ok(token) => {
            let result = match request {
                | Request::Discard => state.0.lock().map_err(|_| "Configuration review unavailable".into()).map(|mut retained| {
                    *retained = None;
                    None
                }),
                | Request::Apply { review, consent } => {
                    let selected = if !consent {
                        Err("Confirm the reviewed settings update".into())
                    } else {
                        state
                            .0
                            .lock()
                            .map_err(|_| "Configuration review unavailable".to_string())
                            .and_then(|mut retained| retained.take().ok_or_else(|| "Preview the existing settings first".into()))
                    };
                    match selected {
                        | Ok(prepared) => tauri::async_runtime::spawn_blocking(move || prepared.apply(&review, true, token))
                            .await
                            .map_err(|_| "Settings worker stopped; inspect the selected file and backup".to_string())
                            .and_then(core::convert::identity)
                            .map(Some),
                        | Err(why) => Err(why),
                    }
                }
                | Request::Preview { target } => {
                    let reset = state
                        .0
                        .lock()
                        .map_err(|_| "Configuration review unavailable".to_string())
                        .map(|mut retained| *retained = None);
                    match reset {
                        | Ok(()) => {
                            let models = rfd::AsyncFileDialog::new()
                                .set_title("Select existing GGUF models")
                                .add_filter("GGUF model", &["gguf"])
                                .pick_files()
                                .await;
                            let selection = match models {
                                | None => None,
                                | Some(models) => rfd::AsyncFileDialog::new()
                                    .set_title("Select the existing client settings to review")
                                    .add_filter("Client settings", &["json", "jsonc", "yaml", "yml"])
                                    .pick_file()
                                    .await
                                    .map(|settings| (models, settings)),
                            };
                            match selection {
                                | None => Ok(None),
                                | Some((models, settings)) => match app.path().resource_dir() {
                                    | Ok(directory) => tauri::async_runtime::spawn_blocking(move || {
                                        let companion = directory.join("companion").join(if cfg!(windows) { "acorn.exe" } else { "acorn" });
                                        let models = models.iter().map(|model| model.path().to_path_buf()).collect::<Vec<_>>();
                                        Prepared::preview(
                                            &companion,
                                            option_env!("ACORN_COMPANION_SHA256").unwrap_or(""),
                                            target,
                                            &models,
                                            settings.path(),
                                            token,
                                        )
                                    })
                                    .await
                                    .map_err(|_| "Configuration preview stopped; original settings unchanged".to_string())
                                    .and_then(core::convert::identity)
                                    .and_then(|prepared| {
                                        state
                                            .0
                                            .lock()
                                            .map_err(|_| "Configuration review unavailable".to_string())
                                            .map(|mut retained| {
                                                let value = prepared.view();
                                                *retained = Some(prepared);
                                                Some(value)
                                            })
                                    }),
                                    | Err(_) => Err("Cannot locate bundled companion".into()),
                                },
                            }
                        }
                        | Err(why) => Err(why),
                    }
                }
            };
            if let Ok(mut active) = active.0.lock() {
                *active = None;
            }
            result
        }
        | Err(why) => Err(why),
    }
}
