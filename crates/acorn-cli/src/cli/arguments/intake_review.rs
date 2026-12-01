//! Opt-in remote intake capture and selected admission.
use clap::{Args, Subcommand};
use std::path::PathBuf;

/// Separate read-only capture from exact local queue admission.
#[derive(Clone, Debug, Subcommand)]
pub enum Review {
    /// Review or admit one discovery draft to an explicitly selected local SQLite database
    Candidate {
        /// Existing local candidate database; preview does not migrate it
        #[arg(long)]
        database: PathBuf,
        /// Discovery draft JSON containing data, identities and provenance
        #[arg(long)]
        draft: PathBuf,
        /// Exact previously returned review JSON; required for admission
        #[arg(long, requires = "yes")]
        expected: Option<PathBuf>,
        /// Confirm this reviewed database write
        #[arg(long, requires = "expected")]
        yes: bool,
    },
    /// Admit retained selected items without running workers or callbacks
    Admit {
        /// Original ACRE configuration
        #[arg(long)]
        config: PathBuf,
        /// Private capture file
        #[arg(long)]
        review: PathBuf,
        /// Exact captured SHA-256
        #[arg(long)]
        sha256: String,
        /// Exact captured item identity; repeat for each selected item
        #[arg(long = "item-id", required = true)]
        ids: Vec<String>,
        /// New private file for durable per-item receipts
        #[arg(long)]
        receipts: PathBuf,
        /// Confirm this exact selection and local queue write
        #[arg(long)]
        yes: bool,
    },
    /// Fetch one bounded source without opening or modifying the operation queue
    Capture {
        #[command(flatten)]
        source: Source,
        /// Source binding returned by sources
        #[arg(long)]
        binding: String,
        /// New private capture file (contains original submissions)
        #[arg(long)]
        output: PathBuf,
        /// Confirm read-only network access to the displayed source
        #[arg(long)]
        yes: bool,
    },
    /// Inspect source and existing database identity offline before capture
    Sources {
        #[command(flatten)]
        source: Source,
    },
}
/// Explicit source identity for one bounded capture.
#[derive(Clone, Debug, Args)]
pub struct Source {
    /// ACRE configuration used to authorize the source
    #[arg(long)]
    pub config: PathBuf,
    /// Exact HTTPS GitLab origin bound to the credential
    #[arg(long)]
    pub origin: String,
    /// Capture the configured JSONL inbox or merge-request notes
    #[arg(long, value_parser=["jsonl","notes"])]
    pub kind: String,
    /// GitLab after date for notes (YYYY-MM-DD)
    #[arg(long, default_value = "")]
    pub after: String,
    /// GitLab before date for notes, at most 31 days after start
    #[arg(long, default_value = "")]
    pub before: String,
}
