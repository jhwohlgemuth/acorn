//! Native destination authority for saving an already reviewed workspace snapshot.
use acorn_host::command::snapshot::{PreparedSnapshot, SnapshotFile};
use serde_json::{json, Value};

#[tauri::command]
pub(crate) async fn save_snapshot(files: Vec<SnapshotFile>) -> Result<Option<Value>, String> {
    match PreparedSnapshot::try_from(files) {
        | Ok(snapshot) => {
            let snapshot_parent = rfd::AsyncFileDialog::new()
                .set_title("Choose parent for a new ACORN snapshot folder")
                .pick_folder()
                .await;
            match snapshot_parent {
                | None => Ok(None),
                | Some(parent) => tauri::async_runtime::spawn_blocking(move || snapshot.save(parent.path()))
                    .await
                    .map_err(|_| "Snapshot save worker stopped".to_string())
                    .and_then(core::convert::identity)
                    .map(|name| Some(json!({"name":name}))),
            }
        }
        | Err(why) => Err(why),
    }
}
