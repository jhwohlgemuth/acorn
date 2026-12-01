//! Native-retained report bytes, protected publication credentials and explicit Save.
use super::ChatState;
use crate::credentials::{self, Kind, NativeStore, Scope};
use acorn_host::{
    command::{
        export,
        report::{Prepared, Request},
    },
    fs,
};
use alloc::{collections::BTreeMap, sync::Arc};
use secrecy::ExposeSecret;
use serde_json::{json, Value};
use std::sync::Mutex;
use tauri::{Manager, State};

#[derive(Default)]
struct Cache {
    generation: u64,
    prepared: BTreeMap<u64, Arc<Prepared>>,
    receipts: BTreeMap<u64, Value>,
}
#[derive(Default)]
pub(crate) struct ReportState(Mutex<Cache>);
impl ReportState {
    fn get(&self, id: u64) -> Result<Arc<Prepared>, String> {
        self.0.lock().map_err(|_| "Report state unavailable".to_string()).and_then(|cache| {
            cache
                .prepared
                .get(&id)
                .map(Arc::clone)
                .ok_or_else(|| "Report preview expired; prepare the selected source again".into())
        })
    }
}
fn check_queue(existing: impl Iterator<Item = (usize, Value)>, source_bytes: usize, review: &Value) -> Result<(), String> {
    let target = |review: &Value| {
        review
            .pointer("/manifest/authenticatedUrl")
            .and_then(Value::as_str)
            .and_then(|url| url.rsplit_once('/'))
            .map(|(directory, _)| directory.to_string())
    };
    let candidate = target(review);
    let (count, sources, pdfs, duplicate) = existing.fold(
        (
            1_usize,
            source_bytes,
            review.get("pdf_bytes").and_then(Value::as_u64).unwrap_or(u64::MAX),
            false,
        ),
        |(count, sources, pdfs, duplicate), (bytes, entry)| {
            (
                count.saturating_add(1),
                sources.saturating_add(bytes),
                pdfs.saturating_add(entry.get("pdf_bytes").and_then(Value::as_u64).unwrap_or(u64::MAX)),
                duplicate || target(&entry) == candidate,
            )
        },
    );
    if candidate.is_none() {
        Err("Companion returned an invalid report destination".into())
    } else if count > 500 || sources > 2 * 1024 * 1024 || pdfs > 8 * 1024 * 1024 {
        Err("Report queue exceeds 500 projects, 2 MiB of source JSON or 8 MiB of PDFs. Discard saved or published reports before adding more.".into())
    } else if duplicate {
        Err("This package version is already queued. Discard its existing preparation before replacing it.".into())
    } else {
        Ok(())
    }
}
#[tauri::command]
pub(crate) fn discard_report(state: State<'_, ReportState>, id: u64) -> Result<(), String> {
    state.0.lock().map_err(|_| "Report state unavailable".to_string()).map(|mut cache| {
        cache.prepared.remove(&id);
        cache.receipts.remove(&id);
    })
}
#[tauri::command]
pub(crate) fn list_reports(state: State<'_, ReportState>) -> Result<Vec<Value>, String> {
    state.0.lock().map_err(|_| "Report state unavailable".to_string()).map(|cache| {
        cache
            .prepared
            .iter()
            .map(|(id, report)| json!({"id":id,"review":report.as_ref().as_ref(),"receipt":cache.receipts.get(id)}))
            .collect()
    })
}
#[tauri::command]
pub(crate) async fn prepare_report(
    app: tauri::AppHandle,
    active: State<'_, ChatState>,
    state: State<'_, ReportState>,
    request: Request,
) -> Result<Value, String> {
    let ready = request.validate().and_then(|_| active.claim());
    match ready {
        | Ok(token) => {
            let result = match app.path().resource_dir() {
                | Ok(directory) => tauri::async_runtime::spawn_blocking(move || {
                    let companion = directory.join("companion").join(if cfg!(windows) { "acorn.exe" } else { "acorn" });
                    let renderer = export::renderer_path();
                    Prepared::prepare(
                        &companion,
                        option_env!("ACORN_COMPANION_SHA256").unwrap_or(""),
                        renderer.as_deref(),
                        request,
                        token,
                    )
                })
                .await
                .map_err(|_| "Report preparation worker stopped".to_string())
                .and_then(core::convert::identity),
                | Err(_) => Err("Cannot locate bundled companion".into()),
            }
            .and_then(|report| {
                state.0.lock().map_err(|_| "Report state unavailable".to_string()).and_then(|mut cache| {
                    let review = report.as_ref();
                    check_queue(
                        cache
                            .prepared
                            .values()
                            .map(|item| (item.request().content.len(), item.as_ref().as_ref().clone())),
                        report.request().content.len(),
                        review,
                    )
                    .and_then(|()| {
                        cache
                            .generation
                            .checked_add(1)
                            .ok_or_else(|| "Report generation limit reached".to_string())
                    })
                    .map(|id| {
                        cache.generation = id;
                        let value = json!({"id":id,"review":report.as_ref()});
                        cache.prepared.insert(id, Arc::new(report));
                        value
                    })
                })
            });
            if let Ok(mut active) = active.0.lock() {
                *active = None;
            }
            result
        }
        | Err(why) => Err(why),
    }
}
#[tauri::command]
pub(crate) async fn publish_report(
    app: tauri::AppHandle,
    active: State<'_, ChatState>,
    state: State<'_, ReportState>,
    id: u64,
    sha256: String,
    consent: bool,
) -> Result<Value, String> {
    let ready = state.get(id).and_then(|report| {
        if !consent || report.as_ref().as_ref().get("sha256").and_then(Value::as_str) != Some(sha256.as_str()) {
            Err("Authorize the exact reviewed report and destination".into())
        } else {
            active.claim().map(|token| (report, token))
        }
    });
    match ready {
        | Ok((report, token)) => {
            let result = match app.path().resource_dir() {
                | Ok(directory) => tauri::async_runtime::spawn_blocking(move || {
                    let request = report.request();
                    credentials::load(
                        &NativeStore,
                        Scope {
                            kind: Kind::Gitlab,
                            origin: request.origin.clone(),
                            profile: request.profile.clone(),
                        },
                    )
                    .and_then(|secret| {
                        let companion = directory.join("companion").join(if cfg!(windows) { "acorn.exe" } else { "acorn" });
                        report.publish(
                            &companion,
                            option_env!("ACORN_COMPANION_SHA256").unwrap_or(""),
                            &sha256,
                            secret.expose_secret(),
                            true,
                            token,
                        )
                    })
                })
                .await
                .map_err(|_| "Report publication worker stopped; inspect the target before retrying".to_string())
                .and_then(core::convert::identity),
                | Err(_) => Err("Cannot locate bundled companion".into()),
            };
            if let Ok(receipt) = &result {
                if let Ok(mut cache) = state.0.lock() {
                    if cache.prepared.contains_key(&id) {
                        cache.receipts.insert(id, receipt.clone());
                    }
                }
            }
            if let Ok(mut active) = active.0.lock() {
                *active = None;
            }
            result
        }
        | Err(why) => Err(why),
    }
}
#[tauri::command]
pub(crate) async fn save_report(state: State<'_, ReportState>, id: u64) -> Result<bool, String> {
    match state.get(id) {
        | Ok(report) => {
            let report_destination = rfd::AsyncFileDialog::new()
                .set_file_name(format!("{}-report.pdf", report.request().project_id))
                .add_filter("Prepared PDF", &["pdf"])
                .save_file()
                .await;
            match report_destination {
                | None => Ok(false),
                | Some(file) => tauri::async_runtime::spawn_blocking(move || {
                    report
                        .pdf()
                        .and_then(|bytes| fs::write_bytes(file.path(), &bytes).map_err(|_| "Cannot save the selected report destination".to_string()))
                        .map(|()| true)
                })
                .await
                .map_err(|_| "Report Save worker stopped".to_string())
                .and_then(core::convert::identity),
            }
        }
        | Err(why) => Err(why),
    }
}

#[cfg(test)]
mod tests;
