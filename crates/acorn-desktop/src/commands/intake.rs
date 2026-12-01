//! Native configuration selection, immutable review identity and confirmed local batch application.
use super::ChatState;
use crate::credentials::{self, Kind, NativeStore, Scope};
use acorn_host::command::intake;
use secrecy::ExposeSecret;
use serde_json::{json, Value};
use std::{fs, path::PathBuf, sync::Mutex};
use tauri::{Manager, State};

pub(crate) mod candidate;
pub(crate) mod capture;
pub(crate) mod delivery;
pub(crate) mod graduation;

#[derive(Default)]
struct Cache {
    generation: u64,
    review: Option<Review>,
}
#[derive(Default)]
pub(crate) struct IntakeState(Mutex<Cache>);
struct Review {
    batch: String,
    config: PathBuf,
    id: u64,
    sha256: String,
}
impl IntakeState {
    fn retain(&self, mut value: Value, config: PathBuf, batch: String) -> Result<Value, String> {
        self.0.lock().map_err(|_| "Intake state unavailable".to_string()).and_then(|mut cache| {
            cache
                .generation
                .checked_add(1)
                .ok_or_else(|| "Intake generation limit reached".to_string())
                .and_then(|id| {
                    value
                        .get("sha256")
                        .and_then(Value::as_str)
                        .map(str::to_string)
                        .ok_or_else(|| "Inspection has no review digest".to_string())
                        .map(|sha256| {
                            cache.generation = id;
                            cache.review = Some(Review { batch, config, id, sha256 });
                            if let Some(fields) = value.as_object_mut() {
                                fields.insert("id".into(), json!(id));
                            }
                            value
                        })
                })
        })
    }
}
#[tauri::command]
pub(crate) async fn apply_intake(
    app: tauri::AppHandle,
    state: State<'_, ChatState>,
    intake_state: State<'_, IntakeState>,
    id: u64,
    sha256: String,
    consent: bool,
) -> Result<Value, String> {
    let ready = if consent {
        state.claim()
    } else {
        Err("Confirm the reviewed local project writes before applying".into())
    };
    match ready {
        | Ok(token) => {
            let review = intake_state
                .0
                .lock()
                .map_err(|_| "Intake state unavailable".to_string())
                .and_then(|mut cache| {
                    if cache.review.as_ref().is_some_and(|review| review.id == id && review.sha256 == sha256) {
                        cache.review.take().ok_or_else(|| "Inspection expired".into())
                    } else {
                        Err("Inspect and approve this exact batch before applying".into())
                    }
                });
            let result = match review {
                | Ok(review) => match app.path().resource_dir() {
                    | Ok(directory) => tauri::async_runtime::spawn_blocking(move || {
                        let companion = directory.join("companion").join(if cfg!(windows) { "acorn.exe" } else { "acorn" });
                        intake::apply(
                            &companion,
                            option_env!("ACORN_COMPANION_SHA256").unwrap_or(""),
                            &review.config,
                            &review.batch,
                            &review.sha256,
                            token,
                        )
                    })
                    .await
                    .map_err(|_| "Batch worker stopped; inspect the batch before retrying".to_string())
                    .and_then(core::convert::identity),
                    | Err(_) => Err("Cannot locate bundled companion".into()),
                },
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
pub(crate) async fn export_intake_review(
    app: tauri::AppHandle,
    state: State<'_, ChatState>,
    request: intake::remote::Request,
    consent: bool,
) -> Result<Option<Value>, String> {
    let ready = request.validate().and_then(|_| {
        if consent {
            state.claim()
        } else {
            Err("Authorize retrieval from this GitLab origin and selected operation database access".into())
        }
    });
    match ready {
        | Ok(token) => {
            let config = rfd::AsyncFileDialog::new()
                .set_title("Select the ACRE configuration used for remote admission")
                .add_filter("ACRE configuration", &["json", "jsonc", "ron", "yaml", "yml"])
                .pick_file()
                .await;
            let selection = match config {
                | None => None,
                | Some(config) => rfd::AsyncFileDialog::new()
                    .set_title("Select the existing intake operation database")
                    .add_filter("SQLite database", &["db", "sqlite", "sqlite3"])
                    .pick_file()
                    .await
                    .map(|database| (config, database)),
            };
            let result = match selection {
                | None => Ok(None),
                | Some((config, database)) => match app.path().resource_dir() {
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
                            intake::remote::export(
                                &companion,
                                option_env!("ACORN_COMPANION_SHA256").unwrap_or(""),
                                &request,
                                config.path(),
                                database.path(),
                                secret.expose_secret(),
                                token,
                            )
                        })
                    })
                    .await
                    .map_err(|_| "Remote intake review worker stopped".to_string())
                    .and_then(core::convert::identity)
                    .map(Some),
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
#[tauri::command]
pub(crate) async fn inspect_intake(
    app: tauri::AppHandle,
    state: State<'_, ChatState>,
    intake_state: State<'_, IntakeState>,
    batch_id: String,
) -> Result<Option<Value>, String> {
    let ready = intake::validate_batch(&batch_id).and_then(|()| state.claim());
    match ready {
        | Ok(token) => {
            let selected = rfd::AsyncFileDialog::new()
                .set_title("Select the ACRE configuration used to stage this batch")
                .add_filter("ACRE configuration", &["json", "jsonc", "ron", "yaml", "yml"])
                .pick_file()
                .await;
            let captured = batch_id.clone();
            let result = match selected {
                | None => Ok(None),
                | Some(file) => match app.path().resource_dir() {
                    | Ok(directory) => tauri::async_runtime::spawn_blocking(move || {
                        let companion = directory.join("companion").join(if cfg!(windows) { "acorn.exe" } else { "acorn" });
                        fs::canonicalize(file.path())
                            .map_err(|_| "Cannot resolve selected configuration".to_string())
                            .and_then(|config| {
                                intake::inspect(&companion, option_env!("ACORN_COMPANION_SHA256").unwrap_or(""), &config, &batch_id, token)
                                    .map(|value| (value, config))
                            })
                    })
                    .await
                    .map_err(|_| "Intake inspection worker stopped".to_string())
                    .and_then(core::convert::identity)
                    .map(Some),
                    | Err(_) => Err("Cannot locate the bundled companion".into()),
                },
            }
            .and_then(|selected| match selected {
                | None => Ok(None),
                | Some((value, config)) => intake_state.retain(value, config, captured).map(Some),
            });
            if let Ok(mut active) = state.0.lock() {
                *active = None;
            }
            result
        }
        | Err(why) => Err(why),
    }
}
#[tauri::command]
pub(crate) async fn stage_intake(
    app: tauri::AppHandle,
    state: State<'_, ChatState>,
    intake_state: State<'_, IntakeState>,
    consent: bool,
) -> Result<Option<Value>, String> {
    let ready = if consent {
        state.claim()
    } else {
        Err("Confirm creation of local intake review records before staging".into())
    };
    match ready {
        | Ok(token) => {
            let configuration = rfd::AsyncFileDialog::new()
                .set_title("Select the ACRE configuration for this batch")
                .add_filter("ACRE configuration", &["json", "jsonc", "ron", "yaml", "yml"])
                .pick_file()
                .await;
            let selected = match configuration {
                | None => None,
                | Some(config) => rfd::AsyncFileDialog::new()
                    .set_title("Select the durable JSONL intake source")
                    .add_filter("JSON lines", &["jsonl", "ndjson"])
                    .pick_file()
                    .await
                    .map(|source| (config, source)),
            };
            let result = match selected {
                | None => Ok(None),
                | Some((config, source)) => match app.path().resource_dir() {
                    | Ok(directory) => tauri::async_runtime::spawn_blocking(move || {
                        let companion = directory.join("companion").join(if cfg!(windows) { "acorn.exe" } else { "acorn" });
                        fs::canonicalize(config.path())
                            .map_err(|_| "Cannot resolve selected configuration".to_string())
                            .and_then(|config| {
                                intake::stage(
                                    &companion,
                                    option_env!("ACORN_COMPANION_SHA256").unwrap_or(""),
                                    &config,
                                    source.path(),
                                    token,
                                )
                                .map(|value| (value, config))
                            })
                    })
                    .await
                    .map_err(|_| "Staging worker stopped; local review records may exist".to_string())
                    .and_then(core::convert::identity)
                    .map(Some),
                    | Err(_) => Err("Cannot locate the bundled companion".into()),
                },
            }
            .and_then(|selected| match selected {
                | None => Ok(None),
                | Some((value, config)) => value
                    .get("batch_id")
                    .and_then(Value::as_str)
                    .map(str::to_string)
                    .ok_or_else(|| "Staging review has no batch ID".to_string())
                    .and_then(|batch| intake_state.retain(value, config, batch))
                    .map(Some),
            });
            if let Ok(mut active) = state.0.lock() {
                *active = None;
            }
            result
        }
        | Err(why) => Err(why),
    }
}
#[tauri::command]
pub(crate) async fn stage_remote_intake(
    app: tauri::AppHandle,
    state: State<'_, ChatState>,
    intake_state: State<'_, IntakeState>,
    request: intake::remote::StageRequest,
    consent: bool,
) -> Result<Option<Value>, String> {
    let ready = request.validate().and_then(|_| {
        if consent {
            state.claim()
        } else {
            Err("Authorize this exact GitLab source and local snapshot/review writes".into())
        }
    });
    match ready {
        | Ok(token) => {
            let selected = rfd::AsyncFileDialog::new()
                .set_title("Select the ACRE configuration with local project destinations")
                .add_filter("ACRE configuration", &["json", "jsonc", "ron", "yaml", "yml"])
                .pick_file()
                .await;
            let result = match selected {
                | None => Ok(None),
                | Some(config) => match app.path().resource_dir() {
                    | Ok(directory) => tauri::async_runtime::spawn_blocking(move || {
                        fs::canonicalize(config.path())
                            .map_err(|_| "Cannot resolve selected configuration".to_string())
                            .and_then(|config| {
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
                                    intake::remote::stage(
                                        &companion,
                                        option_env!("ACORN_COMPANION_SHA256").unwrap_or(""),
                                        &request,
                                        &config,
                                        secret.expose_secret(),
                                        token,
                                    )
                                    .map(|value| (value, config))
                                })
                            })
                    })
                    .await
                    .map_err(|_| "Remote staging worker stopped; captured sources or review records may exist".to_string())
                    .and_then(core::convert::identity)
                    .map(Some),
                    | Err(_) => Err("Cannot locate the bundled companion".into()),
                },
            }
            .and_then(|selected| match selected {
                | None => Ok(None),
                | Some((value, config)) => value
                    .get("batch_id")
                    .and_then(Value::as_str)
                    .map(str::to_string)
                    .ok_or_else(|| "Staging review has no batch ID".to_string())
                    .and_then(|batch| intake_state.retain(value, config, batch))
                    .map(Some),
            });
            if let Ok(mut active) = state.0.lock() {
                *active = None;
            }
            result
        }
        | Err(why) => Err(why),
    }
}
