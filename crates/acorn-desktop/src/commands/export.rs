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
                let metadata = json!({"id":id,"name":artifact.name,"bytes":artifact.bytes.len()});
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
        | Err(error) => Err(error),
        | Ok(token) => {
            let reference = if request.format == MimeType::Powerpoint {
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
            let result = match reference.and_then(|reference| {
                app.path()
                    .resource_dir()
                    .map(|directory| (directory, reference))
                    .map_err(|_| "Cannot locate the bundled companion".to_string())
            }) {
                | Err(error) => Err(error),
                | Ok((directory, reference)) => tauri::async_runtime::spawn_blocking(move || {
                    let companion = directory.join("companion").join(if cfg!(windows) { "acorn.exe" } else { "acorn" });
                    reference.as_deref().map(export::read_reference).transpose().and_then(|reference| {
                        Artifact::prepare(
                            &companion,
                            option_env!("ACORN_COMPANION_SHA256").unwrap_or(""),
                            export::renderer_path().as_deref(),
                            reference.as_deref(),
                            &request,
                            token,
                        )
                    })
                })
                .await
                .map_err(|_| "Export worker stopped".to_string())
                .and_then(core::convert::identity),
            }
            .and_then(|artifact| {
                state
                    .0
                    .lock()
                    .map_err(|_| "Export state is unavailable".to_string())
                    .and_then(|mut cache| cache.store(artifact))
            });
            if let Ok(mut operation) = active.0.lock() {
                *operation = None;
            }
            result
        }
    }
}
#[tauri::command]
pub(crate) fn renderer_status() -> bool {
    export::renderer_path().is_some()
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
mod tests {
    use super::*;

    fn artifact() -> Artifact {
        Artifact {
            bytes: b"%PDF-fixture".to_vec(),
            name: "fixture.pdf".into(),
        }
    }

    #[test]
    fn test_only_latest_generation_can_be_saved_once() {
        let mut cache = ExportCache::default();
        let first = cache.store(artifact()).unwrap().get("id").and_then(Value::as_u64).unwrap();
        let second = cache.store(artifact()).unwrap().get("id").and_then(Value::as_u64).unwrap();
        assert!(cache.take(first).is_err());
        assert_eq!(cache.take(second).unwrap().bytes, b"%PDF-fixture");
        assert!(cache.take(second).is_err());
    }
    #[test]
    fn test_prepared_metadata_never_contains_artifact_bytes() {
        let mut cache = ExportCache::default();
        let result = cache.store(artifact()).unwrap();
        assert_eq!(result.as_object().unwrap().len(), 3);
        assert!(!result.to_string().contains("%PDF"));
    }
}
