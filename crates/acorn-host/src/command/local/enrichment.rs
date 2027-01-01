//! Scoped metadata enrichment on a private snapshot with explicit lookup consent.
use super::super::agent::{exact_origin, redact, Endpoint, EndpointMode};
use super::super::{command, private_directory, verify};
use crate::fs::{read_text_bounded, TempDir};
use acorn_cmd::{args, runtime::CommandSpec, CancellationToken, CaptureLimits, ExecutionOptions, ProcessTermination};
use acorn_core::util::MimeType;
use acorn_schema::{codec::DocumentCodec, enrichment::Provider, standard::rads::ResearchActivity, validation::Validate};
use core::time::Duration;
use serde::Deserialize;
use serde_json::{json, Value};
use std::{
    fs,
    path::{Path, PathBuf},
};

const FAILED: &str = "Enrichment failed, timed out or was cancelled. The original source is unchanged.";
/// Limit of the source, the evidence and the enriched copy.
const MAX_CONTENT_BYTES: usize = 256 * 1024;
/// Limit of the review, which repeats the enriched activity.
const MAX_REVIEW_BYTES: usize = 1024 * 1024;

/// Model that may propose text for fields that no provider fills.
#[derive(Debug, Deserialize, Validate)]
#[serde(deny_unknown_fields)]
pub struct Assistant {
    /// Endpoint that receives the evidence and the names of the empty fields, but not the source.
    pub endpoint: Endpoint,
    /// Text that a proposal must be based on.
    #[validate(length(min = 1, max = 262144, unit = "bytes"))]
    pub evidence: String,
    /// Protected Endpoint credential profile for the exact origin, required outside loopback.
    #[serde(default)]
    pub profile: Option<String>,
}
/// What the companion produced, before private values are removed.
struct Preview {
    content: String,
    diagnostics: String,
    review: Value,
}
/// Bounded source and explicitly authorized enrichment providers.
#[derive(Debug, Deserialize, Validate)]
#[serde(deny_unknown_fields)]
pub struct Request {
    /// Permission to share lookup identifiers and queries from this exact source.
    pub consent: bool,
    /// Model that may propose text for empty fields. Without it, no model is asked.
    #[serde(default)]
    #[validate(nested)]
    pub assistant: Option<Assistant>,
    /// Immutable research activity snapshot.
    #[validate(length(min = 1, max = 262144, unit = "bytes"))]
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
/// Files of one run in its private folder.
struct Staged {
    evidence: PathBuf,
    report: PathBuf,
    source: PathBuf,
}
impl Preview {
    /// Withhold a copy that holds a credential, and remove private paths and credentials from everything else.
    fn into_reply(self, request: &Request, directory: &Path, credentials: &[(&str, &str)]) -> Result<Value, String> {
        let Self {
            content,
            diagnostics,
            mut review,
        } = self;
        if ResearchActivity::decode(&content, &request.format).is_err() {
            Err("Enrichment produced an invalid activity".into())
        } else if credentials.iter().any(|(_, secret)| content.contains(*secret)) {
            Err("Provider output may contain a protected credential; preview withheld".into())
        } else {
            let canonical = directory.canonicalize().unwrap_or_else(|_| directory.to_path_buf());
            let folders = [canonical.to_string_lossy(), directory.to_string_lossy()];
            let secrets = credentials.iter().map(|(_, secret)| *secret);
            let without_folders = folders
                .iter()
                .fold(diagnostics, |text, folder| text.replace(folder.as_ref(), "<snapshot>"));
            let diagnostics = secrets.clone().fold(without_folders, |text, secret| text.replace(secret, "[REDACTED]"));
            if let Some(fields) = review.as_object_mut() {
                fields.remove("source");
            }
            secrets
                .chain(folders.iter().map(AsRef::as_ref))
                .for_each(|private| redact(&mut review, private));
            Ok(json!({
                "changed": content != request.content,
                "content": content,
                "diagnostics": diagnostics.trim(),
                "format": request.format.file_type(),
                "providers": request.providers,
                "review": review,
            }))
        }
    }
}
impl Request {
    fn check_credentials(&self, credentials: &[(&str, &str)]) -> Result<(), String> {
        self.validate().and_then(|()| {
            let profiles = self.profiles();
            let is_exact = |name: &str| credentials.iter().filter(|(key, value)| *key == name && !value.is_empty()).count() == 1;
            if credentials.len() == profiles.len() && profiles.iter().all(|(_, name, _)| is_exact(name)) {
                Ok(())
            } else {
                Err("Authenticated enrichment requires the exact selected protected credentials".into())
            }
        })
    }
    /// Add the fixed arguments. Request text is only ever one argument value or a file.
    fn configure(&self, command: CommandSpec, staged: &Staged) -> CommandSpec {
        let global_arguments = args!["--quiet", "--no-local-database", "--no-clear-cache"];
        let providers = self.providers.iter().map(ToString::to_string).collect::<Vec<_>>().join(",");
        let base = command
            .args(args![
                ..global_arguments,
                &staged.source,
                ("--standard", "rads"),
                "--enrich",
                "--no-color",
                ("--provider", providers.as_str()),
                ("--report", &staged.report),
            ])
            .env("NO_COLOR", "1")
            .env("OPENALEX_API_HOST", "api.openalex.org")
            .env("ORCID_SERVER_HOST", "pub.orcid.org");
        self.assistant.iter().fold(base, |command, Assistant { endpoint, .. }| {
            let mode = match endpoint.mode {
                | EndpointMode::ChatCompletions => "chat-completions",
                | EndpointMode::Responses => "responses",
            };
            let base_url = exact_origin(&endpoint.origin).map(|origin| origin.to_string()).unwrap_or_default();
            command
                .args(args![
                    ("--inference", "openai"),
                    ("--timeout", "60s"),
                    ("--endpoint-mode", mode),
                    ("--base-url", base_url.as_str()),
                    ("--model", endpoint.model.as_str()),
                    ("--evidence", &staged.evidence)
                ])
                .env("OPENAI_API_KEY", "")
        })
    }
    /// Write the source and the evidence to a private folder without any configuration.
    fn stage(&self, directory: &Path) -> Result<Staged, String> {
        let staged = Staged {
            evidence: directory.join("evidence.txt"),
            report: directory.join("review.json"),
            source: directory.join(format!("input.{}", self.format.file_type())),
        };
        let evidence = self.assistant.as_ref().map(|assistant| assistant.evidence.as_str()).unwrap_or_default();
        let files = [
            (directory.join(".env"), ""),
            (directory.join(".acorn.json"), "{}"),
            (staged.evidence.clone(), evidence),
            (staged.source.clone(), self.content.as_str()),
        ];
        private_directory(directory)
            .and_then(|()| {
                let written = files.iter().try_for_each(|(path, content)| fs::write(path, content));
                written.map_err(|_| "Cannot stage enrichment source".to_string())
            })
            .map(|()| staged)
    }
    fn time_limit(&self) -> Duration {
        Duration::from_secs(if self.assistant.is_some() { 180 } else { 120 })
    }
    /// Exact credential origin, child environment name and protected profile for selected providers.
    pub fn profiles(&self) -> Vec<(&str, &'static str, &str)> {
        self.openalex_profile
            .as_deref()
            .map(|profile| ("https://api.openalex.org", "OPENALEX_API_KEY", profile))
            .into_iter()
            .chain(
                self.orcid_profile
                    .as_deref()
                    .map(|profile| ("https://pub.orcid.org", "ORCID_API_TOKEN", profile)),
            )
            .chain(self.assistant.as_ref().and_then(|assistant| {
                let profile = assistant.profile.as_deref();
                profile.map(|profile| (assistant.endpoint.origin.as_str(), "OPENAI_API_KEY", profile))
            }))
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
        } else if Validate::validate(self).is_err() || self.content.len() > MAX_CONTENT_BYTES {
            Err("Choose 1–5 providers, and a research activity and an evidence document of at most 256 KiB each".into())
        } else if unsupported_enrichment_provider {
            Err("Choose supported enrichment providers".into())
        } else if invalid_enrichment_profiles {
            Err("Choose an exact protected Endpoint profile for each selected authenticated provider".into())
        } else if ResearchActivity::decode(&self.content, &self.format).is_err() {
            Err("Select a decodable JSON, JSONC, YAML, Markdown or ZON research activity".into())
        } else {
            self.assistant.as_ref().map_or(Ok(()), Assistant::check)
        }
    }
}
impl Assistant {
    fn check(&self) -> Result<(), String> {
        self.endpoint
            .validate()
            .and_then(|()| exact_origin(&self.endpoint.origin))
            .and_then(
                |origin| match (self.evidence.trim().is_empty(), origin.is_non_loopback_http_or_https(), &self.profile) {
                    | (true, ..) => Err("Choose an evidence document with text".into()),
                    | (false, true, None) => Err("A remote endpoint requires a saved credential for its exact origin and profile".into()),
                    | (false, ..) => Ok(()),
                },
            )
    }
}
impl Staged {
    /// Read the enriched copy and its review. A failed run needs a failed lookup to explain it.
    fn read(&self, is_success: bool) -> Result<(String, Value), String> {
        let written = read_text_bounded(&self.report, MAX_REVIEW_BYTES).map_err(|_| FAILED.to_string());
        let review = written.and_then(|text| {
            let reviews = serde_json::from_str::<Vec<Value>>(&text).unwrap_or_default();
            reviews.into_iter().next().ok_or_else(|| FAILED.to_string())
        });
        review.and_then(|review| {
            let steps = review.pointer("/report/steps").and_then(Value::as_array);
            let has_failures = |step: &Value| {
                step.get("failures")
                    .and_then(Value::as_array)
                    .is_some_and(|failures| !failures.is_empty())
            };
            if is_success || steps.is_some_and(|steps| steps.iter().any(has_failures)) {
                let copied = read_text_bounded(&self.source, MAX_CONTENT_BYTES);
                let content = copied.map_err(|_| "Enriched source exceeds 256 KiB or is unavailable".to_string());
                content.map(|content| (content, review))
            } else {
                Err(FAILED.into())
            }
        })
    }
}
/// Prepare a private copy with only the exact selected providers' protected credentials.
///
/// A failed lookup or an unavailable model is part of the preview. The caller's source is never written.
pub fn run_with_credentials(
    companion: &Path,
    digest: &str,
    request: &Request,
    credentials: &[(&str, &str)],
    cancellation: CancellationToken,
) -> Result<Value, String> {
    request
        .check_credentials(credentials)
        .and_then(|()| verify(companion, digest, cancellation.clone()))
        .and_then(|_| TempDir::create("acorn-enrichment").map_err(|_| "Cannot isolate enrichment preview".to_string()))
        .and_then(|directory| {
            let staged = request.stage(directory.path());
            let executed = staged.and_then(|staged| {
                let limits = CaptureLimits::new(Some(MAX_CONTENT_BYTES), Some(4096));
                let options = ExecutionOptions::new()
                    .with_cancellation(cancellation)
                    .with_timeout(request.time_limit())
                    .with_capture_limits(limits);
                let execution = request.configure(command(companion, None), &staged).envs(credentials.iter().copied());
                execution
                    .current_dir(directory.path())
                    .execute(&options)
                    .map_err(|_| FAILED.to_string())
                    .map(|output| (staged, output))
            });
            executed.and_then(|(staged, output)| {
                let streams = [output.stdout(), output.stderr()];
                let is_truncated = streams.iter().any(|stream| stream.truncated_bytes() > 0 || stream.truncated_lines() > 0);
                match (output.termination(), is_truncated) {
                    | (ProcessTermination::Exited, false) => {
                        let diagnostics = streams.map(|stream| String::from_utf8_lossy(stream.bytes()).into_owned()).join("\n");
                        let is_success = output.status().is_some_and(|status| status.success());
                        staged.read(is_success).and_then(|(content, review)| {
                            let preview = Preview {
                                content,
                                diagnostics,
                                review,
                            };
                            preview.into_reply(request, directory.path(), credentials)
                        })
                    }
                    | (ProcessTermination::Exited, true) => Err("Enrichment diagnostics exceed the preview limit".into()),
                    | (ProcessTermination::Cancelled | ProcessTermination::TimedOut, _) => Err(FAILED.into()),
                }
            })
        })
}

#[cfg(test)]
mod tests;
