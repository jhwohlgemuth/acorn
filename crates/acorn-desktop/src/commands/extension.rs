//! One-use native script selection and separate trust confirmation for host automation.
pub(crate) mod effects;
use super::ChatState;
use acorn_host::command::extension::automation::{self, Selection};
use serde::Deserialize;
use serde_json::Value;
use std::sync::Mutex;
use tauri::{Manager, State};

#[derive(Default)]
pub(crate) struct AutomationState(Mutex<Option<Selection>>);
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct RunRequest {
    arguments: Vec<String>,
    consent: bool,
    sha256: String,
}
#[tauri::command]
pub(crate) async fn run_automation(
    app: tauri::AppHandle,
    state: State<'_, ChatState>,
    selection: State<'_, AutomationState>,
    request: RunRequest,
) -> Result<Option<Value>, String> {
    let prepared = state.claim();
    match prepared {
        | Ok(token) => {
            let selected = selection
                .0
                .lock()
                .map_err(|_| "Script selection unavailable".to_string())
                .and_then(|mut selected| {
                    selected
                        .as_ref()
                        .ok_or_else(|| "Select and review a local automation script first".to_string())
                        .and_then(|value| value.validate(&request.sha256, &request.arguments, request.consent))
                        .and_then(|()| selected.take().ok_or_else(|| "Script selection unavailable".to_string()))
                });
            let result = match selected {
                | Ok(selected) => {
                    let preview = selected.preview();
                    let confirmation = format!("Run {}?\nSHA-256: {}\nArguments: {}\n\nThis trusted script can write files and run programs with your account's permissions, including network access. It runs from a private temporary workspace. Cancellation cannot undo completed effects.", preview.get("name").and_then(Value::as_str).unwrap_or_default(), request.sha256, serde_json::to_string(&request.arguments).unwrap_or_default());
                    let approved = rfd::AsyncMessageDialog::new()
                        .set_title("Trust local automation")
                        .set_description(confirmation)
                        .set_level(rfd::MessageLevel::Warning)
                        .set_buttons(rfd::MessageButtons::OkCancel)
                        .show()
                        .await;
                    if approved != rfd::MessageDialogResult::Ok || token.is_cancelled() {
                        Ok(None)
                    } else {
                        match app.path().resource_dir() {
                            | Ok(directory) => tauri::async_runtime::spawn_blocking(move || {
                                let companion = directory.join("companion").join(if cfg!(windows) { "acorn.exe" } else { "acorn" });
                                automation::run(
                                    &companion,
                                    option_env!("ACORN_COMPANION_SHA256").unwrap_or(""),
                                    &selected,
                                    &request.arguments,
                                    token,
                                )
                                .map(Some)
                            })
                            .await
                            .map_err(|_| "Automation worker stopped; completed effects may persist".to_string())
                            .and_then(core::convert::identity),
                            | Err(_) => Err("Cannot locate bundled companion".into()),
                        }
                    }
                }
                | Err(why) => Err(why),
            };
            if let Ok(mut active) = state.0.lock() {
                *active = None;
            }
            result
        }
        | Err(why) => Err(why),
    }
}
#[tauri::command]
pub(crate) async fn select_automation(state: State<'_, ChatState>, selection: State<'_, AutomationState>) -> Result<Option<Value>, String> {
    match state.claim() {
        | Ok(token) => {
            if let Ok(mut selected) = selection.0.lock() {
                *selected = None;
            }
            let selected = rfd::AsyncFileDialog::new()
                .set_title("Select trusted local automation for source review")
                .add_filter("Rhai source", &["rhai"])
                .pick_file()
                .await;
            let result = match selected {
                | None => Ok(None),
                | Some(file) => {
                    let path = file.path().to_path_buf();
                    tauri::async_runtime::spawn_blocking(move || Selection::read(&path))
                        .await
                        .map_err(|_| "Script selection worker stopped".to_string())
                        .and_then(core::convert::identity)
                        .and_then(|selected| {
                            if token.is_cancelled() {
                                Ok(None)
                            } else {
                                selection
                                    .0
                                    .lock()
                                    .map_err(|_| "Script selection unavailable".to_string())
                                    .map(|mut current| {
                                        let preview = selected.preview();
                                        *current = Some(selected);
                                        Some(preview)
                                    })
                            }
                        })
                }
            };
            if let Ok(mut active) = state.0.lock() {
                *active = None;
            }
            result
        }
        | Err(why) => Err(why),
    }
}
