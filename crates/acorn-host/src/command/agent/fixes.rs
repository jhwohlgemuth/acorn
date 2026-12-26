//! Non-Needle check suggestions projected into reviewed copies, never executable actions.
use super::super::AskAgent;
use super::{command, exact_origin, private_directory, redact, verify, Endpoint, EndpointMode};
use crate::command::local::validate_vale;
use crate::fs::TempDir;
use acorn_cmd::{runtime::CommandSpec, CancellationToken, CaptureLimits, ExecutionOptions};
use acorn_core::util::MimeType;
use acorn_schema::validation::Validate;
use acorn_schema::{codec::DocumentCodec, standard::rads::ResearchActivity};
use core::time::Duration;
use serde::Deserialize;
use serde_json::{json, Value};
use std::{fs, path::Path};

/// A reviewed endpoint or installed ACP agent for inert document suggestions.
#[derive(Clone, Copy)]
pub enum Provider<'a> {
    /// Installed named ACP profile using its native authentication.
    Acp(AskAgent),
    /// Non-Needle endpoint and its native-scoped credential.
    Endpoint(&'a Endpoint, Option<&'a str>),
}
/// Category and outbound-check policy for an inert suggestion request.
#[derive(Clone, Debug, Deserialize, Validate)]
#[serde(deny_unknown_fields)]
pub struct Checks {
    /// Separate authorization to contact links in the selected content.
    pub consent: bool,
    /// Explicit categories to omit, including unsupported crosswalk checks.
    #[validate(length(max = 8))]
    pub skip: Vec<String>,
    /// Include website reachability when online link checks are enabled.
    pub websites: bool,
}
/// Inert source content and its explicitly selected portable RAD representation.
#[derive(Clone, Copy)]
pub struct Document<'a> {
    /// Selected source snapshot, without filesystem authority.
    pub content: &'a str,
    /// Portable format used for both input and proposed-copy decoding.
    pub format: &'a MimeType,
}
/// Check policy and optional native-selected Vale installation.
#[derive(Default)]
pub struct Options<'a> {
    /// Explicit categories and network-check consent.
    pub checks: Checks,
    /// Existing installation selected natively; never accepted from IPC.
    pub vale: Option<&'a Path>,
}
impl Checks {
    /// Whether an existing Vale installation must be selected before execution.
    pub fn needs_vale(&self) -> bool {
        !self.skip.iter().any(|category| category == "prose")
    }
    /// Enforce closed categories and separate link-network consent before any native dialog.
    pub fn validate_policy(&self, offline: bool) -> Result<(), String> {
        let categories = ["schema", "link", "prose", "quality", "compute", "fair", "readability", "crosswalk"];
        let links = !self.skip.iter().any(|category| category == "link");

        let no_selected_checks = !categories
            .iter()
            .any(|category| *category != "crosswalk" && !self.skip.iter().any(|skip| skip == category));
        if self.validate().is_err() || self.skip.iter().any(|category| !categories.contains(&category.as_str())) {
            Err("Choose only supported check categories".into())
        } else if no_selected_checks {
            Err("Select at least one supported check category".into())
        } else if self.websites && (offline || !links) {
            Err("Website checks require online Link checks".into())
        } else if links && !offline && !self.consent {
            Err("Authorize link checks to contact URLs in the selected content".into())
        } else {
            Ok(())
        }
    }
}
impl Default for Checks {
    fn default() -> Self {
        Self {
            consent: false,
            skip: ["link", "prose", "crosswalk"].map(str::to_string).to_vec(),
            websites: false,
        }
    }
}
impl Options<'_> {
    fn configure(&self, command: CommandSpec) -> CommandSpec {
        let skip = self
            .checks
            .skip
            .iter()
            .map(String::as_str)
            .filter(|category| *category != "crosswalk")
            .chain(core::iter::once("crosswalk"))
            .collect::<Vec<_>>()
            .join(",");
        let command = command.arg("--skip").arg(skip);
        let command = if self.checks.websites {
            command
        } else {
            command.arg("--disable-website-checks")
        };
        match self.vale.filter(|_| self.checks.needs_vale()) {
            | Some(path) => command.arg("--vale-directory").arg(path),
            | None => command,
        }
    }
    fn validate(&self, offline: bool) -> Result<(), String> {
        self.checks.validate_policy(offline).and_then(|()| {
            if self.checks.needs_vale() {
                self.vale
                    .ok_or_else(|| "Select an existing Vale installation or skip Prose".to_string())
                    .and_then(validate_vale)
            } else {
                Ok(())
            }
        })
    }
}
impl Provider<'_> {
    /// Suggest bounded inert document copies using the selected provider and explicit check policy.
    pub fn suggest(
        self,
        companion: &Path,
        digest: &str,
        source: Document<'_>,
        options: &Options<'_>,
        cancellation: CancellationToken,
    ) -> Result<Value, String> {
        let content = source.content;
        self.validate().and_then(|()| options.validate(self.offline())).and_then(|()| {
        if content.is_empty() || content.len() > 256 * 1024 || ResearchActivity::decode(content, source.format).is_err() {
            Err("Select a JSON, JSONC, YAML, Markdown or ZON research activity of at most 256 KiB that decodes successfully. Use Local checks to repair missing required fields or malformed content first".into())
        } else {
            verify(companion, digest, cancellation.clone())
                .and_then(|_| TempDir::create("acorn-fix-review").map_err(|_| "Cannot create private fix workspace".to_string()))
                .and_then(|directory| {
                    private_directory(directory.path())
                        .and_then(|()| {
                            fs::write(directory.path().join(".env"), "")
                                .and_then(|()| fs::write(directory.path().join(".acorn.json"), "{}"))
                                .and_then(|()| fs::write(directory.path().join(format!("input.{}", source.format.file_type())), content))
                                .map_err(|_| "Cannot stage the selected activity".to_string())
                        })
                        .and_then(|()| {
                            let base = command(companion, self.agent())
                                .args(["--quiet", "--no-local-database", "--no-clear-cache"])
                                .current_dir(directory.path());
                            let base = if self.offline() { base.arg("--offline") } else { base };
                            options.configure(self
                                .configure(base.args([
                                    "check",
                                    &format!("input.{}", source.format.file_type()),
                                    "--standard",
                                    "rads",
                                    "--output",
                                    "json-report",
                                    "--no-fail",
                                    "--all",
                                    "--suggest-fixes",
                                    "--timeout",
                                    "30s",
                                ])))
                                .checked_execute(
                                    &ExecutionOptions::new()
                                        .with_cancellation(cancellation)
                                        .with_timeout(Duration::from_secs(120))
                                        .with_capture_limits(CaptureLimits::new(Some(1024 * 1024), Some(16384))),
                                )
                                .map_err(|_| {
                                    "Fix suggestions failed, timed out or were cancelled. Check the selected agent/endpoint and its authentication."
                                        .to_string()
                                })
                                .and_then(|output| {
                                    if output.stdout().truncated_bytes() > 0 || output.stdout().truncated_lines() > 0 {
                                        Err("Fix report exceeds 1 MiB or 16,384 lines".into())
                                    } else {
                                        core::str::from_utf8(output.stdout().bytes())
                                            .map_err(|_| "Companion returned invalid UTF-8".to_string())
                                            .and_then(|text| {
                                                eserde::json::from_str::<Value>(text)
                                                    .map_err(|_| "Companion returned an invalid fix report".to_string())
                                            })
                                            .map(|mut report| {
                                                if let Some(secret) = self.secret().filter(|secret| !secret.is_empty()) {
                                                    redact(&mut report, secret);
                                                }
                                                redact(&mut report, &directory.path().display().to_string());
                                                if let Some(vale) = options.vale {
                                                    redact(&mut report, &vale.display().to_string());
                                                }
                                                review(source, report)
                                            })
                                    }
                                })
                        })
                })
        }
    })
    }
}
impl<'a> Provider<'a> {
    fn agent(self) -> Option<AskAgent> {
        match self {
            | Self::Acp(agent) => Some(agent),
            | Self::Endpoint(..) => None,
        }
    }
    fn configure(self, command: CommandSpec) -> CommandSpec {
        match self {
            | Self::Acp(agent) => command.args(["--backend", "acp", "--agent", agent.name()]),
            | Self::Endpoint(endpoint, secret) => {
                let mode = match endpoint.mode {
                    | EndpointMode::ChatCompletions => "chat-completions",
                    | EndpointMode::Responses => "responses",
                };
                command
                    .args(["--backend", "openai", "--base-url", &endpoint.origin, "--endpoint-mode", mode])
                    .arg(format!("--model={}", endpoint.model))
                    .env("OPENAI_API_KEY", secret.unwrap_or(""))
            }
        }
    }
    fn offline(self) -> bool {
        matches!(self, Self::Endpoint(endpoint, _) if endpoint.offline)
    }
    fn secret(self) -> Option<&'a str> {
        match self {
            | Self::Acp(_) => None,
            | Self::Endpoint(_, secret) => secret,
        }
    }
    fn validate(self) -> Result<(), String> {
        match self {
            | Self::Acp(_) => Ok(()),
            | Self::Endpoint(endpoint, secret) => {
                let origin = endpoint.validate().and_then(|()| exact_origin(&endpoint.origin));
                origin.and_then(|origin| {
                    if origin.is_non_loopback_http_or_https() && secret.is_none_or(str::is_empty) {
                        Err("A remote endpoint requires a saved credential for its exact origin and profile".into())
                    } else {
                        Ok(())
                    }
                })
            }
        }
    }
}
fn project(source: Document<'_>, fix: &Value) -> Option<String> {
    let content = source.content;
    let name = format!("input.{}", source.format.file_type());
    let effects =
        json!({"elevation":false,"filesystem_write":true,"package_manager":false,"network":false,"process":false,"reversible":true,"restart":false});
    let action = fix
        .get("actions")
        .and_then(Value::as_array)
        .filter(|actions| actions.len() == 1)
        .and_then(|actions| actions.first());

    let invalid_fix_proposal = fix.get("status").and_then(Value::as_str) != Some("proposed")
        || fix.get("effects") != Some(&effects)
        || fix
            .get("target")
            .and_then(Value::as_str)
            .is_none_or(|target| target != name && !target.ends_with(&format!("/{name}")));
    if invalid_fix_proposal {
        None
    } else {
        action
            .filter(|action| action.get("kind").and_then(Value::as_str) == Some("document-change"))
            .and_then(|action| {
                action
                    .get("expected")
                    .and_then(Value::as_str)
                    .zip(action.get("replacement").and_then(Value::as_str))
            })
            .filter(|(expected, replacement)| !expected.is_empty() && expected != replacement && content.matches(expected).count() == 1)
            .map(|(expected, replacement)| content.replacen(expected, replacement, 1))
            .filter(|proposed| proposed.len() <= 256 * 1024 && ResearchActivity::decode(proposed, source.format).is_ok())
    }
}
fn review(source: Document<'_>, report: Value) -> Value {
    let fixes = report
        .pointer("/fixes/categories")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .flat_map(|category| match category.get("fixes") {
            | Some(Value::Array(fixes)) => fixes.iter().collect::<Vec<_>>(),
            | Some(fix @ Value::Object(_)) => vec![fix],
            | _ => Vec::new(),
        });
    let (_, proposals) = fixes.fold((0_usize, Vec::new()), |(bytes, mut proposals), fix| {
        match project(source, fix).filter(|proposed| bytes.saturating_add(proposed.len()) <= 2 * 1024 * 1024) {
            | Some(proposed) => {
                let bytes = bytes.saturating_add(proposed.len());
                proposals.push(json!({"fix":fix,"proposed":proposed}));
                (bytes, proposals)
            }
            | None => (bytes, proposals),
        }
    });
    json!({"report":report,"proposals":proposals,"name":format!("reviewed-copy.{}",source.format.file_type()),"format":source.format.file_type(),"effects":"Only individual, unambiguous document changes that decode in the selected RAD format are offered as copies. Other proposals stay informational. No original file or workspace source is modified. Proposal copies are capped at 2 MiB total."})
}

#[cfg(test)]
mod tests;
