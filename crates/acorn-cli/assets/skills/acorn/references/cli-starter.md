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
acorn-sdk = { version = "0.9.0", features = ["args", "logging", "terminal"] }
clap = { version = "4.4.2", features = ["derive", "env"] }
color-eyre = "0.6.5"
eserde = { version = "0.1", features = ["derive", "json"] }
serde = { version = "1", features = ["derive"] }
serde_json = "1"
tracing = "0.1.40"

[dev-dependencies]
assert_cmd = "2.0.16"
exitcode = "1.1.2"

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
use acorn_sdk::{logging, terminal::write_stdout};
use clap::Parser;
use std::process::ExitCode;

mod cli;
mod commands;
use cli::Arguments;

fn main() -> ExitCode {
    let args = Arguments::parse();
    let level = args.verbose.tracing_level_filter();
    logging::run("SPROUT_LOG_LEVEL", level, || match args.completions.script::<Arguments>() {
        | Some(script) => {
            write_stdout(script);
            Ok(())
        }
        | None => commands::run(&args),
    })
}
```

## `src/cli.rs`

```rust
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
use crate::cli::{Check, Void};
use acorn_sdk::{
    args::OutputFormat,
    terminal::{write_stdout, Label},
};
use color_eyre::eyre::{eyre, Result, WrapErr};
use serde::Serialize;
use std::fs;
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
        .and_then(|findings| findings.render(options.format.format).map(|output| (findings, output)))
        .map(|(findings, output)| {
            write_stdout(format!("{output}\n"));
            findings
        })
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
#[test]
fn test_completions_need_no_command() {
    let output = Command::cargo_bin("sprout")
        .unwrap()
        .args(["--show-completions", "bash"])
        .assert()
        .success();
    assert!(String::from_utf8_lossy(&output.get_output().stdout).contains("sprout"));
}
```
