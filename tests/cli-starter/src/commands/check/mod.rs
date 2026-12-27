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
