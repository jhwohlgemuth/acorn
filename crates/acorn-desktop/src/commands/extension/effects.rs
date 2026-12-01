//! Native-retained effect inspection, evaluation and separately confirmed writes.
use super::super::ChatState;
use acorn_host::command::extension::effects::{self, Sources};
use serde::Deserialize;
use serde_json::{json, Value};
use std::sync::Mutex;
use tauri::{Manager, State};

#[derive(Deserialize)]
#[serde(tag = "action", rename_all = "lowercase", deny_unknown_fields)]
pub(crate) enum Request {
    Select { hook: String },
    Evaluate { id: u64, consent: bool, network: bool },
    Apply { id: u64, consent: bool },
    Discard,
}
enum Review {
    Inspected(Sources, Value),
    Evaluated(Value),
}
#[derive(Default)]
pub(crate) struct EffectsState(Mutex<(u64, Option<Review>)>);
impl EffectsState {
    fn take(&self, id: u64, consent: bool) -> Result<Review, String> {
        self.0.lock().map_err(|_| "Hook review unavailable".to_string()).and_then(|mut cache| {
            if consent && cache.0 == id {
                cache.1.take().ok_or_else(|| "Select and review the hook again".into())
            } else {
                Err("Authorize the current hook review before continuing".into())
            }
        })
    }
}
#[tauri::command]
pub(crate) async fn reviewed_hook(
    app: tauri::AppHandle,
    active: State<'_, ChatState>,
    state: State<'_, EffectsState>,
    request: Request,
) -> Result<Value, String> {
    match active.claim() {
        | Ok(token) => {
            let selected = match request {
                | Request::Select { hook } => {
                    if let Ok(mut cache) = state.0.lock() {
                        cache.1 = None;
                    }
                    if !["check", "enrich", "format", "link", "validate"].contains(&hook.as_str()) {
                        Err("Choose a supported workflow hook".into())
                    } else {
                        let root = rfd::AsyncFileDialog::new()
                            .set_title("Choose the allowed hook filesystem root")
                            .pick_folder()
                            .await;
                        let script = if root.is_some() {
                            rfd::AsyncFileDialog::new()
                                .set_title("Select the reviewed Rhai script")
                                .add_filter("Rhai", &["rhai"])
                                .pick_file()
                                .await
                        } else {
                            None
                        };
                        let manifest = if script.is_some() {
                            rfd::AsyncFileDialog::new()
                                .set_title("Select the digest-pinned capability manifest")
                                .add_filter("Manifest", &["json", "jsonc", "yaml", "yml"])
                                .pick_file()
                                .await
                        } else {
                            None
                        };
                        let input = if manifest.is_some() {
                            rfd::AsyncFileDialog::new()
                                .set_title("Select hook input beneath the allowed root")
                                .pick_file()
                                .await
                        } else {
                            None
                        };
                        match (root, script, manifest, input) {
                            | (Some(root), Some(script), Some(manifest), Some(input)) => Ok(Some((
                                Review::Inspected(
                                    Sources {
                                        script: script.path().to_path_buf(),
                                        manifest: manifest.path().to_path_buf(),
                                        input: input.path().to_path_buf(),
                                        root: root.path().to_path_buf(),
                                        hook,
                                    },
                                    Value::Null,
                                ),
                                false,
                                false,
                            ))),
                            | _ => Ok(None),
                        }
                    }
                }
                | Request::Evaluate { id, consent, network } => state.take(id, consent).and_then(|review| match review {
                    | Review::Inspected(_, _) => Ok(Some((review, true, network))),
                    | Review::Evaluated(_) => Err("Inspect sources before evaluation".into()),
                }),
                | Request::Apply { id, consent } => state.take(id, consent).and_then(|review| match review {
                    | Review::Evaluated(_) => Ok(Some((review, true, false))),
                    | Review::Inspected(_, _) => Err("Evaluate and review proposals before Apply".into()),
                }),
                | Request::Discard => {
                    if let Ok(mut cache) = state.0.lock() {
                        cache.1 = None;
                    }
                    Ok(None)
                }
            };
            let result = match selected {
                | Ok(None) => Ok(Value::Null),
                | Ok(Some((review, evaluate, network))) => match app.path().resource_dir() {
                    | Ok(directory) => tauri::async_runtime::spawn_blocking(move || {
                        let companion = directory.join("companion").join(if cfg!(windows) { "acorn.exe" } else { "acorn" });
                        let request = match &review {
                            | Review::Inspected(source, expected) => {
                                if evaluate {
                                    effects::Request::Evaluate(source, expected, network)
                                } else {
                                    effects::Request::Inspect(source)
                                }
                            }
                            | Review::Evaluated(plan) => effects::Request::Apply(plan),
                        };
                        effects::run(&companion, option_env!("ACORN_COMPANION_SHA256").unwrap_or(""), request, token)
                            .map(|value| (review, evaluate, value))
                    })
                    .await
                    .map_err(|_| "Hook worker stopped; inspect destinations after an Apply attempt".to_string())
                    .and_then(core::convert::identity)
                    .and_then(|(review, evaluate, value)| match review {
                        | Review::Evaluated(_) => Ok(json!({"stage":"receipt","report":value})),
                        | Review::Inspected(source, _) => state.0.lock().map_err(|_| "Hook review unavailable".to_string()).and_then(|mut cache| {
                            cache
                                .0
                                .checked_add(1)
                                .ok_or_else(|| "Hook review generation exhausted".to_string())
                                .map(|id| {
                                    cache.0 = id;
                                    cache.1 = Some(if evaluate {
                                        Review::Evaluated(value.clone())
                                    } else {
                                        Review::Inspected(source, value.clone())
                                    });
                                    json!({"id":id,"stage":if evaluate{"evaluated"}else{"inspected"},"report":value})
                                })
                        }),
                    }),
                    | Err(_) => Err("Cannot locate bundled companion".into()),
                },
                | Err(why) => Err(why),
            };
            if let Ok(mut operation) = active.0.lock() {
                *operation = None;
            }
            result
        }
        | Err(why) => Err(why),
    }
}
