//! Scoped metadata enrichment on a private snapshot with explicit lookup consent.
use super::super::{command, private_directory, verify};
use crate::fs::{read_text_bounded, TempDir};
use acorn_cmd::{CancellationToken, CaptureLimits, ExecutionOptions};
use acorn_core::util::MimeType;
use acorn_schema::{codec::DocumentCodec, enrichment::Provider, standard::rads::ResearchActivity, validation::Validate};
use core::time::Duration;
use serde::Deserialize;
use serde_json::{json, Value};
use std::{fs, path::Path};

/// Bounded source and explicitly authorized enrichment providers.
#[derive(Debug, Deserialize, Validate)]
#[serde(deny_unknown_fields)]
pub struct Request {
    /// Permission to share lookup identifiers and queries from this exact source.
    pub consent: bool,
    /// Immutable research activity snapshot.
    #[validate(length(min = 1, max = 262144))]
    pub content: String,
    /// Portable source representation retained in the reviewed copy.
    pub format: MimeType,
    /// Protected Endpoint credential profile for https://api.openalex.org.
    #[serde(default)]
    pub openalex_profile: Option<String>,
    /// Protected Endpoint credential profile for https://pub.orcid.org.
    #[serde(default)]
    pub orcid_profile: Option<String>,
    /// Selected lookup providers; authenticated providers require their matching profile.
    #[validate(length(min = 1, max = 5))]
    pub providers: Vec<Provider>,
}
impl Request {
    /// Exact credential origin, child environment name and protected profile for selected providers.
    pub fn profiles(&self) -> Vec<(&'static str, &'static str, &str)> {
        self.openalex_profile
            .as_deref()
            .map(|profile| ("https://api.openalex.org", "OPENALEX_API_KEY", profile))
            .into_iter()
            .chain(
                self.orcid_profile
                    .as_deref()
                    .map(|profile| ("https://pub.orcid.org", "ORCID_API_TOKEN", profile)),
            )
            .collect()
    }
    /// Refuse invalid input, unapproved sharing or unsupported provider authority before process creation.
    pub fn validate(&self) -> Result<(), String> {
        let unsupported_enrichment_provider = self.providers.iter().any(|provider| {
            !matches!(
                provider,
                Provider::CiteAs | Provider::OpenAlex | Provider::Orcid | Provider::Osti | Provider::Ror
            )
        });
        let invalid_enrichment_profiles = self.providers.contains(&Provider::OpenAlex) != self.openalex_profile.is_some()
            || self.providers.contains(&Provider::Orcid) != self.orcid_profile.is_some()
            || self.profiles().iter().any(|(_, _, profile)| {
                profile.is_empty() || profile.len() > 64 || !profile.bytes().all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_'))
            });
        if !self.consent {
            Err("Authorize the displayed providers to receive lookup identifiers and queries from this source".into())
        } else if Validate::validate(self).is_err() || self.content.len() > 256 * 1024 {
            Err("Choose 1–5 providers and a research activity of at most 256 KiB".into())
        } else if unsupported_enrichment_provider {
            Err("Choose supported enrichment providers".into())
        } else if invalid_enrichment_profiles {
            Err("Choose an exact protected Endpoint profile for each selected authenticated provider".into())
        } else if ResearchActivity::decode(&self.content, &self.format).is_err() {
            Err("Select a decodable JSON, JSONC, YAML, Markdown or ZON research activity".into())
        } else {
            Ok(())
        }
    }
}
/// Prepare a private copy with only the exact selected providers' protected credentials.
pub fn run_with_credentials(
    companion: &Path,
    digest: &str,
    request: &Request,
    credentials: &[(&str, &str)],
    cancellation: CancellationToken,
) -> Result<Value, String> {
    request.validate().and_then(|()| {
        let profiles = request.profiles();
        if credentials.len() != profiles.len() || profiles.iter().any(|(_, name, _)| credentials.iter().filter(|(key, value)| key == name && !value.is_empty()).count() != 1) {
            Err("Authenticated enrichment requires the exact selected protected credentials".to_string())
        } else { Ok(()) }
    }).and_then(|()| verify(companion,digest,cancellation.clone()))
        .and_then(|_| TempDir::create("acorn-enrichment").map_err(|_| "Cannot isolate enrichment preview".to_string()))
        .and_then(|directory| {
            let source=directory.path().join(format!("input.{}",request.format.file_type()));
            private_directory(directory.path()).and_then(|()| {
                fs::write(directory.path().join(".env"),"").and_then(|()|fs::write(directory.path().join(".acorn.json"),"{}"))
                    .and_then(|()|fs::write(&source,&request.content)).map_err(|_|"Cannot stage enrichment source".to_string())
            }).and_then(|()| {
                command(companion,None).args(["--quiet","--no-local-database","--no-clear-cache","format"])
                    .arg(&source).args(["--standard","rads","--enrich","--no-color","--provider"])
                    .arg(request.providers.iter().map(ToString::to_string).collect::<Vec<_>>().join(","))
                    .current_dir(directory.path()).env("NO_COLOR","1")
                    .env("OPENALEX_API_HOST","api.openalex.org").env("ORCID_SERVER_HOST","pub.orcid.org").envs(credentials.iter().copied())
                    .checked_execute(&ExecutionOptions::new().with_cancellation(cancellation).with_timeout(Duration::from_secs(120))
                        .with_capture_limits(CaptureLimits::new(Some(256*1024),Some(4096))))
                    .map_err(|_|"Enrichment failed, timed out or was cancelled. The original source is unchanged.".to_string())
            }).and_then(|output| {
                if output.stdout().truncated_bytes()>0 || output.stderr().truncated_bytes()>0 || output.stdout().truncated_lines()>0 || output.stderr().truncated_lines()>0 {
                    Err("Enrichment diagnostics exceed the preview limit".into())
                } else {
                    read_text_bounded(&source,256*1024).map_err(|_|"Enriched source exceeds 256 KiB or is unavailable".to_string())
                        .and_then(|content|ResearchActivity::decode(&content,&request.format).map_err(|_|"Enrichment produced an invalid activity".to_string()).map(|_|content))
                        .and_then(|content| {
                            if credentials.iter().any(|(_, secret)| content.contains(*secret)) {
                                Err("Provider output may contain a protected credential; preview withheld".into())
                            } else {
                            let diagnostics=format!("{}\n{}",String::from_utf8_lossy(output.stdout().bytes()),String::from_utf8_lossy(output.stderr().bytes()));
                            let canonical=directory.path().canonicalize().unwrap_or_else(|_|directory.path().to_path_buf());
                            let diagnostics=diagnostics.replace(canonical.to_string_lossy().as_ref(),"<snapshot>").replace(directory.path().to_string_lossy().as_ref(),"<snapshot>");
                            let diagnostics=credentials.iter().fold(diagnostics,|text,(_,secret)|text.replace(*secret,"[REDACTED]"));
                            Ok(json!({"changed":content!=request.content,"content":content,"diagnostics":diagnostics.trim(),"format":request.format.file_type(),"providers":request.providers}))
                            }
                        })
                }
            })
        })
}

#[cfg(test)]
mod tests;
