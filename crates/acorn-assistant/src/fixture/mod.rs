//! Deterministic fixture provider, chosen by the message prefix.
//!
//! Waiting is returned as data, so this module stays free of clocks and I/O. The service does the waiting.
use crate::{
    contract::{
        profile::{self, ItemKind, ProfileKind, Task},
        Action, Answer, Card, ChatRequest, Edit, Grounding, Proposal, Reference,
    },
    util::constants::fixture::{ECHO, EXAMPLE, IDENTIFIER, INVENTED, MARKDOWN, MARKUP, MAX_LINE, MAX_TITLE, SLOW, TITLE_KEY, TOOL_REQUEST},
};
use alloc::{
    format,
    string::{String, ToString},
    vec,
    vec::Vec,
};
use core::time::Duration;
use serde_json::{json, Value};

/// What the service should do with a fixture request.
///
/// Oakley gets an [`Answer`]. A profile gets text as a model writes it, which the service then checks.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum Outcome<T = Answer> {
    /// Reply with the answer after waiting.
    Answer {
        /// The answer.
        answer: T,
        /// Time to wait first.
        delay: Duration,
    },
    /// Report that the reply was cut off. Profiles only.
    CutOff,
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
impl profile::ChatRequest {
    /// Choose the reply for a profile of this kind. With `may_ask`, `fixture:tools` first asks for one of ACORN's tools.
    #[must_use]
    pub fn fixture(&self, kind: ProfileKind, may_ask: bool) -> Outcome<String> {
        let command = self.message.trim_start().strip_prefix("fixture:").unwrap_or_default();
        let text = || match (command.starts_with("markup"), self.documents().len()) {
            | (true, _) => MARKUP.to_string(),
            | (false, 0) => "Fixture general reply.".to_string(),
            | (false, count) => format!("Fixture general reply about {count} documents."),
        };
        let written = || match (&self.output, kind) {
            | (Some(output), _) => {
                let examples = output.schema.get("examples").and_then(Value::as_array);
                let example = examples.and_then(|examples| examples.first());
                example.map_or_else(|| "The schema holds no example.".to_string(), ToString::to_string)
            }
            | (None, ProfileKind::General) => text(),
            | (None, ProfileKind::Research) if may_ask && command.starts_with("tools") => TOOL_REQUEST.to_string(),
            | (None, ProfileKind::Research) => self.fixture_research(command).to_string(),
        };
        let delay = if command.starts_with("slow") { SLOW } else { Duration::ZERO };
        match command {
            | _ if command.starts_with("provider-error") => Outcome::Fail,
            | _ if command.starts_with("timeout") => Outcome::Hang,
            | _ if command.starts_with("truncated") => Outcome::CutOff,
            | _ => Outcome::Answer { answer: written(), delay },
        }
    }
    /// Quote the first line of each document, and the first line of each that holds an identifier when metadata is asked for.
    ///
    /// The reply starts with an invented quote and ends with items that lack evidence, which the service must leave out.
    fn fixture_research(&self, command: &str) -> Value {
        let task = self.task.unwrap_or_default();
        let kind = if task == Task::Metadata { ItemKind::Title } else { ItemKind::Factual };
        let first = |text: &str| {
            let line = text.lines().map(str::trim).find(|trimmed| !trimmed.is_empty()).unwrap_or_default();
            let start = line.chars().take(MAX_LINE).collect::<String>();
            (kind, start.clone(), start)
        };
        let identified = |text: &str| {
            let words = text.lines().flat_map(|line| line.split_whitespace().map(move |word| (line, word)));
            let mut named = words.map(|(line, word)| (line, word.trim_end_matches(['.', ',', ';'])));
            let first = named.find(|(line, word)| word.starts_with(IDENTIFIER) && line.chars().count() <= MAX_LINE);
            first.map(|(line, word)| (ItemKind::Identifier, word.to_string(), line.trim().to_string()))
        };
        let documents = || self.documents().iter().enumerate();
        let firsts = documents().map(|(index, document)| (index, first(&document.text)));
        let identifiers = documents()
            .filter(|_| task == Task::Metadata)
            .filter_map(|(index, document)| identified(&document.text).map(|found| (index, found)));
        let found = firsts.chain(identifiers).collect::<Vec<_>>();
        let quotes = found
            .iter()
            .map(|(document, (_, _, quote))| json!({"document": document, "quote": quote}));
        let items = found
            .iter()
            .zip(1_usize..)
            .map(|((_, (kind, text, _)), position)| json!({"kind": kind, "text": text, "citations": [0, position]}));
        let unsupported = [
            json!({"kind": kind, "text": "The fixture invented this item.", "citations": [0]}),
            json!({"kind": ItemKind::Identifier, "text": "10.0000/invented", "citations": [1]}),
        ];
        let text = if command.starts_with("markup") {
            MARKUP.to_string()
        } else {
            format!("Fixture {task} reply.")
        };
        let invented = json!({"document": 0, "quote": INVENTED});
        json!({
            "text": text,
            "citations": core::iter::once(invented).chain(quotes).collect::<Vec<_>>(),
            "items": items.chain(unsupported).collect::<Vec<_>>()
        })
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
