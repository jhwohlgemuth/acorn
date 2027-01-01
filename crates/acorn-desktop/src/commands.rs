//! Desktop-owned chat consent, process lifecycle and fixed companion location.
use acorn_cmd::CancellationToken;
use acorn_core::{util::MimeType, validation};
use acorn_host::command::{
    self,
    agent::service::{ServiceReply, ServiceRequest},
    AskAgent,
};
use acorn_host::fs;
use secrecy::ExposeSecret;
use serde::Deserialize;
use serde_json::{json, Value};
use std::sync::Mutex;
use tauri::{Manager, State};

mod agent;
pub(crate) mod bot;
pub(crate) mod credentials;
pub(crate) mod daemon;
mod enrichment;
pub(crate) mod export;
pub(crate) mod extension;
pub(crate) mod fixes;
pub(crate) mod gather;
pub(crate) mod intake;
pub(crate) mod mcp;
pub(crate) mod model;
pub(crate) mod notice;
pub(crate) mod provision;
pub(crate) mod report;
pub(crate) mod repository;
pub(crate) mod server;
pub(crate) mod transfer;

const OPEN_TEXT_FORMATS: &[MimeType] = &[
    MimeType::Cff,
    MimeType::Json,
    MimeType::Jsonc,
    MimeType::LdJson,
    MimeType::Markdown,
    MimeType::RdfXml,
    MimeType::Toml,
    MimeType::Turtle,
    MimeType::Text,
    MimeType::Yaml,
    MimeType::Zon,
];
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct AskRequest {
    agent: AskAgent,
    endpoint: Option<agent::EndpointRequest>,
    #[serde(default)]
    needle: bool,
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
        } else if self.needle {
            if self.endpoint.is_some() || !self.offline || !self.context.is_empty() || !self.turns.is_empty() {
                Err("Needle preview requires offline mode, one prompt and no shared context or conversation history".into())
            } else {
                Ok(())
            }
        } else if let Some(endpoint) = &self.endpoint {
            endpoint.validate(self.offline)
        } else if self.offline {
            Err("Offline mode requires a local loopback endpoint; installed ACP agents may contact a provider".into())
        } else {
            Ok(())
        }
    }
}
impl ChatState {
    fn claim(&self) -> Result<CancellationToken, String> {
        self.0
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
        | Ok(token) => {
            let model = if request.needle {
                rfd::AsyncFileDialog::new()
                    .set_title("Select an existing local Needle model for offline route preview")
                    .pick_folder()
                    .await
                    .map(|folder| folder.path().to_path_buf())
            } else {
                None
            };
            let path = app
                .path()
                .resource_dir()
                .map(|directory| directory.join("companion").join(if cfg!(windows) { "acorn.exe" } else { "acorn" }));
            let result = match path {
                | Ok(_) if request.needle && model.is_none() => Err("Needle model selection cancelled".into()),
                | Ok(path) => tauri::async_runtime::spawn_blocking(move || {
                    let digest = option_env!("ACORN_COMPANION_SHA256").unwrap_or("");
                    if let Some(model) = model {
                        command::agent::preview_route(&path, digest, &model, &request.message, token)
                    } else {
                        let context =
                            json!({"message":request.message,"findings":request.context,"turns":request.turns,"target":null,"omitted":false});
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
                    }
                })
                .await
                .map_err(|_| "Chat worker stopped".to_string())
                .and_then(core::convert::identity),
                | Err(_) => Err("Cannot locate the bundled companion".into()),
            };
            if let Ok(mut active) = state.0.lock() {
                *active = None;
            }
            result
        }
        | Err(error) => Err(error),
    }
}
/// Send one request to the assistant service the user connected to. The page checks the reply as it does in a browser.
#[tauri::command]
pub(crate) async fn ask_service(state: State<'_, ChatState>, request: ServiceRequest) -> Result<ServiceReply, String> {
    match state.claim() {
        | Ok(token) => {
            let result = request.send(token).await.map_err(|why| why.to_string());
            if let Ok(mut active) = state.0.lock() {
                *active = None;
            }
            result
        }
        | Err(_) => Err("busy".into()),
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
pub(crate) async fn open_extension() -> Result<Option<Value>, String> {
    let selected_script = rfd::AsyncFileDialog::new()
        .set_title("Select Rhai source for review")
        .add_filter("Rhai source", &["rhai"])
        .pick_file()
        .await;
    match selected_script {
        | None => Ok(None),
        | Some(file) => {
            let path = file.path().to_path_buf();
            tauri::async_runtime::spawn_blocking(move || {
                fs::read_text_bounded(&path, acorn_core::util::constants::app::MAX_EXEC_BYTES)
                    .map(|content| Some(json!({"name":path.file_name().and_then(|name| name.to_str()).unwrap_or("selected.rhai"),"content":content})))
                    .map_err(|_| "Cannot read the selected UTF-8 script (512 KiB maximum)".to_string())
            })
            .await
            .map_err(|_| "Script selection worker stopped".to_string())
            .and_then(core::convert::identity)
        }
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
pub(crate) async fn run_local(
    app: tauri::AppHandle,
    state: State<'_, ChatState>,
    request: command::local::LocalRequest,
    folder: Option<bool>,
    snapshot: Option<Vec<command::snapshot::SnapshotFile>>,
    repository: Option<command::local::repository::Selection>,
) -> Result<Value, String> {
    let folder = folder.unwrap_or(false) || repository.is_some();
    let prepared = request
        .validate()
        .and_then(|()| repository.as_ref().map(|selection| selection.validate()).transpose().map(|_| ()))
        .and_then(|()| {
            let unsupported_repository_check = repository.is_some()
                && !matches!(
                    &request,
                    command::local::LocalRequest::Check {
                        offline: true,
                        websites: false,
                        ..
                    }
                );
            let unsupported_snapshot_check = snapshot.is_some()
                && (folder
                    || !matches!(
                        &request,
                        command::local::LocalRequest::Check {
                            offline: true,
                            websites: false,
                            ..
                        }
                    ));
            if unsupported_repository_check {
                Err("Repository selection requires offline checks".to_string())
            } else if unsupported_snapshot_check {
                Err("Loaded snapshot checks require offline checks without a folder selection".to_string())
            } else if folder && !request.allows_folder() {
                Err("Folder checks require offline mode".to_string())
            } else {
                Ok(())
            }
        })
        .and_then(|()| snapshot.map(command::snapshot::PreparedSnapshot::try_from).transpose())
        .and_then(|snapshot| {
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
                        Ok((token, snapshot))
                    }
                })
        });
    match prepared {
        | Ok((token, snapshot)) => {
            let selected_folder = if folder {
                rfd::AsyncFileDialog::new()
                    .set_title(if repository.is_some() {
                        "Choose local Git repository"
                    } else if matches!(&request, command::local::LocalRequest::Gather) {
                        "Choose folder to gather identifiers"
                    } else {
                        "Choose folder for offline checks"
                    })
                    .pick_folder()
                    .await
                    .map(|folder| folder.path().to_path_buf())
            } else {
                None
            };
            let needs_vale = request.needs_vale();
            let vale = if needs_vale && (!folder || selected_folder.is_some()) {
                rfd::AsyncFileDialog::new()
                    .set_title("Select existing Vale installation containing .vale.ini")
                    .pick_folder()
                    .await
                    .map(|folder| folder.path().to_path_buf())
            } else {
                None
            };
            let result = if (folder && selected_folder.is_none()) || (needs_vale && vale.is_none()) {
                Ok(Value::Null)
            } else {
                match app.path().resource_dir() {
                    | Ok(directory) => tauri::async_runtime::spawn_blocking(move || {
                        let path = directory.join("companion").join(if cfg!(windows) { "acorn.exe" } else { "acorn" });
                        match (snapshot, selected_folder) {
                            | (Some(snapshot), _) => command::local::run_snapshot(
                                &path,
                                option_env!("ACORN_COMPANION_SHA256").unwrap_or(""),
                                &request,
                                vale.as_deref(),
                                snapshot,
                                token,
                            ),
                            | (None, Some(source)) => {
                                if let Some(selection) = &repository {
                                    command::local::repository::run(
                                        &path,
                                        option_env!("ACORN_COMPANION_SHA256").unwrap_or(""),
                                        &request,
                                        vale.as_deref(),
                                        &source,
                                        selection,
                                        token,
                                    )
                                } else {
                                    command::local::run_folder(
                                        &path,
                                        option_env!("ACORN_COMPANION_SHA256").unwrap_or(""),
                                        &request,
                                        vale.as_deref(),
                                        &source,
                                        token,
                                    )
                                }
                            }
                            | (None, None) => match &request {
                                | command::local::LocalRequest::Resolve { request } => {
                                    enrichment::resolve(&path, option_env!("ACORN_COMPANION_SHA256").unwrap_or(""), request, token)
                                }
                                | command::local::LocalRequest::Enrich { request } => {
                                    enrichment::run(&path, option_env!("ACORN_COMPANION_SHA256").unwrap_or(""), request, token)
                                }
                                | _ => command::local::run(
                                    &path,
                                    option_env!("ACORN_COMPANION_SHA256").unwrap_or(""),
                                    &request,
                                    vale.as_deref(),
                                    token,
                                ),
                            },
                        }
                    })
                    .await
                    .map_err(|_| "Local worker stopped".to_string())
                    .and_then(core::convert::identity),
                    | Err(_) => Err("Cannot locate the bundled companion".into()),
                }
            };
            if let Ok(mut active) = state.0.lock() {
                *active = None;
            }
            result
        }
        | Err(error) => Err(error),
    }
}
/// Save an approved Oakley draft where the user chooses. `original` is the fingerprint of the file the draft was made from.
///
/// An existing file is replaced only while it still holds that text. Returns whether a file was replaced, or nothing when the user cancels.
#[tauri::command]
pub(crate) async fn save_draft(content: String, filename: String, original: String) -> Result<Option<bool>, String> {
    let checked = validation::digest(&original).ok();
    let digest = checked.and_then(|()| original.strip_prefix("sha256:")).map(ToOwned::to_owned);
    let ready = refused_save(&filename, content.len()).map_or_else(|| digest.ok_or_else(|| "Invalid draft fingerprint".to_string()), Err);
    match ready {
        | Ok(digest) => match rfd::AsyncFileDialog::new().set_file_name(filename).save_file().await {
            | None => Ok(None),
            | Some(file) => {
                let path = file.path().to_path_buf();
                tauri::async_runtime::spawn_blocking(move || {
                    fs::write_reviewed(path, &content, &digest).map(Some).map_err(|why| match why {
                        | fs::FsError::Changed(_) => "That file is not the version Oakley reviewed, so it was not replaced. Reload the file and ask again, or save the draft under a new name.".to_string(),
                        | _ => "Could not save the draft there".to_string(),
                    })
                })
                .await
                .map_err(|_| "File worker stopped".to_string())
                .and_then(core::convert::identity)
            }
        },
        | Err(why) => Err(why),
    }
}
#[tauri::command]
pub(crate) async fn save_skill_archive(skill: String, version: String, sha256: String) -> Result<bool, String> {
    let archive: &'static [u8] = match skill.as_str() {
        | "acorn" => include_bytes!(concat!(env!("OUT_DIR"), "/skills/acorn/acorn-skill.zip")),
        | "diagrams" => include_bytes!(concat!(env!("OUT_DIR"), "/skills/diagrams/diagrams-skill.zip")),
        | "planning" => include_bytes!(concat!(env!("OUT_DIR"), "/skills/planning/planning-skill.zip")),
        | "praxis" => include_bytes!(concat!(env!("OUT_DIR"), "/skills/praxis/praxis-skill.zip")),
        | _ => &[],
    };
    let catalog = serde_json::from_str::<Value>(include_str!(concat!(env!("OUT_DIR"), "/skills/catalog.json")));
    let digest = ring::digest::digest(&ring::digest::SHA256, archive)
        .as_ref()
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect::<String>();
    let matched = catalog.is_ok_and(|catalog| {
        let entries = catalog.get("skills").and_then(Value::as_array).cloned().unwrap_or_default();
        catalog.get("schemaVersion").and_then(Value::as_u64) == Some(1)
            && catalog.get("appVersion").and_then(Value::as_str) == Some(version.as_str())
            && entries.iter().any(|entry| {
                entry.get("id").and_then(Value::as_str) == Some(skill.as_str())
                    && entry.get("archive").and_then(|archive| archive.get("sha256")).and_then(Value::as_str) == Some(digest.as_str())
            })
    });
    let invalid = archive.is_empty() || archive.len() > 8 * 1024 * 1024;
    if version != env!("CARGO_PKG_VERSION") || sha256 != digest || !matched || invalid {
        Err("The bundled Skill archive does not match this app".into())
    } else {
        let archive_destination = rfd::AsyncFileDialog::new()
            .set_file_name(format!("{skill}-skill-{version}.zip"))
            .add_filter("Skill archive", &["zip"])
            .save_file()
            .await;
        match archive_destination {
            | None => Ok(false),
            | Some(file) => tauri::async_runtime::spawn_blocking(move || {
                fs::write_bytes(file.path(), archive)
                    .map(|()| true)
                    .map_err(|_| "Could not save the selected Skill archive".to_string())
            })
            .await
            .map_err(|_| "File worker stopped".to_string())
            .and_then(core::convert::identity),
        }
    }
}
/// Why a file cannot be saved, if it cannot: presentations embed their images, so they may be larger than other text.
fn refused_save(filename: &str, size: usize) -> Option<String> {
    let safe_name = !filename.is_empty()
        && filename.len() <= 128
        && filename
            .chars()
            .all(|character| character.is_ascii_alphanumeric() || matches!(character, '.' | '-' | '_'))
        && filename != "."
        && filename != "..";
    let megabytes: usize = if filename.ends_with(".html") { 16 } else { 2 };
    let too_large = size > megabytes.saturating_mul(1024 * 1024);
    (too_large || !safe_name).then(|| format!("Invalid save name or content exceeds {megabytes} MiB"))
}
#[tauri::command]
pub(crate) async fn save_text(content: String, filename: String) -> Result<bool, String> {
    if let Some(reason) = refused_save(&filename, content.len()) {
        Err(reason)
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
mod tests;
