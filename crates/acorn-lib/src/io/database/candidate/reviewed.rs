//! An explicit review does not create or migrate the selected database.
use super::ResearchActivityCandidate;
use crate::io::ApiResult;
use color_eyre::eyre::eyre;
use serde_json::Value;
use std::path::Path;

/// Review one candidate, or admit it only if the complete reviewed proposal still matches.
///
/// The selected database must already exist. Preview opens SQLite read-only; apply uses a
/// transaction and refuses stale or ambiguous matches before any schema or candidate write.
/// DuckDB admission is unavailable until its read-only review contract is implemented.
pub fn execute(path: &Path, candidate: ResearchActivityCandidate, expected: Option<&Value>) -> ApiResult<Value> {
    #[cfg(feature = "duckdb")]
    {
        let _ = (path, candidate, expected);
        Err(eyre!("Reviewed candidate admission requires a SQLite build"))
    }
    #[cfg(not(feature = "duckdb"))]
    {
        sqlite::execute(path, candidate, expected)
    }
}
#[cfg(not(feature = "duckdb"))]
mod sqlite {
    use super::super::{matching_rows, merge_candidate, CandidateAction, CandidatePersistence, ConnectionExt};
    use super::{eyre, ApiResult, Path, ResearchActivityCandidate, Value};
    use crate::io::database::{backend::Connection, schema::Table, transaction, TableSchemaProvider};
    use rusqlite::OpenFlags;
    use serde_json::json;

    pub(super) fn execute(path: &Path, candidate: ResearchActivityCandidate, expected: Option<&Value>) -> ApiResult<Value> {
        let candidate = ResearchActivityCandidate::new(candidate.rad_json, candidate.identity_keys, candidate.provenance);
        if !candidate.rad_json.is_object() || candidate.identity_keys.is_empty() || candidate.identity_keys.len() > 100 {
            Err(eyre!("Review an object draft with 1-100 project identities"))
        } else {
            let flags = if expected.is_some() {
                OpenFlags::SQLITE_OPEN_READ_WRITE
            } else {
                OpenFlags::SQLITE_OPEN_READ_ONLY
            };
            Connection::open_with_flags(path, flags).map_err(Into::into).and_then(|connection| {
                transaction(&connection, |connection| {
                    proposal(connection, &candidate).and_then(|current| match expected {
                        | None => Ok(current),
                        | Some(expected) if expected != &current => Err(eyre!("Candidate or database state changed; review again before admission")),
                        | Some(_) if current.get("action").and_then(Value::as_str) == Some("ambiguous") => {
                            Err(eyre!("Several database rows match; resolve identities before admission"))
                        }
                        | Some(_) => connection
                            .execute_batch(&Table::ResearchActivities.create_statement())
                            .map_err(Into::into)
                            .and_then(|()| connection.persist_candidate(candidate))
                            .and_then(|receipt: CandidatePersistence| serde_json::to_value(receipt).map_err(Into::into)),
                    })
                })
            })
        }
    }
    fn proposal(connection: &Connection, candidate: &ResearchActivityCandidate) -> ApiResult<Value> {
        connection.query_row("SELECT COUNT(*) FROM sqlite_master WHERE type = 'trigger' AND tbl_name = 'research_activities'", [], |row| row.get::<_, i64>(0))
            .map_err(Into::into).and_then(|triggers|if triggers==0 {Ok(())}else{Err(eyre!("Candidate admission refuses database triggers; use a standard ACORN candidate table"))})
            .and_then(|()|connection.query_row("SELECT COUNT(*) FROM sqlite_master WHERE type = 'table' AND name = 'research_activities'", [], |row| row.get::<_, i64>(0)).map_err(color_eyre::Report::from))
            .and_then(|tables| {
                let rows = if tables == 0 { Ok(Vec::new()) } else {
                    connection.query_row("SELECT COUNT(*), COALESCE(SUM(length(rad_json) + length(identity_keys_json) + length(provenance_json)), 0) FROM research_activities", [], |row| row.get::<_, i64>(0).and_then(|count| row.get::<_, i64>(1).map(|bytes| (count,bytes))))
                        .map_err(Into::into).and_then(|(count,bytes)| {
                            if count > 10000 || bytes > 32 * 1024 * 1024 {Err(eyre!("Candidate review exceeds 10,000 rows or 32 MiB"))}
                            else {connection.research_activities()}
                        })
                };
                rows.and_then(|rows| matching_rows(rows, &candidate.identity_keys)).and_then(|mut matches| {
                    matches.sort_by(|left,right| left.iid.cmp(&right.iid));
                    match matches.as_slice() {
                        | [] => Ok(json!({"action":"created","candidate":candidate,"current":[],"proposed":candidate,"conflicts":[],"table_exists":tables!=0})),
                        | [row] => merge_candidate(row,candidate.clone()).map(|merged| {
                            let action=if !merged.conflicts.is_empty(){CandidateAction::Conflict}else if merged.changed {CandidateAction::Enriched}else {CandidateAction::Unchanged};
                            json!({"action":action,"candidate":candidate,"current":matches,"proposed":{"rad_json":merged.rad_json,"identity_keys":merged.identity_keys,"provenance":merged.provenance},"conflicts":merged.conflicts,"table_exists":true})
                        }),
                        | _ => Ok(json!({"action":"ambiguous","candidate":candidate,"current":matches,"proposed":null,"conflicts":[],"table_exists":true})),
                    }
                })
            })
    }
}

#[cfg(all(test, not(feature = "duckdb")))]
mod tests;
