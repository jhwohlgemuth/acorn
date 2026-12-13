//! Validated source selection for database-backed artifacts
use super::backend::{self, BackendRow};
use super::schema::{ResearchActivityRevisionRow, ResearchActivityRow, Table};
use super::Database;
use crate::io::ApiResult;
use acorn_schema::standard::rads::ResearchActivity;
use acorn_schema::validation::is_identifier;
use color_eyre::eyre::eyre;
use jiff::Timestamp;
use serde::Serialize;
use std::path::{Path, PathBuf};

/// At most two revision rows for one identifier, so ambiguity is detectable.
const SELECT_REVISION: &str = include_str!("../../../assets/migrations/queries/select_research_activity_revision.sql");

/// Database identity and timestamp evidence for resolved artifact input.
#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
#[serde(tag = "kind", rename_all = "kebab-case")]
pub enum ArtifactProvenance {
    /// The mutable canonical activity state observed at its last update.
    CurrentActivity {
        /// Portable identifier of the canonical activity.
        activity_iid: String,
        /// Time when the canonical activity was first created.
        created_at: Timestamp,
        /// Time of the selected canonical activity state.
        updated_at: Timestamp,
    },
    /// One immutable historical activity revision.
    Revision {
        /// Portable identifier of the canonical activity.
        activity_iid: String,
        /// Time when the immutable revision was recorded.
        created_at: Timestamp,
        /// Operation that created the immutable revision.
        reason: String,
        /// Portable identifier of the immutable revision.
        revision_iid: String,
    },
}
#[derive(Clone, Debug, Eq, PartialEq)]
enum Source {
    CurrentActivity(String),
    File(PathBuf),
    Revision(String),
}
/// One file, current activity, or immutable revision selected for artifact generation.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ArtifactSource(Source);
/// Typed research activity and exact database source evidence for artifact generation.
#[derive(Clone, Debug, Serialize)]
pub struct ResolvedArtifact {
    /// Selected research activity data.
    pub activity: ResearchActivity,
    /// Exact current-state or immutable-revision identity.
    pub provenance: ArtifactProvenance,
}
impl ArtifactSource {
    /// Select a local file without opening it
    pub fn file(path: impl Into<PathBuf>) -> ApiResult<Self> {
        let path = path.into();
        (!path.as_os_str().is_empty())
            .then_some(Self(Source::File(path)))
            .ok_or_else(|| eyre!("Artifact file path cannot be empty"))
    }
    /// Select the current canonical activity by its portable database identifier
    pub fn current_activity(iid: impl Into<String>) -> ApiResult<Self> {
        let iid = iid.into();
        validate_iid(&iid).map(|()| Self(Source::CurrentActivity(iid)))
    }
    /// Select an immutable activity revision by its portable database identifier
    pub fn revision(iid: impl Into<String>) -> ApiResult<Self> {
        let iid = iid.into();
        validate_iid(&iid).map(|()| Self(Source::Revision(iid)))
    }
    /// Select exactly one of a file, current activity, or immutable revision
    pub fn from_inputs(file: Option<PathBuf>, activity_iid: Option<String>, revision_iid: Option<String>) -> ApiResult<Self> {
        match (file, activity_iid, revision_iid) {
            | (Some(path), None, None) => Self::file(path),
            | (None, Some(iid), None) => Self::current_activity(iid),
            | (None, None, Some(iid)) => Self::revision(iid),
            | (None, None, None) => Err(eyre!("Select one artifact source: file, activity, or revision")),
            | _ => Err(eyre!("Artifact source must be exactly one of file, activity, or revision")),
        }
    }
    /// Return the file path when this source selects a file
    pub fn as_file(&self) -> Option<&Path> {
        match &self.0 {
            | Source::File(path) => Some(path),
            | _ => None,
        }
    }
    /// Return the portable identifier when this source selects current activity data
    pub fn as_current_activity(&self) -> Option<&str> {
        match &self.0 {
            | Source::CurrentActivity(iid) => Some(iid),
            | _ => None,
        }
    }
    /// Return the portable identifier when this source selects an immutable revision
    pub fn as_revision(&self) -> Option<&str> {
        match &self.0 {
            | Source::Revision(iid) => Some(iid),
            | _ => None,
        }
    }
    /// Resolve a current activity or immutable revision from the configured database.
    pub fn resolve(&self, database: &Database<Table>) -> ApiResult<ResolvedArtifact> {
        match &self.0 {
            | Source::CurrentActivity(iid) => resolve_current(database, iid),
            | Source::File(_) => Err(eyre!("File artifact sources do not resolve through the database")),
            | Source::Revision(iid) => resolve_revision(database, iid),
        }
    }
}
fn activity(json: Option<&str>, source: &str) -> ApiResult<ResearchActivity> {
    json.ok_or_else(|| eyre!("Persisted artifact {source} is missing research activity JSON"))
        .and_then(|json| eserde::json::from_str(json).map_err(|why| eyre!("Failed to deserialize persisted artifact {source} — {why}")))
}
fn resolve_current(database: &Database<Table>, iid: &str) -> ApiResult<ResolvedArtifact> {
    database.research_activity_by_iid(iid).and_then(|row| match row {
        | Some(row) => resolved_current_row(&row, iid),
        | None => Err(eyre!("Artifact activity {iid} was not found")),
    })
}
fn resolve_revision(database: &Database<Table>, iid: &str) -> ApiResult<ResolvedArtifact> {
    revision_row(database, iid).and_then(|row| match row {
        | Some(row) => resolved_revision_row(&row, iid),
        | None => Err(eyre!("Artifact revision {iid} was not found")),
    })
}
fn resolved_current_row(row: &ResearchActivityRow, requested_iid: &str) -> ApiResult<ResolvedArtifact> {
    let source = format!("activity {requested_iid}");
    let activity_iid = row
        .iid
        .as_ref()
        .filter(|iid| iid.as_str() == requested_iid)
        .cloned()
        .ok_or_else(|| eyre!("Persisted artifact {source} has a mismatched identifier"));
    let created_at = row
        .created_at
        .ok_or_else(|| eyre!("Persisted artifact {source} is missing its creation time"));
    let updated_at = row
        .updated_at
        .ok_or_else(|| eyre!("Persisted artifact {source} is missing its update time"));
    activity(row.rad_json.as_deref(), &source).and_then(|activity| {
        activity_iid.and_then(|activity_iid| {
            created_at.and_then(|created_at| {
                updated_at.map(|updated_at| ResolvedArtifact {
                    activity,
                    provenance: ArtifactProvenance::CurrentActivity {
                        activity_iid,
                        created_at,
                        updated_at,
                    },
                })
            })
        })
    })
}
fn resolved_revision_row(row: &ResearchActivityRevisionRow, requested_iid: &str) -> ApiResult<ResolvedArtifact> {
    let source = format!("revision {requested_iid}");
    let revision_iid = row
        .iid
        .as_ref()
        .filter(|iid| iid.as_str() == requested_iid)
        .cloned()
        .ok_or_else(|| eyre!("Persisted artifact {source} has a mismatched identifier"));
    let activity_iid = row
        .research_activity_iid
        .as_deref()
        .ok_or_else(|| eyre!("Persisted artifact {source} is missing its activity identifier"))
        .and_then(|iid| validate_iid(iid).map(|()| iid.to_string()));
    let created_at = row
        .created_at
        .ok_or_else(|| eyre!("Persisted artifact {source} is missing its creation time"));
    let reason = row
        .reason
        .clone()
        .ok_or_else(|| eyre!("Persisted artifact {source} is missing its reason"));
    activity(row.rad_json.as_deref(), &source).and_then(|activity| {
        activity_iid.and_then(|activity_iid| {
            created_at.and_then(|created_at| {
                reason.and_then(|reason| {
                    revision_iid.map(|revision_iid| ResolvedArtifact {
                        activity,
                        provenance: ArtifactProvenance::Revision {
                            activity_iid,
                            created_at,
                            reason,
                            revision_iid,
                        },
                    })
                })
            })
        })
    })
}
fn revision_row(database: &Database<Table>, iid: &str) -> ApiResult<Option<ResearchActivityRevisionRow>> {
    database.migrate_table(Table::ResearchActivityRevisions).and_then(|()| {
        database.with_connection(|connection| {
            connection
                .prepare(SELECT_REVISION)
                .map_err(|why| eyre!("Failed to prepare artifact revision lookup — {why}"))
                .and_then(|mut statement| {
                    statement
                        .query_map(backend::params![iid], |row: &BackendRow<'_>| Ok(ResearchActivityRevisionRow::from(row)))
                        .map_err(|why| eyre!("Failed to query artifact revision {iid} — {why}"))
                        .and_then(|rows| {
                            rows.collect::<core::result::Result<Vec<_>, _>>()
                                .map_err(|why| eyre!("Failed to read artifact revision {iid} — {why}"))
                        })
                        .and_then(|mut rows| match rows.len() {
                            | 0 | 1 => Ok(rows.pop()),
                            | _ => Err(eyre!("Artifact revision {iid} is ambiguous")),
                        })
                })
        })
    })
}
// Database keys use NanoID; UUID/digest rules would reject existing rows.
fn validate_iid(iid: &str) -> ApiResult<()> {
    (is_identifier(iid) && iid.len() <= 128 && !iid.contains('.'))
        .then_some(())
        .ok_or_else(|| eyre!("Artifact database identifier must contain 1-128 ASCII letters, digits, '_' or '-'"))
}

#[cfg(test)]
mod tests;
