//! Desktop-owned chat consent, process lifecycle and fixed companion location.
use acorn_cmd::CancellationToken;
use acorn_core::util::MimeType;
use acorn_host::command::{self, AskAgent};
use acorn_host::fs;
use secrecy::ExposeSecret;
use serde::Deserialize;
use serde_json::{json, Value};
use std::sync::Mutex;
use tauri::{Manager, State};

mod agent;
pub(crate) mod credentials;
pub(crate) mod export;
pub(crate) mod mcp;

const OPEN_TEXT_FORMATS: &[MimeType] = &[
    MimeType::Cff,
    MimeType::Json,
    MimeType::LdJson,
    MimeType::Markdown,
    MimeType::RdfXml,
    MimeType::Turtle,
    MimeType::Text,
    MimeType::Yaml,
];
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct AskRequest {
    agent: AskAgent,
    endpoint: Option<agent::EndpointRequest>,
    #[serde(default)]
    offline: bool,
    consent: bool,
    message: String,
    context: String,
    turns: Vec<Value>,
}

#[derive(Default)]
pub(crate) struct ChatState(Mutex<Option<CancellationToken>>);
impl AskRequest {
    fn validate(&self) -> Result<(), String> {
        if !self.consent {
            Err("Confirm sharing the displayed context with your selected agent".into())
        } else if self.message.trim().is_empty() || self.message.len() > 8192 || self.context.len() > 128 * 1024 || self.turns.len() > 20 {
            Err("Chat input is empty or exceeds its limits".into())
        } else if let Some(endpoint) = &self.endpoint {
            endpoint.validate(self.offline)
        } else if self.offline {
            Err("Offline mode requires a local loopback endpoint; installed ACP agents may contact a provider".into())
        } else {
            Ok(())
        }
    }
}
impl Drop for ChatState {
    fn drop(&mut self) {
        if let Ok(active) = self.0.lock() {
            if let Some(token) = active.as_ref() {
                token.cancel();
            }
        }
    }
}
#[tauri::command]
pub(crate) async fn ask(app: tauri::AppHandle, state: State<'_, ChatState>, request: AskRequest) -> Result<Value, String> {
    let prepared = request.validate().and_then(|()| {
        state
            .0
            .lock()
            .map_err(|_| "Chat state is unavailable".to_string())
            .and_then(|mut active| {
                if active.is_some() {
                    Err("A chat request is already running".into())
                } else {
                    let token = CancellationToken::new();
                    *active = Some(token.clone());
                    Ok(token)
                }
            })
    });
    match prepared {
        | Err(error) => Err(error),
        | Ok(token) => {
            let path = app
                .path()
                .resource_dir()
                .map(|directory| directory.join("companion").join(if cfg!(windows) { "acorn.exe" } else { "acorn" }));
            let result = match path {
                | Err(_) => Err("Cannot locate the bundled companion".into()),
                | Ok(path) => tauri::async_runtime::spawn_blocking(move || {
                    let context = json!({"message":request.message,"findings":request.context,"turns":request.turns,"target":null,"omitted":false});
                    let digest = option_env!("ACORN_COMPANION_SHA256").unwrap_or("");
                    match request.endpoint {
                        | Some(endpoint) => endpoint
                            .resolve(&crate::credentials::NativeStore, request.offline)
                            .and_then(|(endpoint, secret)| {
                                command::agent::ask_endpoint(
                                    &path,
                                    digest,
                                    &endpoint,
                                    secret.as_ref().map(ExposeSecret::expose_secret),
                                    &context,
                                    token,
                                )
                            }),
                        | None => command::ask(&path, digest, request.agent, &context, token),
                    }
                })
                .await
                .map_err(|_| "Chat worker stopped".to_string())
                .and_then(core::convert::identity),
            };
            if let Ok(mut active) = state.0.lock() {
                *active = None;
            }
            result
        }
    }
}
#[tauri::command]
pub(crate) fn cancel_ask(state: State<'_, ChatState>) -> Result<(), String> {
    state.0.lock().map_err(|_| "Chat state is unavailable".to_string()).map(|active| {
        if let Some(token) = active.as_ref() {
            token.cancel();
        }
    })
}
#[tauri::command]
pub(crate) async fn companion_status(app: tauri::AppHandle) -> Result<String, String> {
    match app.path().resource_dir() {
        | Err(_) => Err("Cannot locate the bundled companion".into()),
        | Ok(directory) => tauri::async_runtime::spawn_blocking(move || {
            let path = directory.join("companion").join(if cfg!(windows) { "acorn.exe" } else { "acorn" });
            command::verify(&path, option_env!("ACORN_COMPANION_SHA256").unwrap_or(""), CancellationToken::new())
        })
        .await
        .map_err(|_| "Companion worker stopped".to_string())
        .and_then(core::convert::identity),
    }
}
#[tauri::command]
pub(crate) async fn open_folder() -> Result<Option<Value>, String> {
    match rfd::AsyncFileDialog::new().pick_folder().await {
        | None => Ok(None),
        | Some(folder) => {
            let path = folder.path().to_path_buf();
            tauri::async_runtime::spawn_blocking(move || {
                fs::read_text_folder(&path).map(|folder| Some(json!({"files":folder.files.into_iter().map(|(path,content)| json!({"path":path,"content":content})).collect::<Vec<_>>(),"skipped":folder.skipped}))).map_err(|_| "Could not read selected folder".to_string())
            }).await.map_err(|_| "Folder worker stopped".to_string()).and_then(core::convert::identity)
        }
    }
}
#[tauri::command]
pub(crate) async fn open_text() -> Result<Option<Value>, String> {
    let extensions = OPEN_TEXT_FORMATS.iter().flat_map(MimeType::file_extensions).collect::<Vec<_>>();
    let selected = rfd::AsyncFileDialog::new().add_filter("Research metadata", &extensions).pick_file().await;
    match selected {
        | None => Ok(None),
        | Some(file) => {
            let path = file.path().to_path_buf();
            tauri::async_runtime::spawn_blocking(move || {
                fs::read_text_bounded(&path, 2 * 1024 * 1024)
                    .map_err(|_| "Cannot read selected UTF-8 file (maximum 2 MiB)".to_string())
                    .and_then(|content| {
                        path.file_name()
                            .and_then(|name| name.to_str())
                            .map(|name| Some(json!({"path":name,"content":content})))
                            .ok_or_else(|| "Selected filename is not UTF-8".to_string())
                    })
            })
            .await
            .map_err(|_| "File worker stopped".to_string())
            .and_then(core::convert::identity)
        }
    }
}

#[tauri::command]
pub(crate) async fn run_local(app: tauri::AppHandle, state: State<'_, ChatState>, request: command::local::LocalRequest) -> Result<Value, String> {
    let prepared = request.validate().and_then(|()| {
        state
            .0
            .lock()
            .map_err(|_| "Operation state is unavailable".to_string())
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
    match prepared {
        | Err(error) => Err(error),
        | Ok(token) => {
            let needs_vale = request.needs_vale();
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
                    | Err(_) => Err("Cannot locate the bundled companion".into()),
                    | Ok(directory) => tauri::async_runtime::spawn_blocking(move || {
                        let path = directory.join("companion").join(if cfg!(windows) { "acorn.exe" } else { "acorn" });
                        command::local::run(
                            &path,
                            option_env!("ACORN_COMPANION_SHA256").unwrap_or(""),
                            &request,
                            vale.as_deref(),
                            token,
                        )
                    })
                    .await
                    .map_err(|_| "Local worker stopped".to_string())
                    .and_then(core::convert::identity),
                }
            };
            if let Ok(mut active) = state.0.lock() {
                *active = None;
            }
            result
        }
    }
}
#[tauri::command]
pub(crate) async fn save_text(content: String, filename: String) -> Result<bool, String> {
    let safe_name = !filename.is_empty()
        && filename.len() <= 128
        && filename
            .chars()
            .all(|character| character.is_ascii_alphanumeric() || matches!(character, '.' | '-' | '_'))
        && filename != "."
        && filename != "..";
    if content.len() > 2 * 1024 * 1024 || !safe_name {
        Err("Invalid save name or content exceeds 2 MiB".into())
    } else {
        match rfd::AsyncFileDialog::new().set_file_name(filename).save_file().await {
            | None => Ok(false),
            | Some(file) => {
                let path = file.path().to_path_buf();
                tauri::async_runtime::spawn_blocking(move || {
                    fs::write_text(path, &content)
                        .map(|()| true)
                        .map_err(|_| "Could not save selected file".to_string())
                })
                .await
                .map_err(|_| "File worker stopped".to_string())
                .and_then(core::convert::identity)
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_consent_and_input_limits() {
        let request = AskRequest {
            agent: AskAgent::Codex,
            endpoint: None,
            offline: false,
            consent: false,
            message: "Explain".into(),
            context: String::new(),
            turns: Vec::new(),
        };
        assert!(request.validate().is_err());
        let request = AskRequest { consent: true, ..request };
        assert!(request.validate().is_ok());
        assert!(AskRequest {
            message: " ".into(),
            ..request
        }
        .validate()
        .is_err());
    }
    #[test]
    fn test_picker_extensions_match_supported_workspace_formats() {
        let extensions = OPEN_TEXT_FORMATS.iter().flat_map(MimeType::file_extensions).collect::<Vec<_>>();
        assert_eq!(
            extensions,
            ["cff", "json", "jsonld", "json-ld", "md", "markdown", "rdf", "rdfxml", "rdf-xml", "ttl", "turtle", "txt", "yaml", "yml"]
        );
        for extension in extensions {
            assert!(OPEN_TEXT_FORMATS.contains(&MimeType::from(format!("selected.{extension}"))));
        }
    }
    #[test]
    fn test_unknown_native_authority_is_rejected() {
        assert!(serde_json::from_value::<AskRequest>(
            json!({"agent":"codex","consent":true,"message":"hello","context":"","turns":[],"path":"/tmp/secret"})
        )
        .is_err());
        assert!(serde_json::from_value::<AskRequest>(json!({"agent":"shell","consent":true,"message":"hello","context":"","turns":[]})).is_err());
    }
}
