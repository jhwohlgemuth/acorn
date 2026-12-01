//! Native destination, credential and one-use deployment authority for persistent bots.
use super::super::ChatState;
use crate::credentials::{self, Kind, NativeStore, Scope};
use acorn_cmd::CancellationToken;
use acorn_host::command::provision::bot::{
    control::{Action, Owned},
    Prepared, Settings,
};
use alloc::collections::BTreeMap;
use secrecy::{ExposeSecret, SecretString};
use serde::Deserialize;
use serde_json::{json, Value};
use std::sync::Mutex;
use tauri::{Manager, State};

#[derive(Deserialize)]
#[serde(tag = "action", rename_all = "lowercase", deny_unknown_fields)]
pub(crate) enum Request {
    Apply { review: String, consent: bool },
    Control { id: String, operation: Action, consent: bool },
    Discard,
    List,
    Preview { settings: Box<Settings> },
}
#[derive(Default)]
pub(crate) struct BotSetupState {
    review: Mutex<Option<Prepared>>,
    owned: Mutex<BTreeMap<String, Owned>>,
}
#[tauri::command]
pub(crate) async fn provision_bot(
    app: tauri::AppHandle,
    active: State<'_, ChatState>,
    state: State<'_, BotSetupState>,
    request: Request,
) -> Result<Option<Value>, String> {
    let claimed = active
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
    match claimed {
        | Ok(token) => {
            let result = match request {
                | Request::List => state
                    .owned
                    .lock()
                    .map_err(|_| "Bot control state unavailable".into())
                    .map(|owned| Some(json!(owned.values().map(Owned::summary).collect::<Vec<_>>()))),
                | Request::Control { id, operation, consent } => {
                    let owned = state
                        .owned
                        .lock()
                        .map_err(|_| "Bot control state unavailable".to_string())
                        .and_then(|owned| {
                            owned
                                .get(&id)
                                .cloned()
                                .ok_or_else(|| "This container was not created and verified during this desktop session".into())
                        });
                    match owned {
                        | Ok(owned) => tauri::async_runtime::spawn_blocking(move || owned.control(operation, consent, token))
                            .await
                            .map_err(|_| "Bot control stopped; refresh container status before retrying".to_string())
                            .and_then(core::convert::identity)
                            .map(Some),
                        | Err(why) => Err(why),
                    }
                }
                | Request::Discard => state.review.lock().map_err(|_| "Bot review unavailable".into()).map(|mut selected| {
                    *selected = None;
                    None
                }),
                | Request::Preview { settings } => {
                    let reset = state
                        .review
                        .lock()
                        .map_err(|_| "Bot review unavailable".to_string())
                        .map(|mut selected| *selected = None)
                        .and_then(|()| settings.validate());
                    match reset {
                        | Ok(_) => {
                            let source = rfd::AsyncFileDialog::new()
                                .set_title("Select trusted bot ACRE configuration")
                                .add_filter("JSON configuration", &["json"])
                                .pick_file()
                                .await;
                            let selection = match source {
                                | None => None,
                                | Some(source) => rfd::AsyncFileDialog::new()
                                    .set_title("Select parent for the new permanent bot directory")
                                    .pick_folder()
                                    .await
                                    .map(|parent| (source, parent)),
                            };
                            match selection {
                                | None => Ok(None),
                                | Some((source, parent)) => Prepared::preview(*settings, source.path(), parent.path()).and_then(|prepared| {
                                    if token.is_cancelled() {
                                        Err("Bot preview cancelled".into())
                                    } else {
                                        state.review.lock().map_err(|_| "Bot review unavailable".into()).map(|mut selected| {
                                            let value = prepared.view();
                                            *selected = Some(prepared);
                                            Some(value)
                                        })
                                    }
                                }),
                            }
                        }
                        | Err(why) => Err(why),
                    }
                }
                | Request::Apply { review, consent } => {
                    let selected = if !consent {
                        Err("Confirm the reviewed bot deployment".into())
                    } else {
                        state
                            .owned
                            .lock()
                            .map_err(|_| "Bot control state unavailable".to_string())
                            .and_then(|owned| {
                                if owned.len() < 16 {
                                    Ok(())
                                } else {
                                    Err("This session already manages 16 created bots; manage further deployments through Docker".into())
                                }
                            })
                            .and_then(|()| {
                                state
                                    .review
                                    .lock()
                                    .map_err(|_| "Bot review unavailable".to_string())
                                    .and_then(|mut selected| selected.take().ok_or_else(|| "Select and review bot setup first".into()))
                            })
                    };
                    match selected {
                        | Ok(prepared) if prepared.review() != review => Err("Bot review changed; prepare it again".into()),
                        | Ok(prepared) => {
                            let details = prepared.view();
                            let description=format!("Start {} using the reviewed image and configuration?\n\nGitLab: {}\nDirectory: {}\n\nThis persistent container receives the selected GitLab and observation credentials, which Docker administrators can inspect. Its trusted image and configuration control handlers and remote changes. It keeps running after ACORN closes. Cancellation cannot undo completed effects.",details.pointer("/settings/name").and_then(Value::as_str).unwrap_or_default(),details.pointer("/settings/origin").and_then(Value::as_str).unwrap_or_default(),details.get("directory").and_then(Value::as_str).unwrap_or_default());
                            let description = format!(
                                "{description}\nMode: {}\nWebhook review: {}",
                                details.pointer("/settings/event_source").and_then(Value::as_str).unwrap_or("poll"),
                                details.get("webhook").unwrap_or(&Value::Null)
                            );
                            let approval = rfd::AsyncMessageDialog::new()
                                .set_title("Authorize persistent bot")
                                .set_description(description)
                                .set_buttons(rfd::MessageButtons::OkCancel)
                                .set_level(rfd::MessageLevel::Warning)
                                .show()
                                .await;
                            if approval != rfd::MessageDialogResult::Ok || token.is_cancelled() {
                                Err("Bot deployment cancelled".into())
                            } else {
                                match app.path().resource_dir() {
                                    | Ok(directory) => tauri::async_runtime::spawn_blocking(move || {
                                        let (origin, profile) = prepared.gitlab_scope();
                                        let gitlab = credentials::load(
                                            &NativeStore,
                                            Scope {
                                                kind: Kind::Gitlab,
                                                origin: origin.into(),
                                                profile: profile.into(),
                                            },
                                        );
                                        gitlab.and_then(|gitlab| {
                                            let (origin, profile) = prepared.observation_scope();
                                            credentials::load(
                                                &NativeStore,
                                                Scope {
                                                    kind: Kind::Endpoint,
                                                    origin,
                                                    profile: profile.into(),
                                                },
                                            )
                                            .and_then(|observation| {
                                                webhook_credentials(&prepared).and_then(|webhook| {
                                                    let companion =
                                                        directory.join("companion").join(if cfg!(windows) { "acorn.exe" } else { "acorn" });
                                                    prepared
                                                        .apply(
                                                            &companion,
                                                            option_env!("ACORN_COMPANION_SHA256").unwrap_or(""),
                                                            &review,
                                                            true,
                                                            (
                                                                gitlab.expose_secret(),
                                                                observation.expose_secret(),
                                                                webhook
                                                                    .as_ref()
                                                                    .map(|(token, signing)| (token.expose_secret(), signing.expose_secret())),
                                                            ),
                                                            token.clone(),
                                                        )
                                                        .map(|mut receipt| {
                                                            let owned = match Owned::capture(&receipt, token) {
                                                                | Ok(owned) => {
                                                                    if let Some(fields) = receipt.as_object_mut() {
                                                                        fields.insert("container_id".into(), json!(owned.id()));
                                                                    }
                                                                    Some(owned)
                                                                }
                                                                | Err(why) => {
                                                                    if let Some(fields) = receipt.as_object_mut() {
                                                                        fields.insert("control_error".into(), json!(why));
                                                                    }
                                                                    None
                                                                }
                                                            };
                                                            (receipt, owned)
                                                        })
                                                })
                                            })
                                        })
                                    })
                                    .await
                                    .map_err(|_| "Bot setup stopped; inspect Docker and the selected directory before retrying".to_string())
                                    .and_then(core::convert::identity)
                                    .and_then(|(receipt, owned)| {
                                        state
                                            .owned
                                            .lock()
                                            .map_err(|_| "Bot was created but control state is unavailable; inspect Docker".to_string())
                                            .map(|mut retained| {
                                                if let Some(owned) = owned {
                                                    retained.insert(owned.id().to_string(), owned);
                                                }
                                                Some(receipt)
                                            })
                                    }),
                                    | Err(_) => Err("Cannot locate bundled companion".into()),
                                }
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
fn webhook_credentials(prepared: &Prepared) -> Result<Option<(SecretString, SecretString)>, String> {
    prepared
        .webhook_scope()
        .map(|(origin, profile, signing_profile)| {
            credentials::load(
                &NativeStore,
                Scope {
                    kind: Kind::Endpoint,
                    origin: origin.into(),
                    profile: profile.into(),
                },
            )
            .and_then(|token| {
                credentials::load(
                    &NativeStore,
                    Scope {
                        kind: Kind::Endpoint,
                        origin: origin.into(),
                        profile: signing_profile.into(),
                    },
                )
                .map(|signing| (token, signing))
            })
        })
        .transpose()
}
