//! Bounded staging, inspection and reviewed application of local intake batches.
use super::{command, private_directory, verify};
use crate::fs::{file_checksum, TempDir};
use acorn_cmd::{CancellationToken, CaptureLimits, ExecutionOptions, ProcessTermination};
use core::time::Duration;
use data_encoding::HEXLOWER;
use ring::digest::{digest as sha256, SHA256};
use serde_json::{json, Value};
use std::{fs, path::Path};

/// Reviewed admission of a partial discovery draft to an existing local database.
pub mod candidate;
/// Private reviewed remote capture and admission.
pub mod capture;

/// Reviewed exact-selection callback delivery.
pub mod delivery;
/// Reviewed local logbook promotion.
pub mod graduation;

/// Scoped remote review export.
pub mod remote;

/// Apply a batch only after reproducing its exact configuration-bound inspection.
///
/// The CLI revalidates proposals and locks destinations. Cancellation can leave completed project writes.
pub fn apply(
    companion: &Path,
    digest: &str,
    config: &Path,
    batch_id: &str,
    reviewed: &str,
    cancellation: CancellationToken,
) -> Result<Value, String> {
    inspect(companion,digest,config,batch_id,cancellation.clone()).and_then(|current| {
        if current.get("sha256").and_then(Value::as_str)!=Some(reviewed) {Err("The batch, local indexes or configuration changed. Inspect and approve again.".into())}
        else {TempDir::create("acorn-intake-apply").map_err(|_|"Cannot isolate batch application".to_string()).and_then(|directory|{
            private_directory(directory.path()).and_then(|()|fs::write(directory.path().join(".env"),"")
                .and_then(|()|fs::write(directory.path().join(".acorn.json"),"{}"))
                .map_err(|_|"Cannot isolate batch application settings".to_string()))
                .and_then(|()|command(companion,None).current_dir(directory.path()).env("NO_COLOR","1")
                    .args(["--offline","--no-local-database","--no-clear-cache","intake","apply","--config"]).arg(config)
                    .arg("--batch-id").arg(batch_id).arg("--yes")
                    .checked_execute(&ExecutionOptions::new().with_cancellation(cancellation).with_timeout(Duration::from_secs(120))
                        .with_capture_limits(CaptureLimits::new(Some(1024*1024),Some(16384))))
                    .map_err(|_|"Batch application failed, timed out or was cancelled; some projects may already have changed. Inspect the batch again before retrying.".to_string()))
                .map(|_|json!({"batch_id":batch_id,"message":"Reviewed batch application completed. Inspect again to see current project states. No callbacks were sent."}))
        })}
    })
}
/// Inspect a batch using only a native-selected existing configuration; no stage/apply/delivery.
pub fn inspect(companion: &Path, digest: &str, config: &Path, batch_id: &str, cancellation: CancellationToken) -> Result<Value, String> {
    validate_batch(batch_id).and_then(|()|fs::symlink_metadata(config).map_err(|_|"Selected configuration is unavailable".to_string()))
        .and_then(|metadata|if metadata.file_type().is_file() && metadata.len()<=256*1024 {Ok(())}else{Err("Choose a regular ACRE configuration of at most 256 KiB".into())})
        .and_then(|()|fs::canonicalize(config).map_err(|_|"Cannot resolve the selected configuration".to_string()))
        .and_then(|config|verify(companion,digest,cancellation.clone()).and_then(|_|TempDir::create("acorn-intake-inspection")
            .map_err(|_|"Cannot isolate intake inspection".to_string())).and_then(|directory|{
                private_directory(directory.path()).and_then(|()|fs::write(directory.path().join(".env"),"")
                    .and_then(|()|fs::write(directory.path().join(".acorn.json"),"{}"))
                    .map_err(|_|"Cannot isolate intake settings".to_string()))
                    .and_then(|()|command(companion,None).current_dir(directory.path()).env("NO_COLOR","1")
                        .args(["--offline","--no-local-database","--no-clear-cache","intake","inspect","--config"]).arg(&config)
                        .arg("--batch-id").arg(batch_id)
                        .checked_execute(&ExecutionOptions::new().with_cancellation(cancellation).with_timeout(Duration::from_secs(120))
                            .with_capture_limits(CaptureLimits::new(Some(1024*1024),Some(16384))))
                        .map_err(|_|"Cannot inspect this local batch. Check its ID, original staging configuration and batch files; the request may also have timed out or been cancelled.".to_string()))
                    .and_then(|output|{
                        if output.stdout().truncated_bytes()>0 || output.stdout().truncated_lines()>0 {Err("Intake inspection exceeds 1 MiB or 16384 lines".into())}
                        else {core::str::from_utf8(output.stdout().bytes()).map_err(|_|"Intake inspection is not UTF-8".to_string()).and_then(|text|{
                            let text=match config.parent().and_then(Path::to_str){Some(root)=>text.replace(root,"<selected workspace>"),None=>text.to_string()};
                            file_checksum(&config,None).map_err(|_|"Cannot bind the selected configuration to this review".to_string()).map(|config_hash| {
                            let bound=json!({"batch_id":batch_id,"configuration_sha256":config_hash.checksum_value,"report":text}).to_string();
                            json!({"sha256":HEXLOWER.encode(sha256(&SHA256,bound.as_bytes()).as_ref()),"batch_id":batch_id,"configuration":config.file_name().and_then(|name|name.to_str()).unwrap_or("ACRE configuration"),"report":text,"effects":"Read-only inspection. No staging, apply, export, callbacks or remote access. Inspect again after local changes; paths beneath the selected workspace are redacted."})
                            })
                        })}
                    })
            }))
}
/// Stage a native-selected durable JSONL file, then inspect its persisted review proposal.
///
/// This writes batch records beside the configuration, never canonical project indexes or callbacks.
pub fn stage(companion: &Path, digest: &str, config: &Path, source: &Path, cancellation: CancellationToken) -> Result<Value, String> {
    [(config, 256 * 1024), (source, 10 * 1024 * 1024)].into_iter().try_for_each(|(path, limit)| {
        fs::symlink_metadata(path).map_err(|_| "Selected intake file is unavailable".to_string()).and_then(|metadata| {
            if metadata.file_type().is_file() && metadata.len() <= limit { Ok(()) }
            else { Err("Choose regular files: configuration at most 256 KiB and JSONL at most 10 MiB".into()) }
        })
    }).and_then(|()| fs::canonicalize(config).and_then(|config| fs::canonicalize(source).map(|source| (config, source)))
        .map_err(|_| "Cannot resolve the selected intake files".to_string()))
    .and_then(|(config, source)| verify(companion, digest, cancellation.clone()).and_then(|_| TempDir::create("acorn-intake-stage")
        .map_err(|_| "Cannot isolate intake staging".to_string())).and_then(|directory| {
        private_directory(directory.path()).and_then(|()| fs::write(directory.path().join(".env"), "")
            .and_then(|()| fs::write(directory.path().join(".acorn.json"), "{}"))
            .map_err(|_| "Cannot isolate staging settings".to_string()))
        .and_then(|()| command(companion, None).current_dir(directory.path()).env("NO_COLOR", "1")
            .args(["--offline", "--no-local-database", "--no-clear-cache", "intake", "stage", "--batch", "--config"])
            .arg(&config).arg("--source").arg(source)
            .execute(&ExecutionOptions::new().with_cancellation(cancellation.clone()).with_timeout(Duration::from_secs(120))
                .with_capture_limits(CaptureLimits::new(Some(1024 * 1024), Some(16384))))
            .map_err(|_| "Staging failed; local review records may have been created. No indexes were applied.".to_string()))
        .and_then(|output| {
            if output.termination() != ProcessTermination::Exited || output.stdout().truncated_bytes() > 0 || output.stdout().truncated_lines() > 0 {
                Err("Staging was interrupted or exceeded output limits; inspect local review records before retrying. No indexes were applied.".into())
            } else {
                core::str::from_utf8(output.stdout().bytes()).map_err(|_| "Invalid staging response".to_string())
                    .and_then(|text| eserde::json::from_str::<Value>(text).map_err(|_| "Staging could not produce a batch summary. Check the configuration and JSONL source.".to_string()))
                    .and_then(|summary| {
                        let batch = summary.get("batchId").and_then(Value::as_str).ok_or_else(|| "Staging response has no batch ID".to_string());
                        batch.and_then(|batch| inspect(companion, digest, &config, batch, cancellation)
                            .map_err(|why| format!("Batch {batch} was staged, but inspection failed: {why}. Retain this ID to inspect again."))
                            .map(|mut value| {
                            if let Some(fields) = value.as_object_mut() {
                                fields.insert("staging".into(), summary.clone());
                                fields.insert("effects".into(), json!("Staged local review records and inspected the batch. No project indexes were applied and no callbacks were sent. Keep the original configuration and JSONL file unchanged until applying; review rejected lines before proceeding."));
                            }
                            value
                        }))
                    })
            }
        })
    }))
}
/// Reject malformed batch identifiers before a native picker or process starts.
pub fn validate_batch(id: &str) -> Result<(), String> {
    if id.len() == 64 && id.bytes().all(|byte| byte.is_ascii_hexdigit()) {
        Ok(())
    } else {
        Err("Enter the 64-character batch ID returned by intake staging".into())
    }
}
