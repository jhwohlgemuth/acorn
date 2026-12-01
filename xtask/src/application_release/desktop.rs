//! Validate the publication contract before packaging application releases.
#[path = "../../../crates/acorn-desktop/release/manifest.rs"]
#[allow(dead_code)]
mod manifest;
use reqwest::{blocking::Client, redirect::Policy};
use serde::Serialize;
use sha2::{Digest, Sha256};
use std::{
    fs,
    io::Read,
    path::{Path, PathBuf},
    time::Duration,
};

#[derive(Debug, Serialize)]
struct ReleaseFile {
    bytes: u64,
    path: PathBuf,
    sha256: String,
    url: String,
}
pub(super) fn check(root: &Path, version: &str) -> Result<(), String> {
    fs::read_to_string(root.join("crates/acorn-desktop/release/manifest.json"))
        .map_err(|why| format!("Cannot read desktop publication metadata: {why}"))
        .and_then(|content| manifest::parse(&content, version))
        .and_then(|catalog| {
            fs::read_to_string(root.join("crates/acorn-desktop/tauri.conf.json"))
                .map_err(|why| why.to_string())
                .and_then(|content| serde_json::from_str::<serde_json::Value>(&content).map_err(|why| why.to_string()))
                .and_then(|config| {
                    if config.get("identifier").and_then(serde_json::Value::as_str) == Some(catalog.identifier.as_str()) {
                        Ok(())
                    } else {
                        Err("Desktop publication identity differs from the Tauri bundle".into())
                    }
                })
        })
}
fn checksum(mut reader: impl Read) -> Result<(u64, String), String> {
    let mut digest = Sha256::new();
    let mut bytes = 0u64;
    let mut buffer = [0u8; 64 * 1024];
    loop {
        match reader.read(&mut buffer) {
            | Ok(0) => break Ok((bytes, format!("{:x}", digest.finalize()))),
            | Ok(size) => {
                digest.update(buffer.get(..size).unwrap_or_default());
                bytes += size as u64;
            }
            | Err(_) => break Err("Cannot read release artifact".into()),
        }
    }
}
/// Review all accepted artifacts, then optionally upload and verify public bytes.
pub(super) fn release(catalog: &Path, directory: &Path, version: &str, publish: bool) -> Result<(), String> {
    fs::read_to_string(catalog).map_err(|_|"Cannot read desktop publication catalog".to_string())
        .and_then(|content|review(&content,directory,version))
        .and_then(|files|{
            if publish {
                files.iter().try_for_each(|file|super::upload_artifact_with_digest(&file.path,&file.url,Some(&file.sha256)).and_then(|()|verify_public(file)))
                    .map(|()|println!("Published desktop artifacts match the catalog and are anonymously downloadable. Bundled channel metadata was not changed."))
            } else {
                serde_json::to_string_pretty(&files).map_err(|_|"Cannot render desktop publication review".to_string()).map(|value|println!("{value}"))
            }
        })
}
fn review(content: &str, directory: &Path, version: &str) -> Result<Vec<ReleaseFile>, String> {
    manifest::parse(content, version).and_then(|catalog| {
        catalog
            .channels
            .into_iter()
            .flat_map(|channel| channel.artifacts)
            .map(|artifact| {
                let filename = artifact.url.rsplit('/').next().unwrap_or_default().to_string();
                let path = directory.join(&filename);
                fs::symlink_metadata(&path)
                    .map_err(|_| format!("Missing artifact: {filename}"))
                    .and_then(|metadata| {
                        if !metadata.file_type().is_file() || metadata.len() == 0 || metadata.len() > 2 * 1024 * 1024 * 1024 {
                            Err(format!("Artifact must be a regular, nonempty file of at most 2 GiB: {filename}"))
                        } else {
                            fs::File::open(&path)
                                .map_err(|_| format!("Cannot open artifact: {filename}"))
                                .and_then(checksum)
                                .and_then(|(bytes, sha256)| {
                                    if sha256 != artifact.sha256 {
                                        Err(format!("Artifact digest differs from accepted catalog: {filename}"))
                                    } else {
                                        Ok(ReleaseFile {
                                            bytes,
                                            path,
                                            sha256,
                                            url: artifact.url,
                                        })
                                    }
                                })
                        }
                    })
            })
            .collect::<Result<Vec<_>, _>>()
            .and_then(|files| {
                if files.is_empty() {
                    Err("The catalog has no accepted artifacts to publish".into())
                } else {
                    Ok(files)
                }
            })
    })
}
fn verify_public(file: &ReleaseFile) -> Result<(), String> {
    Client::builder()
        .redirect(Policy::none())
        .timeout(Duration::from_secs(120))
        .build()
        .map_err(|_| "Cannot create anonymous release verifier".to_string())
        .and_then(|client| client.get(&file.url).send().map_err(|_| "Anonymous artifact download failed".to_string()))
        .and_then(|response| {
            if response.status().as_u16() != 200 {
                Err(format!("Artifact is not anonymously downloadable: HTTP {}", response.status().as_u16()))
            } else {
                checksum(response.take(file.bytes.saturating_add(1))).and_then(|(bytes, digest)| {
                    if bytes == file.bytes && digest == file.sha256 {
                        Ok(())
                    } else {
                        Err("Anonymous artifact bytes differ from the accepted catalog".into())
                    }
                })
            }
        })
}

#[cfg(test)]
mod tests;
