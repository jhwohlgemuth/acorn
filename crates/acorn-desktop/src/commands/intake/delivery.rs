//! Native-selected callback files and protected exact-origin URL authority.
use super::super::ChatState;
use crate::credentials::{self, Kind, NativeStore, Scope};
use acorn_host::command::intake::delivery::{self, Prepared};
use secrecy::ExposeSecret;
use serde_json::{json, Value};
use std::sync::Mutex;
use tauri::{Manager, State};

#[derive(Default)]
struct Cache {
    generation: u64,
    review: Option<Review>,
}
#[derive(Default)]
pub(crate) struct DeliveryState(Mutex<Cache>);
struct Review {
    id: u64,
    prepared: Prepared,
    scope: Scope,
}
#[tauri::command]
pub(crate) async fn preview_delivery(
    app: tauri::AppHandle,
    active: State<'_, ChatState>,
    state: State<'_, DeliveryState>,
    credential_scope: Scope,
) -> Result<Option<Value>, String> {
    let ready = scope(credential_scope).and_then(|scope| active.claim().map(|token| (scope, token)));
    match ready {
        | Ok((scope, token)) => {
            let config = rfd::AsyncFileDialog::new()
                .set_title("Select the original ACRE callback configuration")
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
            let retained_scope = scope.clone();
            let result = match selected {
                | None => Ok(None),
                | Some((config, database)) => match app.path().resource_dir() {
                    | Ok(directory) => tauri::async_runtime::spawn_blocking(move || {
                        credentials::load(&NativeStore, scope.clone()).and_then(|secret| {
                            delivery::validate_url(secret.expose_secret(), &scope.origin).and_then(|()| {
                                let companion = directory.join("companion").join(if cfg!(windows) { "acorn.exe" } else { "acorn" });
                                Prepared::preview(
                                    &companion,
                                    option_env!("ACORN_COMPANION_SHA256").unwrap_or(""),
                                    config.path(),
                                    database.path(),
                                    secret.expose_secret(),
                                    token,
                                )
                            })
                        })
                    })
                    .await
                    .map_err(|_| "Callback preview worker stopped".to_string())
                    .and_then(core::convert::identity)
                    .map(Some),
                    | Err(_) => Err("Cannot locate bundled companion".into()),
                },
            }
            .and_then(|prepared| match prepared {
                | None => Ok(None),
                | Some(prepared) => state
                    .0
                    .lock()
                    .map_err(|_| "Callback review state unavailable".to_string())
                    .and_then(|mut cache| {
                        cache
                            .generation
                            .checked_add(1)
                            .ok_or_else(|| "Callback review generation limit reached".to_string())
                            .map(|id| {
                                let result = json!({"id":id,"review":prepared.as_ref(),"scope":retained_scope});
                                cache.generation = id;
                                cache.review = Some(Review {
                                    id,
                                    prepared,
                                    scope: retained_scope,
                                });
                                Some(result)
                            })
                    }),
            });
            if let Ok(mut active) = active.0.lock() {
                *active = None;
            }
            result
        }
        | Err(why) => Err(why),
    }
}
fn scope(scope: Scope) -> Result<Scope, String> {
    if scope.kind != Kind::Callback {
        Err("Choose a Callback URL credential profile".into())
    } else {
        scope.normalized()
    }
}
#[tauri::command]
pub(crate) async fn send_delivery(
    app: tauri::AppHandle,
    active: State<'_, ChatState>,
    state: State<'_, DeliveryState>,
    id: u64,
    callback_ids: Vec<String>,
    consent: bool,
) -> Result<Value, String> {
    let ready = if consent {
        active.claim()
    } else {
        Err("Confirm the exact reviewed callback selection before sending".into())
    };
    match ready {
        | Ok(token) => {
            let retained = state
                .0
                .lock()
                .map_err(|_| "Callback review state unavailable".to_string())
                .and_then(|mut cache| {
                    if cache.review.as_ref().is_some_and(|review| review.id == id) {
                        cache.review.take().ok_or_else(|| "Callback review expired".into())
                    } else {
                        Err("Preview this exact callback selection again".into())
                    }
                });
            let result = match retained {
                | Ok(review) => match app.path().resource_dir() {
                    | Ok(directory) => tauri::async_runtime::spawn_blocking(move || {
                        credentials::load(&NativeStore, review.scope.clone()).and_then(|secret| {
                            delivery::validate_url(secret.expose_secret(), &review.scope.origin).and_then(|()| {
                                let companion = directory.join("companion").join(if cfg!(windows) { "acorn.exe" } else { "acorn" });
                                review.prepared.send(
                                    &companion,
                                    option_env!("ACORN_COMPANION_SHA256").unwrap_or(""),
                                    secret.expose_secret(),
                                    &callback_ids,
                                    token,
                                )
                            })
                        })
                    })
                    .await
                    .map_err(|_| "Callback worker stopped; inspect durable receipts before retrying".to_string())
                    .and_then(core::convert::identity),
                    | Err(_) => Err("Cannot locate bundled companion".into()),
                },
                | Err(why) => Err(why),
            };
            if let Ok(mut active) = active.0.lock() {
                *active = None;
            }
            result
        }
        | Err(why) => Err(why),
    }
}
