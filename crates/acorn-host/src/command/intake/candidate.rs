//! Pinned companion adapter for one native-retained database admission review.
use super::super::{command, private_directory, verify};
use crate::fs::TempDir;
use acorn_cmd::{CancellationToken, CaptureLimits, ExecutionOptions};
use core::time::Duration;
use serde_json::Value;
use std::{fs, path::Path};

/// Preview or apply an exact native-retained review. No database path is accepted from the page.
pub fn run(
    companion: &Path,
    digest: &str,
    database: &Path,
    draft: &Value,
    expected: Option<&Value>,
    cancellation: CancellationToken,
) -> Result<Value, String> {
    validate(draft).and_then(|()|verify(companion,digest,cancellation.clone())).and_then(|_| {
        TempDir::create("acorn-candidate").map_err(|_|"Cannot isolate candidate review".to_string()).and_then(|directory| {
            private_directory(directory.path()).and_then(|()| {
                fs::write(directory.path().join(".env"),"").and_then(|()|fs::write(directory.path().join(".acorn.json"),"{}"))
                    .and_then(|()|fs::write(directory.path().join("draft.json"),draft.to_string()))
                    .and_then(|()|if let Some(expected)=expected {fs::write(directory.path().join("review.json"),expected.to_string())}else{Ok(())})
                    .map_err(|_|"Cannot stage candidate review".to_string())
            }).and_then(|()| {
                let base=command(companion,None).current_dir(directory.path()).args(["--quiet","--offline","--no-local-database","--no-clear-cache","intake","review","candidate","--database"]).arg(database).arg("--draft").arg(directory.path().join("draft.json"));
                let invocation=if expected.is_some(){base.arg("--yes").arg("--expected").arg(directory.path().join("review.json"))}else{base};
                invocation.checked_execute(&ExecutionOptions::new().with_cancellation(cancellation).with_timeout(Duration::from_secs(30)).with_capture_limits(CaptureLimits::new(Some(2*1024*1024),Some(16384))))
                    .map_err(|_|if expected.is_some(){"Admission failed, changed, timed out or was cancelled. Inspect the database before retrying; a commit may have completed.".into()}else{"Cannot review this draft/database; choose an existing SQLite database and valid draft.".to_string()})
            }).and_then(|output| {
                if output.stdout().truncated_bytes()>0||output.stdout().truncated_lines()>0 {Err("Candidate review exceeds its output limit".into())}
                else {core::str::from_utf8(output.stdout().bytes()).map_err(|_|"Invalid candidate report encoding".to_string())
                    .and_then(|text|eserde::json::from_str::<Value>(text).map_err(|_|"Invalid candidate report".to_string()))}
            })
        })
    })
}
/// Bound page-supplied draft bytes before any native picker or process.
pub fn validate(draft: &Value) -> Result<(), String> {
    let fields = draft.as_object();

    let invalid_candidate_draft = draft.to_string().len() > 2 * 1024 * 1024
        || fields.is_none_or(|fields| fields.len() != 3)
        || !draft.get("data").is_some_and(Value::is_object)
        || !draft.get("provenance").is_some_and(Value::is_array)
        || !draft.get("identities").and_then(Value::as_array).is_some_and(|ids| {
            !ids.is_empty()
                && ids.len() <= 100
                && ids.iter().all(|id| {
                    id.as_str()
                        .is_some_and(|id| !id.trim().is_empty() && id.len() <= 2048 && !id.chars().any(char::is_control))
                })
        });
    if invalid_candidate_draft {
        Err("Select a bounded project draft with data, identities and provenance".into())
    } else {
        Ok(())
    }
}
