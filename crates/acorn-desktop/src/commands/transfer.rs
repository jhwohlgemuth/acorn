//! Native destination and credential authority for exact reviewed transfers.
use super::ChatState;
use crate::credentials::{self, Kind, NativeStore, Scope};
use acorn_cmd::CancellationToken;
use acorn_host::command::transfer::{self, Plan, Provider};
use core::time::Duration;
use serde::Deserialize;
use serde_json::{json, Value};
use std::{path::PathBuf, sync::Mutex};
use tauri::State;

#[derive(Deserialize)]
#[serde(tag = "kind", rename_all = "lowercase", deny_unknown_fields)]
pub(crate) enum Request {
    Preview {
        source: transfer::Request,
        profile: Option<String>,
        consent: bool,
    },
    Destination {
        name: String,
    },
    Apply {
        review: String,
        consent: bool,
    },
    Discard,
}
struct Prepared {
    plan: Plan,
    profile: Option<String>,
    target: Option<PathBuf>,
}
#[derive(Default)]
pub(crate) struct TransferState(Mutex<Option<Prepared>>);
impl Prepared {
    fn review(&self) -> Result<String, String> {
        self.plan.digest().map(|digest| {
            let value = json!({"plan":digest,"profile":self.profile,"target":self.target}).to_string();
            ring::digest::digest(&ring::digest::SHA256, value.as_bytes())
                .as_ref()
                .iter()
                .map(|byte| format!("{byte:02x}"))
                .collect()
        })
    }
    fn view(&self) -> Result<Value, String> {
        self.review().map(|review|{
            let ready=self.plan.ready_bytes();
            let space=self.target.as_ref().and_then(|target|target.parent()).map(transfer::available_bytes);
            json!({"plan":self.plan,"profile":self.profile,"destination":self.target,"review":review,"bytes":ready.as_ref().ok(),"disabled_reason":ready.err(),"available_bytes":space.as_ref().and_then(|result|result.as_ref().ok()),"space_error":space.and_then(Result::err)})
        })
    }
}
async fn cancelled(token: CancellationToken) {
    while !token.is_cancelled() {
        tokio::time::sleep(Duration::from_millis(50)).await;
    }
}
async fn credential(source: &transfer::Request, profile: Option<String>) -> Result<Option<secrecy::SecretString>, String> {
    match profile {
        | None => Ok(None),
        | Some(_) if source.provider != Provider::Gitlab => Err("Public model transfers do not use credentials".into()),
        | Some(profile) => {
            let scope = Scope {
                kind: Kind::Gitlab,
                origin: source.origin.clone(),
                profile,
            };
            tauri::async_runtime::spawn_blocking(move || credentials::load(&NativeStore, scope))
                .await
                .map_err(|_| "Credential lookup stopped".to_string())
                .and_then(core::convert::identity)
                .map(Some)
        }
    }
}
#[tauri::command]
pub(crate) async fn reviewed_transfer(active: State<'_, ChatState>, state: State<'_, TransferState>, request: Request) -> Result<Value, String> {
    let started = active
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
    match started {
        | Ok(cancellation) => {
            let result = run(state.inner(), request, cancellation).await;
            if let Ok(mut active) = active.0.lock() {
                *active = None;
            }
            result
        }
        | Err(error) => Err(error),
    }
}
async fn run(state: &TransferState, request: Request, cancellation: CancellationToken) -> Result<Value, String> {
    match request {
        | Request::Discard => state.0.lock().map_err(|_| "Transfer state unavailable".into()).map(|mut state| {
            *state = None;
            Value::Null
        }),
        | Request::Preview { source, profile, consent } => {
            let reset = state
                .0
                .lock()
                .map_err(|_| "Transfer state unavailable".to_string())
                .map(|mut state| *state = None);

            let validated_transfer = reset.and_then(|()| source.validate()).and_then(|()| {
                if consent {
                    Ok(())
                } else {
                    Err("Authorize metadata access for these exact files".into())
                }
            });
            match validated_transfer {
                | Ok(()) => match credential(&source, profile.clone()).await {
                    | Ok(secret) => {
                        let result = tokio::select! {biased; _=cancelled(cancellation)=>Err("Metadata preview cancelled".into()),result=transfer::preview(source,secret.as_ref(),false)=>result};
                        result.and_then(|plan| {
                            let prepared = Prepared { plan, profile, target: None };
                            prepared.view().and_then(|view| {
                                state.0.lock().map_err(|_| "Transfer state unavailable".into()).map(|mut state| {
                                    *state = Some(prepared);
                                    view
                                })
                            })
                        })
                    }
                    | Err(error) => Err(error),
                },
                | Err(error) => Err(error),
            }
        }
        | Request::Destination { name } => {
            let selected = state
                .0
                .lock()
                .map_err(|_| "Transfer state unavailable".to_string())
                .and_then(|mut state| state.take().ok_or_else(|| "Preview the source first".into()));
            match selected {
                | Ok(mut prepared) => {
                    prepared.target = None;
                    let destination = {
                        let transfer_parent = rfd::AsyncFileDialog::new()
                            .set_title("Choose parent for a new transfer folder")
                            .pick_folder()
                            .await;
                        match transfer_parent {
                            | None => Ok(None),
                            | Some(parent) => transfer::destination(parent.path(), &name).map(Some),
                        }
                    };
                    let error = destination.as_ref().err().cloned();
                    prepared.target = destination.ok().flatten();
                    let view = prepared.view();
                    state.0.lock().map_err(|_| "Transfer state unavailable".into()).and_then(|mut state| {
                        *state = Some(prepared);
                        match error {
                            | Some(error) => Err(error),
                            | None => view,
                        }
                    })
                }
                | Err(error) => Err(error),
            }
        }
        | Request::Apply { review, consent } => {
            let selected = state
                .0
                .lock()
                .map_err(|_| "Transfer state unavailable".to_string())
                .and_then(|mut state| state.take().ok_or_else(|| "Review the source and destination first".into()));

            let checked_reviewed_transfer = selected.and_then(|prepared| {
                prepared.review().and_then(|expected| {
                    if !consent || review != expected {
                        Err("Authorize this exact source and destination review".into())
                    } else {
                        Ok(prepared)
                    }
                })
            });
            match checked_reviewed_transfer {
                | Ok(prepared) => {
                    let destination_parts = prepared
                        .target
                        .as_ref()
                        .and_then(|target| target.parent().zip(target.file_name().and_then(|name| name.to_str())));
                    match destination_parts {
                        | None => Err("Choose a native destination before transfer".into()),
                        | Some((parent, name)) => match credential(&prepared.plan.source, prepared.profile.clone()).await {
                            | Ok(secret) => match prepared.plan.digest() {
                                | Ok(digest) => transfer::apply(&prepared.plan, &digest, parent, name, secret.as_ref(), false, cancellation).await,
                                | Err(error) => Err(error),
                            },
                            | Err(error) => Err(error),
                        },
                    }
                }
                | Err(error) => Err(error),
            }
        }
    }
}

#[cfg(test)]
mod tests;
