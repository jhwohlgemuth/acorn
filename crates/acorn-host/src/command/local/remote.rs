//! Explicit HTTPS document capture followed by the existing offline gather pipeline.
use super::{run_folder, LocalRequest};
use crate::{
    command::private_directory,
    fs::TempDir,
    http::{HttpClient, HttpPolicy},
};
use acorn_cmd::CancellationToken;
use core::time::Duration;
use data_encoding::{BASE64, HEXLOWER};
use flate2::read::MultiGzDecoder;
use reqwest::{
    header::{HeaderMap, HeaderValue, CONTENT_ENCODING, CONTENT_TYPE},
    Method,
};
use ring::digest::{digest, SHA256};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::{fs, io::Read, path::Path};
use url::Url;

const LIMIT: usize = 2 * 1024 * 1024;
const TIMEOUT: Duration = Duration::from_secs(60);
/// Supported remote readers from the existing document pipeline.
#[derive(Clone, Copy, Deserialize, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Format {
    /// Office Open XML document.
    Docx,
    /// HTML document.
    Html,
    /// JSON text.
    Json,
    /// Markdown text.
    Md,
    /// PDF document.
    Pdf,
    /// Plain text.
    Txt,
}
/// One captured document and the content type its server reported.
#[derive(Debug)]
pub struct Document {
    /// Complete response body, never empty or over 2 MiB.
    pub bytes: Vec<u8>,
    /// Reported content type, when it is readable text.
    pub content_type: Option<String>,
}
/// Remote source and format selection; no local path or executable is accepted.
#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Request {
    /// Explicit network consent for this source and credential selection.
    pub consent: bool,
    /// Selected document format for the existing CLI reader.
    pub format: Format,
    /// Offline mode refuses capture before credential or network access.
    pub offline: bool,
    /// Optional protected GitLab profile; absence means a public unauthenticated request.
    pub profile: Option<String>,
    /// Exact HTTPS document URL, without URL credentials or fragment.
    pub url: String,
}
impl Document {
    /// Return the `{ content, contentType }` value the page decodes, with the body as base64.
    pub fn encoded(&self) -> Value {
        json!({"content": BASE64.encode(&self.bytes), "contentType": self.content_type})
    }
}
impl Format {
    fn extension(self) -> &'static str {
        match self {
            | Self::Docx => "docx",
            | Self::Html => "html",
            | Self::Json => "json",
            | Self::Md => "md",
            | Self::Pdf => "pdf",
            | Self::Txt => "txt",
        }
    }
}
impl Request {
    /// Validate user intent and return the exact protected credential origin.
    pub fn validate(&self) -> Result<String, String> {
        let invalid_remote_profile = self.profile.as_ref().is_some_and(|profile| {
            profile.is_empty() || profile.len() > 64 || !profile.bytes().all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_'))
        });
        if self.offline || !self.consent {
            Err("Allow the selected remote fetch; gathering is unavailable offline".into())
        } else if invalid_remote_profile {
            Err("Use a simple GitLab credential profile of 1–64 characters".into())
        } else {
            Url::parse(&self.url)
                .map_err(|_| "Enter an HTTPS document URL".to_string())
                .and_then(|url| {
                    let valid_remote_url = self.url.len() <= 4096
                        && url.scheme() == "https"
                        && url.host_str().is_some()
                        && url.username().is_empty()
                        && url.password().is_none()
                        && url.fragment().is_none();
                    if valid_remote_url {
                        Ok(url.origin().ascii_serialization())
                    } else {
                        Err("Use an HTTPS document URL without credentials or fragment (maximum 4096 characters)".into())
                    }
                })
        }
    }
}
async fn cancelled(cancellation: CancellationToken) {
    while !cancellation.is_cancelled() {
        tokio::time::sleep(Duration::from_millis(100)).await;
    }
}
/// Fetch one bounded document; never follow redirects, use netrc, or retry anonymously.
pub async fn capture(request: &Request, secret: Option<&str>, cancellation: CancellationToken) -> Result<Document, String> {
    let ready = if cancellation.is_cancelled() {
        Err("Remote document fetch cancelled".to_string())
    } else {
        request.validate()
    };
    let prepared = ready.and_then(|_| headers(request, secret)).and_then(|headers| {
        HttpClient::new(policy())
            .map_err(|_| "Cannot initialize remote document transport".to_string())
            .map(|client| (client, headers))
    });
    match prepared {
        | Ok((client, headers)) => transfer(&client, &request.url, headers, secret, TIMEOUT, cancellation).await,
        | Err(why) => Err(why),
    }
}
/// Undo the compression some servers apply whatever the client accepts, within the same size limit.
fn decoded(encoding: &str, bytes: Vec<u8>) -> Result<Vec<u8>, String> {
    match encoding.trim().to_ascii_lowercase().as_str() {
        | "" | "identity" => Ok(bytes),
        | "gzip" | "x-gzip" => {
            let mut content = Vec::new();
            let mut decoder = MultiGzDecoder::new(bytes.as_slice()).take(LIMIT.saturating_add(1) as u64);
            match decoder.read_to_end(&mut content) {
                | Ok(_) if content.len() <= LIMIT => Ok(content),
                | Ok(_) => Err("Remote document exceeds 2 MiB".into()),
                | Err(_) => Err("Remote document could not be decompressed".into()),
            }
        }
        | _ => Err("The server sent this document in an unsupported compressed form; download it and open the file instead".into()),
    }
}
/// Run discovery on captured bytes privately and offline; return provenance and the CLI loading report.
pub fn gather(companion: &Path, expected_digest: &str, request: &Request, bytes: &[u8], cancellation: CancellationToken) -> Result<Value, String> {
    request.validate().and_then(|_|{
        if bytes.is_empty()||bytes.len()>LIMIT||cancellation.is_cancelled(){Err("Captured document is empty, oversized or cancelled".into())}
        else{Ok(())}
    }).and_then(|()|TempDir::create("acorn-remote-gather").map_err(|_|"Cannot isolate captured document".to_string())).and_then(|directory|{
        private_directory(directory.path()).and_then(|()|fs::write(directory.path().join(format!("source.{}",request.format.extension())),bytes).map_err(|_|"Cannot stage captured document".to_string()))
            .and_then(|()|run_folder(companion,expected_digest,&LocalRequest::Gather,None,directory.path(),cancellation))
            .map(|report|json!({"source":request.url,"bytes":bytes.len(),"sha256":HEXLOWER.encode(digest(&SHA256,bytes).as_ref()),"format":request.format,"report":report,"message":"Captured this document and gathered identifiers offline. No identifiers were resolved, enriched or admitted to a database."}))
    })
}
fn headers(request: &Request, secret: Option<&str>) -> Result<HeaderMap, String> {
    match (&request.profile, secret) {
        | (None, None) => Ok(HeaderMap::new()),
        | (Some(_), Some(secret)) if !secret.is_empty() && secret.len() <= 8192 => HeaderValue::from_str(secret)
            .map_err(|_| "Saved GitLab credential is invalid".to_string())
            .map(|mut value| {
                value.set_sensitive(true);
                let mut headers = HeaderMap::new();
                headers.insert("private-token", value);
                headers
            }),
        | _ => Err("Credential scope does not match the selected public or GitLab source".into()),
    }
}
fn policy() -> HttpPolicy {
    HttpPolicy::default().with_max_redirects(0).with_timeout(TIMEOUT).without_decompression()
}
async fn transfer(
    client: &HttpClient,
    url: &str,
    headers: HeaderMap,
    secret: Option<&str>,
    timeout: Duration,
    cancellation: CancellationToken,
) -> Result<Document, String> {
    let fetching = async {
        match client.request_with_headers(Method::GET, url, headers).await {
            | Ok(response) if !response.status().is_success() => {
                Err("The source refused this document request; verify access and use a direct file URL".into())
            }
            | Ok(response) if response.content_length().is_some_and(|bytes| bytes > LIMIT as u64) => Err("Remote document exceeds 2 MiB".into()),
            | Ok(mut response) => {
                let content_type = response
                    .headers()
                    .get(CONTENT_TYPE)
                    .and_then(|value| value.to_str().ok())
                    .map(ToOwned::to_owned);
                let encodings = response.headers().get_all(CONTENT_ENCODING).iter();
                let encoding = encodings.map(|value| value.to_str().unwrap_or("unknown")).collect::<Vec<_>>().join(",");
                let mut bytes = Vec::new();
                loop {
                    match response.chunk().await {
                        | Ok(Some(chunk)) if bytes.len().saturating_add(chunk.len()) <= LIMIT => bytes.extend_from_slice(&chunk),
                        | Ok(Some(_)) => break Err("Remote document exceeds 2 MiB".into()),
                        | Ok(None) => {
                            let content = if bytes.is_empty() { Ok(bytes) } else { decoded(&encoding, bytes) };
                            break content.and_then(|bytes| {
                                if bytes.is_empty() {
                                    Err("Remote document was empty".into())
                                } else if secret.is_some_and(|secret| bytes.windows(secret.len()).any(|window| window == secret.as_bytes())) {
                                    Err("Provider response contained a protected credential and was withheld".into())
                                } else {
                                    Ok(Document { bytes, content_type })
                                }
                            });
                        }
                        | Err(_) => break Err("Document transfer was interrupted".into()),
                    }
                }
            }
            | Err(_) => Err("Remote document fetch failed; verify the URL, origin and access. Redirects are refused.".into()),
        }
    };
    tokio::select! {
        result=tokio::time::timeout(timeout,fetching)=>result.unwrap_or_else(|_|Err("Remote document fetch timed out".into())),
        ()=cancelled(cancellation)=>Err("Remote document fetch cancelled".into()),
    }
}

#[cfg(test)]
mod tests;
