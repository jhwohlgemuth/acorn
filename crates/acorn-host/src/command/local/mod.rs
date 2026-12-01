//! Fixed native checks, artifact previews and confirmed local controls through the pinned companion.
use super::{command, private_directory, verify};
#[cfg(feature = "selected-folder")]
use crate::fs::BinaryFolder;
use crate::fs::TempDir;
use acorn_cmd::{CancellationToken, CaptureLimits, ExecutionOptions, ProcessTermination};
use acorn_core::util::MimeType;
use acorn_schema::standard::Standard;
use core::time::Duration;
use serde::Deserialize;
use serde_json::Value;
#[cfg(unix)]
use std::os::unix::fs::PermissionsExt;
use std::{fs, path::Path};

pub mod configuration;
pub mod enrichment;
/// Bounded remote capture followed by offline document discovery.
#[cfg(all(feature = "transfer", feature = "selected-folder"))]
pub mod remote;
/// Offline snapshots from native-selected Git repositories.
#[cfg(feature = "selected-folder")]
pub mod repository;
/// Reviewed public identifier metadata resolution.
pub mod resolve;
/// Bounded public DOE CODE search pages.
pub mod search;

/// Named bounded workflows accepted by the desktop bridge.
#[derive(Debug, Deserialize)]
#[serde(tag = "kind", rename_all = "lowercase", deny_unknown_fields)]
pub enum LocalRequest {
    /// Check a bounded content snapshot; no caller filesystem path is accepted.
    Check {
        /// Selected UTF-8 content.
        content: String,
        /// Allowlisted file extension used for the temporary input.
        format: MimeType,
        /// Allowlisted metadata standard.
        standard: Standard,
        /// Explicit categories to skip.
        skip: Vec<String>,
        /// Prevent network access in the companion.
        offline: bool,
        /// Permit website checks when online.
        websites: bool,
        /// Confirm outbound network checks.
        consent: bool,
    },
    /// Format supplied ACRE configuration as an offline copy without activating it.
    Configuration {
        /// Immutable source bytes and closed source syntax.
        request: configuration::Request,
    },
    /// Read or explicitly control jobs through the existing local daemon client.
    Daemon {
        /// Closed local transport and job operation.
        request: super::daemon::DaemonRequest,
    },
    /// Inspect local prerequisites without applying fixes or contacting the network.
    Doctor,
    /// Apply exactly one source-bound registered host repair after separate network/mutation consent.
    DoctorFix {
        /// Identifier returned by the current diagnostic preview.
        id: String,
        /// Exact SHA-256 of the reviewed fix and commands.
        sha256: String,
        /// Explicit authorization for this repair's disclosed host/network effects.
        consent: bool,
    },
    /// Preview compiled-in host repair recipes without executing them.
    DoctorPlan,
    /// Enrich a private activity snapshot through explicitly selected public providers.
    Enrich {
        /// Source-bound network permission and closed lookup choices.
        request: enrichment::Request,
    },
    /// Review or evaluate explicitly supplied source with the restricted Rhai engine.
    Extension {
        /// Closed review request with source-bound evaluation consent.
        request: super::extension::ExtensionRequest,
    },
    /// Gather identifiers from a complete native-selected folder without resolution or persistence.
    Gather,
    /// Preview an endpoint definition from a supplied OpenAPI document without network access.
    ImportSpec {
        /// Selected JSON or YAML API specification.
        content: String,
        /// Name for the generated endpoint definition.
        name: String,
        /// Explicit HTTP(S) API domain; this preview never contacts it.
        domain: String,
    },
    /// Prepare linked data from a private activity snapshot without writing the original.
    Link {
        /// Selected UTF-8 activity content.
        content: String,
        /// Supported research activity source format.
        format: MimeType,
    },
    /// Preview the bundled companion's MCP manifest without creating or installing a bundle.
    McpPlan,
    /// Inspect or explicitly acquire a named native prerequisite.
    Prerequisite {
        /// Closed prerequisite and acquisition policy.
        request: super::prerequisite::PrerequisiteRequest,
    },
    /// Resolve reviewed public identifiers without database admission.
    Resolve {
        /// Exact normalized values and network consent.
        request: resolve::Request,
    },
    /// Search one public DOE CODE page without database admission.
    Search {
        /// Closed query, filter, projection and page options.
        request: search::Request,
    },
    /// Calculate the content SWHID for the selected UTF-8 bytes.
    Swhid {
        /// Selected UTF-8 content.
        content: String,
    },
}
impl LocalRequest {
    /// Whether this request can check a native-selected folder without outbound access.
    pub fn allows_folder(&self) -> bool {
        matches!(
            self,
            Self::Gather
                | Self::Check {
                    offline: true,
                    websites: false,
                    ..
                }
        )
    }
    /// Whether the native backend must select an existing Vale installation.
    pub fn needs_vale(&self) -> bool {
        matches!(self, Self::Check { skip, .. } if !skip.iter().any(|category| category == "prose"))
    }
    /// Validate bounded input and closed option sets before any process or native dialog.
    pub fn validate(&self) -> Result<(), String> {
        match self {
            | Self::DoctorFix { id, sha256, consent } => {
                let invalid_repair_authorization = !consent
                    || !id.starts_with("host-fix-")
                    || id.len() > 32
                    || !id.bytes().all(|value| value.is_ascii_alphanumeric() || value == b'-')
                    || sha256.len() != 64
                    || !sha256.bytes().all(|value| value.is_ascii_hexdigit());
                if invalid_repair_authorization {
                    Err("Review and authorize a current diagnostic repair and its exact digest".into())
                } else {
                    Ok(())
                }
            }

            | Self::Doctor | Self::DoctorPlan | Self::Gather | Self::McpPlan => Ok(()),
            | Self::Configuration { request } => request.validate(),
            | Self::Search { request } => request.validate(),
            | Self::Resolve { request } => request.validate(),
            | Self::Daemon { request } => request.validate(),
            | Self::Enrich { request } => request.validate(),
            | Self::Extension { request } => request.validate(),
            | Self::Prerequisite { request } => request.validate(),
            | Self::ImportSpec { content, name, domain } => {
                let invalid_api_domain = domain.len() > 2048
                    || domain.chars().any(char::is_whitespace)
                    || domain.contains('@')
                    || !(domain.starts_with("https://") || domain.starts_with("http://"));
                if content.is_empty() || content.len() > 2 * 1024 * 1024 {
                    Err("Choose an API specification of 1 byte to 2 MiB".into())
                } else if name.trim().is_empty() || name.len() > 128 || name.chars().any(char::is_control) {
                    Err("Enter an endpoint name of 1–128 characters without control characters".into())
                } else if invalid_api_domain {
                    Err("Enter an HTTP(S) API domain without credentials or whitespace".into())
                } else {
                    Ok(())
                }
            }
            | Self::Link { content, format } => {
                if ![MimeType::Json, MimeType::Jsonc, MimeType::Markdown, MimeType::Yaml, MimeType::Zon].contains(format) {
                    Err("Choose a RAD JSON, JSONC, Markdown, YAML or ZON file".into())
                } else if content.is_empty() || content.len() > 2 * 1024 * 1024 {
                    Err("Choose nonempty text of at most 2 MiB".into())
                } else {
                    Ok(())
                }
            }
            | Self::Swhid { content } => {
                if content.len() > 2 * 1024 * 1024 {
                    Err("Choose text of at most 2 MiB".into())
                } else {
                    Ok(())
                }
            }
            | Self::Check {
                content,
                format,
                standard,
                skip,
                offline,
                websites,
                consent,
            } => {
                let formats = [
                    MimeType::Cff,
                    MimeType::Json,
                    MimeType::Jsonc,
                    MimeType::LdJson,
                    MimeType::Markdown,
                    MimeType::RdfXml,
                    MimeType::Ron,
                    MimeType::Text,
                    MimeType::Turtle,
                    MimeType::Yaml,
                    MimeType::Zon,
                ];
                let standards = [
                    Standard::ApplicationConfigurationResearchEnablement,
                    Standard::CitationFileFormat,
                    Standard::Czml,
                    Standard::Datacite,
                    Standard::Dcat,
                    Standard::DublinCore,
                    Standard::Huwise,
                    Standard::Invenio,
                    Standard::Kitfile,
                    Standard::ModelKit,
                    Standard::Raid,
                    Standard::ResearchActivityData,
                    Standard::Text,
                ];
                let categories = ["schema", "link", "prose", "quality", "compute", "fair", "readability", "crosswalk"];
                let supported_input = formats.contains(format) && standards.contains(standard);
                let supported_skip = skip.len() <= categories.len() && skip.iter().all(|category| categories.contains(&category.as_str()));
                if content.is_empty() || content.len() > 2 * 1024 * 1024 {
                    Err("Choose nonempty text of at most 2 MiB".into())
                } else if !supported_input || !supported_skip {
                    Err("Unsupported check format, standard or category".into())
                } else if !offline && !consent {
                    Err("Confirm network access before running online checks".into())
                } else if *offline && *websites {
                    Err("Website checks require online mode".into())
                } else {
                    Ok(())
                }
            }
        }
    }
}
fn redact_snapshot_paths(value: &mut Value, root: &str, canonical: &str) {
    match value {
        | Value::String(text) => {
            *text = text.replace(canonical, "snapshot").replace(root, "snapshot");
        }
        | Value::Array(values) => values.iter_mut().for_each(|value| redact_snapshot_paths(value, root, canonical)),
        | Value::Object(values) => values.values_mut().for_each(|value| redact_snapshot_paths(value, root, canonical)),
        | Value::Null | Value::Bool(_) | Value::Number(_) => {}
    }
}
/// Execute a validated named workflow in a private, disposable directory.
///
/// `companion`, `digest`, and `vale` are native-owned authority, never IPC fields.
/// Vale must be an existing directory selected by the native dialog; it is never installed or synchronized.
pub fn run(companion: &Path, digest: &str, request: &LocalRequest, vale: Option<&Path>, cancellation: CancellationToken) -> Result<Value, String> {
    match request {
        | LocalRequest::Configuration { request } => configuration::run(companion, digest, request, cancellation),
        | LocalRequest::Search { request } => search::run(companion, digest, request, cancellation),
        | LocalRequest::Resolve { request } => resolve::run_with_credentials(companion, digest, request, &[], cancellation),
        | LocalRequest::Daemon { request } => super::daemon::run(companion, digest, request, cancellation),
        | LocalRequest::Enrich { request } => enrichment::run_with_credentials(companion, digest, request, &[], cancellation),
        | LocalRequest::Extension { request } => super::extension::run(companion, digest, request, cancellation),
        | LocalRequest::Prerequisite { request } => super::prerequisite::run(companion, digest, request, cancellation),
        | LocalRequest::Check { .. }
        | LocalRequest::Doctor
        | LocalRequest::DoctorPlan
        | LocalRequest::DoctorFix { .. }
        | LocalRequest::Gather
        | LocalRequest::ImportSpec { .. }
        | LocalRequest::Link { .. }
        | LocalRequest::McpPlan
        | LocalRequest::Swhid { .. } => run_with_source(companion, digest, request, vale, None, cancellation),
    }
}
/// Check or gather identifiers from a complete private copy of an explicitly selected native folder offline.
///
/// The source path is native-owned authority and must never come from IPC.
#[cfg(feature = "selected-folder")]
pub fn run_folder(
    companion: &Path,
    digest: &str,
    request: &LocalRequest,
    vale: Option<&Path>,
    source: &Path,
    cancellation: CancellationToken,
) -> Result<Value, String> {
    if !request.allows_folder() {
        Err("Folder checks require offline mode with website checks disabled".into())
    } else {
        request.validate().and_then(|()| crate::fs::read_binary_folder(source).map_err(|_| "Cannot read selected folder".to_string())).and_then(|folder| {
            TempDir::create("acorn-folder-check").map_err(|_| "Cannot create private folder snapshot".to_string()).and_then(|directory| {
                private_directory(directory.path()).and_then(|()| folder.stage_complete(directory.path()).map_err(|_| "Cannot process a partial folder: select 1–500 readable regular files, at most 2 MiB each and 32 MiB total, without links or excluded entries.".to_string()))
                    .and_then(|()| run_with_source(companion, digest, request, vale, Some(directory.path()), cancellation))
                    .map(|report| serde_json::json!({"scope":"selected-folder","snapshot_files":folder.files.iter().map(|(name, bytes)| serde_json::json!({"name":name,"bytes":bytes.len()})).collect::<Vec<_>>(),"report":report}))
            })
        })
    }
}
/// Check an already loaded repository or workspace snapshot without remote access.
#[cfg(feature = "selected-folder")]
pub fn run_snapshot(
    companion: &Path,
    digest: &str,
    request: &LocalRequest,
    vale: Option<&Path>,
    snapshot: super::snapshot::PreparedSnapshot,
    cancellation: CancellationToken,
) -> Result<Value, String> {
    let unsupported_folder_check = !matches!(
        request,
        LocalRequest::Check {
            offline: true,
            websites: false,
            ..
        }
    );
    if unsupported_folder_check {
        Err("Loaded snapshot checks require offline mode with website checks disabled".into())
    } else if cancellation.is_cancelled() {
        Err("Snapshot checks cancelled".into())
    } else {
        request.validate().and_then(|()| {
            let folder = BinaryFolder::from(snapshot);
            TempDir::create("acorn-snapshot-check")
                .map_err(|_| "Cannot create private diagnostic snapshot".to_string())
                .and_then(|directory| {
                    private_directory(directory.path())
                        .and_then(|()| folder.stage_complete(directory.path()).map_err(|_| "Cannot stage the complete loaded snapshot".to_string()))
                        .and_then(|()| run_with_source(companion, digest, request, vale, Some(directory.path()), cancellation))
                        .map(|mut report| {
                            let canonical = directory.path().canonicalize().unwrap_or_else(|_| directory.path().to_path_buf());
                            redact_snapshot_paths(&mut report, &directory.path().to_string_lossy(), &canonical.to_string_lossy());
                            if let Some(name) = directory.path().file_name().and_then(|name| name.to_str()) {
                                redact_snapshot_paths(&mut report, name, name);
                            }
                            serde_json::json!({"scope":"loaded-snapshot","snapshot_files":folder.files.iter().map(|(name,bytes)|serde_json::json!({"name":name,"bytes":bytes.len()})).collect::<Vec<_>>(),"report":report})
                        })
                })
        })
    }
}
fn run_with_source(
    companion: &Path,
    digest: &str,
    request: &LocalRequest,
    vale: Option<&Path>,
    folder: Option<&Path>,
    cancellation: CancellationToken,
) -> Result<Value, String> {
    request.validate().and_then(|()| {
        if request.needs_vale() {
            vale.ok_or_else(|| "Select an existing Vale directory or skip Prose".to_string()).and_then(validate_vale)
        } else { Ok(()) }
    }).and_then(|()| verify(companion, digest, cancellation.clone())).and_then(|_| {
        TempDir::create("acorn-local").map_err(|_| "Cannot create private check workspace".to_string()).and_then(|directory| {
            private_directory(directory.path()).and_then(|()| {
                fs::write(directory.path().join(".env"), "").and_then(|()| fs::write(directory.path().join(".acorn.json"), "{}")).map_err(|_| "Cannot isolate local configuration".to_string())
            }).and_then(|()| {
                let base = command(companion, None).args(["--no-local-database", "--no-clear-cache", "--quiet"]).current_dir(directory.path());
                let prepared = match request {
                    LocalRequest::Resolve { .. } | LocalRequest::Search { .. } | LocalRequest::Configuration { .. } | LocalRequest::Daemon { .. } | LocalRequest::Enrich { .. } | LocalRequest::Extension { .. } | LocalRequest::Prerequisite { .. } => Err("This operation uses its dedicated adapter".into()),
                    LocalRequest::McpPlan => Ok(base.args(["--offline", "create", "mcp", "--dry-run", "--output"]).arg(directory.path().join("acorn.mcpb"))),
                    LocalRequest::Doctor => Ok(base.args(["--offline", "doctor", "--report", "--check", "system,memory,gpu,software"])),
                    LocalRequest::DoctorPlan => Ok(base.args(["--offline", "doctor", "--report", "--preview-fixes"])),
                    LocalRequest::DoctorFix { id, sha256, .. } => Ok(base.args(["doctor", "--report", "--fix-id"]).arg(id).arg("--reviewed-digest").arg(sha256)),
                    LocalRequest::Gather => folder.ok_or_else(|| "Choose a local folder before gathering identifiers".to_string())
                        .map(|source| base.args(["--offline", "gather"]).arg(source).args(["--drafts", "--max-depth", "20", "--output"]).arg(directory.path().join("gather-report.json"))
                            .env("TMPDIR", directory.path()).env("TMP", directory.path()).env("TEMP", directory.path())),
                    LocalRequest::ImportSpec { content, name, domain } => {
                        let source = directory.path().join("openapi.yaml");
                        fs::write(&source, content).map_err(|_| "Cannot stage API specification".to_string())
                            .map(|()| base.args(["--offline", "import", "spec"]).arg(source).arg("--name").arg(name).arg("--domain").arg(domain).arg("--dry-run"))
                    }
                    LocalRequest::Link { content, format } => {
                        let source = directory.path().join(format!("input.{}", format.file_type()));
                        fs::write(&source, content).map_err(|_| "Cannot stage selected activity".to_string())
                            .map(|()| base.args(["--offline", "link"]).arg(source))
                    }
                    LocalRequest::Swhid { content } => {
                        let source = directory.path().join("input.txt");
                        fs::write(&source, content).map_err(|_| "Cannot stage selected content".to_string())
                            .map(|()| base.args(["--offline", "swhid"]).arg(source).args(["--kind", "content", "--raw"]))
                    }
                    LocalRequest::Check {content, format, standard, skip, offline, websites, ..} => {
                        let source = folder.map(Path::to_path_buf).unwrap_or_else(|| directory.path().join(format!("input.{}", format.file_type())));
                        let staged = if folder.is_some() { Ok(()) } else { fs::write(&source, content) };
                        staged.map_err(|_| "Cannot stage selected content".to_string()).and_then(|()| {
                                let base = if *offline { base.arg("--offline") } else { base };
                                let check = base.arg("check").arg(source).args(["--standard", &standard_argument(standard), "--output", "json-report", "--no-fail", "--all"]);
                                let check = if *websites { check } else { check.arg("--disable-website-checks") };
                                let check = if skip.is_empty() { check } else { check.arg("--skip").arg(skip.join(",")) };
                                if request.needs_vale() {
                                    vale.map(|path| check.arg("--vale-directory").arg(path)).ok_or_else(|| "Select an existing Vale directory or skip Prose".to_string())
                                } else {
                                    Ok(check)
                                }
                            })
                    }
                };
                let options = ExecutionOptions::new().with_cancellation(cancellation)
                    .with_capture_limits(CaptureLimits::new(Some(2 * 1024 * 1024), Some(32768)))
                    .with_timeout(Duration::from_secs(120));
                prepared.and_then(|spec| {
                    let result = if matches!(request, LocalRequest::Gather) { spec.execute(&options) } else { spec.checked_execute(&options) };
                    result.map_err(|_| if matches!(request, LocalRequest::DoctorFix { .. }) {"Host repair failed, the reviewed plan changed, or the request timed out or was cancelled. Refresh diagnostics before retrying; completed installations or downloads are not undone.".to_string()} else {"Local operation failed, timed out or was cancelled. Check the selected format, standard and installed prerequisites.".to_string()})})
                    .and_then(|output| {
                        if output.termination() != ProcessTermination::Exited {
                            Err("Local operation timed out or was cancelled".into())
                        } else if output.stdout().truncated_bytes() > 0 || output.stdout().truncated_lines() > 0 {
                            Err("Local result exceeds 2 MiB or 32768 lines".into())
                        } else {
                            match request {
                                LocalRequest::McpPlan => core::str::from_utf8(output.stdout().bytes())
                                    .map_err(|_| "Companion returned invalid MCP plan text".to_string())
                                    .and_then(|text| {
                                        let canonical = directory.path().canonicalize().unwrap_or_else(|_| directory.path().to_path_buf());
                                        let content = text.replace(canonical.to_string_lossy().as_ref(), "<bundle>").replace(directory.path().to_string_lossy().as_ref(), "<bundle>");
                                        serde_json::Deserializer::from_str(text).into_iter::<Value>().next()
                                            .ok_or_else(|| "Companion returned an empty MCP plan".to_string())
                                            .and_then(|value| value.map_err(|_| "Companion returned an invalid MCP manifest".to_string()))
                                            .and_then(|manifest| if manifest.is_object() { Ok(manifest) } else { Err("Companion returned an invalid MCP manifest".into()) })
                                            .map(|manifest| serde_json::json!({"content":content,"manifest":manifest,"format":"text"}))
                                    }),
                                LocalRequest::ImportSpec { .. } => serde_json::from_slice::<Value>(output.stdout().bytes())
                                    .map_err(|_| "Companion returned an invalid endpoint definition".to_string())
                                    .and_then(|value| serde_json::to_string_pretty(&value).map_err(|_| "Cannot display endpoint definition".to_string()))
                                    .map(|content| serde_json::json!({"content":content,"format":"json"})),
                                LocalRequest::Link { .. } => crate::fs::read_text_bounded(directory.path().join("input.jsonld"), 2 * 1024 * 1024)
                                    .map(|content| serde_json::json!({"content":content,"format":"jsonld"}))
                                    .map_err(|_| "Linked-data output is unavailable or exceeds 2 MiB".into()),
                                LocalRequest::Swhid { .. } => core::str::from_utf8(output.stdout().bytes())
                                    .map_err(|_| "Companion returned invalid identifier text".to_string())
                                    .and_then(|text| {
                                        let identifier = text.trim();
                                        if identifier.len() == 50 && identifier.starts_with("swh:1:cnt:") && identifier.chars().skip(10).all(|value| value.is_ascii_hexdigit()) {
                                            Ok(serde_json::json!({"identifier":identifier}))
                                        } else {
                                            Err("Companion returned an invalid content SWHID".into())
                                        }
                                    }),
                                LocalRequest::Resolve { .. } | LocalRequest::Search { .. } | LocalRequest::Configuration { .. } | LocalRequest::Daemon { .. } | LocalRequest::Enrich { .. } | LocalRequest::Extension { .. } | LocalRequest::Prerequisite { .. } => Err("Unexpected native operation result".into()),
                                LocalRequest::Gather => crate::fs::read_text_bounded(directory.path().join("gather-report.json"), 2 * 1024 * 1024)
                                    .map_err(|_| "Gather report is unavailable or exceeds 2 MiB".to_string())
                                    .and_then(|text| serde_json::from_str::<Value>(&text).map_err(|_| "Companion returned an invalid gather report".to_string()))
                                    .map(|mut report| {
                                        if let Some(root) = folder {
                                            let canonical = root.canonicalize().unwrap_or_else(|_| root.to_path_buf());
                                            redact_snapshot_paths(&mut report, &root.to_string_lossy(), &canonical.to_string_lossy());
                                        }
                                        let canonical = directory.path().canonicalize().unwrap_or_else(|_| directory.path().to_path_buf());
                                        redact_snapshot_paths(&mut report, &directory.path().to_string_lossy(), &canonical.to_string_lossy());
                                        report
                                    }),
                                LocalRequest::Check { .. } | LocalRequest::Doctor | LocalRequest::DoctorPlan | LocalRequest::DoctorFix { .. } => serde_json::from_slice(output.stdout().bytes()).map_err(|_| "Companion returned an invalid JSON report".into()),
                            }
                        }
                    })
            })
        })
    })
}
fn standard_argument(standard: &Standard) -> String {
    match standard {
        | Standard::ApplicationConfigurationResearchEnablement => "acre".into(),
        | Standard::CitationFileFormat => "cff".into(),
        | Standard::DublinCore => "dcmi".into(),
        | Standard::ResearchActivityData => "rads".into(),
        | other => other.to_string(),
    }
}
pub(crate) fn validate_vale(directory: &Path) -> Result<(), String> {
    let executable = directory.join(if cfg!(windows) { "vale.exe" } else { "vale" });
    let executable = fs::metadata(executable).is_ok_and(|metadata| {
        #[cfg(unix)]
        let permitted = metadata.permissions().mode() & 0o111 != 0;
        #[cfg(not(unix))]
        let permitted = true;
        metadata.is_file() && permitted
    });
    if executable && directory.join(".vale.ini").is_file() {
        Ok(())
    } else {
        Err("Selected Vale folder must contain an executable vale and a .vale.ini file. Choose an existing installation or turn off Prose.".into())
    }
}

#[cfg(test)]
mod regression;
#[cfg(test)]
mod tests;
