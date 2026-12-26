//! Version 1 wire contract between browser Oakley and the assistant service.
//!
//! `crates/acorn-web/assistant/contract.md` and `bridge.schema.json` define these shapes. Requests are parsed here with every limit
//! the schema cannot express; replies are only ever serialized.
use acorn_analysis::CheckDiagnostic;
use acorn_core::{util::MimeType, validation};
use alloc::{collections::BTreeSet, string::String, vec::Vec};
use serde::{de::DeserializeOwned, Deserialize, Deserializer, Serialize, Serializer};
use serde_json::Value;
use strum::{Display, EnumString};

/// Largest request body, in bytes.
pub const BODY_LIMIT: usize = 163_840;
/// Most cards in one reply.
const MAX_CARDS: usize = 8;
/// Longest diagnostic code, in characters.
const MAX_CODE: usize = 128;
/// Most diagnostics in one request.
const MAX_DIAGNOSTICS: usize = 50;
/// Longest source label, in characters.
const MAX_LABEL: usize = 256;
/// Longest diagnostic message, in characters.
const MAX_MESSAGE: usize = 1024;
/// Longest diagnostic path, in characters.
const MAX_PATH: usize = 512;
/// Most diagnostic references in one reply.
pub const MAX_REFERENCES: usize = 16;
/// Largest integer JavaScript represents exactly, which bounds every count on the wire.
const MAX_SAFE_INTEGER: u64 = 9_007_199_254_740_991;
/// Most earlier turns in one request.
const MAX_TURNS: usize = 18;
/// Wire name of a format that can be explained and never gets fix proposals.
const OTHER_FORMAT: &str = "other";
/// Longest question, in both characters and UTF-8 bytes.
const QUESTION_LIMIT: usize = 8192;
/// Longest answer text, in characters.
pub const REPLY_TEXT: usize = 16_384;
/// Largest serialized source, in bytes.
const SOURCE_BYTES: usize = 122_880;
/// Largest serialized turn list, in bytes.
const TURNS_BYTES: usize = 24_576;
/// Display card in a reply. A card points at data the browser already holds and cannot run anything.
#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "lowercase", tag = "kind")]
pub enum Card {
    /// A finding the browser draws from its own diagnostic.
    Finding(Reference),
    /// A suggested change, shown for review.
    Proposal(Proposal),
}
/// Reason a request was refused. No provider error text is ever forwarded.
#[derive(Clone, Copy, Debug, Display, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
#[strum(serialize_all = "snake_case")]
pub enum ErrorCode {
    /// A request is already running for this session.
    Busy,
    /// The body is not JSON, has an unknown field or breaks a limit.
    InvalidRequest,
    /// The route accepts `POST` only.
    MethodNotAllowed,
    /// The path is unknown.
    NotFound,
    /// The browser origin is not allowed.
    OriginForbidden,
    /// The declared body is too large.
    PayloadTooLarge,
    /// The model provider failed or returned something unusable.
    ProviderFailed,
    /// A rate limit or the session cap was reached.
    RateLimited,
    /// The service deadline passed.
    Timeout,
    /// The bearer is missing, wrong or expired.
    Unauthenticated,
    /// The body is not declared as `application/json`.
    UnsupportedMediaType,
}
/// What an answer rests on.
#[derive(Clone, Copy, Debug, Default, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Grounding {
    /// General knowledge.
    #[default]
    General,
    /// The diagnostics the browser sent.
    Diagnostic,
    /// The assistant does not handle the request.
    Unsupported,
}
/// Configured provider kind.
#[derive(Clone, Copy, Debug, Deserialize, Display, EnumString, Eq, PartialEq, Serialize)]
#[serde(rename_all = "kebab-case")]
#[strum(serialize_all = "kebab-case")]
pub enum ProviderKind {
    /// An agent installed beside the service.
    Acp,
    /// Deterministic replies without network access.
    Fixture,
    /// An OpenAI-compatible Chat Completions endpoint.
    OpenaiCompatible,
}
/// Author of an earlier turn.
#[derive(Clone, Copy, Debug, Deserialize, Display, Eq, PartialEq, Serialize)]
#[serde(rename_all = "lowercase")]
#[strum(serialize_all = "lowercase")]
pub enum Role {
    /// The assistant.
    Assistant,
    /// The person asking.
    User,
}
/// An answer before the service adds its provenance.
#[derive(Clone, Debug, Default, Eq, PartialEq, Serialize)]
pub struct Answer {
    /// Display cards.
    pub cards: Vec<Card>,
    /// What the answer rests on.
    pub grounding: Grounding,
    /// Diagnostics the answer discusses.
    pub references: Vec<Reference>,
    /// Untrusted display text.
    pub text: String,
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
/// A question with its bounded history and, when the person shares one, a file.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct ChatRequest {
    /// The question.
    pub message: String,
    /// The shared file.
    #[serde(default, deserialize_with = "present", skip_serializing_if = "Option::is_none")]
    pub source: Option<Source>,
    /// Earlier turns, oldest first.
    pub turns: Vec<Turn>,
}
/// One exact text replacement.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub struct Edit {
    /// Text that must occur exactly once in the document.
    pub expected: String,
    /// Text that takes its place.
    pub replacement: String,
}
/// Body of every error reply.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize)]
pub struct ErrorReply {
    /// Reason for the refusal.
    pub error: ErrorCode,
    /// Seconds to wait before trying again.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub retry_after: Option<u64>,
}
/// A suggested change to the shared file. Nothing here can apply it.
#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
pub struct Proposal {
    /// Finding the proposal addresses.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub diagnostic: Option<usize>,
    /// Replacements, applied in order.
    pub edits: Vec<Edit>,
    /// Fingerprint of the source the proposal was made against.
    pub fingerprint: String,
    /// Identifier, unique within the reply.
    pub id: String,
    /// Untrusted description.
    pub summary: String,
}
/// Provider and model behind a reply.
#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
pub struct Provenance {
    /// Configured model name.
    pub model: String,
    /// Configured provider kind.
    pub provider: ProviderKind,
}
/// Index into the diagnostics the browser sent.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize)]
pub struct Reference {
    /// Position in `source.validation.diagnostics`.
    pub diagnostic: usize,
}
/// What the browser shows before asking for consent.
#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
pub struct ServiceDescription {
    /// Operator's statement of where messages go and how long they are kept.
    pub data_handling: String,
    /// Configured provider and model.
    #[serde(flatten)]
    pub provenance: Provenance,
}
/// Reply to a session request.
#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
pub struct SessionReply {
    /// Seconds until the session expires when idle.
    pub expires_in: u32,
    /// Provider, model and data handling.
    pub service: ServiceDescription,
    /// Opaque session bearer.
    pub session: String,
}
/// Body of a session request, which carries nothing.
#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct SessionRequest {}
/// The file a person chose to share.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Source {
    /// Exact text of the file.
    pub content: String,
    /// `sha256:` digest of `content`, as the browser computed it.
    pub fingerprint: String,
    /// Document format, written as [`MimeType::document_format`] or `other`.
    #[serde(deserialize_with = "read_format", serialize_with = "write_format")]
    pub format: MimeType,
    /// Workspace path, used as a name only. The service never opens it.
    pub label: String,
    /// The browser's validation result.
    #[serde(default, deserialize_with = "present", skip_serializing_if = "Option::is_none")]
    pub validation: Option<Validation>,
}
/// One earlier message.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Turn {
    /// Author.
    pub role: Role,
    /// Message text.
    pub text: String,
}
/// The browser's validation result for the shared file.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Validation {
    /// Total number of findings, which can exceed the number sent.
    pub diagnostic_count: u64,
    /// The first findings, in the browser's order.
    pub diagnostics: Vec<CheckDiagnostic>,
    /// Whether some findings were left out.
    pub truncated: bool,
    /// Whether the file is valid.
    pub valid: bool,
}
impl Answer {
    /// Whether every bound holds and every index resolves in the request, so the browser accepts the reply.
    #[must_use]
    pub fn fits(&self, request: &ChatRequest) -> bool {
        let limit = request.diagnostics().len();
        let references = self.references.len() <= MAX_REFERENCES && self.references.iter().all(|reference| reference.diagnostic < limit);
        let cards = self.cards.len() <= MAX_CARDS && self.cards.iter().all(|card| card.diagnostic().is_none_or(|index| index < limit));
        let ids: Vec<&str> = self.cards.iter().filter_map(Card::id).collect();
        let unique = ids.iter().collect::<BTreeSet<_>>().len() == ids.len();
        let grounded = self.grounding != Grounding::Diagnostic || !self.references.is_empty();
        is_text(&self.text, 1, REPLY_TEXT) && references && cards && unique && grounded
    }
}
impl Card {
    /// Return the finding the card points at.
    #[must_use]
    pub const fn diagnostic(&self) -> Option<usize> {
        match self {
            | Self::Finding(reference) => Some(reference.diagnostic),
            | Self::Proposal(proposal) => proposal.diagnostic,
        }
    }
    const fn id(&self) -> Option<&str> {
        match self {
            | Self::Finding(_) => None,
            | Self::Proposal(proposal) => Some(proposal.id.as_str()),
        }
    }
}
impl ChatRequest {
    /// Return the diagnostics the browser sent. Their number bounds every index in a reply.
    #[must_use]
    pub fn diagnostics(&self) -> &[CheckDiagnostic] {
        self.source
            .as_ref()
            .and_then(|source| source.validation.as_ref())
            .map_or(&[], |validation| validation.diagnostics.as_slice())
    }
    /// Parse a request body, or return `None` when it is not JSON or breaks any version 1 limit.
    #[must_use]
    pub fn parse(body: &[u8]) -> Option<Self> {
        parse_exact::<Self>(body).filter(Self::is_valid)
    }
    fn is_valid(&self) -> bool {
        let message = self.message.len() <= QUESTION_LIMIT && self.message.chars().any(|character| !character.is_whitespace());
        let turns = self.turns.len() <= MAX_TURNS && self.turns.iter().all(Turn::is_valid) && serialized_len(&self.turns) <= TURNS_BYTES;
        message && turns && self.source.as_ref().is_none_or(Source::is_valid)
    }
}
impl ErrorCode {
    /// Return the HTTP status sent with the code.
    #[must_use]
    pub const fn status(self) -> u16 {
        match self {
            | Self::Unauthenticated => 401,
            | Self::OriginForbidden => 403,
            | Self::NotFound => 404,
            | Self::MethodNotAllowed => 405,
            | Self::PayloadTooLarge => 413,
            | Self::UnsupportedMediaType => 415,
            | Self::InvalidRequest => 422,
            | Self::Busy | Self::RateLimited => 429,
            | Self::ProviderFailed => 502,
            | Self::Timeout => 504,
        }
    }
}
impl SessionRequest {
    /// Parse a request body, or return `None` when it is anything but an empty object.
    #[must_use]
    pub fn parse(body: &[u8]) -> Option<Self> {
        parse_exact(body)
    }
}
impl Source {
    fn is_valid(&self) -> bool {
        let names = is_text(&self.label, 1, MAX_LABEL) && validation::digest(&self.fingerprint).is_ok();
        names && self.validation.as_ref().is_none_or(Validation::is_valid) && serialized_len(self) <= SOURCE_BYTES
    }
}
impl Turn {
    fn is_valid(&self) -> bool {
        let limit = match self.role {
            | Role::Assistant => REPLY_TEXT,
            | Role::User => QUESTION_LIMIT,
        };
        is_text(&self.text, 1, limit)
    }
}
impl Validation {
    fn is_bounded(diagnostic: &CheckDiagnostic) -> bool {
        let code = diagnostic.code.as_ref().is_none_or(|code| is_text(code, 0, MAX_CODE));
        let path = diagnostic.path.as_ref().is_none_or(|path| is_text(path, 0, MAX_PATH));
        code && path && is_text(&diagnostic.message, 1, MAX_MESSAGE)
    }
    fn is_valid(&self) -> bool {
        let sent = u64::try_from(self.diagnostics.len()).unwrap_or(u64::MAX);
        let counted = sent <= self.diagnostic_count && self.diagnostic_count <= MAX_SAFE_INTEGER;
        counted && self.diagnostics.len() <= MAX_DIAGNOSTICS && self.diagnostics.iter().all(Self::is_bounded)
    }
}
/// Return the wire name of a document format.
pub(crate) fn format_name(format: &MimeType) -> &'static str {
    format.document_format().unwrap_or(OTHER_FORMAT)
}
/// Whether `value` has between `min` and `max` characters.
pub(crate) fn is_text(value: &str, min: usize, max: usize) -> bool {
    (min..=max).contains(&value.chars().count())
}
/// Parse JSON that must have exactly the shape of `T`.
///
/// Derived deserializers also accept an array of field values in place of an object, which the contract does not.
/// Comparing the result with what was sent rules that out at every level.
fn parse_exact<T: DeserializeOwned + Serialize>(body: &[u8]) -> Option<T> {
    serde_json::from_slice::<Value>(body).ok().and_then(|sent| {
        T::deserialize(&sent)
            .ok()
            .filter(|parsed| serde_json::to_value(parsed).is_ok_and(|kept| kept == sent))
    })
}
/// Read an optional field that must hold a value when it is present, so `null` is an error.
fn present<'de, D: Deserializer<'de>, T: Deserialize<'de>>(deserializer: D) -> Result<Option<T>, D::Error> {
    T::deserialize(deserializer).map(Some)
}
/// Read a document format. [`parse_exact`] refuses any name that [`write_format`] would write differently.
fn read_format<'de, D: Deserializer<'de>>(deserializer: D) -> Result<MimeType, D::Error> {
    String::deserialize(deserializer).map(MimeType::from)
}
/// Size of the JSON serialization, in bytes.
fn serialized_len<T: Serialize + ?Sized>(value: &T) -> usize {
    serde_json::to_vec(value).map_or(usize::MAX, |bytes| bytes.len())
}
/// Write a document format by its wire name.
fn write_format<S: Serializer>(format: &MimeType, serializer: S) -> Result<S::Ok, S::Error> {
    serializer.serialize_str(format_name(format))
}

#[cfg(test)]
mod tests;
