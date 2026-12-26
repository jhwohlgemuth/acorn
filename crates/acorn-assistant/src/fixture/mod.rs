//! Deterministic fixture provider, chosen by the message prefix.
//!
//! Waiting is returned as data, so this module stays free of clocks and I/O. The service does the waiting.
use crate::contract::{is_text, Answer, Card, ChatRequest, Edit, Grounding, Proposal, Reference};
use alloc::{format, string::ToString, vec};
use core::time::Duration;

/// Exact text the contract's proposal example replaces.
const EXAMPLE: &str = "\"title\": 1";
/// Longest title the fixture revises, in characters.
const MAX_TITLE: usize = 200;
/// Wait before the `fixture:slow` reply, so a test can cancel it.
const SLOW: Duration = Duration::from_secs(5);
/// Key of a title the fixture can revise.
const TITLE_KEY: &str = "\"title\":";
/// What the service should do with a fixture request.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum Outcome {
    /// Reply with the answer after waiting.
    Answer {
        /// The answer.
        answer: Answer,
        /// Time to wait first.
        delay: Duration,
    },
    /// Report a provider failure.
    Fail,
    /// Never reply, so the deadline passes.
    Hang,
}
impl Answer {
    fn fixture_finding(request: &ChatRequest) -> Self {
        if request.diagnostics().is_empty() {
            Self::fixture_unsupported()
        } else {
            let reference = Reference { diagnostic: 0 };
            Self {
                cards: vec![Card::Finding(reference)],
                grounding: Grounding::Diagnostic,
                references: vec![reference],
                text: "Fixture finding reply about diagnostic 0.".to_string(),
            }
        }
    }
    fn fixture_general() -> Self {
        Self {
            text: "Fixture general reply.".to_string(),
            ..Self::default()
        }
    }
    fn fixture_proposal(request: &ChatRequest) -> Self {
        let grounded = (!request.diagnostics().is_empty()).then_some(Reference { diagnostic: 0 });
        request
            .source
            .as_ref()
            .and_then(|source| Edit::fixture(&source.content).map(|edit| (source, edit)))
            .map_or_else(Self::fixture_unsupported, |(source, edit)| Self {
                cards: vec![Card::Proposal(Proposal {
                    diagnostic: grounded.map(|reference| reference.diagnostic),
                    edits: vec![edit],
                    fingerprint: source.fingerprint.clone(),
                    id: "fixture-title-string".to_string(),
                    summary: "Make the title a string.".to_string(),
                })],
                grounding: grounded.map_or(Grounding::General, |_| Grounding::Diagnostic),
                references: grounded.into_iter().collect(),
                text: "Fixture proposal reply.".to_string(),
            })
    }
    fn fixture_unsupported() -> Self {
        Self {
            grounding: Grounding::Unsupported,
            text: "Fixture cannot answer this request.".to_string(),
            ..Self::default()
        }
    }
}
impl Edit {
    /// The contract example edit, or a deterministic title revision that ACORN can validate again.
    fn fixture(content: &str) -> Option<Self> {
        if content.contains(EXAMPLE) {
            Some(Self {
                expected: EXAMPLE.to_string(),
                replacement: "\"title\": \"1\"".to_string(),
            })
        } else {
            content
                .match_indices(TITLE_KEY)
                .filter_map(|(start, key)| content.get(start.saturating_add(key.len())..))
                .find_map(Self::fixture_title)
        }
    }
    /// Revise the title whose value starts `rest`, when it is a plain one-line string.
    fn fixture_title(rest: &str) -> Option<Self> {
        let value = rest.trim_start();
        let space = rest.strip_suffix(value).unwrap_or_default();
        value
            .strip_prefix('"')
            .and_then(|text| text.split(['\\', '\n']).next())
            .and_then(|line| line.split_once('"'))
            .map(|(title, _)| title)
            .filter(|title| is_text(title, 1, MAX_TITLE))
            .map(|title| Self {
                expected: format!("{TITLE_KEY}{space}\"{title}\""),
                replacement: format!("{TITLE_KEY} \"{title} (reviewed)\""),
            })
    }
}
impl From<&ChatRequest> for Outcome {
    fn from(request: &ChatRequest) -> Self {
        let command = request.message.trim_start().strip_prefix("fixture:").unwrap_or_default();
        let after = |delay: Duration, answer: Answer| Self::Answer { answer, delay };
        let reply = |answer: Answer| after(Duration::ZERO, answer);
        match command {
            | _ if command.starts_with("provider-error") => Self::Fail,
            | _ if command.starts_with("timeout") => Self::Hang,
            | _ if command.starts_with("slow") => after(SLOW, Answer::fixture_general()),
            | _ if command.starts_with("general") => reply(Answer::fixture_general()),
            | _ if command.starts_with("finding") => reply(Answer::fixture_finding(request)),
            | _ if command.starts_with("proposal") => reply(Answer::fixture_proposal(request)),
            | _ => reply(Answer::fixture_unsupported()),
        }
    }
}

#[cfg(test)]
mod tests;
