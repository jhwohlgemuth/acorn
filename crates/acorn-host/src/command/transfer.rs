//! Reviewed, immutable repository and public GGUF acquisition.
//! Provider metadata is evidence, never executable configuration or destination authority.
use crate::{
    download::{download_to_with_headers, DownloadExpectation},
    http::{HttpClient, HttpPolicy},
};
use acorn_cmd::CancellationToken;
use acorn_core::util::Checksum;
use alloc::collections::BTreeSet;
use core::time::Duration;
use data_encoding::HEXLOWER;
use eserde::Deserialize;
use reqwest::{
    header::{HeaderMap, HeaderValue, AUTHORIZATION},
    Method,
};
use ring::digest::{digest, SHA256};
use secrecy::{ExposeSecret, SecretString};
use serde::Serialize;
use serde_json::{json, Value};
use std::{
    fs,
    path::{Path, PathBuf},
};
use url::Url;

/// Closed source providers supported by the first reviewed transfer contract.
#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Provider {
    /// GitLab repository blobs (LFS pointers are not expanded).
    Gitlab,
    /// Public, ungated GGUF files from Hugging Face.
    Huggingface,
}
/// Immutable evidence for one explicitly selected file.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct File {
    /// Relative source and destination name.
    pub path: String,
    /// Provider-declared byte count; absent evidence disables transfer.
    pub bytes: Option<u64>,
    /// Provider-declared SHA-256; absent evidence disables transfer.
    pub sha256: Option<String>,
}
/// Provider-declared license identity and the pinned model card where it was observed.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct License {
    /// License identity from the provider's pinned model card.
    pub identity: String,
    /// Immutable model card URL; this is evidence, not a claim of legal suitability.
    pub evidence: String,
}
/// Versioned review record; credentials and local destination authority are excluded.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Plan {
    /// Wire contract version.
    pub version: u8,
    /// Exact source selection.
    pub source: Request,
    /// Files in source selection order.
    pub files: Vec<File>,
    /// Pinned model-card evidence; repository files may have no known license.
    pub license: Option<License>,
}
/// Explicit source and file selection; branch names, discovery and fallback are excluded.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Request {
    /// GitLab or public Hugging Face.
    pub provider: Provider,
    /// Exact canonical HTTPS origin, with no trailing slash.
    pub origin: String,
    /// Namespace/repository path or GitLab numeric project ID.
    pub repository: String,
    /// Exact lowercase 40-character commit SHA.
    pub revision: String,
    /// Explicit relative filenames; at most 500.
    pub files: Vec<String>,
}
impl Plan {
    /// Compute a digest of the complete typed review, including missing evidence.
    pub fn digest(&self) -> Result<String, String> {
        self.validate()
            .and_then(|()| serde_json::to_vec(self).map_err(|_| "Cannot encode transfer review".to_string()))
            .map(|bytes| HEXLOWER.encode(digest(&SHA256, &bytes).as_ref()))
    }
    /// Require complete byte/checksum evidence and, for models, a declared license.
    pub fn ready_bytes(&self) -> Result<u64, String> {
        self.validate().and_then(|()| {
            if self.source.provider == Provider::Huggingface && self.license.is_none() {
                Err("The pinned model card has no usable license evidence; transfer is disabled".into())
            } else {
                self.files.iter().try_fold(0_u64, |sum, file| match (file.bytes, &file.sha256) {
                    | (Some(bytes), Some(_)) => sum
                        .checked_add(bytes)
                        .filter(|total| *total <= 1_099_511_627_776)
                        .ok_or_else(|| "Reviewed transfer exceeds 1 TiB".to_string()),
                    | _ => Err(format!("Missing size or SHA-256 evidence for {}", file.path)),
                })
            }
        })
    }
    /// Validate a supplied record before treating it as a review or using its URLs.
    pub fn validate(&self) -> Result<(), String> {
        self.source.validate().and_then(|()| {
            let invalid_transfer_plan = self.version != 1
                || self.files.len() != self.source.files.len()
                || self
                    .files
                    .iter()
                    .zip(&self.source.files)
                    .any(|(file, selected)| &file.path != selected || file.sha256.as_ref().is_some_and(|value| !hex(value, 64)));
            let invalid_license_evidence = self.license.as_ref().is_some_and(|license| {
                license.identity.is_empty()
                    || license.identity.len() > 256
                    || license.identity.chars().any(char::is_control)
                    || license.evidence
                        != format!(
                            "https://huggingface.co/{}/blob/{}/README.md",
                            self.source.repository, self.source.revision
                        )
                    || self.source.provider != Provider::Huggingface
            });
            if invalid_transfer_plan {
                Err("Transfer review does not match its source selection or checksum contract".into())
            } else if invalid_license_evidence {
                Err("Transfer license evidence is invalid".into())
            } else {
                Ok(())
            }
        })
    }
}
impl Request {
    fn url(&self, path: &str, raw: bool) -> String {
        match self.provider {
            | Provider::Gitlab => format!(
                "{}/api/v4/projects/{}/repository/files/{}{}?ref={}",
                self.origin,
                encode(&self.repository),
                encode(path),
                if raw { "/raw" } else { "" },
                self.revision
            ),
            | Provider::Huggingface => format!(
                "https://huggingface.co/{}/resolve/{}/{}",
                self.repository,
                self.revision,
                path.split('/').map(encode).collect::<Vec<_>>().join("/")
            ),
        }
    }
    /// Validate source, immutable revision and collision-free relative paths without network I/O.
    pub fn validate(&self) -> Result<(), String> {
        let origin = Url::parse(&self.origin).is_ok_and(|url| url.scheme() == "https" && url.origin().ascii_serialization() == self.origin);
        let names = self.files.iter().map(|name| name.to_ascii_lowercase()).collect::<BTreeSet<_>>();

        let invalid_transfer_source = !origin
            || self.origin.len() > 2048
            || !hex(&self.revision, 40)
            || !relative(&self.repository)
            || !self
                .repository
                .bytes()
                .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'/' | b'-' | b'_' | b'.'));
        let invalid_transfer_paths = self.files.is_empty()
            || self.files.len() > 500
            || self.files.iter().any(|name| !relative(name))
            || names.len() != self.files.len()
            || names
                .iter()
                .any(|name| name.match_indices('/').any(|(end, _)| names.contains(&name[..end])));
        let unsupported_model_source = self.provider == Provider::Huggingface
            && (self.origin != "https://huggingface.co"
                || self.repository.split('/').count() != 2
                || self.repository.to_ascii_lowercase().contains("needle")
                || self.files.iter().any(|path| !path.to_ascii_lowercase().ends_with(".gguf")));
        if invalid_transfer_source {
            Err("Choose an exact HTTPS origin, repository and lowercase 40-character commit SHA".into())
        } else if invalid_transfer_paths {
            Err("Choose 1–500 distinct relative file paths without directory/file or case collisions".into())
        } else if unsupported_model_source {
            Err("Choose public non-Needle GGUF files from an exact huggingface.co namespace/repository".into())
        } else {
            Ok(())
        }
    }
}
/// Apply the exact reviewed record into one newly created directory, with cleanup receipts.
///
/// The native caller owns destination selection, exact-origin credential lookup and separate
/// consent. Cancellation removes only this attempt's new directory; failed cleanup names it.
pub async fn apply(
    plan: &Plan,
    review: &str,
    parent: &Path,
    name: &str,
    token: Option<&SecretString>,
    offline: bool,
    cancellation: CancellationToken,
) -> Result<Value, String> {
    let prepared = plan
        .digest()
        .and_then(|actual| {
            if actual != review || offline {
                Err("Transfer review changed or acquisition is offline".into())
            } else {
                plan.ready_bytes()
            }
        })
        .and_then(|bytes| {
            destination(parent, name).and_then(|target| {
                let unchanged = if target == parent.join(name) {
                    Ok(())
                } else {
                    Err("The selected destination changed; choose it again".to_string())
                };
                unchanged.and_then(|()| available_bytes(parent)).and_then(|free| {
                    if free < bytes.saturating_add(64 * 1024 * 1024) {
                        Err("Insufficient destination space for the complete reviewed transfer and 64 MiB reserve".into())
                    } else {
                        Ok((bytes, target))
                    }
                })
            })
        })
        .and_then(|(bytes, target)| {
            headers(&plan.source, token).and_then(|headers| client(&plan.source, false).map(|client| (bytes, target, headers, client)))
        });
    match prepared {
        | Ok((total, target, headers, client)) => {
            let directory = tempfile::Builder::new()
                .prefix(name)
                .rand_bytes(0)
                .tempdir_in(target.parent().unwrap_or(parent))
                .map_err(|_| "Cannot create the new transfer directory; existing paths are never replaced".to_string());
            match directory {
                | Ok(directory) => {
                    let operation = async {
                        let mut receipts = Vec::new();
                        let mut failure = None;
                        for file in &plan.files {
                            let expectation = DownloadExpectation::new()
                                .with_exact_bytes(file.bytes.unwrap_or_default())
                                .with_checksum(Checksum::from(format!("sha256:{}", file.sha256.as_deref().unwrap_or_default()).as_str()));

                            let download_result = download_to_with_headers(
                                &client,
                                &plan.source.url(&file.path, true),
                                directory.path().join(&file.path),
                                expectation,
                                headers.clone(),
                            )
                            .await;
                            match download_result {
                                | Ok(receipt) => receipts.push(json!({"path":file.path,"bytes":receipt.bytes,"sha256":file.sha256})),
                                | Err(_) => {
                                    failure = Some(format!("Transfer or integrity verification failed for {}", file.path));
                                    break;
                                }
                            }
                        }
                        match failure {
                            | Some(error) => Err(error),
                            | None => Ok(receipts),
                        }
                    };
                    let result = tokio::select! {biased; _=cancelled(cancellation)=>Err("Transfer cancelled".to_string()),result=operation=>result};
                    match result {
                        | Ok(receipts) => Ok(json!({"destination":directory.keep(),"bytes":total,"files":receipts,"review":review})),
                        | Err(error) => {
                            let path = directory.path().to_path_buf();
                            match directory.close() {
                                | Ok(()) => Err(format!("{error}. Removed this attempt's new folder.")),
                                | Err(_) => Err(format!(
                                    "{error}. Cleanup failed; inspect the partial transfer at {}. Reviewed files: {}",
                                    path.display(),
                                    plan.files.iter().map(|file| file.path.as_str()).collect::<Vec<_>>().join(", ")
                                )),
                            }
                        }
                    }
                }
                | Err(error) => Err(error),
            }
        }
        | Err(error) => Err(error),
    }
}
/// Report available bytes on the selected filesystem without creating payload files.
#[cfg(unix)]
pub fn available_bytes(parent: &Path) -> Result<u64, String> {
    rustix::fs::statvfs(parent)
        .map_err(|_| "Cannot inspect destination free space".to_string())
        .and_then(|value| {
            value
                .f_bavail
                .checked_mul(value.f_frsize)
                .ok_or_else(|| "Destination free-space count overflowed".to_string())
        })
}
/// Reviewed transfers are unavailable where the free-space check is not implemented.
#[cfg(not(unix))]
pub fn available_bytes(_parent: &Path) -> Result<u64, String> {
    Err("Reviewed transfers are not yet available on this platform".into())
}
async fn cancelled(token: CancellationToken) {
    while !token.is_cancelled() {
        tokio::time::sleep(Duration::from_millis(50)).await;
    }
}
fn client(source: &Request, metadata: bool) -> Result<HttpClient, String> {
    HttpClient::new(
        HttpPolicy::default()
            .with_max_redirects(if !metadata && source.provider == Provider::Huggingface { 5 } else { 0 })
            .with_timeout(Duration::from_secs(if metadata { 60 } else { 3600 })),
    )
    .map_err(|_| "Cannot initialize transfer transport".into())
}
/// Validate the native-selected parent and new child name before review and again before apply.
pub fn destination(parent: &Path, name: &str) -> Result<PathBuf, String> {
    if !relative(name) || name.contains('/') || name.len() > 128 {
        Err("Choose a new folder name of at most 128 characters".into())
    } else {
        parent
            .symlink_metadata()
            .map_err(|_| "Cannot inspect selected parent folder".to_string())
            .and_then(|metadata| {
                if !metadata.is_dir() || metadata.file_type().is_symlink() {
                    Err("Select a real parent directory".into())
                } else {
                    fs::canonicalize(parent)
                        .map_err(|_| "Cannot resolve selected parent".to_string())
                        .and_then(|parent| {
                            let target = parent.join(name);
                            if target.symlink_metadata().is_ok() {
                                Err("The destination already exists; choose a new folder name".into())
                            } else {
                                Ok(target)
                            }
                        })
                }
            })
    }
}
fn encode(value: &str) -> String {
    url::form_urlencoded::byte_serialize(value.as_bytes())
        .collect::<String>()
        .replace('+', "%20")
}
fn headers(source: &Request, token: Option<&SecretString>) -> Result<HeaderMap, String> {
    match token {
        | Some(_) if source.provider == Provider::Huggingface => Err("Public model acquisition does not accept credentials".into()),
        | Some(token) => HeaderValue::from_str(&format!("Bearer {}", token.expose_secret()))
            .map_err(|_| "Invalid protected transfer credential".to_string())
            .map(|mut value| {
                value.set_sensitive(true);
                let mut headers = HeaderMap::new();
                headers.insert(AUTHORIZATION, value);
                headers
            }),
        | None => Ok(HeaderMap::new()),
    }
}
fn hex(value: &str, length: usize) -> bool {
    value.len() == length && value.bytes().all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte))
}
fn model_plan(source: Request, value: &Value) -> Result<Plan, String> {
    let unavailable_model_metadata = value.get("sha").and_then(Value::as_str) != Some(source.revision.as_str())
        || value.get("private").and_then(Value::as_bool) != Some(false)
        || value.get("gated").and_then(Value::as_bool) != Some(false);
    if unavailable_model_metadata {
        Err("Model metadata must confirm the exact public, ungated revision".into())
    } else {
        let license = value
            .pointer("/cardData/license")
            .and_then(Value::as_str)
            .filter(|license| !license.is_empty() && license.len() <= 256 && !license.chars().any(char::is_control))
            .map(|identity| License {
                identity: identity.into(),
                evidence: format!("https://huggingface.co/{}/blob/{}/README.md", source.repository, source.revision),
            });
        let siblings = value.get("siblings").and_then(Value::as_array);
        let files = source
            .files
            .iter()
            .map(|path| {
                let matches = siblings
                    .into_iter()
                    .flatten()
                    .filter(|file| file.get("rfilename").and_then(Value::as_str) == Some(path.as_str()))
                    .collect::<Vec<_>>();
                match matches.as_slice() {
                    | [file] => Ok(File {
                        path: path.clone(),
                        bytes: file.get("size").and_then(Value::as_u64),
                        sha256: file
                            .pointer("/lfs/sha256")
                            .and_then(Value::as_str)
                            .filter(|value| hex(value, 64))
                            .map(str::to_string),
                    }),
                    | _ => Err(format!("Pinned metadata did not identify exactly one file: {path}")),
                }
            })
            .collect::<Result<Vec<_>, String>>();
        files.map(|files| Plan {
            version: 1,
            source,
            files,
            license,
        })
    }
}
/// Read metadata only; no file bytes, local database or inference state are changed.
pub async fn preview(source: Request, token: Option<&SecretString>, offline: bool) -> Result<Plan, String> {
    let prepared = source
        .validate()
        .and_then(|()| {
            if offline {
                Err("Transfer metadata requires online consent".into())
            } else {
                headers(&source, token)
            }
        })
        .and_then(|headers| client(&source, true).map(|client| (headers, client)));
    match prepared {
        | Ok((headers, client)) => match source.provider {
            | Provider::Gitlab => {
                let mut files = Vec::new();
                let mut failure = None;
                for path in &source.files {
                    match client.request_with_headers(Method::HEAD, &source.url(path, false), headers.clone()).await {
                        | Ok(response) if response.status().is_success() => {
                            let header = |name| response.headers().get(name).and_then(|value| value.to_str().ok());
                            if header("x-gitlab-commit-id") != Some(source.revision.as_str()) {
                                failure = Some("GitLab metadata did not confirm the pinned commit".into());
                                break;
                            }
                            files.push(File {
                                path: path.clone(),
                                bytes: header("x-gitlab-size").and_then(|value| value.parse().ok()),
                                sha256: header("x-gitlab-content-sha256").filter(|value| hex(value, 64)).map(str::to_string),
                            });
                        }
                        | _ => {
                            failure = Some("GitLab metadata failed. Verify the project, commit, files and protected credential.".into());
                            break;
                        }
                    }
                }
                match failure {
                    | Some(error) => Err(error),
                    | None => Ok(Plan {
                        version: 1,
                        source,
                        files,
                        license: None,
                    }),
                }
            }
            | Provider::Huggingface => {
                let url = format!(
                    "https://huggingface.co/api/models/{}/revision/{}?blobs=true",
                    source.repository, source.revision
                );
                match client.request_with_headers(Method::GET, &url, headers).await {
                    | Ok(mut response) if response.status().is_success() => {
                        let mut bytes = Vec::new();
                        let body = loop {
                            match response.chunk().await {
                                | Ok(Some(chunk)) if bytes.len().saturating_add(chunk.len()) <= 2 * 1024 * 1024 => bytes.extend_from_slice(&chunk),
                                | Ok(None) => break Ok(bytes),
                                | _ => break Err("Model metadata failed or exceeded 2 MiB".to_string()),
                            }
                        };
                        body.and_then(|bytes| serde_json::from_slice::<Value>(&bytes).map_err(|_| "Invalid model metadata".to_string()))
                            .and_then(|value| model_plan(source, &value))
                    }
                    | _ => Err("Public model metadata is unavailable; private or gated repositories are excluded".into()),
                }
            }
        },
        | Err(error) => Err(error),
    }
}
fn relative(value: &str) -> bool {
    !value.is_empty()
        && value.len() <= 2048
        && value.is_ascii()
        && !value.contains(['\\', ':', '?', '#', '%'])
        && !value.chars().any(char::is_control)
        && value.split('/').count() <= 20
        && value
            .split('/')
            .all(|part| !part.is_empty() && !matches!(part, "." | "..") && !part.ends_with(['.', ' ']) && !part.starts_with(' '))
}

#[cfg(test)]
mod tests;
