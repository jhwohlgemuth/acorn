//! Explicit identifier resolution without database admission or source-file authority.
use crate::{
    command::{command, private_directory, verify},
    fs::{read_text_bounded, TempDir},
};
use acorn_cmd::{CancellationToken, CaptureLimits, ExecutionOptions, ProcessTermination};
use acorn_schema::pid::{Identifier, PID};
use alloc::collections::BTreeSet;
use core::time::Duration;
use serde::Deserialize;
use serde_json::{json, Value};
use std::{fs, path::Path};

/// Exact normalized identifiers and consent for the existing metadata resolvers.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Request {
    /// Permission to share this exact list with its public metadata providers.
    pub consent: bool,
    /// Reviewed normalized DOI, arXiv, Handle, ISNI, ORCID, RAiD, ROR or SWHID values.
    pub identifiers: Vec<Identifier>,
    /// Offline mode refuses resolution before the companion starts.
    pub offline: bool,
    /// Protected Endpoint profile for https://pub.orcid.org when ORCID values are selected.
    #[serde(default)]
    pub orcid_profile: Option<String>,
    /// Protected Endpoint profile for https://api.raid.org when RAiD values are selected.
    #[serde(default)]
    pub raid_profile: Option<String>,
}
impl Request {
    /// Exact protected origins, child environment names and user-selected provider profiles.
    pub fn profiles(&self) -> Vec<(&'static str, &'static str, &str)> {
        self.orcid_profile
            .as_deref()
            .map(|profile| ("https://pub.orcid.org", "ORCID_API_TOKEN", profile))
            .into_iter()
            .chain(
                self.raid_profile
                    .as_deref()
                    .map(|profile| ("https://api.raid.org", "RAID_API_TOKEN", profile)),
            )
            .collect()
    }
    fn text(&self) -> String {
        self.identifiers
            .iter()
            .map(|identifier| match identifier.kind {
                | PID::Handle => format!("hdl:{}", identifier.value),
                | PID::RAID => format!("https://raid.org/{}", identifier.value),
                | _ => identifier.value.clone(),
            })
            .collect::<Vec<_>>()
            .join("\n")
    }
    /// Validate a bounded exact list and prevent discovery of unreviewed identifiers.
    pub fn validate(&self) -> Result<(), String> {
        let invalid_identifier_selection = self.identifiers.is_empty()
            || self.identifiers.len() > 20
            || self.identifiers.iter().any(|identifier| {
                identifier.value.len() > 2048
                    || !matches!(
                        identifier.kind,
                        PID::DOI | PID::Arxiv | PID::Handle | PID::ISNI | PID::ORCID | PID::RAID | PID::ROR | PID::SWHID
                    )
                    || identifier.normalized().as_ref() != Some(identifier)
            });
        let invalid_identifier_profiles = self.identifiers.iter().any(|identifier| identifier.kind == PID::ORCID) != self.orcid_profile.is_some()
            || self.identifiers.iter().any(|identifier| identifier.kind == PID::RAID) != self.raid_profile.is_some()
            || [&self.orcid_profile, &self.raid_profile].into_iter().flatten().any(|profile| {
                profile.is_empty() || profile.len() > 64 || !profile.bytes().all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_'))
            });
        if !self.consent || self.offline {
            Err("Allow lookup of the reviewed identifiers; resolution is unavailable offline".into())
        } else if invalid_identifier_selection {
            Err("Review 1–20 normalized DOI, arXiv, Handle, ISNI, ORCID, RAiD, ROR or SWHID identifiers (at most 2048 bytes each)".into())
        } else if invalid_identifier_profiles {
            Err("Select simple protected profiles only for the ORCID/RAiD providers present in the reviewed list".into())
        } else {
            let reviewed = self.identifiers.iter().cloned().collect::<BTreeSet<_>>();
            let discovered = Identifier::find_all(&self.text())
                .into_iter()
                .filter(|identifier| identifier.kind != PID::URL)
                .collect::<BTreeSet<_>>();
            if reviewed.len() != self.identifiers.len() || reviewed != discovered {
                Err("Identifier discovery differs from the reviewed list; use distinct, unambiguous canonical identifiers".into())
            } else {
                Ok(())
            }
        }
    }
}
fn contains_secret(value: &Value, secret: &str) -> bool {
    match value {
        | Value::String(text) => text.contains(secret),
        | Value::Array(values) => values.iter().any(|value| contains_secret(value, secret)),
        | Value::Object(values) => values.iter().any(|(key, value)| key.contains(secret) || contains_secret(value, secret)),
        | _ => false,
    }
}
/// Resolve reviewed values with the native-selected provider secrets, when required.
pub fn run_with_credentials(
    companion: &Path,
    expected_digest: &str,
    request: &Request,
    credentials: &[(&str, &str)],
    cancellation: CancellationToken,
) -> Result<Value, String> {
    request.validate().and_then(|()|{
        if credentials.iter().map(|(name,_)|*name).collect::<Vec<_>>()!=request.profiles().iter().map(|(_,name,_)|*name).collect::<Vec<_>>()||credentials.iter().any(|(_,secret)|secret.is_empty()||secret.len()>8192||secret.chars().any(char::is_control)) {
            Err("Use only the exact protected credentials for the reviewed provider profiles".to_string())
        }else{Ok(())}
    }).and_then(|()|verify(companion,expected_digest,cancellation.clone())).and_then(|_|{
        TempDir::create("acorn-identifier-resolution").map_err(|_|"Cannot isolate identifier resolution".to_string()).and_then(|directory|{
            private_directory(directory.path()).and_then(|()|fs::write(directory.path().join(".env"),"").and_then(|()|fs::write(directory.path().join(".acorn.json"),"{}"))
                .map_err(|_|"Cannot isolate resolver settings".to_string())).and_then(|()|{
                let path=directory.path().join("resolution.json");
                let base=command(companion,None).envs(credentials.iter().map(|(name,secret)|(*name,*secret)));
                base.current_dir(directory.path())
                    .args(["--quiet","--no-local-database","--no-clear-cache","gather","--resolve","--drafts","--text"])
                    .arg(request.text()).arg("--output").arg(&path)
                    .env("TMPDIR",directory.path()).env("TMP",directory.path()).env("TEMP",directory.path())
                    .execute(&ExecutionOptions::new().with_cancellation(cancellation).with_timeout(Duration::from_secs(120)).with_capture_limits(CaptureLimits::new(Some(64*1024),Some(2048))))
                    .map_err(|_|"Identifier resolution failed before a report was available".to_string())
                    .and_then(|output|if output.termination()!=ProcessTermination::Exited {Err("Identifier resolution cancelled or timed out".into())}else{Ok(())})
                    .and_then(|()|read_text_bounded(&path,2*1024*1024).map_err(|_|"Resolver report unavailable or exceeds 2 MiB".to_string()))
                    .and_then(|text|if credentials.iter().any(|(_,secret)|text.contains(secret)){Err("Resolver report contained a protected credential and was withheld".into())}else{eserde::json::from_str::<Value>(&text).map_err(|_|"Companion returned an invalid resolution report".to_string())})
                    .and_then(|report|if credentials.iter().any(|(_,secret)|contains_secret(&report,secret)){Err("Resolver report contained a protected credential and was withheld".into())}else{Ok(report)})
                    .map(|mut report|{
                        let canonical=directory.path().canonicalize().unwrap_or_else(|_|directory.path().to_path_buf());
                        super::redact_snapshot_paths(&mut report,&directory.path().to_string_lossy(),&canonical.to_string_lossy());
                        json!({"identifiers":request.identifiers,"report":report,"message":"Lookup results may include failed or unsupported resolutions. No candidates were admitted to a database and no source documents were changed."})
                    })
            })
        })
    })
}

#[cfg(test)]
mod tests;
