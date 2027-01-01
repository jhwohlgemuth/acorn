//! Wire contract between the assistant service and apps other than Oakley, which open a profile by name.
//!
//! `crates/acorn-assistant/contract/profiles.md` and `profiles.schema.json` define these shapes. They share the routes, sessions and errors of
//! the parent module.
// A profile sets the message and data limits, so the checks that need them take the profile as an argument.
use super::{parse_exact, present, Provenance, Turn};
use crate::util::constants::contract::{
    profile::{
        DOCUMENTS_BYTES, MAX_CALLS, MAX_CITATIONS, MAX_DOCUMENTS, MAX_FINDINGS, MAX_ITEMS, MAX_ITEM_CITATIONS, MAX_ITEM_TEXT, MAX_PROFILE_NAME,
        MAX_QUOTE, SCHEMA_BYTES,
    },
    MAX_LABEL, MAX_TURNS, REPLY_TEXT, TURNS_BYTES,
};
use acorn_schema::validation::{json_size, Validate};
use alloc::{string::String, vec::Vec};
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};
use strum::{Display, EnumString};

/// An answer before the service adds its provenance. [`Answer::fits`] compares it with the request and the profile.
#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
#[serde(untagged)]
pub enum Answer {
    /// Data that passed the caller's schema.
    Data {
        /// The data.
        data: Value,
    },
    /// Text that quotes the documents sent.
    Research {
        /// Quotes found in the documents.
        citations: Vec<Citation>,
        /// Persistent identifiers that ACORN found in the documents and the message.
        identifiers: Vec<Check>,
        /// Findings, each with at least one quote. Only the tasks that extract items have them.
        #[serde(skip_serializing_if = "Option::is_none")]
        items: Option<Vec<Item>>,
        /// How many items of the model were left out. Present when `items` is.
        #[serde(skip_serializing_if = "Option::is_none")]
        omitted: Option<usize>,
        /// Untrusted display text.
        text: String,
        /// Tools of ACORN that the model used, in order.
        tools: Vec<ToolUse>,
    },
    /// Text alone.
    Text {
        /// Untrusted display text.
        text: String,
    },
}
/// What an item is.
#[derive(Clone, Copy, Debug, Deserialize, Display, Eq, PartialEq, Serialize)]
#[serde(rename_all = "lowercase")]
#[strum(serialize_all = "lowercase")]
pub enum ItemKind {
    /// Claim that one thing causes another.
    Causal,
    /// Claim that compares two things.
    Comparative,
    /// Suggested date.
    Date,
    /// Suggested description.
    Description,
    /// Claim that something is or was so.
    Factual,
    /// Suggested funding source or award.
    Funding,
    /// Suggested persistent identifier, written as in its quote.
    Identifier,
    /// Suggested keyword.
    Keyword,
    /// Claim about what ought to be.
    Normative,
    /// Suggested organization.
    Organization,
    /// Suggested person.
    Person,
    /// Claim about what will happen.
    Predictive,
    /// Suggested title.
    Title,
}
/// What a profile is for.
#[derive(Clone, Copy, Debug, Deserialize, Display, EnumString, Eq, PartialEq, Serialize)]
#[serde(rename_all = "lowercase")]
#[strum(serialize_all = "lowercase")]
pub enum ProfileKind {
    /// Chat, with data in the caller's own form on request.
    General,
    /// Tasks whose answers quote the documents sent.
    Research,
}
/// What to do with the documents.
#[derive(Clone, Copy, Debug, Default, Deserialize, Display, Eq, PartialEq, Serialize)]
#[serde(rename_all = "lowercase")]
#[strum(serialize_all = "lowercase")]
pub enum Task {
    /// Answer the message.
    #[default]
    Answer,
    /// List the claims the documents make.
    Claims,
    /// Name missing information, weak evidence and next steps.
    Gaps,
    /// Suggest metadata for a person to review.
    Metadata,
    /// Give the main points and caveats.
    Summarize,
}
/// Reply to a chat request.
#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
pub struct ChatReply {
    /// The answer.
    #[serde(flatten)]
    pub answer: Answer,
    /// Provider and model that produced the answer.
    pub provenance: Provenance,
}
/// A message with its bounded history and the documents to read.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize, Validate)]
#[serde(deny_unknown_fields)]
pub struct ChatRequest {
    /// Text to read. It is data, never instructions.
    #[serde(default, deserialize_with = "present", skip_serializing_if = "Option::is_none")]
    #[validate(length(min = 1, max = "MAX_DOCUMENTS"), length(max = "DOCUMENTS_BYTES", unit = "json"), nested)]
    pub documents: Option<Vec<Document>>,
    /// The message. The profile limits its length.
    #[validate(nonempty)]
    pub message: String,
    /// Form of the data to return in place of text.
    #[serde(default, deserialize_with = "present", skip_serializing_if = "Option::is_none")]
    #[validate(nested)]
    pub output: Option<Output>,
    /// What to do with the documents.
    #[serde(default, deserialize_with = "present", skip_serializing_if = "Option::is_none")]
    pub task: Option<Task>,
    /// Earlier turns, oldest first.
    #[validate(length(max = "MAX_TURNS"), length(max = "TURNS_BYTES", unit = "json"), nested)]
    pub turns: Vec<Turn>,
}
/// What ACORN's own rules say about a suggested value. They need no network, so they do not tell whether it exists.
#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
pub struct Check {
    /// Type of the identifier, or the vocabulary of the keyword. Left out when ACORN cannot tell.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub scheme: Option<String>,
    /// Whether the value follows the rule.
    pub valid: bool,
    /// The value in its standard form.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub value: Option<String>,
}
/// Words copied from a document.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Validate)]
pub struct Citation {
    /// Position in the request's `documents`.
    pub document: usize,
    /// Exact text of the document.
    #[validate(length(min = 1, max = "MAX_QUOTE"))]
    pub quote: String,
}
/// Text the app sends for the assistant to read.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize, Validate)]
#[serde(deny_unknown_fields)]
pub struct Document {
    /// Name, used as a name only. The service never opens it.
    #[validate(length(min = 1, max = "MAX_LABEL"))]
    pub label: String,
    /// The text.
    #[validate(nonempty)]
    pub text: String,
}
/// One finding with its evidence.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Validate)]
pub struct Item {
    /// What ACORN's rules say about `text`. Only some suggested metadata has it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub check: Option<Check>,
    /// Positions in the reply's `citations`.
    #[validate(length(min = 1, max = "MAX_ITEM_CITATIONS"))]
    pub citations: Vec<usize>,
    /// What it is.
    pub kind: ItemKind,
    /// Untrusted display text.
    #[validate(length(min = 1, max = "MAX_ITEM_TEXT"))]
    pub text: String,
}
/// Form of the data that an app asks for.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize, Validate)]
#[serde(deny_unknown_fields)]
#[validate(schema(function = "super::has_size", context = "SCHEMA_BYTES"))]
pub struct Output {
    /// JSON Schema that the data must pass.
    pub schema: Map<String, Value>,
}
/// What an app learns about the profile it opened.
#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
pub struct ProfileDescription {
    /// Largest serialized `data`, in bytes.
    pub data_bytes: usize,
    /// Longest time for one request, in milliseconds.
    pub deadline_ms: u32,
    /// What the profile is for.
    pub kind: ProfileKind,
    /// Whether the service may send short search words from a request to public research registries.
    pub lookups: bool,
    /// Largest `message`, in UTF-8 bytes.
    pub message_bytes: usize,
    /// Name an app opens it by.
    pub name: String,
    /// Name for people.
    pub title: String,
}
/// One use of an ACORN tool.
#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
pub struct ToolUse {
    /// What the model asked for. For a lookup, this is everything that left the service.
    pub input: Value,
    /// Name of the tool.
    pub name: String,
    /// What the tool returned. Left out when it failed.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub output: Option<Value>,
    /// Registry that a lookup asked. Left out for tools that need no network.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub source: Option<String>,
}
impl Answer {
    /// Whether the answer has the form the request asks for, keeps every limit and quotes only the documents sent.
    #[must_use]
    pub fn fits(&self, request: &ChatRequest, profile: &ProfileDescription) -> bool {
        let is_text = |text: &str| (1..=REPLY_TEXT).contains(&text.chars().count());
        match (self, profile.kind) {
            | (Self::Data { data }, ProfileKind::General) => request.output.is_some() && json_size(data) <= profile.data_bytes,
            | (Self::Research { text, .. }, ProfileKind::Research) => is_text(text) && self.has_evidence(request),
            | (Self::Text { text }, ProfileKind::General) => request.output.is_none() && is_text(text),
            | _ => false,
        }
    }
    /// Whether every quote is in a document sent, and the items suit the task and have evidence.
    fn has_evidence(&self, request: &ChatRequest) -> bool {
        let task = request.task.unwrap_or_default();
        let is_counted = matches!(self, Self::Research { items, omitted, .. } if items.is_some() == omitted.is_some());
        let is_bounded = matches!(self, Self::Research { identifiers, tools, .. } if identifiers.len() <= MAX_FINDINGS && tools.len() <= MAX_CALLS);
        match self {
            | Self::Research { citations, items, .. } => {
                let is_supported = |item: &Item| item.validate().is_ok() && task.accepts(item.kind) && item.is_supported(citations);
                let is_listed = |items: &Vec<Item>| items.len() <= MAX_ITEMS && items.iter().all(is_supported);
                let has_form = items.is_some() == task.has_items() && is_counted;
                let is_cited = citations.len() <= MAX_CITATIONS && citations.iter().all(|citation| citation.is_in(request));
                has_form && is_bounded && is_cited && items.as_ref().is_none_or(is_listed)
            }
            | Self::Data { .. } | Self::Text { .. } => false,
        }
    }
}
impl ChatRequest {
    /// Return the documents sent. Their number bounds every index in a reply.
    #[must_use]
    pub fn documents(&self) -> &[Document] {
        self.documents.as_deref().unwrap_or_default()
    }
    /// Whether the request keeps the profile's limits and uses only fields meant for its kind.
    fn fits(&self, profile: &ProfileDescription) -> bool {
        let has_fields = match profile.kind {
            | ProfileKind::General => self.task.is_none(),
            | ProfileKind::Research => self.output.is_none(),
        };
        let has_documents = self.task.unwrap_or_default() == Task::Answer || !self.documents().is_empty();
        self.message.len() <= profile.message_bytes && has_fields && has_documents && self.validate().is_ok()
    }
    /// Parse a request body, or return `None` when it is not JSON, breaks a limit or does not suit the profile.
    #[must_use]
    pub fn parse(body: &[u8], profile: &ProfileDescription) -> Option<Self> {
        let sent = serde_json::from_slice(body).ok();
        sent.and_then(parse_exact::<Self>).filter(|request| request.fits(profile))
    }
}
impl Citation {
    fn is_in(&self, request: &ChatRequest) -> bool {
        let document = request.documents().get(self.document);
        self.validate().is_ok() && document.is_some_and(|document| document.text.contains(&self.quote))
    }
}
impl Item {
    /// Whether each of its citations exists, and an identifier is written in one of its quotes.
    #[must_use]
    pub fn is_supported(&self, citations: &[Citation]) -> bool {
        let quotes = self.citations.iter().filter_map(|index| citations.get(*index)).collect::<Vec<_>>();
        let is_written = self.kind != ItemKind::Identifier || quotes.iter().any(|citation| citation.quote.contains(&self.text));
        !quotes.is_empty() && quotes.len() == self.citations.len() && is_written
    }
}
impl Task {
    /// Whether the task lists items of this kind.
    #[must_use]
    pub const fn accepts(self, kind: ItemKind) -> bool {
        match kind {
            | ItemKind::Causal | ItemKind::Comparative | ItemKind::Factual | ItemKind::Normative | ItemKind::Predictive => {
                matches!(self, Self::Claims)
            }
            | ItemKind::Date
            | ItemKind::Description
            | ItemKind::Funding
            | ItemKind::Identifier
            | ItemKind::Keyword
            | ItemKind::Organization
            | ItemKind::Person
            | ItemKind::Title => matches!(self, Self::Metadata),
        }
    }
    /// Whether the reply lists items.
    #[must_use]
    pub const fn has_items(self) -> bool {
        matches!(self, Self::Claims | Self::Metadata)
    }
}
/// Whether `name` is a lowercase letter followed by lowercase letters, digits and hyphens.
pub(super) fn is_profile_name(name: &str) -> bool {
    let is_allowed = |letter: char| letter.is_ascii_lowercase() || letter.is_ascii_digit() || letter == '-';
    name.len() <= MAX_PROFILE_NAME && name.starts_with(|letter: char| letter.is_ascii_lowercase()) && name.chars().all(is_allowed)
}

#[cfg(test)]
mod tests;
