//! Provider-neutral, versioned contract for assisted gather extraction.
//!
//! An [`InferenceRequest`] names every behavior-affecting input: the source
//! and its content digest, the requested fields, the provider and model, the
//! prompt template revision, generation parameters, and limits. Its
//! [`fingerprint`](InferenceRequest::fingerprint) is the cache and response
//! identity. An [`InferenceResponse`] must echo that fingerprint and provider.
//!
//! Proposal and refusal text is model output and stays [`Untrusted`]. Parse
//! errors never quote response content. Credentials are not part of this
//! contract; a transport supplies its own.
use super::extraction::{Cardinality, Field};
use crate::io::fingerprint::Fingerprint;
use acorn_core::{util::StringConversion, Untrusted};
use acorn_schema::standard::rads::{ResearchActivity, Sections};
use acorn_schema::validation::Validate as ValidateSchema;
use alloc::collections::BTreeSet;
use async_trait::async_trait;
use color_eyre::eyre::{eyre, Report};
use core::future::Future;
use core::time::Duration;
use futures::future::{select, Either};
use jiff::Timestamp;
use serde::Serialize;
use tokio::time::timeout;
use validator::Validate;

/// Version of the request and response wire format.
pub const INFERENCE_CONTRACT_VERSION: u32 = 1;
/// Largest source content, in bytes, sent in one request.
pub const MAX_INFERENCE_CONTENT_BYTES: usize = 256 * 1024;
/// Largest response, in bytes, that any request may allow.
pub const MAX_INFERENCE_RESPONSE_BYTES: usize = 1024 * 1024;
/// Largest proposal value, in bytes.
pub const MAX_PROPOSAL_VALUE_BYTES: usize = 16 * 1024;
/// Delivers one serialized request to a model and returns its raw answer.
///
/// Implementations own endpoint, credentials, and wire translation; they must
/// not log request content or credentials. Errors are reported only as
/// [`InferenceError::Provider`], without their detail.
#[async_trait]
pub trait InferenceTransport: Send + Sync {
    /// Send the request JSON and return the response JSON.
    async fn send(&self, request: String) -> Result<String, Report>;
}
/// Why an adapter produced no accepted response; messages never include model or source text.
#[derive(Clone, Debug, Eq, PartialEq, thiserror::Error)]
pub enum InferenceError {
    /// The caller cancelled the request.
    #[error("Gather inference was cancelled")]
    Cancelled,
    /// The request failed its contract check.
    #[error("Gather inference request is invalid")]
    InvalidRequest,
    /// The response was malformed or did not match the request.
    #[error("Gather inference response was rejected")]
    Malformed,
    /// The response exceeded the request's byte limit.
    #[error("Gather inference response exceeded its byte limit")]
    Oversized,
    /// The transport failed.
    #[error("Gather inference provider failed")]
    Provider,
    /// The provider declined; the reason is model output.
    #[error("Gather inference provider refused the request")]
    Refused(Untrusted),
    /// The provider did not answer within the request's timeout.
    #[error("Gather inference timed out")]
    TimedOut,
    /// The adapter cannot serve this provider, field, or content size.
    #[error("Gather inference provider does not support this request")]
    Unsupported,
}
/// What one adapter can serve.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct InferenceCapability {
    /// Fields the adapter's prompt supports.
    pub fields: BTreeSet<Field>,
    /// Largest content the adapter's model accepts, in bytes.
    pub max_content_bytes: usize,
}
/// Response limits for one request.
#[derive(Clone, Copy, Debug, eserde::Deserialize, Eq, PartialEq, Serialize, Validate)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct InferenceLimits {
    /// Largest accepted response, in bytes; at most [`MAX_INFERENCE_RESPONSE_BYTES`].
    #[validate(range(min = 1, max = 1_048_576))]
    pub max_response_bytes: usize,
    /// Time allowed for the provider to answer, in milliseconds.
    #[validate(range(min = 1, max = 600_000))]
    pub timeout_millis: u64,
}
/// Generation parameters that change model output.
#[derive(Clone, Debug, eserde::Deserialize, Eq, PartialEq, Serialize, Validate)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct InferenceParameters {
    /// Largest number of output tokens the provider may generate.
    #[validate(range(min = 1, max = 32768))]
    pub max_output_tokens: u32,
    /// Fixed sampling seed, when the provider supports one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub seed: Option<u64>,
    /// Sampling temperature in thousandths (for example 200 for 0.2).
    #[validate(range(max = 2000))]
    pub temperature_milli: u16,
}
/// Typed request for proposals for unresolved fields of one source.
#[derive(Clone, Debug, eserde::Deserialize, Eq, PartialEq, Serialize, Validate)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct InferenceRequest {
    /// Source text given to the model, already bounded by the caller.
    #[validate(length(min = 1))]
    pub content: String,
    /// Fields to propose, in caller order.
    #[validate(length(min = 1, max = 8), nested)]
    pub fields: Vec<RequestedField>,
    /// Response and time limits.
    #[validate(nested)]
    pub limits: InferenceLimits,
    /// Generation parameters.
    #[validate(nested)]
    pub parameters: InferenceParameters,
    /// Prompt template and its revision.
    #[validate(nested)]
    pub prompt: PromptRevision,
    /// Provider and model expected to answer.
    #[validate(nested)]
    pub provider: ProviderIdentity,
    /// Retrieved source identity.
    #[validate(nested)]
    pub source: SourceProvenance,
    /// Wire-format version; must equal [`INFERENCE_CONTRACT_VERSION`].
    pub version: u32,
}
/// Typed provider answer bound to one request fingerprint.
#[derive(Clone, Debug, eserde::Deserialize, Eq, PartialEq, Serialize, Validate)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct InferenceResponse {
    /// Proposed values; empty when the provider refused.
    #[serde(default)]
    #[validate(length(max = 8), nested)]
    pub proposals: Vec<Proposal>,
    /// Provider and model that answered.
    #[validate(nested)]
    pub provider: ProviderIdentity,
    /// Model-supplied refusal reason; exclusive with proposals.
    #[eserde(compat)]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub refusal: Option<Untrusted>,
    /// [`InferenceRequest::fingerprint`] of the request answered.
    #[validate(length(min = 64, max = 64))]
    pub request_fingerprint: String,
    /// Wire-format version; must equal [`INFERENCE_CONTRACT_VERSION`].
    pub version: u32,
}
/// Prompt template identity.
#[derive(Clone, Debug, eserde::Deserialize, Eq, PartialEq, Serialize, Validate)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct PromptRevision {
    /// Template revision, such as a version or content digest.
    #[validate(length(min = 1, max = 128))]
    pub revision: String,
    /// Stable template name.
    #[validate(length(min = 1, max = 128))]
    pub template: String,
}
/// Proposed values for one requested field.
#[derive(Clone, Debug, eserde::Deserialize, Eq, PartialEq, Serialize, Validate)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct Proposal {
    /// Model-supplied supporting excerpt, when given.
    #[eserde(compat)]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub evidence: Option<Untrusted>,
    /// Canonical RAD field path; must be one of the requested fields.
    #[validate(length(min = 1, max = 64))]
    pub path: String,
    /// Proposed values in provider order.
    #[eserde(compat)]
    #[validate(length(min = 1, max = 32))]
    pub values: Vec<Untrusted>,
}
/// One explicit provider adapter: identity, capability, and transport.
///
/// No registry or automatic selection exists; the caller constructs the
/// adapter it was told to use.
#[derive(Clone, Debug)]
pub struct ProviderAdapter<T> {
    capability: InferenceCapability,
    identity: ProviderIdentity,
    transport: T,
}
/// Provider and model identity.
#[derive(Clone, Debug, eserde::Deserialize, Eq, PartialEq, Serialize, Validate)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct ProviderIdentity {
    /// Model name as the provider reports it.
    #[validate(length(min = 1, max = 256))]
    pub model: String,
    /// Provider name.
    #[validate(length(min = 1, max = 128))]
    pub provider: String,
    /// Model revision or digest, when the provider exposes one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[validate(length(min = 1, max = 256))]
    pub revision: Option<String>,
}
/// A proposal that failed validation; its text is not retained.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Rejection {
    /// Field the proposal was for.
    pub path: String,
    /// Rule the proposal broke.
    pub reason: String,
}
/// One field the provider is asked to propose.
#[derive(Clone, Debug, eserde::Deserialize, Eq, PartialEq, Serialize, Validate)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct RequestedField {
    /// Canonical RAD field path, as accepted by deterministic extraction.
    #[validate(length(min = 1, max = 64))]
    pub path: String,
}
/// Retrieved source identity for provenance.
#[derive(Clone, Debug, eserde::Deserialize, Eq, PartialEq, Serialize, Validate)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct SourceProvenance {
    /// Lowercase hexadecimal SHA-256 of the original response body.
    #[validate(length(min = 64, max = 64))]
    pub content_sha256: String,
    /// URI that supplied the body after redirects.
    #[validate(length(min = 1, max = 2048))]
    pub final_uri: String,
    /// Time the body was retrieved.
    #[eserde(compat)]
    pub retrieved_at: Timestamp,
    /// URI the caller requested.
    #[validate(length(min = 1, max = 2048))]
    pub uri: String,
}
impl Field {
    /// Check values against this field's research activity schema rules.
    ///
    /// # Errors
    /// Reports the first broken rule. The message never quotes a value.
    pub fn check(self, values: &[String]) -> Result<(), Report> {
        let first = values.first().cloned().unwrap_or_default();
        let list = values.to_vec();
        let mut sections = Sections::init().build();
        let mut activity = ResearchActivity::init().build();
        match self {
            | Self::Achievement => sections.achievement = Some(list),
            | Self::Approach => sections.approach = list,
            | Self::Capabilities => sections.capabilities = Some(list),
            | Self::Challenge => sections.challenge = first,
            | Self::Impact => sections.impact = list,
            | Self::Mission => sections.mission = first,
            | Self::Subtitle => activity.subtitle = Some(first),
            | Self::Title => activity.title = first,
        }
        activity.sections = Some(sections);
        let path = self.path();
        let report = activity.validate().err().unwrap_or_default();
        let broken = report.iter().find(|issue| issue.path.starts_with(path));
        if values.iter().any(|value| value.chars().any(char::is_control)) {
            Err(eyre!("{path} contains control characters"))
        } else {
            broken.map_or(Ok(()), |issue| Err(eyre!("{path} is invalid — {}", issue.error)))
        }
    }
}
impl InferenceRequest {
    /// Check the contract rules that field attributes cannot express.
    ///
    /// # Errors
    /// Rejects attribute violations, another version, unsupported or repeated
    /// fields, oversized content, and a content digest that is not lowercase hex.
    pub fn checked(self) -> Result<Self, Report> {
        let fields = self.fields.iter().map(|field| field.path.parse::<Field>()).collect::<Result<Vec<_>, _>>();
        let distinct = fields
            .as_ref()
            .is_ok_and(|fields| fields.iter().collect::<BTreeSet<_>>().len() == fields.len());
        let digest = self.source.content_sha256.bytes().all(|byte| matches!(byte, b'0'..=b'9' | b'a'..=b'f'));
        match (self.validate(), fields) {
            | (Err(why), _) => Err(eyre!("Invalid gather inference request — {why}")),
            | (Ok(()), Err(why)) => Err(why),
            | (Ok(()), Ok(_)) if !distinct => Err(eyre!("Gather inference fields must be distinct")),
            | (Ok(()), Ok(_)) if self.version != INFERENCE_CONTRACT_VERSION => Err(eyre!("Unsupported gather inference contract version")),
            | (Ok(()), Ok(_)) if self.content.len() > MAX_INFERENCE_CONTENT_BYTES => Err(eyre!("Gather inference content is too large")),
            | (Ok(()), Ok(_)) if !digest => Err(eyre!("Gather inference content digest must be lowercase hexadecimal")),
            | (Ok(()), Ok(_)) => Ok(self),
        }
    }
    /// Return the requested fields, in caller order.
    pub fn field_set(&self) -> Vec<Field> {
        self.fields.iter().filter_map(|field| field.path.parse().ok()).collect()
    }
    /// Cache and response identity over every serialized input.
    ///
    /// Any change to content, source, fields, provider, prompt, parameters,
    /// limits, or version changes the fingerprint.
    pub fn fingerprint(&self) -> String {
        let canonical = serde_json::to_vec(self).unwrap_or_default();
        Fingerprint::from_entries([("acorn.gather.inference.request", canonical)]).to_string()
    }
    /// Parse and check a request.
    ///
    /// # Errors
    /// Rejects malformed JSON, unknown fields, and any [`checked`](Self::checked) violation.
    pub fn parse(json: &str) -> Result<Self, Report> {
        eserde::json::from_str::<Self>(json)
            .map_err(|errors| eyre!("Invalid gather inference request — {} error(s)", errors.iter().count()))
            .and_then(Self::checked)
    }
}
impl InferenceResponse {
    fn matches(&self, request: &InferenceRequest) -> Result<(), Report> {
        let requested = request.field_set();
        let paths = self.proposals.iter().map(|proposal| proposal.path.as_str()).collect::<BTreeSet<_>>();
        let proposed = self
            .proposals
            .iter()
            .map(|proposal| proposal.path.parse::<Field>().ok())
            .collect::<Option<Vec<_>>>();
        let oversized = self
            .proposals
            .iter()
            .flat_map(|proposal| proposal.values.iter())
            .any(|value| value.satisfies(|text| text.len() > MAX_PROPOSAL_VALUE_BYTES));
        let ambiguous = proposed
            .iter()
            .flatten()
            .zip(&self.proposals)
            .any(|(field, proposal)| field.cardinality() == Cardinality::One && proposal.values.len() > 1);
        let exclusive = self.proposals.is_empty() != self.refusal.is_none();
        if self.version != INFERENCE_CONTRACT_VERSION {
            Err(eyre!("Unsupported gather inference contract version"))
        } else if self.request_fingerprint != request.fingerprint() {
            Err(eyre!("Gather inference response answers a different request"))
        } else if self.provider != request.provider {
            Err(eyre!("Gather inference response came from a different provider or model"))
        } else if !exclusive {
            Err(eyre!("Gather inference response must contain either proposals or a refusal"))
        } else if paths.len() != self.proposals.len() {
            Err(eyre!("Gather inference proposals must have distinct fields"))
        } else if !proposed.is_some_and(|fields| fields.iter().all(|field| requested.contains(field))) {
            Err(eyre!("Gather inference proposed a field that was not requested"))
        } else if ambiguous {
            Err(eyre!("Gather inference proposed several values for a scalar field"))
        } else if oversized {
            Err(eyre!("Gather inference proposal value exceeds {MAX_PROPOSAL_VALUE_BYTES} bytes"))
        } else {
            Ok(())
        }
    }
    /// Parse a response and check it against the request it answers.
    ///
    /// Diagnostics report counts and rule names only; they never quote response text.
    ///
    /// # Errors
    /// Rejects a response over the request's byte limit, malformed JSON,
    /// unknown fields, another version, fingerprint or provider, proposals for
    /// unrequested or repeated fields, a scalar field with several values,
    /// an oversized value, and a response with both or neither of proposals and refusal.
    pub fn parse(json: &str, request: &InferenceRequest) -> Result<Self, Report> {
        if json.len() > request.limits.max_response_bytes {
            Err(eyre!("Gather inference response exceeds {} bytes", request.limits.max_response_bytes))
        } else {
            eserde::json::from_str::<Self>(json)
                .map_err(|errors| eyre!("Malformed gather inference response — {} error(s)", errors.iter().count()))
                .and_then(|response| {
                    response
                        .validate()
                        .map(|()| response)
                        .map_err(|_| eyre!("Gather inference response violates field limits"))
                })
                .and_then(|response| response.matches(request).map(|()| response))
        }
    }
    /// Return the requested fields this response proposes values for.
    pub fn proposed_fields(&self) -> Vec<Field> {
        self.proposals.iter().filter_map(|proposal| proposal.path.parse().ok()).collect()
    }
}
impl Proposal {
    /// Release proposed text only when it passes the field's shape and schema checks.
    pub(in crate::io) fn accept(self) -> Result<(Field, Vec<String>), Report> {
        let Self { path, values, .. } = self;
        path.parse::<Field>().and_then(|field| {
            values
                .into_iter()
                .map(|value: Untrusted| value.verify(|text| Ok::<_, Report>(text.collapse_whitespace())))
                .collect::<Result<Vec<_>, _>>()
                .and_then(|texts| {
                    let distinct = texts.into_iter().filter(|text| !text.is_empty()).fold(Vec::new(), |mut kept, text| {
                        if !kept.contains(&text) {
                            kept.push(text);
                        }
                        kept
                    });
                    if distinct.is_empty() {
                        Err(eyre!("{path} proposal is empty"))
                    } else {
                        field.check(&distinct).map(|()| (field, distinct))
                    }
                })
        })
    }
}
impl<T: InferenceTransport> ProviderAdapter<T> {
    fn accept(answer: &str, request: &InferenceRequest) -> Result<InferenceResponse, InferenceError> {
        if answer.len() > request.limits.max_response_bytes {
            Err(InferenceError::Oversized)
        } else {
            match InferenceResponse::parse(answer, request) {
                | Ok(response) => match response.refusal {
                    | Some(reason) => Err(InferenceError::Refused(reason)),
                    | None => Ok(response),
                },
                | Err(_) => Err(InferenceError::Malformed),
            }
        }
    }
    /// Return what this adapter can serve.
    pub const fn capability(&self) -> &InferenceCapability {
        &self.capability
    }
    /// Return the provider and model this adapter answers as.
    pub const fn identity(&self) -> &ProviderIdentity {
        &self.identity
    }
    /// Request proposals; finish early when `cancel` completes.
    ///
    /// The transport is not called unless the request passes its contract
    /// check and matches this adapter's identity and capability.
    ///
    /// # Errors
    /// Returns [`InferenceError`] for an invalid or unsupported request,
    /// cancellation, timeout, transport failure, an oversized or malformed
    /// response, or a refusal. No partial proposals are returned.
    pub async fn infer(&self, request: &InferenceRequest, cancel: impl Future<Output = ()>) -> Result<InferenceResponse, InferenceError> {
        let checked = request.clone().checked().map_err(|_| InferenceError::InvalidRequest);
        let supported = request.provider == self.identity
            && request.content.len() <= self.capability.max_content_bytes
            && request.field_set().iter().all(|field| self.capability.fields.contains(field));
        match checked {
            | Ok(_) if !supported => Err(InferenceError::Unsupported),
            | Ok(checked) => match serde_json::to_string(&checked) {
                | Ok(json) => {
                    let limit = Duration::from_millis(checked.limits.timeout_millis);
                    let call = Box::pin(timeout(limit, self.transport.send(json)));
                    match select(call, Box::pin(cancel)).await {
                        | Either::Left((Ok(Ok(answer)), _)) => Self::accept(&answer, &checked),
                        | Either::Left((Ok(Err(_)), _)) => Err(InferenceError::Provider),
                        | Either::Left((Err(_), _)) => Err(InferenceError::TimedOut),
                        | Either::Right(((), _)) => Err(InferenceError::Cancelled),
                    }
                }
                | Err(_) => Err(InferenceError::InvalidRequest),
            },
            | Err(why) => Err(why),
        }
    }
    /// Create the adapter for one provider and model.
    pub const fn new(identity: ProviderIdentity, capability: InferenceCapability, transport: T) -> Self {
        Self {
            capability,
            identity,
            transport,
        }
    }
}

#[cfg(test)]
mod tests;
