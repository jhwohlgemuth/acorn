//! Explicitly scoped non-Needle suggestions over inert snapshots, without original-file write authority.
use super::{agent::EndpointRequest, ChatState};
use crate::credentials::NativeStore;
use acorn_cmd::CancellationToken;
use acorn_core::util::MimeType;
use acorn_host::command::{agent::fixes, AskAgent};
use secrecy::ExposeSecret;
use serde::Deserialize;
use serde_json::Value;
use tauri::{Manager, State};

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Request {
    agent: Option<AskAgent>,
    #[serde(default)]
    checks: fixes::Checks,
    consent: bool,
    content: String,
    endpoint: Option<EndpointRequest>,
    offline: bool,
    #[serde(default = "default_format")]
    source_format: MimeType,
}
impl Request {
    fn validate(&self) -> Result<(), String> {
        if !self.consent || self.content.is_empty() || self.content.len() > 256 * 1024 {
            Err("Authorize sharing the selected activity's findings with the displayed agent or endpoint".into())
        } else {
            match (&self.endpoint, self.agent) {
                | (Some(endpoint), None) => endpoint.validate(self.offline).and_then(|()| self.checks.validate_policy(self.offline)),
                | (None, Some(_)) if !self.offline => self.checks.validate_policy(false),
                | (None, Some(_)) => Err("Installed ACP agents may contact providers; local-only mode requires a loopback endpoint".into()),
                | _ => Err("Select exactly one named ACP agent or configured endpoint".into()),
            }
        }
    }
}
fn default_format() -> MimeType {
    MimeType::Json
}
#[tauri::command]
pub(crate) async fn suggest_fixes(app: tauri::AppHandle, active: State<'_, ChatState>, request: Request) -> Result<Value, String> {
    let ready = request.validate().and_then(|()| {
        active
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
    });
    match ready {
        | Ok(token) => {
            let needs_vale = request.checks.needs_vale();
            let vale = if needs_vale {
                rfd::AsyncFileDialog::new()
                    .set_title("Select existing Vale installation containing .vale.ini")
                    .pick_folder()
                    .await
                    .map(|folder| folder.path().to_path_buf())
            } else {
                None
            };
            let result = if needs_vale && vale.is_none() {
                Ok(Value::Null)
            } else {
                match app.path().resource_dir() {
                    | Ok(directory) => tauri::async_runtime::spawn_blocking(move || {
                        let companion = directory.join("companion").join(if cfg!(windows) { "acorn.exe" } else { "acorn" });
                        let digest = option_env!("ACORN_COMPANION_SHA256").unwrap_or("");
                        let options = fixes::Options {
                            checks: request.checks,
                            vale: vale.as_deref(),
                        };
                        match (&request.endpoint, request.agent) {
                            | (Some(endpoint), None) => endpoint.resolve(&NativeStore, request.offline).and_then(|(endpoint, secret)| {
                                fixes::Provider::Endpoint(&endpoint, secret.as_ref().map(|secret| secret.expose_secret())).suggest(
                                    &companion,
                                    digest,
                                    fixes::Document {
                                        content: &request.content,
                                        format: &request.source_format,
                                    },
                                    &options,
                                    token,
                                )
                            }),
                            | (None, Some(agent)) => fixes::Provider::Acp(agent).suggest(
                                &companion,
                                digest,
                                fixes::Document {
                                    content: &request.content,
                                    format: &request.source_format,
                                },
                                &options,
                                token,
                            ),
                            | _ => Err("Invalid fix provider selection".into()),
                        }
                    })
                    .await
                    .map_err(|_| "Fix suggestion worker stopped".to_string())
                    .and_then(core::convert::identity),
                    | Err(_) => Err("Cannot locate bundled companion".into()),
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

#[cfg(test)]
mod tests;
