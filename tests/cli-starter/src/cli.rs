//! Command-line arguments.
use acorn_sdk::args::{styles, Completions, Format, Verbosity};
use clap::{Args, Parser, Subcommand, ValueHint};
use color_eyre::eyre;
use std::path::PathBuf;

const PRIMARY_COLOR: u8 = 135;
/// Return type of every command.
pub type Void = eyre::Result<()>;
/// Subcommands.
#[derive(Debug, Subcommand)]
pub enum Commands {
    /// Check that a note is complete
    ///
    ///     $> sprout check note.json
    ///
    ///     Emit JSON for other programs
    ///     $> sprout check note.json --format json
    ///
    #[clap(verbatim_doc_comment)]
    Check(Check),
}
/// Top-level arguments.
#[derive(Debug, Parser)]
#[command(version, about, styles = styles(PRIMARY_COLOR), arg_required_else_help = true)]
pub struct Arguments {
    /// Shell completions.
    #[command(flatten)]
    pub completions: Completions,
    /// Log verbosity.
    #[command(flatten)]
    pub verbose: Verbosity,
    /// Command to run.
    #[command(subcommand)]
    pub command: Option<Commands>,
}
/// Arguments of `check`.
#[derive(Args, Debug)]
pub struct Check {
    /// JSON file to check
    #[arg(value_name = "PATH", value_hint = ValueHint::FilePath, help_heading = "ARGS")]
    pub path: PathBuf,
    /// Result format.
    #[command(flatten)]
    pub format: Format,
}
