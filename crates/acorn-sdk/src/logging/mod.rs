//! Logging to standard error, and named exit codes.
//!
//! [`run`] keeps results and status apart: the program writes its result to standard output, and everything logged with
//! [`tracing`] goes to standard error, so `app --format json | jq` works at any log level.
use crate::terminal::{escape_controls, Label};
use color_eyre::eyre::{eyre, Report, Result};
use std::{env, io::Write, process::ExitCode};
use tracing::error;
pub use tracing::level_filters::LevelFilter;
use tracing_subscriber::EnvFilter;

/// Runs a program and returns its exit code: `exitcode::OK`, or `exitcode::SOFTWARE` after it logs why the program failed.
///
/// The log shows `level` and above, unless the environment variable named by `variable` holds other
/// [directives](tracing_subscriber::EnvFilter). Colors show only in a terminal, and never when `NO_COLOR` is set.
/// Messages are written as they are so that a [`Label`] keeps its color; pass text from other sources through
/// [`escape_controls`] before you log it.
///
/// # Examples
/// ```rust
/// use acorn_sdk::logging::{self, LevelFilter};
/// use std::process::ExitCode;
///
/// fn main() -> ExitCode {
///     logging::run("SPROUT_LOG_LEVEL", LevelFilter::ERROR, || Ok(()))
/// }
/// ```
pub fn run(variable: &str, level: LevelFilter, program: impl FnOnce() -> Result<()>) -> ExitCode {
    let started = color_eyre::install().and_then(|()| start(variable, level));
    let code = match started {
        | Ok(()) => match program() {
            | Ok(()) => exitcode::OK,
            | Err(report) => {
                error!("{}", failure(&report));
                exitcode::SOFTWARE
            }
        },
        | Err(report) => {
            // There is no log to write to yet.
            let _ = writeln!(anstream::stderr(), "{}", failure(&report));
            exitcode::SOFTWARE
        }
    };
    u8::try_from(code).map_or(ExitCode::FAILURE, ExitCode::from)
}
fn failure(report: &Report) -> String {
    format!("=> {} {}", Label::fail(), escape_controls(&format!("{report:#}")))
}
fn filter(variable: &str, level: LevelFilter) -> Result<EnvFilter> {
    let value = env::var(variable)
        .ok()
        .filter(|value| !value.is_empty())
        .unwrap_or_else(|| level.to_string());
    EnvFilter::try_new(value).map_err(|why| eyre!("Read {variable} — {why}"))
}
fn start(variable: &str, level: LevelFilter) -> Result<()> {
    filter(variable, level).and_then(|filter| {
        tracing_subscriber::fmt()
            .with_env_filter(filter)
            .with_ansi(true)
            .with_ansi_sanitization(false)
            .with_target(false)
            .without_time()
            .compact()
            .with_writer(anstream::stderr)
            .try_init()
            .map_err(|why| eyre!("Start logging — {why}"))
    })
}

#[cfg(test)]
mod tests;
