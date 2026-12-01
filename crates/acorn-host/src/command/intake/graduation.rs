//! Local index promotion through the CLI's digest checks, validation and durable backups.
use super::super::{command, private_directory, verify};
use crate::fs::TempDir;
use acorn_cmd::{CancellationToken, CaptureLimits, ExecutionOptions};
use core::time::Duration;
use serde_json::Value;
use std::{fs, path::Path};

/// Inspect or apply an explicit selection from a native-selected index.
///
/// Apply requires a retained review digest and nonempty accepted identifiers. No network or callbacks occur.
pub fn run(
    companion: &Path,
    digest: &str,
    index: &Path,
    expected: Option<&str>,
    accepted: &[String],
    apply: bool,
    cancellation: CancellationToken,
) -> Result<Value, String> {
    let valid_digest = expected.is_none_or(|value| {
        value
            .strip_prefix("sha256:")
            .is_some_and(|hex| hex.len() == 64 && hex.bytes().all(|b| b.is_ascii_hexdigit()))
    });

    let invalid_graduation_selection = !valid_digest
        || accepted.len() > 1000
        || accepted
            .iter()
            .any(|id| id.is_empty() || id.len() > 1024 || id.chars().any(char::is_control))
        || (apply && (expected.is_none() || accepted.is_empty()))
        || (!accepted.is_empty() && expected.is_none());
    if invalid_graduation_selection {
        Err("Review a nonempty, bounded entry selection against the current index digest".into())
    } else {
        fs::symlink_metadata(index).map_err(|_|"Selected index is unavailable".to_string()).and_then(|metadata|{
            if metadata.file_type().is_file() && metadata.len()<=10*1024*1024 {Ok(())}
            else {Err("Choose a regular research activity index of at most 10 MiB".into())}
        }).and_then(|()|fs::canonicalize(index).map_err(|_|"Cannot resolve the selected index".to_string()))
        .and_then(|index|verify(companion,digest,cancellation.clone()).and_then(|_|TempDir::create("acorn-graduation")
            .map_err(|_|"Cannot isolate index promotion".to_string())).and_then(|directory|{
            private_directory(directory.path()).and_then(|()|fs::write(directory.path().join(".env"),"")
                .and_then(|()|fs::write(directory.path().join(".acorn.json"),"{}"))
                .map_err(|_|"Cannot isolate promotion settings".to_string()))
                .and_then(|()|{
                    let base=command(companion,None).current_dir(directory.path())
                        .args(["--quiet","--offline","--no-local-database","--no-clear-cache","intake","run","--index"]).arg(&index);
                    let base=match expected{Some(expected)=>base.arg("--expected-digest").arg(expected),None=>base};
                    let base=accepted.iter().fold(base,|base,id|base.arg("--accept").arg(id));
                    let invocation=if apply{base}else{base.arg("--dry-run")};
                    invocation.checked_execute(&ExecutionOptions::new().with_cancellation(cancellation).with_timeout(Duration::from_secs(120))
                        .with_capture_limits(CaptureLimits::new(Some(1024*1024),Some(16384))))
                        .map_err(|_|if apply{"Promotion failed, timed out or was cancelled. Inspect the original index and its graduation backup before retrying; replacement may have completed.".to_string()}else{"Cannot review this index. Check its format, selected entries and source freshness; the request may have been cancelled.".to_string()})
                }).and_then(|output|{
                    if output.stdout().truncated_bytes()>0||output.stdout().truncated_lines()>0{Err("Promotion report exceeds 1 MiB or 16384 lines".into())}
                    else{core::str::from_utf8(output.stdout().bytes()).map_err(|_|"Promotion report is not UTF-8".to_string())
                        .and_then(|text|eserde::json::from_str::<Value>(text).map_err(|_|"Invalid promotion report".to_string()))
                        .map(|mut value|{
                            if let Some(fields)=value.as_object_mut(){
                                fields.insert("index".into(),Value::String(index.file_name().and_then(|name|name.to_str()).unwrap_or("selected index").into()));
                                if let Some(backup)=fields.get("backup").and_then(Value::as_str).and_then(|name|Path::new(name).file_name()).and_then(|name|name.to_str()).map(str::to_string){fields.insert("backup".into(),Value::String(backup));}
                            }value
                        })}
                })
        }))
    }
}
