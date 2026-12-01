//! Native-only prepared artifacts and one-shot Save dialogs.
use super::ChatState;
use acorn_cmd::CancellationToken;
use acorn_core::util::MimeType;
use acorn_host::{
    command::export::{self, Artifact, ExportRequest},
    fs,
};
use serde_json::{json, Value};
use std::sync::Mutex;
use tauri::{Manager, State};

const PREVIEW_LIMIT: usize = 64 * 1024;
#[derive(Default)]
struct ExportCache {
    generation: u64,
    prepared: Option<(u64, Artifact)>,
}
#[derive(Default)]
pub(crate) struct ExportState(Mutex<ExportCache>);
impl ExportCache {
    fn store(&mut self, artifact: Artifact) -> Result<Value, String> {
        self.generation
            .checked_add(1)
            .ok_or_else(|| "Export generation limit reached; restart the app".to_string())
            .map(|id| {
                self.generation = id;
                let preview = matches!(
                    MimeType::from(artifact.name.as_str()),
                    MimeType::Cff | MimeType::Json | MimeType::JsonLines | MimeType::LdJson | MimeType::Markdown | MimeType::RdfXml | MimeType::Turtle | MimeType::Yaml | MimeType::Zon
                )
                .then(|| core::str::from_utf8(&artifact.bytes).ok())
                .flatten()
                .map(|text| {
                    let end = (0..=text.len().min(PREVIEW_LIMIT)).rev().find(|index| text.is_char_boundary(*index)).unwrap_or(0);
                    &text[..end]
                });
                let metadata = json!({"id":id,"name":artifact.name,"bytes":artifact.bytes.len(),"preview":preview,"preview_truncated":preview.is_some_and(|text| text.len() < artifact.bytes.len()),"report":artifact.report});
                self.prepared = Some((id, artifact));
                metadata
            })
    }
    fn take(&mut self, id: u64) -> Result<Artifact, String> {
        if self.prepared.as_ref().is_some_and(|(generation, _)| *generation == id) {
            self.prepared
                .take()
                .map(|(_, artifact)| artifact)
                .ok_or_else(|| "Prepared export is unavailable".into())
        } else {
            Err("Prepared export expired; prepare the current selection again".into())
        }
    }
}
#[tauri::command]
pub(crate) fn discard_export(state: State<'_, ExportState>, id: u64) -> Result<(), String> {
    state.0.lock().map_err(|_| "Export state is unavailable".to_string()).map(|mut cache| {
        if cache.prepared.as_ref().is_some_and(|(generation, _)| *generation == id) {
            cache.prepared = None;
        }
    })
}
#[tauri::command]
pub(crate) async fn prepare_bag_export(app: tauri::AppHandle, active: State<'_, ChatState>, state: State<'_, ExportState>) -> Result<Value, String> {
    let prepared = active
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
        });
    match prepared {
        | Ok(token) => {
            let selection = rfd::AsyncFileDialog::new()
                .set_title("Choose complete folder for BagIt ZIP")
                .pick_folder()
                .await;
            let result = {
                let selected_folder = selection.ok_or_else(|| "Folder selection cancelled".to_string()).and_then(|folder| {
                    app.path()
                        .resource_dir()
                        .map(|directory| (directory, folder.path().to_path_buf()))
                        .map_err(|_| "Cannot locate the bundled companion".to_string())
                });
                match selected_folder {
                    | Ok((directory, path)) => tauri::async_runtime::spawn_blocking(move || {
                        let companion = directory.join("companion").join(if cfg!(windows) { "acorn.exe" } else { "acorn" });
                        fs::read_binary_folder(&path)
                            .map_err(|_| "Cannot read the selected folder".to_string())
                            .and_then(|folder| {
                                let files = folder
                                    .files
                                    .iter()
                                    .map(|(name, bytes)| json!({"name":name,"bytes":bytes.len()}))
                                    .collect::<Vec<_>>();
                                Artifact::prepare_bag(&companion, option_env!("ACORN_COMPANION_SHA256").unwrap_or(""), &folder, token)
                                    .map(|artifact| (artifact, files))
                            })
                    })
                    .await
                    .map_err(|_| "Export worker stopped".to_string())
                    .and_then(core::convert::identity),
                    | Err(error) => Err(error),
                }
            }
            .and_then(|(artifact, files)| {
                state
                    .0
                    .lock()
                    .map_err(|_| "Export state is unavailable".to_string())
                    .and_then(|mut cache| cache.store(artifact))
                    .map(|mut metadata| {
                        if let Some(object) = metadata.as_object_mut() {
                            object.insert("files".into(), json!(files));
                        }
                        metadata
                    })
            });
            if let Ok(mut operation) = active.0.lock() {
                *operation = None;
            }
            result
        }
        | Err(error) => Err(error),
    }
}
#[tauri::command]
pub(crate) async fn prepare_export(
    app: tauri::AppHandle,
    active: State<'_, ChatState>,
    state: State<'_, ExportState>,
    request: ExportRequest,
) -> Result<Value, String> {
    let prepared = request.validate().and_then(|()| {
        active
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
        | Ok(token) => {
            let folder = if request.folder {
                rfd::AsyncFileDialog::new()
                    .set_title("Choose research activities and images")
                    .pick_folder()
                    .await
                    .map(|folder| Some(folder.path().to_path_buf()))
                    .ok_or_else(|| "Folder selection cancelled".to_string())
            } else {
                Ok(None)
            };
            let reference = if folder.is_ok() && request.format == MimeType::Powerpoint {
                rfd::AsyncFileDialog::new()
                    .set_title("Choose PowerPoint reference deck")
                    .add_filter("PowerPoint", &[MimeType::Powerpoint.file_type()])
                    .pick_file()
                    .await
                    .map(|file| file.path().to_path_buf())
                    .ok_or_else(|| "Reference selection cancelled".to_string())
                    .map(Some)
            } else {
                Ok(None)
            };
            let result = {
                let selected_sources = folder
                    .and_then(|folder| reference.map(|reference| (folder, reference)))
                    .and_then(|(folder, reference)| {
                        app.path()
                            .resource_dir()
                            .map(|directory| (directory, folder, reference))
                            .map_err(|_| "Cannot locate the bundled companion".to_string())
                    });
                match selected_sources {
                    | Ok((directory, folder, reference)) => tauri::async_runtime::spawn_blocking(move || {
                        let companion = directory.join("companion").join(if cfg!(windows) { "acorn.exe" } else { "acorn" });
                        let captured = match folder {
                            | Some(path) => fs::read_binary_folder(&path)
                                .map_err(|_| "Cannot read the selected folder".to_string())
                                .and_then(|folder| request.capture_folder(&folder)),
                            | None => Ok((request, Vec::new())),
                        };
                        captured.and_then(|(request, names)| {
                            reference.as_deref().map(export::read_reference).transpose().and_then(|reference| {
                                let renderer = if request.format == MimeType::Pdf {
                                    export::renderer_path().or_else(|| {
                                        acorn_host::command::prerequisite::renderer_path(
                                            &companion,
                                            option_env!("ACORN_COMPANION_SHA256").unwrap_or(""),
                                            token.clone(),
                                        )
                                    })
                                } else {
                                    None
                                };
                                Artifact::prepare(
                                    &companion,
                                    option_env!("ACORN_COMPANION_SHA256").unwrap_or(""),
                                    renderer.as_deref(),
                                    reference.as_deref(),
                                    &request,
                                    token,
                                )
                                .map(|artifact| (artifact, names))
                            })
                        })
                    })
                    .await
                    .map_err(|_| "Export worker stopped".to_string())
                    .and_then(core::convert::identity),
                    | Err(error) => Err(error),
                }
            }
            .and_then(|(artifact, names)| {
                state
                    .0
                    .lock()
                    .map_err(|_| "Export state is unavailable".to_string())
                    .and_then(|mut cache| cache.store(artifact))
                    .map(|mut metadata| {
                        if !names.is_empty() {
                            if let Some(object) = metadata.as_object_mut() {
                                object.insert("activities".into(), json!(names));
                            }
                        }
                        metadata
                    })
            });
            if let Ok(mut operation) = active.0.lock() {
                *operation = None;
            }
            result
        }
        | Err(error) => Err(error),
    }
}
#[tauri::command]
pub(crate) async fn renderer_status(app: tauri::AppHandle, active: State<'_, ChatState>) -> Result<bool, String> {
    let prepared = active
        .0
        .lock()
        .map_err(|_| "Operation state is unavailable".to_string())
        .and_then(|mut active| {
            if active.is_some() {
                Err("Another native operation is already running".to_string())
            } else {
                let token = CancellationToken::new();
                *active = Some(token.clone());
                Ok(token)
            }
        });
    match prepared {
        | Ok(token) => {
            let result = match app.path().resource_dir() {
                | Ok(directory) => tauri::async_runtime::spawn_blocking(move || {
                    let companion = directory.join("companion").join(if cfg!(windows) { "acorn.exe" } else { "acorn" });
                    export::renderer_path()
                        .or_else(|| {
                            acorn_host::command::prerequisite::renderer_path(&companion, option_env!("ACORN_COMPANION_SHA256").unwrap_or(""), token)
                        })
                        .is_some()
                })
                .await
                .map_err(|_| "Renderer inspection worker stopped".to_string()),
                | Err(_) => Err("Cannot locate the bundled companion".into()),
            };
            if let Ok(mut operation) = active.0.lock() {
                *operation = None;
            }
            result
        }
        | Err(why) => Err(why),
    }
}
#[tauri::command]
pub(crate) async fn save_export(state: State<'_, ExportState>, id: u64) -> Result<bool, String> {
    let artifact = state
        .0
        .lock()
        .map_err(|_| "Export state is unavailable".to_string())
        .and_then(|mut cache| cache.take(id));
    match artifact {
        | Err(error) => Err(error),
        | Ok(artifact) => match rfd::AsyncFileDialog::new()
            .set_file_name(&artifact.name)
            .add_filter("Exported document", &[MimeType::from(artifact.name.as_str()).file_type()])
            .save_file()
            .await
        {
            | None => Ok(false),
            | Some(file) => {
                let path = file.path().to_path_buf();
                tauri::async_runtime::spawn_blocking(move || {
                    fs::write_bytes(path, &artifact.bytes)
                        .map(|()| true)
                        .map_err(|_| "Cannot save the selected export destination".to_string())
                })
                .await
                .map_err(|_| "Save worker stopped".to_string())
                .and_then(core::convert::identity)
            }
        },
    }
}

#[cfg(test)]
mod tests;
