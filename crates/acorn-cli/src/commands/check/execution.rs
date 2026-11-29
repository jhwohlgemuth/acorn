//! Versioned execution metadata for the opt-in JSON report.
use acorn::analyzer::host::service::{AnalysisReport, ExecutionStatus};
use acorn_analysis::{CheckCategory, StandardCheckCapabilities};
use acorn_schema::standard::Standard;
use serde::Serialize;

#[derive(Serialize)]
#[serde(tag = "state", rename_all = "lowercase")]
enum State {
    Executed,
    Skipped { reason: String },
    Unsupported { reason: String },
}
#[derive(Serialize)]
struct Category {
    category: CheckCategory,
    standard: Standard,
    #[serde(flatten)]
    state: State,
}
/// Category execution metadata; findings remain in the existing checks array.
#[derive(Serialize)]
pub(super) struct Report {
    version: u8,
    categories: Vec<Category>,
}
impl From<&AnalysisReport> for Report {
    fn from(report: &AnalysisReport) -> Self {
        let categories = report
            .batches
            .iter()
            .flat_map(|batch| {
                let observed = batch.categories.iter().map(|category| Category {
                    category: category.category.clone(),
                    standard: batch.standard,
                    state: State::from(&category.status),
                });
                let omitted = report
                    .skipped_categories
                    .iter()
                    .filter(|category| !batch.categories.iter().any(|observed| &observed.category == *category))
                    .map(|category| Category {
                        category: category.clone(),
                        standard: batch.standard,
                        state: if batch.standard.supports_check(category) {
                            State::Skipped {
                                reason: "disabled by --skip".into(),
                            }
                        } else {
                            State::Unsupported {
                                reason: format!("{} does not support {category} checks", batch.standard),
                            }
                        },
                    });
                observed.chain(omitted)
            })
            .collect();
        Self { version: 1, categories }
    }
}
impl From<&ExecutionStatus> for State {
    fn from(status: &ExecutionStatus) -> Self {
        match status {
            | ExecutionStatus::Executed => Self::Executed,
            | ExecutionStatus::Skipped { reason } => Self::Skipped { reason: reason.clone() },
            | ExecutionStatus::Unsupported { reason } => Self::Unsupported { reason: reason.clone() },
        }
    }
}
