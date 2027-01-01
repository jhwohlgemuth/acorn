//! Deterministic fixture provider, chosen by the message prefix.
//!
//! Waiting is returned as data, so this module stays free of clocks and I/O. The service does the waiting.
use crate::{
    contract::{Action, Answer, Card, ChatRequest, Edit, Grounding, Proposal, Reference},
    util::constants::fixture::{ECHO, EXAMPLE, MARKDOWN, MAX_TITLE, SLOW, TITLE_KEY},
};
use alloc::{
    format,
    string::{String, ToString},
    vec,
    vec::Vec,
};
use core::time::Duration;
use serde_json::Value;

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
    /// Ask for the actions listed in `items`, or report how they went once they have run.
    fn fixture_actions(items: &str, request: &ChatRequest) -> Self {
        let list = serde_json::from_str::<Value>(items).unwrap_or_default();
        let (actions, refused) = Action::from_model(&list, request);
        match (request.steps.is_empty(), actions.is_empty() && refused.is_empty()) {
            | (false, _) => {
                let results = request
                    .steps
                    .iter()
                    .map(|step| format!("{} {}", step.name, if step.ok { "ok" } else { "failed" }))
                    .collect::<Vec<String>>();
                Self::fixture_text(&format!("Fixture ran {} actions: {}", results.len(), results.join(", ")))
            }
            | (true, false) => {
                let text = Self::fixture_text("Working on it.");
                Self { actions, refused, ..text }
            }
            | (true, true) => Self::fixture_unsupported(),
        }
    }
    /// Repeat the start of the workspace context and say how long it is.
    fn fixture_context(request: &ChatRequest) -> Self {
        request.context.as_ref().map_or_else(Self::fixture_unsupported, |context| {
            let start = context.chars().take(ECHO).collect::<String>();
            Self::fixture_text(&format!("Fixture context of {} bytes: {start}", context.len()))
        })
    }
    fn fixture_finding(request: &ChatRequest) -> Self {
        if request.diagnostics().is_empty() {
            Self::fixture_unsupported()
        } else {
            let reference = Reference { diagnostic: 0 };
            Self {
                cards: vec![Card::Finding(reference)],
                grounding: Grounding::Diagnostic,
                references: vec![reference],
                ..Self::fixture_text("Fixture finding reply about diagnostic 0.")
            }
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
                ..Self::fixture_text("Fixture proposal reply.")
            })
    }
    fn fixture_text(text: &str) -> Self {
        Self {
            text: text.to_string(),
            ..Self::default()
        }
    }
    fn fixture_unsupported() -> Self {
        Self {
            grounding: Grounding::Unsupported,
            ..Self::fixture_text("Fixture cannot answer this request.")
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
            .filter(|title| (1..=MAX_TITLE).contains(&title.chars().count()))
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
        let general = || Answer::fixture_text("Fixture general reply.");
        let reply = |answer: Answer| after(Duration::ZERO, answer);
        match command {
            | _ if command.starts_with("provider-error") => Self::Fail,
            | _ if command.starts_with("timeout") => Self::Hang,
            | _ if command.starts_with("slow") => after(SLOW, general()),
            | _ if command.starts_with("general") => reply(general()),
            | _ if command.starts_with("finding") => reply(Answer::fixture_finding(request)),
            | _ if command.starts_with("proposal") => reply(Answer::fixture_proposal(request)),
            | _ if command.starts_with("actions") => {
                let items = command.strip_prefix("actions").unwrap_or_default();
                reply(Answer::fixture_actions(items, request))
            }
            | _ if command.starts_with("context") => reply(Answer::fixture_context(request)),
            | _ if command.starts_with("markdown") => reply(Answer::fixture_text(MARKDOWN)),
            | _ => reply(Answer::fixture_unsupported()),
        }
    }
}

#[cfg(test)]
mod tests;
