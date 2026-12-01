//! Fixed companion calls; filesystem authority is held only by the native controller.
use super::{command, private_directory, verify, CancellationToken, CaptureLimits, Duration, ExecutionOptions, TempDir, Value};
use std::{
    fs,
    path::{Path, PathBuf},
};

/// Separate read-only inspection, consented evaluation and exact proposal application.
pub enum Request<'a> {
    /// Inspect source identity and capabilities without evaluation.
    Inspect(&'a Sources),
    /// Evaluate the exact retained inspection; boolean grants declared network reads.
    Evaluate(&'a Sources, &'a Value, bool),
    /// Apply exact native-retained proposals without re-evaluation.
    Apply(&'a Value),
}
/// Explicit native selections retained across the inspection/evaluation sequence.
pub struct Sources {
    /// Selected Rhai file.
    pub script: PathBuf,
    /// Selected deployment manifest.
    pub manifest: PathBuf,
    /// Selected input file beneath the common root.
    pub input: PathBuf,
    /// Selected common capability root.
    pub root: PathBuf,
    /// Closed workflow hook name.
    pub hook: String,
}
/// Execute one fixed effect-review command against the verified companion.
pub fn run(companion: &Path, digest: &str, request: Request<'_>, token: CancellationToken) -> Result<Value, String> {
    verify(companion,digest,token.clone()).and_then(|_|TempDir::create("acorn-hook-effects").map_err(|_|"Cannot isolate hook operation".to_string())).and_then(|directory| {
        private_directory(directory.path()).and_then(|()|fs::write(directory.path().join(".env"),"").and_then(|()|fs::write(directory.path().join(".acorn.json"),"{}")).map_err(|_|"Cannot isolate hook settings".to_string())).and_then(|()| {
            let base=command(companion,None).current_dir(directory.path()).args(["--quiet","--no-local-database","--no-clear-cache"]);
            let (base,source,expected)=match request {
                Request::Inspect(source)=>(base.arg("--offline").args(["exec","hook","review"]),Some(source),None),
                Request::Evaluate(source,expected,network)=>{
                    let base=if network {base}else{base.arg("--offline")};
                    let base=base.args(["exec","hook","review"]);
                    (if network {base.arg("--network")}else{base},Some(source),Some(expected))
                },
                Request::Apply(expected)=>(base.arg("--offline").args(["exec","hook","apply","--yes"]),None,Some(expected)),
            };
            let base=if let Some(source)=source {
                if ["check","enrich","format","link","validate"].contains(&source.hook.as_str()) {
                    Ok(base.arg("--script").arg(&source.script).arg("--manifest").arg(&source.manifest).arg("--input").arg(&source.input).arg("--root").arg(&source.root).arg("--hook").arg(&source.hook))
                }else{Err("Choose a supported workflow hook".to_string())}
            }else{Ok(base)};
            base.and_then(|base|match expected {
                Some(review)=>{
                    let content=review.to_string();
                    if content.len()>16*1024*1024 {Err("Hook review exceeds 16 MiB".into())}
                    else{fs::write(directory.path().join("review.json"),content).map_err(|_|"Cannot stage retained review".to_string()).map(|()|base.arg(if source.is_some(){"--expected"}else{"--review"}).arg(directory.path().join("review.json")))}
                },None=>Ok(base),
            }).and_then(|base|base.checked_execute(&ExecutionOptions::new().with_cancellation(token).with_timeout(Duration::from_secs(120)).with_capture_limits(CaptureLimits::new(Some(16*1024*1024),Some(131072))))
                .map_err(|_|"Hook operation failed, changed, timed out or was cancelled. Reinspect sources before retrying. After an Apply failure, inspect destinations; rollback may be incomplete.".to_string()))
                .and_then(|output| {
                    if output.stdout().truncated_bytes()>0||output.stdout().truncated_lines()>0 {Err("Hook result exceeds its bounded report size".into())}
                    else{core::str::from_utf8(output.stdout().bytes()).map_err(|_|"Invalid hook result encoding".to_string()).and_then(|text|eserde::json::from_str::<Value>(text).map_err(|_|"Invalid hook result".into()))}
                })
        })
    })
}
