//! Wire contract between browser Oakley and the assistant service.
//!
//! `crates/acorn-web/assistant/contract.md` and `bridge.schema.json` define these shapes.
// Requests are parsed here with every limit the schema cannot express; replies are only ever serialized.
use crate::util::constants::contract::{
    CAPABILITIES_BYTES, CONTEXT_BYTES, MAX_ACTIONS, MAX_ACTION_BYTES, MAX_CARDS, MAX_CODE, MAX_DESCRIPTION, MAX_DIAGNOSTICS, MAX_LABEL, MAX_MESSAGE,
    MAX_NAME, MAX_PATH, MAX_REFERENCES, MAX_SAFE_INTEGER, MAX_STEPS, MAX_TURNS, OTHER_FORMAT, QUESTION_LIMIT, REPLY_TEXT, SOURCE_BYTES, STEPS_BYTES,
    STEP_OUTPUT, TURNS_BYTES, UNNAMED,
};
use acorn_analysis::CheckDiagnostic;
use acorn_core::util::MimeType;
use acorn_schema::{
    agent::CapabilityName,
    validation::{json_size, report_of, rules, IntoValidationReport, Validate, ValidationReport},
};
use alloc::{
    string::{String, ToString},
    vec,
    vec::Vec,
};
use profile::{is_profile_name, ProfileDescription};
use serde::{de::DeserializeOwned, Deserialize, Deserializer, Serialize, Serializer};
use serde_json::{Map, Value};
use strum::{Display, EnumString};

pub mod profile;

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
    /// The reply does not fit the caller's schema or is larger than the profile allows. Profiles only.
    OutputInvalid,
    /// The model stopped at its output limit before the reply was complete. Profiles only.
    OutputTruncated,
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
    /// The service has no profile of that name.
    UnknownProfile,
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
/// Reason an action the model asked for is not passed on.
#[derive(Clone, Copy, Debug, Display, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
#[strum(serialize_all = "snake_case")]
pub enum RefusalReason {
    /// It has no name or its input is not an object.
    Malformed,
    /// The request does not offer it.
    NotOffered,
    /// It is larger than one action may be.
    TooLarge,
    /// The reply already holds as many actions as it may.
    TooMany,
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
/// An action the assistant asks the browser to run. The service only relays it; the browser checks it and decides.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Validate)]
#[validate(schema(function = "has_size", context = "MAX_ACTION_BYTES"))]
pub struct Action {
    /// Untrusted input, which the browser checks against the capability's schema.
    pub input: Map<String, Value>,
    /// Name of a capability in the request.
    pub name: CapabilityName,
}
/// An answer before the service adds its provenance. [`Answer::fits`] also compares it with the request.
#[derive(Clone, Debug, Default, Eq, PartialEq, Serialize, Validate)]
pub struct Answer {
    /// Actions to run before asking again.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    #[validate(length(max = "MAX_ACTIONS"), nested)]
    pub actions: Vec<Action>,
    /// Display cards.
    #[validate(length(max = "MAX_CARDS"), unique(key = "Card::id", some))]
    pub cards: Vec<Card>,
    /// What the answer rests on.
    pub grounding: Grounding,
    /// Diagnostics the answer discusses. An answer that rests on diagnostics names at least one.
    #[validate(length(min = "usize::from(self.grounding == Grounding::Diagnostic)", max = "MAX_REFERENCES"))]
    pub references: Vec<Reference>,
    /// Actions the model asked for that are not passed on.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    #[validate(length(max = "MAX_ACTIONS"), nested)]
    pub refused: Vec<Refusal>,
    /// Untrusted display text, which only an answer with actions can leave empty.
    #[validate(length(min = "self.least_text()", max = "REPLY_TEXT"))]
    pub text: String,
}
/// Something the browser can do when the assistant asks for it.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize, Validate)]
#[serde(deny_unknown_fields)]
pub struct Capability {
    /// What it does, for the model.
    #[validate(length(min = 1, max = "MAX_DESCRIPTION"))]
    pub description: String,
    /// JSON Schema of its input.
    pub input: Map<String, Value>,
    /// Name an action uses.
    pub name: CapabilityName,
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
/// A question with its bounded history, what the assistant can do in the workspace and, when the person shares them, the context and a file.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize, Validate)]
#[serde(deny_unknown_fields)]
pub struct ChatRequest {
    /// Actions the assistant may ask for.
    #[validate(unique(key = "|capability| capability.name"), length(max = "CAPABILITIES_BYTES", unit = "json"), nested)]
    pub capabilities: Vec<Capability>,
    /// What the person is looking at and the loaded data, as ZON. Untrusted.
    #[serde(default, deserialize_with = "present", skip_serializing_if = "Option::is_none")]
    #[validate(length(min = 1, max = "CONTEXT_BYTES", unit = "bytes"))]
    pub context: Option<String>,
    /// The question.
    #[validate(length(max = "QUESTION_LIMIT", unit = "bytes"), nonempty)]
    pub message: String,
    /// The shared file.
    #[serde(default, deserialize_with = "present", skip_serializing_if = "Option::is_none")]
    #[validate(nested)]
    pub source: Option<Source>,
    /// Actions already run for this question, oldest first.
    #[validate(length(max = "MAX_STEPS"), length(max = "STEPS_BYTES", unit = "json"), nested)]
    pub steps: Vec<Step>,
    /// Earlier turns, oldest first.
    #[validate(length(max = "MAX_TURNS"), length(max = "TURNS_BYTES", unit = "json"), nested)]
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
/// An action the model asked for that is not passed on, so that the browser can tell the person and the model.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Validate)]
pub struct Refusal {
    /// Name the model gave it, reduced to letters, digits, `_` and `-`.
    #[validate(length(min = 1, max = "MAX_NAME"))]
    pub name: String,
    /// Why it is not passed on.
    pub reason: RefusalReason,
}
/// The texts of a diagnostic the browser sent, which this contract limits more than [`CheckDiagnostic`] does.
#[derive(Validate)]
struct SentDiagnostic<'a> {
    #[validate(length(max = "MAX_CODE"))]
    code: Option<&'a str>,
    #[validate(length(min = 1, max = "MAX_MESSAGE"))]
    message: &'a str,
    #[validate(length(max = "MAX_PATH"))]
    path: Option<&'a str>,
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
    /// The profile and its limits. Oakley has none.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub profile: Option<ProfileDescription>,
    /// Provider, model and data handling.
    pub service: ServiceDescription,
    /// Opaque session bearer.
    pub session: String,
}
/// Body of a session request. Without a profile it opens Oakley.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct SessionRequest {
    /// Name of the profile that another app opens.
    #[serde(default, deserialize_with = "present", skip_serializing_if = "Option::is_none")]
    pub profile: Option<String>,
}
/// The file a person chose to share.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize, Validate)]
#[serde(deny_unknown_fields)]
#[validate(schema(function = "has_size", context = "SOURCE_BYTES"))]
pub struct Source {
    /// Exact text of the file.
    pub content: String,
    /// `sha256:` digest of `content`, as the browser computed it.
    #[validate(digest)]
    pub fingerprint: String,
    /// Document format, written as [`MimeType::document_format`] or `other`.
    #[serde(deserialize_with = "read_format", serialize_with = "write_format")]
    pub format: MimeType,
    /// Workspace path, used as a name only. The service never opens it.
    #[validate(length(min = 1, max = "MAX_LABEL"))]
    pub label: String,
    /// The browser's validation result.
    #[serde(default, deserialize_with = "present", skip_serializing_if = "Option::is_none")]
    #[validate(nested)]
    pub validation: Option<Validation>,
}
/// An action that already ran for this question, or was refused, with its result.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize, Validate)]
#[serde(deny_unknown_fields)]
pub struct Step {
    /// Input the action ran with.
    pub input: Map<String, Value>,
    /// Capability that ran, or the name of a [`Refusal`].
    #[validate(length(min = 1, max = "MAX_NAME"))]
    pub name: String,
    /// Whether it succeeded.
    pub ok: bool,
    /// Untrusted result text, or the reason it failed.
    #[validate(length(max = "STEP_OUTPUT", unit = "bytes"))]
    pub output: String,
}
/// One earlier message.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize, Validate)]
#[serde(deny_unknown_fields)]
pub struct Turn {
    /// Author.
    pub role: Role,
    /// Message text.
    #[validate(length(min = 1, max = "self.role.text_limit()"))]
    pub text: String,
}
/// The browser's validation result for the shared file.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize, Validate)]
#[serde(deny_unknown_fields)]
#[validate(schema(function = "Validation::has_short_diagnostics", skip_on_field_errors = false))]
pub struct Validation {
    /// Total number of findings, which can exceed the number sent.
    #[validate(range(min = "self.sent()", max = "MAX_SAFE_INTEGER"))]
    pub diagnostic_count: u64,
    /// The first findings, in the browser's order.
    #[validate(length(max = "MAX_DIAGNOSTICS"))]
    pub diagnostics: Vec<CheckDiagnostic>,
    /// Whether some findings were left out.
    pub truncated: bool,
    /// Whether the file is valid.
    pub valid: bool,
}
impl Action {
    fn fits(&self, request: &ChatRequest) -> bool {
        self.validate().is_ok() && self.is_offered(request)
    }
    /// Read a model's action list: the actions to pass on, and those that are malformed, too large, not offered or too many.
    #[must_use]
    pub fn from_model(items: &Value, request: &ChatRequest) -> (Vec<Self>, Vec<Refusal>) {
        let listed = items.as_array().map_or(&[][..], Vec::as_slice);
        let (actions, refused) = listed
            .iter()
            .map(|item| Self::read(item, request))
            .fold((vec![], vec![]), |(mut actions, mut refused), read| {
                match read {
                    | Ok(action) if actions.len() < MAX_ACTIONS => actions.push(action),
                    | Ok(action) => refused.push(Refusal::new(&action.name.to_string(), RefusalReason::TooMany)),
                    | Err(refusal) => refused.push(refusal),
                }
                (actions, refused)
            });
        (actions, refused.into_iter().take(MAX_ACTIONS).collect())
    }
    fn is_offered(&self, request: &ChatRequest) -> bool {
        request.capabilities.iter().any(|capability| capability.name == self.name)
    }
    /// Read one item of a model's action list.
    fn read(item: &Value, request: &ChatRequest) -> Result<Self, Refusal> {
        let given = item.get("name").and_then(Value::as_str).unwrap_or_default();
        let refusal = |reason: RefusalReason| Refusal::new(given, reason);
        let input = item.get("input").and_then(Value::as_object).cloned();
        match (input, given.parse::<CapabilityName>()) {
            | (None, _) => Err(refusal(RefusalReason::Malformed)),
            | (Some(_), Err(_)) if given.is_empty() => Err(refusal(RefusalReason::Malformed)),
            | (Some(_), Err(_)) => Err(refusal(RefusalReason::NotOffered)),
            | (Some(input), Ok(name)) => {
                let action = Self { input, name };
                match (action.is_offered(request), action.validate()) {
                    | (false, _) => Err(refusal(RefusalReason::NotOffered)),
                    | (true, Ok(())) => Ok(action),
                    | (true, Err(_)) => Err(refusal(RefusalReason::TooLarge)),
                }
            }
        }
    }
}
impl Answer {
    /// Whether the answer is valid and everything it points at is in the request, so the browser accepts the reply.
    #[must_use]
    pub fn fits(&self, request: &ChatRequest) -> bool {
        let limit = request.diagnostics().len();
        let references = self.references.iter().all(|reference| reference.diagnostic < limit);
        let cards = self.cards.iter().all(|card| card.diagnostic().is_none_or(|index| index < limit));
        let actions = self.actions.iter().all(|action| action.fits(request));
        self.validate().is_ok() && actions && references && cards
    }
    fn least_text(&self) -> usize {
        usize::from(self.actions.is_empty() && self.refused.is_empty())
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
    /// Parse a request body, or return `None` when it is not JSON or breaks any limit.
    ///
    /// Capabilities that this version does not know are left out, so a newer page can use an older service.
    #[must_use]
    pub fn parse(body: &[u8]) -> Option<Self> {
        let sent = serde_json::from_slice(body).ok().map(without_unknown_capabilities);
        sent.and_then(parse_exact::<Self>).filter(|request| request.validate().is_ok())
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
            | Self::InvalidRequest | Self::UnknownProfile => 422,
            | Self::Busy | Self::RateLimited => 429,
            | Self::OutputInvalid | Self::OutputTruncated | Self::ProviderFailed => 502,
            | Self::Timeout => 504,
        }
    }
}
impl Refusal {
    /// Refuse the action that the model called `name`.
    #[must_use]
    pub fn new(name: &str, reason: RefusalReason) -> Self {
        let kept = name
            .chars()
            .filter(|letter| letter.is_ascii_alphanumeric() || ['_', '-'].contains(letter));
        let name: String = kept.take(MAX_NAME).collect();
        Self {
            name: if name.is_empty() { UNNAMED.into() } else { name },
            reason,
        }
    }
}
impl Role {
    /// Longest message of this author, in characters.
    const fn text_limit(self) -> usize {
        match self {
            | Self::Assistant => REPLY_TEXT,
            | Self::User => QUESTION_LIMIT,
        }
    }
}
impl<'a> From<&'a CheckDiagnostic> for SentDiagnostic<'a> {
    fn from(diagnostic: &'a CheckDiagnostic) -> Self {
        Self {
            code: diagnostic.code.as_deref(),
            message: &diagnostic.message,
            path: diagnostic.path.as_deref(),
        }
    }
}
impl SessionRequest {
    /// Parse a request body, or return `None` when it holds anything but one well-formed profile name or nothing.
    #[must_use]
    pub fn parse(body: &[u8]) -> Option<Self> {
        let sent = serde_json::from_slice(body).ok().and_then(parse_exact::<Self>);
        sent.filter(|request| request.profile.as_deref().is_none_or(is_profile_name))
    }
}
impl Validation {
    fn has_short_diagnostics(&self, _context: &()) -> Result<(), ValidationReport> {
        let sent = self.diagnostics.iter().map(SentDiagnostic::from).collect::<Vec<_>>();
        ValidationReport::new().merge("diagnostics", report_of(sent.validate())).finish()
    }
    fn sent(&self) -> u64 {
        u64::try_from(self.diagnostics.len()).unwrap_or(u64::MAX)
    }
}
/// Return the wire name of a document format.
pub(crate) fn format_name(format: &MimeType) -> &'static str {
    format.document_format().unwrap_or(OTHER_FORMAT)
}
/// Require a value of at most `limit` bytes when it is serialized.
fn has_size<T: Serialize>(value: &T, limit: &usize) -> Result<(), ValidationReport> {
    rules::range(&json_size(value), &(..=*limit)).map_err(|error| error.into_report(""))
}
/// Parse JSON that must have exactly the shape of `T`.
///
/// Derived deserializers also accept an array of field values in place of an object, which the contract does not.
/// Comparing the result with what was sent rules that out at every level.
fn parse_exact<T: DeserializeOwned + Serialize>(sent: Value) -> Option<T> {
    T::deserialize(&sent)
        .ok()
        .filter(|parsed| serde_json::to_value(parsed).is_ok_and(|kept| kept == sent))
}
/// Read an optional field that must hold a value when it is present, so `null` is an error.
fn present<'de, D: Deserializer<'de>, T: Deserialize<'de>>(deserializer: D) -> Result<Option<T>, D::Error> {
    T::deserialize(deserializer).map(Some)
}
/// Read a document format. [`parse_exact`] refuses any name that [`write_format`] would write differently.
fn read_format<'de, D: Deserializer<'de>>(deserializer: D) -> Result<MimeType, D::Error> {
    String::deserialize(deserializer).map(MimeType::from)
}
/// `sent` without the capabilities whose names this version does not know.
fn without_unknown_capabilities(sent: Value) -> Value {
    let is_known = |item: &Value| {
        let name = item.get("name").and_then(Value::as_str);
        name.is_none_or(|name| name.parse::<CapabilityName>().is_ok())
    };
    match sent {
        | Value::Object(fields) => {
            let kept = fields.into_iter().map(|(name, value)| match value {
                | Value::Array(items) if name == "capabilities" => (name, items.into_iter().filter(is_known).collect()),
                | value => (name, value),
            });
            Value::Object(kept.collect())
        }
        | other => other,
    }
}
/// Write a document format by its wire name.
fn write_format<S: Serializer>(format: &MimeType, serializer: S) -> Result<S::Ok, S::Error> {
    serializer.serialize_str(format_name(format))
}

#[cfg(test)]
mod tests;
