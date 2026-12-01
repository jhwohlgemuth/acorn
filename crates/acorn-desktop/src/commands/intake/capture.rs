//! Native retained source and protected credential authority for reviewed remote intake.
use super::super::ChatState;
use crate::credentials::{self, Kind, NativeStore, Scope};
use acorn_host::command::intake::capture::{Prepared, Source};
use secrecy::ExposeSecret;
use serde::Deserialize;
use serde_json::{json, Value};
use std::sync::Mutex;
use tauri::{Manager, State};

#[derive(Deserialize)]
#[serde(tag = "action", rename_all = "lowercase", deny_unknown_fields)]
pub(crate) enum Request {
    Select { source: Source, profile: String },
    Capture { id: u64, consent: bool },
    Admit { id: u64, ids: Vec<String>, consent: bool },
    Discard,
}
#[derive(Default)]
struct Cache {
    generation: u64,
    review: Option<Review>,
}
#[derive(Default)]
pub(crate) struct CaptureState(Mutex<Cache>);
struct Review {
    id: u64,
    prepared: Prepared,
    scope: Scope,
}
impl CaptureState {
    fn retain(&self, prepared: Prepared, scope: Scope) -> Result<Value, String> {
        self.0.lock().map_err(|_| "Intake review unavailable".to_string()).and_then(|mut cache| {
            cache
                .generation
                .checked_add(1)
                .ok_or_else(|| "Intake review generation exhausted".to_string())
                .map(|id| {
                    let value = json!({"id":id,"scope":scope,"view":prepared.view()});
                    cache.generation = id;
                    cache.review = Some(Review { id, prepared, scope });
                    value
                })
        })
    }
    fn take(&self, id: u64, consent: bool) -> Result<Review, String> {
        if !consent {
            Err("Confirm this exact capture or admission before proceeding".into())
        } else {
            self.0.lock().map_err(|_| "Intake review unavailable".to_string()).and_then(|mut cache| {
                if cache.review.as_ref().is_some_and(|review| review.id == id) {
                    cache.review.take().ok_or_else(|| "Intake review expired".into())
                } else {
                    Err("Select and review the source again".into())
                }
            })
        }
    }
}
#[tauri::command]
pub(crate) async fn reviewed_intake(
    app: tauri::AppHandle,
    active: State<'_, ChatState>,
    state: State<'_, CaptureState>,
    request: Request,
) -> Result<Value, String> {
    match active.claim() {
        | Ok(token) => {
            let result = match app.path().resource_dir() {
                | Ok(directory) => {
                    let companion = directory.join("companion").join(if cfg!(windows) { "acorn.exe" } else { "acorn" });
                    let digest = option_env!("ACORN_COMPANION_SHA256").unwrap_or("");
                    match request {
                        | Request::Discard => state.0.lock().map_err(|_| "Intake review unavailable".into()).map(|mut cache| {
                            cache.review = None;
                            Value::Null
                        }),
                        | Request::Select { source, profile } => {
                            let ready = state
                                .0
                                .lock()
                                .map_err(|_| "Intake review unavailable".to_string())
                                .map(|mut cache| cache.review = None)
                                .and_then(|()| {
                                    Scope {
                                        kind: Kind::Gitlab,
                                        origin: source.origin.clone(),
                                        profile,
                                    }
                                    .normalized()
                                });
                            match ready {
                                | Ok(scope) => {
                                    let config = rfd::AsyncFileDialog::new()
                                        .set_title("Select ACRE remote intake configuration")
                                        .add_filter("ACRE configuration", &["json", "jsonc", "yaml", "yml"])
                                        .pick_file()
                                        .await;
                                    let selected = match config {
                                        | None => None,
                                        | Some(config) => rfd::AsyncFileDialog::new()
                                            .set_title("Select the existing operation database")
                                            .pick_file()
                                            .await
                                            .map(|database| (config, database)),
                                    };
                                    match selected {
                                        | None => Ok(Value::Null),
                                        | Some((config, database)) => tauri::async_runtime::spawn_blocking(move || {
                                            Prepared::select(&companion, digest, config.path(), database.path(), source, token)
                                        })
                                        .await
                                        .map_err(|_| "Intake source inspection stopped".to_string())
                                        .and_then(core::convert::identity)
                                        .and_then(|prepared| state.retain(prepared, scope)),
                                    }
                                }
                                | Err(why) => Err(why),
                            }
                        }
                        | Request::Capture { id, consent } => match state.take(id, consent) {
                            | Ok(mut review) => tauri::async_runtime::spawn_blocking(move || {
                                credentials::load(&NativeStore, review.scope.clone())
                                    .and_then(|secret| review.prepared.capture(&companion, digest, secret.expose_secret(), token))
                                    .map(|_| review)
                            })
                            .await
                            .map_err(|_| "Intake capture stopped; nothing admitted".to_string())
                            .and_then(core::convert::identity)
                            .and_then(|review| state.retain(review.prepared, review.scope)),
                            | Err(why) => Err(why),
                        },
                        | Request::Admit { id, ids, consent } => match state.take(id, consent) {
                            | Ok(review) => tauri::async_runtime::spawn_blocking(move || review.prepared.admit(&companion, digest, &ids, token))
                                .await
                                .map_err(|_| "Intake admission stopped; inspect the operation queue".to_string())
                                .and_then(core::convert::identity),
                            | Err(why) => Err(why),
                        },
                    }
                }
                | Err(_) => Err("Cannot locate bundled companion".into()),
            };
            if let Ok(mut active) = active.0.lock() {
                *active = None;
            }
            result
        }
        | Err(why) => Err(why),
    }
}
