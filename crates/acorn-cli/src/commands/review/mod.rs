//! Review of enrichment results, which `format` and `gather` share.
use crate::{
    cli::arguments::{FieldInferenceKind, FieldModelArgs, ReviewArgs},
    commands::infer::ConfiguredInference,
    io::write_stdout,
};
use acorn::io::{
    database::resolve_database_path,
    enrichment::{
        agent::{AssistedReport, EvidenceDocument, ProposalPass},
        planner::NextAction,
    },
    gather::backend::BackendTransport,
    ApiResult, PathExt,
};
use acorn_host::terminal::escape_controls;
use color_eyre::eyre::{eyre, Report};
use core::fmt;
use serde::Serialize;
use std::{
    fs::{read_to_string, remove_file, write, OpenOptions},
    io::ErrorKind,
    path::{Path, PathBuf},
};

/// Configured model with the document it may use.
pub(crate) type Agent = (ProposalPass<BackendTransport<ConfiguredInference>>, EvidenceDocument);
/// What enrichment found for one document, as `--report` writes it.
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct DocumentReview<'a> {
    /// Whether formatting and accepted values change the document.
    changed: bool,
    next_actions: Vec<NextAction>,
    #[serde(flatten)]
    result: &'a AssistedReport,
    source: String,
}
impl<'a> DocumentReview<'a> {
    pub(crate) fn new(source: &str, changed: bool, result: &'a AssistedReport) -> Self {
        Self {
            changed,
            next_actions: result.next_actions(),
            result,
            // Windows marks a resolved path with a prefix that people do not type.
            source: source.trim_start_matches(r"\\?\").to_string(),
        }
    }
    pub(crate) fn print(&self) {
        write_stdout(self.to_string());
    }
}
impl fmt::Display for DocumentReview<'_> {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "Enrichment of {}\n{}", escape_controls(&self.source), self.result)
    }
}
impl ReviewArgs {
    /// Read the evidence and configure the model, if one was asked for. No request is made.
    pub(crate) fn agent(&self, inference: Option<FieldInferenceKind>, model: &FieldModelArgs, offline: bool) -> ApiResult<Option<Agent>> {
        match (inference, &self.evidence) {
            | (Some(kind), Some(path)) => {
                let read = EvidenceDocument::from_path(path);
                read.and_then(|document| {
                    let configured = model.adapter(kind, offline);
                    configured.map(|(adapter, parameters, limits)| Some((ProposalPass::new(adapter, parameters, limits), document)))
                })
            }
            | (Some(_), None) => Err(eyre!("--inference requires --evidence")),
            | (None, _) => Ok(None),
        }
    }
    /// Refuse a report that would replace the local database or that cannot be written, before any lookup starts. No file changes.
    pub(crate) fn check_target(&self, database: Option<&PathBuf>) -> ApiResult<()> {
        self.report.as_deref().map_or(Ok(()), |report| {
            let is_database = resolve_database_path(database).is_ok_and(|path| {
                let mut files = ["", "-wal", "-shm"].iter().map(|suffix| format!("{}{suffix}", path.display()));
                files.any(|file| report.same_as(Path::new(&file)))
            });
            let opened = OpenOptions::new().append(true).open(report).map(drop);
            let is_new = opened.as_ref().is_err_and(|why| why.kind() == ErrorKind::NotFound);
            let writable = match (is_new, report.is_symlink()) {
                | (true, false) => {
                    let created = OpenOptions::new().write(true).create_new(true).open(report);
                    created.map(drop).map(|()| {
                        let _ = remove_file(report);
                    })
                }
                // The file that a link names is created with the report.
                | (true, true) => Ok(()),
                | (false, _) => opened,
            };
            match is_database {
                | true => Err(eyre!("--report would replace the local database")),
                | false => writable.map_err(|why| eyre!("Cannot write the enrichment report {} — {why}", report.display())),
            }
        })
    }
    /// Leave the report of an earlier run out of the inputs. Refuse a report that would replace another input or the evidence.
    pub(crate) fn checked_inputs<T: AsRef<Path>>(&self, inputs: Vec<T>) -> ApiResult<Vec<T>> {
        let Self { evidence, report } = self;
        let is_report = |path: &Path| report.as_deref().is_some_and(|report| report.same_as(path));
        let (replaced, kept) = inputs.into_iter().partition::<Vec<_>, _>(|input| is_report(input.as_ref()));
        let is_evidence = evidence.as_deref().is_some_and(is_report);
        let is_input = !replaced.is_empty() && (kept.is_empty() || !self.is_repeated());
        match is_evidence || is_input {
            | true => Err(eyre!("--report would replace a file that this command reads")),
            | false => Ok(kept),
        }
    }
    /// Whether the report of an earlier run is where this one goes.
    fn is_repeated(&self) -> bool {
        let content = self.report.as_ref().and_then(|path| read_to_string(path).ok()).unwrap_or_default();
        let entries = serde_json::from_str::<Vec<serde_json::Value>>(&content);
        entries.is_ok_and(|entries| {
            entries
                .iter()
                .all(|entry| entry.get("assistance").is_some() && entry.get("report").is_some())
        })
    }
    pub(crate) fn write_report(&self, reviews: &[DocumentReview<'_>]) -> ApiResult<()> {
        self.report.as_ref().map_or(Ok(()), |path| {
            serde_json::to_string_pretty(reviews)
                .map_err(Report::from)
                .and_then(|content| write(path, content).map_err(|why| eyre!("Cannot write the enrichment report {} — {why}", path.display())))
        })
    }
}

#[cfg(test)]
pub(crate) mod tests;
