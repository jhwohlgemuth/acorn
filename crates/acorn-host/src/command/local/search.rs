//! Bounded public DOE CODE searches through the existing CLI gather pipeline.
use crate::{
    command::{command, private_directory, verify},
    fs::{read_text_bounded, TempDir},
};
use acorn_cmd::{CancellationToken, CaptureLimits, ExecutionOptions};
use core::time::Duration;
use serde::Deserialize;
use serde_json::{json, Value};
use std::{fs, path::Path};

/// Search result projection from the existing DOE CODE gather command.
#[derive(Clone, Copy, Debug, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum View {
    /// Credited organizations.
    Organizations,
    /// Developers and contributors.
    People,
    /// Software projects.
    Projects,
}
/// One explicit public search page, without arbitrary provider or persistence settings.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Request {
    /// Explicit permission to share this search with DOE CODE.
    pub consent: bool,
    /// Zero-based upstream project offset; each page requests at most 20 projects.
    pub offset: u32,
    /// Offline mode refuses the operation before starting the companion.
    pub offline: bool,
    /// Optional credited organization filter.
    pub organization: Option<String>,
    /// Literal search terms.
    pub query: String,
    /// Selected result projection.
    pub view: View,
}
impl Request {
    /// Reject missing consent, offline mode, unbounded pages or invalid query/filter text.
    pub fn validate(&self) -> Result<(), String> {
        let text = |value: &str| !value.trim().is_empty() && value.len() <= 256 && !value.chars().any(char::is_control);

        let invalid_search_request = !text(&self.query)
            || self.organization.as_deref().is_some_and(|value| !text(value))
            || self.offset > 10_000
            || !self.offset.is_multiple_of(20);
        if !self.consent || self.offline {
            Err("Allow this public DOE CODE search; it is unavailable offline".into())
        } else if invalid_search_request {
            Err("Use 1–256 character search/filter text and a page offset from 0 to 10000 in steps of 20".into())
        } else {
            Ok(())
        }
    }
}
impl View {
    fn argument(self) -> &'static str {
        match self {
            | Self::Organizations => "organizations",
            | Self::People => "people",
            | Self::Projects => "projects",
        }
    }
}
/// Execute one bounded public search without provider secrets, enrichment or database persistence.
pub fn run(companion: &Path, expected_digest: &str, request: &Request, cancellation: CancellationToken) -> Result<Value, String> {
    request.validate().and_then(|()|verify(companion,expected_digest,cancellation.clone())).and_then(|_|{
        TempDir::create("acorn-osti-search").map_err(|_|"Cannot isolate DOE CODE search".to_string()).and_then(|directory|{
            private_directory(directory.path()).and_then(|()|fs::write(directory.path().join(".env"),"").and_then(|()|fs::write(directory.path().join(".acorn.json"),"{}"))
                .map_err(|_|"Cannot isolate search settings".to_string())).and_then(|()|{
                    let output=directory.path().join("search-report.json");
                    let base=command(companion,None).current_dir(directory.path()).args(["--quiet","--no-local-database","--no-clear-cache","gather","--osti",request.view.argument(),"--limit","20","--offset"])
                        .arg(request.offset.to_string()).args(["--drafts","--output"]).arg(&output);
                    let selected=match &request.organization{Some(organization)=>base.arg("--organization").arg(organization),None=>base};
                    selected.arg("--").arg(&request.query).checked_execute(&ExecutionOptions::new().with_cancellation(cancellation).with_timeout(Duration::from_secs(120)).with_capture_limits(CaptureLimits::new(Some(64*1024),Some(2048))))
                        .map_err(|_|"DOE CODE search failed, timed out or was cancelled; no report was saved".to_string())
                        .and_then(|_|read_text_bounded(&output,2*1024*1024).map_err(|_|"Search report unavailable or exceeds 2 MiB".to_string()))
                        .and_then(|text|eserde::json::from_str::<Value>(&text).map_err(|_|"Search returned an invalid report".to_string()))
                        .map(|report|json!({"provider":"DOE CODE","query":request.query,"organization":request.organization,"view":request.view.argument(),"offset":request.offset,"limit":20,"report":report,"message":"Public search page only. No results were enriched or added to a database."}))
                })
        })
    })
}

#[cfg(test)]
mod tests;
