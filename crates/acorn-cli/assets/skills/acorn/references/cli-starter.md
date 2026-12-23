# CLI starter

A small complete app, `sprout`, that follows the decisions in [New CLI apps](./new-cli.md). It builds as written, and its lints and tests pass. Copy each file to the path in its heading, rename `sprout` and `SPROUT_`, and replace the `check` command.

## `Cargo.toml`

```toml
[package]
name = "sprout"
version = "0.1.0"
edition = "2021"
rust-version = "1.98.0"
description = "Example CLI built to ACORN conventions"
license = "MIT"

[dependencies]
acorn-host = { version = "0.9.0", features = ["terminal"] }
clap = { version = "4.4.2", features = ["derive", "env", "unstable-doc"] }
clap-verbosity-flag = "3.0.2"
clap_complete = "4.6"
color-eyre = "0.6.5"
eserde = { version = "0.1", features = ["derive", "json"] }
exitcode = "1.1.2"
serde = { version = "1", features = ["derive"] }
serde_json = "1"
tracing = "0.1.40"
tracing-log = "0.2.0"
tracing-subscriber = { version = "0.3.23", features = ["ansi", "env-filter", "fmt"] }

[dev-dependencies]
assert_cmd = "2.0.16"

[lints.clippy]
arithmetic_side_effects = "warn"
expect_used = "warn"
indexing_slicing = "warn"
panic = "warn"
std_instead_of_core = "warn"
unwrap_used = "warn"
wildcard_enum_match_arm = "warn"
wildcard_imports = "warn"

[lints.rust]
missing_docs = "deny"
rust_2018_idioms = { level = "warn", priority = -1 }
unsafe_code = "forbid"

[lints.rustdoc]
broken_intra_doc_links = "forbid"
```

## `clippy.toml`

```toml
allow-expect-in-tests = true
allow-unwrap-in-tests = true
```

## `rustfmt.toml`

```toml
match_arm_leading_pipes = "Always"
max_width = 150
```

## `src/main.rs`

```rust
//! Example CLI built to ACORN conventions.
use acorn_host::terminal::Label;
use clap::{CommandFactory, Parser};
use std::{env, io, process::exit};
use tracing::error;
use tracing_log::AsTrace;
use tracing_subscriber::EnvFilter;

mod cli;
mod commands;
use cli::{Arguments, Void};

const LOG_LEVEL: &str = "SPROUT_LOG_LEVEL";
fn init_tracing(args: &Arguments) {
    let default_level = args.verbose.log_level_filter().as_trace().to_string();
    let level = env::var(LOG_LEVEL).ok().filter(|value| !value.is_empty()).unwrap_or(default_level);
    tracing_subscriber::fmt()
        .with_env_filter(EnvFilter::new(level))
        .with_target(false)
        .without_time()
        .compact()
        .with_writer(io::stderr)
        .init();
}
fn main() -> Void {
    color_eyre::install().map(|()| {
        let args = Arguments::parse();
        init_tracing(&args);
        let result = match args.show_completions {
            | Some(shell) => {
                clap_complete::generate(shell, &mut Arguments::command(), "sprout", &mut io::stdout().lock());
                Ok(())
            }
            | None => commands::run(&args),
        };
        match result {
            | Ok(()) => exit(exitcode::OK),
            | Err(report) => {
                error!("=> {} {report:#}", Label::fail());
                exit(exitcode::SOFTWARE)
            }
        }
    })
}
```

## `src/cli.rs`

```rust
//! Command-line arguments.
use clap::builder::styling::{Ansi256Color, AnsiColor, Styles};
use clap::{Args, Parser, Subcommand, ValueEnum, ValueHint};
use clap_verbosity_flag::Verbosity;
use color_eyre::eyre;
use std::path::PathBuf;

const PRIMARY_COLOR: u8 = 135;
const STYLES: Styles = Styles::styled()
    .header(Ansi256Color(PRIMARY_COLOR).on_default().bold())
    .usage(Ansi256Color(PRIMARY_COLOR).on_default().bold())
    .literal(AnsiColor::White.on_default())
    .placeholder(Ansi256Color(183).on_default());
/// Return type of the entry point and every command.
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
/// Result formats.
#[derive(Clone, Copy, Debug, Default, ValueEnum)]
pub enum OutputFormat {
    /// Machine-readable JSON.
    Json,
    /// Human-readable text.
    #[default]
    Text,
}
/// Top-level arguments.
#[derive(Debug, Parser)]
#[command(version, about, styles = STYLES, arg_required_else_help = true)]
pub struct Arguments {
    /// Write a shell completion script to standard output
    #[arg(long, value_enum, value_name = "SHELL", help_heading = "OPTIONS")]
    pub show_completions: Option<clap_complete::Shell>,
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
    /// Result format
    #[arg(short, long, value_enum, default_value_t, value_name = "FORMAT", help_heading = "OPTIONS")]
    pub format: OutputFormat,
}
```

## `src/commands/mod.rs`

```rust
//! Command dispatch.
use crate::cli::{Arguments, Commands, Void};
use color_eyre::eyre::eyre;

pub mod check;
/// Runs the selected command.
pub fn run(args: &Arguments) -> Void {
    match &args.command {
        | Some(Commands::Check(options)) => check::run(options),
        | None => Err(eyre!("No command given; see --help")),
    }
}
```

## `src/commands/check/mod.rs`

```rust
//! Check that a note is complete.
use crate::cli::{Check, OutputFormat, Void};
use acorn_host::terminal::Label;
use color_eyre::eyre::{eyre, Report, Result, WrapErr};
use serde::Serialize;
use std::{
    fs,
    io::{self, Write},
};
use tracing::info;

/// Findings for one note.
#[derive(Debug, PartialEq, Eq, Serialize)]
pub struct Findings {
    /// What needs attention; empty when the note is complete.
    pub problems: Vec<String>,
}
/// User-authored input.
#[derive(Debug, eserde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Note {
    /// Short heading.
    pub title: String,
    /// Body text.
    pub body: String,
}
impl Findings {
    /// Renders the findings as the command's result.
    pub fn render(&self, format: OutputFormat) -> Result<String> {
        match format {
            | OutputFormat::Json => serde_json::to_string_pretty(self).map_err(|why| eyre!("Serialize findings — {why}")),
            | OutputFormat::Text if self.problems.is_empty() => Ok("complete".to_string()),
            | OutputFormat::Text => Ok(self.problems.join("\n")),
        }
    }
}
impl Note {
    /// Parses a note, reporting every error at once.
    pub fn parse(content: &str) -> Result<Self> {
        eserde::json::from_str::<Self>(content).map_err(|errors| {
            let details = errors.iter().map(|error| error.message().to_string()).collect::<Vec<_>>();
            eyre!("Invalid note — {}", details.join("; "))
        })
    }
    /// Lists missing content.
    pub fn check(&self) -> Findings {
        let problems = [("title", &self.title), ("body", &self.body)]
            .into_iter()
            .filter(|(_, value)| value.trim().is_empty())
            .map(|(name, _)| format!("{name} is empty"))
            .collect();
        Findings { problems }
    }
}
/// Checks one file: the result goes to standard output, status goes to the log.
pub fn run(options: &Check) -> Void {
    let path = options.path.display();
    fs::read_to_string(&options.path)
        .wrap_err_with(|| format!("Read {path}"))
        .and_then(|content| Note::parse(&content))
        .map(|note| note.check())
        .and_then(|findings| findings.render(options.format).map(|output| (findings, output)))
        .and_then(|(findings, output)| writeln!(io::stdout().lock(), "{output}").map(|()| findings).map_err(Report::from))
        .and_then(|findings| {
            if findings.problems.is_empty() {
                info!("=> {} {path}", Label::pass());
                Ok(())
            } else {
                Err(eyre!("{path} has {} problem(s)", findings.problems.len()))
            }
        })
}

#[cfg(test)]
mod tests;
```

## `src/commands/check/tests.rs`

```rust
use super::*;

#[test]
fn test_check_lists_empty_fields() {
    let findings = Note::parse(r#"{"title": " ", "body": "text"}"#).unwrap().check();
    assert_eq!(findings.problems, ["title is empty"]);
}
#[test]
fn test_parse_reports_every_error() {
    let message = Note::parse(r#"{"title": 1, "body": 2}"#).unwrap_err().to_string();
    assert_eq!(message.matches("invalid type").count(), 2, "{message}");
}
#[test]
fn test_parse_rejects_unknown_fields() {
    assert!(Note::parse(r#"{"title": "a", "body": "b", "extra": 1}"#).is_err());
}
```

## `tests/check.rs`

```rust
#![allow(clippy::unwrap_used)]
//! Runs the built binary.
use assert_cmd::Command;
use std::{env, fs, process};

fn check(name: &str, content: &str) -> assert_cmd::assert::Assert {
    let path = env::temp_dir().join(format!("sprout-{}-{name}.json", process::id()));
    fs::write(&path, content).unwrap();
    let assert = Command::cargo_bin("sprout")
        .unwrap()
        .args(["-vv", "check", "--format", "json"])
        .arg(&path)
        .assert();
    fs::remove_file(&path).unwrap();
    assert
}

#[test]
fn test_check_keeps_stdout_parseable() {
    let output = check("complete", r#"{"title": "a", "body": "b"}"#).success().get_output().clone();
    assert!(serde_json::from_slice::<serde_json::Value>(&output.stdout).is_ok());
    assert!(!output.stderr.is_empty());
}
#[test]
fn test_check_fails_on_findings() {
    check("empty", r#"{"title": "", "body": "b"}"#).failure().code(exitcode::SOFTWARE);
}
```
