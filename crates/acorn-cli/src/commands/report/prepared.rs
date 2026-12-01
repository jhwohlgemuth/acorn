//! Review and publish retained report bytes using the existing GitLab package lifecycle.
use crate::{cli::arguments::Report, io::write_stdout};
use acorn::io::api::{
    gitlab::{Options, Package, PackageLifecycle, PackageOptions, ReportManifest},
    Configuration,
};
use acorn_host::command::{export::MAX_ARTIFACT_BYTES, report::Request};
use acorn_schema::standard::rads::ReportingWindow;
use color_eyre::eyre::{eyre, Report as Error, Result};
use data_encoding::HEXLOWER;
use ring::digest::{digest, SHA256};
use serde_json::{json, Value};
use std::{
    fs::{self, File},
    io::Read,
    path::Path,
};

fn bounded(path: &Path, limit: usize) -> Result<Vec<u8>> {
    fs::symlink_metadata(path).map_err(Error::new).and_then(|metadata| {
        if !metadata.file_type().is_file() || metadata.len() > limit as u64 {
            Err(eyre!("Prepared report input is not a bounded regular file"))
        } else {
            File::open(path).map_err(Error::new).and_then(|file| {
                let mut bytes = Vec::new();
                file.take((limit as u64).saturating_add(1))
                    .read_to_end(&mut bytes)
                    .map_err(Error::new)
                    .and_then(|_| {
                        if bytes.len() > limit {
                            Err(eyre!("Prepared report input exceeds its limit"))
                        } else {
                            Ok(bytes)
                        }
                    })
            })
        }
    })
}
fn report_pdf(directory: &Path, has_updates: bool) -> Result<Option<Vec<u8>>> {
    let path = directory.join("report.pdf");
    if has_updates {
        bounded(&path, MAX_ARTIFACT_BYTES).and_then(|pdf| {
            if pdf.starts_with(b"%PDF-") {
                Ok(Some(pdf))
            } else {
                Err(eyre!("Prepared artifact is not a PDF"))
            }
        })
    } else {
        match fs::symlink_metadata(path) {
            | Ok(_) => Err(eyre!("No-change preparation must not contain a PDF")),
            | Err(why) if why.kind() == std::io::ErrorKind::NotFound => Ok(None),
            | Err(why) => Err(Error::new(why)),
        }
    }
}
fn review(directory: &Path) -> Result<(Package, ReportManifest, Option<Vec<u8>>, Value)> {
    bounded(&directory.join("request.json"),512*1024).and_then(|bytes|String::from_utf8(bytes).map_err(Error::new))
        .and_then(|text|eserde::json::from_str::<Request>(&text).map_err(Error::new))
        .and_then(|request|request.validate().map_err(|why|eyre!(why)).map(|domain|(request,domain)))
        .and_then(|(request,domain)|request.updates().map_err(|why|eyre!(why)).and_then(|updates|
            report_pdf(directory,!updates.entries.is_empty()).and_then(|pdf| {
                Package::new(Options::from_env().with_domain(domain).with_identifier(request.project.to_string()),PackageOptions::new(&request.package,&request.project_id))
                    .and_then(|package|ReportingWindow::new(request.from.as_deref(),&request.through).map_err(|why|eyre!(why))
                        .and_then(|window|ReportManifest::new(&request.package,&request.project_id,&request.commit,&window,
                            updates.entries.iter().map(|entry|entry.identifier().to_string()).collect(),request.pipeline_id.to_string(),request.job_id.to_string(),pdf.as_deref(),String::new()))
                        .and_then(|manifest|package.url(&manifest.version,if pdf.is_some(){"report.pdf"}else{"manifest.json"})
                            .map(|url|ReportManifest{authenticated_url:url,..manifest}))
                        .and_then(|manifest|serde_json::to_string_pretty(&manifest).map_err(Error::new).map(|text|(manifest,format!("{text}\n"))))
                        .and_then(|(manifest,manifest_json)|serde_json::to_vec(&json!({"request":request,"manifest":manifest})).map_err(Error::new)
                            .map(|bytes|{
                                let value=json!({"manifest":manifest,"sha256":HEXLOWER.encode(digest(&SHA256,&bytes).as_ref()),"pdf_bytes":pdf.as_ref().map_or(0,Vec::len),
                                    "has_pdf":pdf.is_some(),"manifest_json":manifest_json,"source_sha256":HEXLOWER.encode(digest(&SHA256,request.content.as_bytes()).as_ref()),
                                    "origin":request.origin,"gitlab_project":request.project,"profile":request.profile,
                                    "source_identity":"The commit, pipeline and job identifiers were supplied by the user; ACORN does not verify their relationship to this local snapshot.",
                                    "effects":if pdf.is_some(){"Upload this retained PDF and its manifest to the displayed GitLab package. No regeneration or callbacks. Cancellation may leave a partial package; retry retains these exact bytes."}else{"Publish only the displayed no-change manifest. No PDF, renderer or callbacks are involved."}});
                                (package,manifest,pdf,value)
                            })))
            })))
}
/// Review locally or explicitly publish the exact retained artifact and target digest.
pub(crate) async fn run(arguments: &Report, offline: bool) -> Result<()> {
    let reviewed = arguments
        .prepared
        .as_deref()
        .ok_or_else(|| eyre!("Prepared report directory required"))
        .and_then(review);
    let output = match reviewed {
        | Ok((package, manifest, pdf, value)) => {
            if arguments.dry_run {
                Ok(value)
            } else if offline {
                Err(eyre!("Prepared report publication is unavailable offline"))
            } else if arguments.reviewed_digest.as_deref() != value.get("sha256").and_then(Value::as_str) {
                Err(eyre!("Prepared report or target changed; review its exact digest again"))
            } else {
                let published = match pdf.as_deref() {
                    | Some(pdf) => package.publish_reviewed(&manifest, pdf).await,
                    | None => package.publish_reviewed_no_changes(&manifest).await,
                };
                published.map(|()|json!({"published":true,"manifest":manifest,"sha256":value.get("sha256"),"message":if pdf.is_some(){"The retained PDF and manifest were published; no callbacks were sent."}else{"The no-change manifest was published without a PDF or callbacks."}}))
            }
        }
        | Err(why) => Err(why),
    };
    output
        .and_then(|value| serde_json::to_string_pretty(&value).map_err(Error::new))
        .map(|text| write_stdout(format!("{text}\n")))
}
