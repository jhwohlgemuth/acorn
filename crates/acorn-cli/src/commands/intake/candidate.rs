//! Explicit discovery candidate review and exact transactional admission.
use crate::io::write_stdout;
use acorn::io::database::{reviewed, ResearchActivityCandidate};
use acorn_host::fs::read_text_bounded;
use color_eyre::eyre::{eyre, Result};
use serde_json::Value;
use std::{fs, path::Path};

#[derive(eserde::Deserialize)]
#[serde(deny_unknown_fields)]
struct Draft {
    data: Value,
    identities: Vec<String>,
    provenance: Vec<Value>,
}
/// Preview without writes, or admit only an explicitly confirmed current review.
pub fn run(database: &Path, draft: &Path, expected: Option<&Path>, yes: bool) -> Result<()> {
    if yes != expected.is_some() {
        Err(eyre!("Admission requires --yes and the exact --expected review"))
    } else {
        fs::symlink_metadata(database)
            .map_err(Into::into)
            .and_then(|metadata| {
                if metadata.file_type().is_file() {
                    Ok(())
                } else {
                    Err(eyre!("Select an existing regular SQLite database"))
                }
            })
            .and_then(|()| read_text_bounded(draft, 2 * 1024 * 1024).map_err(Into::into))
            .and_then(|text| eserde::json::from_str::<Draft>(&text).map_err(Into::into))
            .and_then(|draft| {
                expected
                    .map(|path| {
                        read_text_bounded(path, 2 * 1024 * 1024)
                            .map_err(color_eyre::Report::from)
                            .and_then(|text| eserde::json::from_str::<Value>(&text).map_err(Into::into))
                    })
                    .transpose()
                    .and_then(|expected| {
                        reviewed::execute(
                            database,
                            ResearchActivityCandidate::new(draft.data, draft.identities, draft.provenance),
                            expected.as_ref(),
                        )
                    })
            })
            .and_then(|value| serde_json::to_string_pretty(&value).map_err(Into::into))
            .map(write_stdout)
    }
}
