//! Explicit, reviewed immutable-file download commands.
use clap::Subcommand;
use std::path::PathBuf;

/// Opt-in metadata planning and exact-review application.
#[derive(Clone, Debug, Subcommand)]
pub enum Reviewed {
    /// Download an exact review into a new directory; emit verified file receipts
    Apply {
        /// JSON plan returned by `download reviewed plan`
        #[arg(long)]
        plan: PathBuf,
        /// Exact SHA-256 shown in the reviewed plan
        #[arg(long)]
        review: String,
        /// New destination directory; its parent must already exist
        #[arg(long)]
        destination: PathBuf,
        /// Confirm the complete file list, destination and license evidence
        #[arg(long)]
        consent: bool,
    },
    /// Read immutable file metadata and emit a review; no payload files are downloaded
    Plan {
        /// Source JSON containing provider, origin, repository, revision and relative files
        #[arg(long)]
        source: PathBuf,
    },
}
