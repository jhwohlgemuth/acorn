//! Selected-content checks and read-only host diagnostics through the pinned companion.
use super::{command, private_directory, verify};
use crate::fs::TempDir;
use acorn_cmd::{CancellationToken, CaptureLimits, ExecutionOptions};
use acorn_core::util::MimeType;
use acorn_schema::standard::Standard;
use core::time::Duration;
use serde::Deserialize;
use serde_json::Value;
#[cfg(unix)]
use std::os::unix::fs::PermissionsExt;
use std::{fs, path::Path};

/// Named read-only workflows accepted by the desktop bridge.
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
    /// Inspect local prerequisites without applying fixes or contacting the network.
    Doctor,
}
impl LocalRequest {
    /// Whether the native backend must select an existing Vale installation.
    pub fn needs_vale(&self) -> bool {
        matches!(self, Self::Check { skip, .. } if !skip.iter().any(|category| category == "prose"))
    }
    /// Validate bounded input and closed option sets before any process or native dialog.
    pub fn validate(&self) -> Result<(), String> {
        match self {
            | Self::Doctor => Ok(()),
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
/// Execute a validated named workflow in a private, disposable directory.
///
/// `companion`, `digest`, and `vale` are native-owned authority, never IPC fields.
/// Vale must be an existing directory selected by the native dialog; it is never installed or synchronized.
pub fn run(companion: &Path, digest: &str, request: &LocalRequest, vale: Option<&Path>, cancellation: CancellationToken) -> Result<Value, String> {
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
                    LocalRequest::Doctor => Ok(base.args(["--offline", "doctor", "--report", "--check", "system,memory,gpu,software"])),
                    LocalRequest::Check {content, format, standard, skip, offline, websites, ..} => {
                            let source = directory.path().join(format!("input.{}", format.file_type()));
                        fs::write(&source, content)
                            .map_err(|_| "Cannot stage selected content".to_string()).and_then(|()| {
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
                prepared.and_then(|spec| spec.checked_execute(&options).map_err(|_| "Local operation failed, timed out or was cancelled. Check the selected format, standard and installed prerequisites.".to_string()))
                    .and_then(|output| {
                        if output.stdout().truncated_bytes() > 0 || output.stdout().truncated_lines() > 0 {
                            Err("Local result exceeds 2 MiB or 32768 lines".into())
                        } else {
                            serde_json::from_slice(output.stdout().bytes()).map_err(|_| "Companion returned an invalid JSON report".into())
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
fn validate_vale(directory: &Path) -> Result<(), String> {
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
mod tests {
    use super::*;
    use serde_json::json;

    fn check() -> Value {
        json!({"kind":"check","content":"{}","format":"json","standard":"rads","skip":["prose"],"offline":true,"websites":false,"consent":false})
    }

    #[cfg(unix)]
    #[test]
    fn test_fixed_check_arguments_and_cleanup() {
        let body = concat!("if [ \"$1\" = --version ]; then echo 'acorn-cli ", env!("CARGO_PKG_VERSION"), "'; exit; fi\n[ \"$1 $2 $3 $4 $5\" = '--no-local-database --no-clear-cache --quiet --offline check' ] || exit 5\n[ \"$(cat \"$6\")\" = '{}' ] || exit 6\nprintf '{\"checks\":[],\"fixes\":{},\"temporary\":\"%s\"}' \"$PWD\"");
        let (_guard, _directory, executable, digest) = super::super::tests::fixture(body);
        let result = run(
            &executable,
            &digest,
            &serde_json::from_value(check()).unwrap(),
            None,
            CancellationToken::new(),
        )
        .unwrap();
        assert_eq!(result.get("checks").unwrap(), &json!([]));
        assert!(!Path::new(result.get("temporary").unwrap().as_str().unwrap()).exists());
    }
    #[test]
    fn test_forged_authority_and_command_rejected() {
        for key in ["args", "path", "executable", "working_directory", "vale", "fix"] {
            let mut value = check();
            value.as_object_mut().unwrap().insert(key.into(), json!("untrusted"));
            assert!(serde_json::from_value::<LocalRequest>(value).is_err());
        }
        assert!(serde_json::from_value::<LocalRequest>(json!({"kind":"exec"})).is_err());
    }
    #[test]
    fn test_options_and_network_consent() {
        let mut value = check();
        assert!(serde_json::from_value::<LocalRequest>(value.clone()).unwrap().validate().is_ok());
        value.as_object_mut().unwrap().insert("format".into(), json!("../../.env"));
        assert!(serde_json::from_value::<LocalRequest>(value.clone()).is_err());
        value = check();
        value.as_object_mut().unwrap().insert("offline".into(), json!(false));
        assert!(serde_json::from_value::<LocalRequest>(value.clone()).unwrap().validate().is_err());
        value.as_object_mut().unwrap().insert("consent".into(), json!(true));
        assert!(serde_json::from_value::<LocalRequest>(value).unwrap().validate().is_ok());
    }
    #[cfg(unix)]
    #[test]
    fn test_oversized_report_rejected() {
        let body = concat!(
            "if [ \"$1\" = --version ]; then echo 'acorn-cli ",
            env!("CARGO_PKG_VERSION"),
            "'; exit; fi\n/usr/bin/yes oversized | /usr/bin/head -c 2200000"
        );
        let (_guard, _directory, executable, digest) = super::super::tests::fixture(body);
        assert!(run(&executable, &digest, &LocalRequest::Doctor, None, CancellationToken::new())
            .unwrap_err()
            .contains("exceeds"));
    }
    #[test]
    #[ignore = "requires ACORN_DESKTOP_TEST_COMPANION pointing to the checkout-built CLI"]
    fn test_real_companion_checks_and_diagnostics() {
        let _guard = super::super::tests::FIXTURE_LOCK.lock().unwrap();
        let executable = std::path::PathBuf::from(std::env::var_os("ACORN_DESKTOP_TEST_COMPANION").expect("explicit companion fixture"));
        let digest = crate::fs::file_checksum(&executable, None).unwrap().checksum_value;
        let request = serde_json::from_value(check()).unwrap();
        let result = run(&executable, &digest, &request, None, CancellationToken::new()).unwrap();
        let execution = result.get("execution").unwrap();
        assert_eq!(execution.get("version").unwrap(), &json!(1));
        assert_eq!(execution.get("categories").unwrap().as_array().unwrap().len(), 8);
        assert!(result
            .get("checks")
            .unwrap()
            .as_array()
            .unwrap()
            .iter()
            .any(|record| record.get("category").unwrap() == "schema"));
        let mut skipped = check();
        skipped.as_object_mut().unwrap().insert(
            "skip".into(),
            json!(["schema", "link", "prose", "quality", "compute", "fair", "readability", "crosswalk"]),
        );
        let empty = run(
            &executable,
            &digest,
            &serde_json::from_value(skipped).unwrap(),
            None,
            CancellationToken::new(),
        )
        .unwrap();
        assert!(empty.get("checks").unwrap().as_array().unwrap().is_empty());
        assert!(empty
            .get("execution")
            .unwrap()
            .get("categories")
            .unwrap()
            .as_array()
            .unwrap()
            .iter()
            .all(|row| row.get("state").unwrap() != "executed"));
        let diagnostics = run(&executable, &digest, &LocalRequest::Doctor, None, CancellationToken::new()).unwrap();
        assert!(diagnostics
            .as_array()
            .unwrap()
            .iter()
            .any(|record| record.get("category").unwrap() == "system"));
        assert!(!diagnostics
            .as_array()
            .unwrap()
            .iter()
            .any(|record| record.get("category").unwrap() == "network"));
    }
    #[test]
    fn test_typed_check_options_preserve_wire_names_and_allowlist() {
        for standard in [
            "acre", "rads", "cff", "czml", "datacite", "dcat", "dcmi", "invenio", "huwise", "kitfile", "modelkit", "raid", "text",
        ] {
            let mut value = check();
            value.as_object_mut().unwrap().insert("standard".into(), json!(standard));
            let request: LocalRequest = serde_json::from_value(value).unwrap();
            assert!(request.validate().is_ok(), "{standard}");
            if let LocalRequest::Check { standard: parsed, .. } = request {
                assert_eq!(standard_argument(&parsed), standard);
            }
        }
        for (field, unsupported) in [("format", "png"), ("standard", "oci"), ("standard", "ckan"), ("standard", "document")] {
            let mut value = check();
            value.as_object_mut().unwrap().insert(field.into(), json!(unsupported));
            assert!(serde_json::from_value::<LocalRequest>(value).unwrap().validate().is_err());
        }
    }
}
