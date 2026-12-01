//! Native-retained index and exact selected promotion review.
use super::ChatState;
use acorn_cmd::CancellationToken;
use acorn_host::command::intake::graduation;
use serde_json::{json, Value};
use std::{path::PathBuf, sync::Mutex};
use tauri::{Manager, State};

#[derive(Default)]
struct Cache {
    generation: u64,
    review: Option<Review>,
}
#[derive(Default)]
pub(crate) struct GraduationState(Mutex<Cache>);
#[derive(Clone)]
struct Review {
    id: u64,
    index: PathBuf,
    value: Value,
}
impl GraduationState {
    fn get(&self, id: u64, consume: bool) -> Result<Review, String> {
        self.0
            .lock()
            .map_err(|_| "Promotion state unavailable".to_string())
            .and_then(|mut cache| {
                if cache.review.as_ref().is_some_and(|review| review.id == id) {
                    let value = if consume { cache.review.take() } else { cache.review.clone() };
                    value.ok_or_else(|| "Promotion review expired".into())
                } else {
                    Err("Inspect the selected index again".into())
                }
            })
    }
    fn retain(&self, index: PathBuf, value: Value) -> Result<Value, String> {
        self.0
            .lock()
            .map_err(|_| "Promotion state unavailable".to_string())
            .and_then(|mut cache| {
                cache
                    .generation
                    .checked_add(1)
                    .ok_or_else(|| "Promotion generation limit reached".to_string())
                    .map(|id| {
                        cache.generation = id;
                        cache.review = Some(Review {
                            id,
                            index,
                            value: value.clone(),
                        });
                        json!({"id":id,"review":value})
                    })
            })
    }
}
#[tauri::command]
pub(crate) async fn apply_graduation(
    app: tauri::AppHandle,
    active: State<'_, ChatState>,
    state: State<'_, GraduationState>,
    id: u64,
    consent: bool,
) -> Result<Value, String> {
    let ready = if consent {
        active.claim()
    } else {
        Err("Authorize the exact reviewed canonical metadata changes".into())
    };
    match ready {
        | Ok(token) => {
            let result = match state.get(id, true) {
                | Ok(review) => {
                    let digest = review.value.get("baseDigest").and_then(Value::as_str).map(str::to_string);
                    let accepted = review
                        .value
                        .get("accepted")
                        .and_then(Value::as_array)
                        .map(|ids| ids.iter().filter_map(Value::as_str).map(str::to_string).collect())
                        .unwrap_or_default();
                    execute(&app, review.index, digest, accepted, true, token).await
                }
                | Err(why) => Err(why),
            };
            if let Ok(mut current) = active.0.lock() {
                *current = None;
            }
            result
        }
        | Err(why) => Err(why),
    }
}
async fn execute(
    app: &tauri::AppHandle,
    index: PathBuf,
    expected: Option<String>,
    accepted: Vec<String>,
    apply: bool,
    token: CancellationToken,
) -> Result<Value, String> {
    match app.path().resource_dir() {
        | Ok(directory) => tauri::async_runtime::spawn_blocking(move || {
            let companion = directory.join("companion").join(if cfg!(windows) { "acorn.exe" } else { "acorn" });
            graduation::run(
                &companion,
                option_env!("ACORN_COMPANION_SHA256").unwrap_or(""),
                &index,
                expected.as_deref(),
                &accepted,
                apply,
                token,
            )
        })
        .await
        .map_err(|_| "Promotion worker stopped; inspect the index before retrying".to_string())
        .and_then(core::convert::identity),
        | Err(_) => Err("Cannot locate bundled companion".into()),
    }
}
#[tauri::command]
pub(crate) async fn inspect_graduation(
    app: tauri::AppHandle,
    active: State<'_, ChatState>,
    state: State<'_, GraduationState>,
) -> Result<Option<Value>, String> {
    match active.claim() {
        | Ok(token) => {
            let selected = rfd::AsyncFileDialog::new()
                .set_title("Select the research activity index to review")
                .add_filter("Research activity", &["json", "jsonc", "yaml", "yml", "zonf"])
                .pick_file()
                .await;
            let result = match selected {
                | None => Ok(None),
                | Some(file) => {
                    let index = file.path().to_path_buf();
                    execute(&app, index.clone(), None, Vec::new(), false, token)
                        .await
                        .and_then(|value| state.retain(index, value))
                        .map(Some)
                }
            };
            if let Ok(mut current) = active.0.lock() {
                *current = None;
            }
            result
        }
        | Err(why) => Err(why),
    }
}
#[tauri::command]
pub(crate) async fn review_graduation(
    app: tauri::AppHandle,
    active: State<'_, ChatState>,
    state: State<'_, GraduationState>,
    id: u64,
    accepted: Vec<String>,
) -> Result<Value, String> {
    match active.claim() {
        | Ok(token) => {
            let review = state.get(id, false).and_then(|review| {
                let eligible = review.value.get("candidates").and_then(Value::as_array);
                let valid = !accepted.is_empty()
                    && accepted.len() <= 1000
                    && accepted.iter().enumerate().all(|(i, id)| {
                        !accepted.iter().take(i).any(|earlier| earlier == id)
                            && eligible.is_some_and(|items| {
                                items
                                    .iter()
                                    .filter(|item| item.get("entryIdentifier").and_then(Value::as_str) == Some(id.as_str()))
                                    .count()
                                    == 1
                            })
                    });
                if valid {
                    Ok(review)
                } else {
                    Err("Select unique eligible entries from this inspection".into())
                }
            });
            let result = match review {
                | Ok(review) => {
                    let digest = review.value.get("baseDigest").and_then(Value::as_str).map(str::to_string);
                    execute(&app, review.index.clone(), digest, accepted, false, token)
                        .await
                        .and_then(|value| state.retain(review.index, value))
                }
                | Err(why) => Err(why),
            };
            if let Ok(mut current) = active.0.lock() {
                *current = None;
            }
            result
        }
        | Err(why) => Err(why),
    }
}
