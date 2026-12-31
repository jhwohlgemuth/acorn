//! Asks one configured model about text fields that deterministic enrichment left empty.
//!
//! [`ProposalPass::run`] takes a finished [`EnrichmentReport`] and returns it unchanged beside an [`Assistance`].
//! The model receives field paths and one source document.
//! It does not receive the research activity or the report.
//! A proposal is kept only when it passes the schema check and the document supports it, and its text stays [`Untrusted`] until a person accepts it.
use super::planner::{CapabilityRunner, EnrichmentPlan, EnrichmentReport, NextAction, SkipReason, StepOutcome, UnresolvedReason};
use super::Enrich;
use crate::io::document::SourceDocument;
use crate::io::fingerprint::Fingerprint;
use crate::io::gather::extraction::Field;
use crate::io::gather::inference::{
    InferenceLimits, InferenceParameters, InferenceRequest, InferenceResponse, InferenceTransport, PromptRevision, Proposal, ProviderAdapter,
    ProviderIdentity, Rejection, RequestedField, SourceProvenance, INFERENCE_CONTRACT_VERSION, MAX_INFERENCE_CONTENT_BYTES,
};
use crate::io::workflow::EnrichmentResult;
use crate::io::ApiResult;
use crate::util::constants::app::MAX_DOCUMENT_BYTES;
use crate::util::constants::enrichment::MIN_EXCERPT_WORDS;
use acorn_core::{util::StringConversion, Location, Untrusted};
use acorn_host::terminal::escape_controls;
use acorn_schema::standard::rads::ResearchActivity;
use async_trait::async_trait;
use color_eyre::eyre::eyre;
use core::fmt;
use core::future::{pending, Future};
use data_encoding::HEXLOWER;
use jiff::Timestamp;
use ring::digest::{digest, SHA256};
use serde::Serialize;
use std::fs::File;
use std::io::Read;
use std::path::Path;

/// What an agent added to a report.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum Assistance {
    /// The model answered. Each proposal still needs review.
    Answered(Box<ProposalAnswer>),
    /// No unresolved field is eligible, so no model was asked.
    NotNeeded,
    /// The caller supplied no agent.
    NotRequested,
    /// No answer could be used. The report is complete without one.
    Unavailable(Unavailability),
}
/// How far the source document supports a proposal. The model never states this itself.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum Confidence {
    /// Every proposed value is in the document.
    Quoted,
    /// The value is a paraphrase and its excerpt is in the document.
    Supported,
}
/// Why no answer could be used.
#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum Unavailability {
    /// The caller supplied no source document.
    NoDocument,
    /// The enrichment plan was offline.
    Offline,
    /// The request failed, was cancelled or was refused, or its answer broke the contract. The message holds no model or source text.
    Request(String),
}
/// Enriches a research activity for a workflow, with an optional agent pass after the plan.
pub struct AssistedPlan<T> {
    /// Configured model and the document it may use. Without it, no model is asked.
    pub agent: Option<(ProposalPass<T>, EvidenceDocument)>,
    /// Deterministic steps, which always run first.
    pub plan: EnrichmentPlan,
    /// Runs the steps of the plan.
    pub runner: Box<dyn CapabilityRunner>,
}
/// A deterministic report beside what an agent added.
#[derive(Clone, Debug, Serialize)]
pub struct AssistedReport {
    /// Proposals, or why there are none.
    pub assistance: Assistance,
    /// Deterministic report, which is the same with and without an agent.
    pub report: EnrichmentReport,
}
/// Source text that a model may use, already bounded by the caller.
#[derive(Clone, Debug, PartialEq)]
pub struct EvidenceDocument {
    /// Readable text, without markup.
    pub content: String,
    /// Where and when the document was retrieved.
    pub source: SourceProvenance,
}
/// One value for a person to review.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct FieldProposal {
    /// How far the document supports the value.
    pub confidence: Confidence,
    /// Passage of the document that the model gave as evidence, when the document contains it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub excerpt: Option<Untrusted>,
    /// Path of the empty field.
    pub path: String,
    /// Proposed text.
    pub values: Vec<Untrusted>,
}
/// Proposals from one answer, with everything needed to trace them.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ProposalAnswer {
    /// Proposals that passed the schema check and that the document supports.
    pub proposals: Vec<FieldProposal>,
    /// Request that was answered.
    pub provenance: ProposalProvenance,
    /// Proposals that were dropped, without their text.
    pub rejected: Vec<Rejection>,
    /// Document that the model received.
    pub source: SourceProvenance,
}
/// Asks one provider about eligible unresolved fields.
///
/// The caller constructs the adapter. No model is chosen here.
#[derive(Clone, Debug)]
pub struct ProposalPass<T> {
    adapter: ProviderAdapter<T>,
    limits: InferenceLimits,
    parameters: InferenceParameters,
}
/// Identity of a request and its answer.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ProposalProvenance {
    /// Response limits sent with the request.
    pub limits: InferenceLimits,
    /// Generation parameters sent with the request.
    pub parameters: InferenceParameters,
    /// Prompt template and its revision.
    pub prompt: PromptRevision,
    /// Provider and model that answered.
    pub provider: ProviderIdentity,
    /// Digest of the request.
    pub request_fingerprint: String,
    /// Digest of the answer.
    pub response_fingerprint: String,
}
impl AssistedReport {
    /// Return what a person can do next.
    pub fn next_actions(&self) -> Vec<NextAction> {
        let has_proposals = matches!(&self.assistance, Assistance::Answered(answer) if !answer.proposals.is_empty());
        let review = has_proposals.then_some(NextAction::ReviewProposals);
        let remaining = self.report.next_actions();
        let is_open = |action: &NextAction| !has_proposals || *action != NextAction::RequestProposals;
        review.into_iter().chain(remaining.into_iter().filter(is_open)).collect()
    }
}
/// Text for a person, with a heading for each part that has something to show.
///
/// Control characters are escaped, and each entry stays on one line.
impl fmt::Display for AssistedReport {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        let Self { assistance, report } = self;
        let steps = || report.steps.iter();
        let applied = steps().filter(|step| step.outcome == StepOutcome::Applied);
        let not_run = steps().filter_map(|step| match step.outcome {
            | StepOutcome::Rejected => Some(format!("{}: its result was dropped", step.capability)),
            | StepOutcome::Skipped(SkipReason::Cancelled) => Some(format!("{}: cancelled", step.capability)),
            | StepOutcome::Skipped(SkipReason::MissingInput) => Some(format!("{}: nothing to look up", step.capability)),
            | StepOutcome::Skipped(SkipReason::Offline) => Some(format!("{}: needs network access", step.capability)),
            | StepOutcome::Applied | StepOutcome::Failed | StepOutcome::Unchanged => None,
        });
        let choices = report.decisions.iter();
        let missing = report.unresolved.iter().filter(|field| field.reason == UnresolvedReason::Missing);
        let sections = [
            (
                "Added or changed",
                applied.map(|step| format!("{}: {}", step.capability, step.changed.join(", "))).collect(),
            ),
            ("Conflicts, with your values kept", report.conflicts().map(str::to_owned).collect()),
            ("Failed lookups", report.failures().map(str::to_owned).collect()),
            ("Not used", not_run.collect()),
            (
                "Choices",
                choices
                    .map(|choice| format!("{}: {} ({} candidates)", choice.field, choice.reason, choice.candidates.len()))
                    .collect(),
            ),
            ("Invalid values", report.invalid.clone()),
            ("Still empty", missing.map(|field| field.path.clone()).collect()),
            (
                "Proposals from a model, not saved unless you accept them",
                assistance.proposals().iter().map(ToString::to_string).collect(),
            ),
            ("Model", assistance.notes()),
            ("Next steps", self.next_actions().iter().map(ToString::to_string).collect::<Vec<_>>()),
        ];
        sections
            .iter()
            .filter(|(_, entries)| !entries.is_empty())
            .try_for_each(|(title, entries)| {
                writeln!(formatter, "{title}:").and_then(|()| {
                    let mut lines = entries.iter().map(|entry| escape_controls(&entry.collapse_whitespace()));
                    lines.try_for_each(|line| writeln!(formatter, "  - {line}"))
                })
            })
    }
}
impl Assistance {
    /// Describe who answered, what was dropped, or why there is no answer.
    fn notes(&self) -> Vec<String> {
        match self {
            | Self::Answered(answer) => {
                let ProviderIdentity { model, provider, .. } = &answer.provenance.provider;
                let dropped = answer
                    .rejected
                    .iter()
                    .map(|rejection| format!("Dropped a proposal: {}", rejection.reason));
                let answered = format!("{provider} answered with {model}, using {}", answer.source.final_uri);
                [answered].into_iter().chain(dropped).collect()
            }
            | Self::NotNeeded => vec!["Not asked, because no field that it may fill is empty".to_owned()],
            | Self::NotRequested => Vec::new(),
            | Self::Unavailable(Unavailability::NoDocument) => vec!["Not asked, because there is no source document".to_owned()],
            | Self::Unavailable(Unavailability::Offline) => vec!["Not asked, because the run is offline".to_owned()],
            | Self::Unavailable(Unavailability::Request(why)) => vec![format!("No usable answer: {why}")],
        }
    }
    /// Return the proposals that a person can review.
    pub fn proposals(&self) -> &[FieldProposal] {
        match self {
            | Self::Answered(answer) => &answer.proposals,
            | Self::NotNeeded | Self::NotRequested | Self::Unavailable(_) => &[],
        }
    }
}
#[async_trait]
impl<T: InferenceTransport> Enrich<(Location, ResearchActivity)> for AssistedPlan<T> {
    type Output = ApiResult<EnrichmentResult<ResearchActivity>>;
    /// Run the plan and then the agent. An agent that cannot answer does not make this fail.
    async fn enrich(&self, (source, data): (Location, ResearchActivity)) -> Self::Output {
        let report = self.plan.run(self.runner.as_ref(), &source, data, pending()).await;
        let assisted = match &self.agent {
            | Some((pass, document)) => pass.run(report, Some(document), pending()).await,
            | None => AssistedReport::from(report),
        };
        let AssistedReport { report, .. } = &assisted;
        Ok(EnrichmentResult {
            data: report.data.clone(),
            conflicts: report.conflicts().map(str::to_owned).collect(),
            decisions: report.decisions.clone(),
            failures: report.failures().map(str::to_owned).collect(),
            report: Some(Box::new(assisted)),
        })
    }
}
impl EvidenceDocument {
    /// Read a text, PDF or office document. Text formats such as Markdown and HTML stay as they are. Only the file name is kept, so that a model does not learn where it is.
    pub fn from_path(path: &Path) -> ApiResult<Self> {
        let shown = path.display();
        let name = path.file_name().map(|file| file.to_string_lossy().into_owned()).unwrap_or_default();
        let limit = u64::try_from(MAX_DOCUMENT_BYTES).unwrap_or(u64::MAX).saturating_add(1);
        let read = File::open(path).and_then(|file| {
            let mut bytes = Vec::new();
            file.take(limit).read_to_end(&mut bytes).map(|_| bytes)
        });
        read.map_err(|why| eyre!("Cannot read the source document {shown} — {why}"))
            .and_then(|bytes| match bytes.len() > MAX_DOCUMENT_BYTES {
                | true => Err(eyre!("The source document {shown} is larger than {MAX_DOCUMENT_BYTES} bytes")),
                | false => {
                    let digest = HEXLOWER.encode(digest(&SHA256, &bytes).as_ref());
                    SourceDocument::from_bytes(&bytes, &name).map(|document| (digest, document.content))
                }
            })
            .and_then(|(content_sha256, content)| {
                let length = content.len();
                let source = SourceProvenance {
                    content_sha256,
                    final_uri: name.clone(),
                    retrieved_at: Timestamp::now(),
                    uri: name,
                };
                match (content.trim().is_empty(), length > MAX_INFERENCE_CONTENT_BYTES) {
                    | (true, _) => Err(eyre!("The source document {shown} has no text")),
                    | (false, true) => {
                        let limit = MAX_INFERENCE_CONTENT_BYTES;
                        Err(eyre!("{shown} has {length} bytes of text, over the limit of {limit}"))
                    }
                    | (false, false) => Ok(Self { content, source }),
                }
            })
    }
    /// Keep a proposal that passes the schema check and that this document supports.
    fn judge(&self, proposal: Proposal) -> Result<FieldProposal, Rejection> {
        let Proposal { evidence, path, .. } = proposal.clone();
        let text = self.content.collapse_whitespace();
        let supports = |given: &String| {
            let passage = given.collapse_whitespace();
            passage.split(' ').count() >= MIN_EXCERPT_WORDS && has_passage(&text, &passage)
        };
        let excerpt = evidence.filter(|given| given.satisfies(supports));
        let accepted = proposal.accept().map_err(|why| why.to_string()).and_then(|(_, values)| {
            let is_quoted = values.iter().all(|value| has_passage(&text, value));
            match (is_quoted, excerpt.is_some()) {
                | (true, _) => Ok((Confidence::Quoted, values)),
                | (false, true) => Ok((Confidence::Supported, values)),
                | (false, false) => Err(format!("{path} proposal is not supported by the source document")),
            }
        });
        match accepted {
            | Ok((confidence, texts)) => {
                let values = texts.into_iter().map(Untrusted::new).collect();
                Ok(FieldProposal {
                    confidence,
                    excerpt,
                    path,
                    values,
                })
            }
            | Err(reason) => Err(Rejection { path, reason }),
        }
    }
}
impl fmt::Display for Confidence {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(match self {
            | Self::Quoted => "quoted from the document",
            | Self::Supported => "paraphrased from the document",
        })
    }
}
/// The path, the proposed text, and how the document supports it, without terminal control sequences.
impl fmt::Display for FieldProposal {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        let Self {
            confidence,
            excerpt,
            path,
            values,
        } = self;
        let texts = values
            .iter()
            .map(|value| format!("\"{}\"", value.terminal().to_string().collapse_whitespace()))
            .collect::<Vec<_>>()
            .join("; ");
        write!(formatter, "{path}: {texts} ({confidence})").and_then(|()| match excerpt {
            | Some(excerpt) => write!(formatter, ", from \"{}\"", excerpt.terminal().to_string().collapse_whitespace()),
            | None => Ok(()),
        })
    }
}
impl FieldProposal {
    /// Release the values that a person accepted, after checking them against the schema of the field again.
    pub(in crate::io) fn accept(self) -> ApiResult<(Field, Vec<String>)> {
        let Self { excerpt, path, values, .. } = self;
        Proposal {
            evidence: excerpt,
            path,
            values,
        }
        .accept()
    }
}
impl From<EnrichmentReport> for AssistedReport {
    /// Complete a run without an agent.
    fn from(report: EnrichmentReport) -> Self {
        Self {
            assistance: Assistance::NotRequested,
            report,
        }
    }
}
impl ProposalAnswer {
    fn new(document: &EvidenceDocument, request: &InferenceRequest, response: InferenceResponse) -> Self {
        let response_fingerprint = Fingerprint::from_bytes(serde_json::to_vec(&response).unwrap_or_default()).to_string();
        let judged = response.proposals.into_iter().map(|proposal| document.judge(proposal));
        let (kept, dropped): (Vec<_>, Vec<_>) = judged.partition(Result::is_ok);
        let provenance = ProposalProvenance {
            limits: request.limits,
            parameters: request.parameters.clone(),
            prompt: request.prompt.clone(),
            provider: response.provider,
            request_fingerprint: response.request_fingerprint,
            response_fingerprint,
        };
        Self {
            proposals: kept.into_iter().filter_map(Result::ok).collect(),
            provenance,
            rejected: dropped.into_iter().filter_map(Result::err).collect(),
            source: document.source.clone(),
        }
    }
}
impl<T: InferenceTransport> ProposalPass<T> {
    /// Ask through one adapter that the caller configured.
    pub const fn new(adapter: ProviderAdapter<T>, parameters: InferenceParameters, limits: InferenceLimits) -> Self {
        Self { adapter, limits, parameters }
    }
    fn request(&self, fields: &[Field], document: &EvidenceDocument) -> InferenceRequest {
        let requested = fields.iter().map(|field| RequestedField {
            path: field.path().to_owned(),
        });
        InferenceRequest {
            content: document.content.clone(),
            fields: requested.collect(),
            limits: self.limits,
            parameters: self.parameters.clone(),
            prompt: PromptRevision::with_evidence(),
            provider: self.adapter.identity().clone(),
            source: document.source.clone(),
            version: INFERENCE_CONTRACT_VERSION,
        }
    }
    /// Add proposals for the eligible fields of a finished report; finish early when `cancel` completes.
    ///
    /// No model is asked when the report has no eligible field, the plan was offline or there is no document.
    /// The report is returned unchanged in every case.
    pub async fn run(&self, report: EnrichmentReport, document: Option<&EvidenceDocument>, cancel: impl Future<Output = ()>) -> AssistedReport {
        let fields = report.eligible_fields();
        let assistance = match document {
            | _ if fields.is_empty() => Assistance::NotNeeded,
            | _ if report.offline => Assistance::Unavailable(Unavailability::Offline),
            | None => Assistance::Unavailable(Unavailability::NoDocument),
            | Some(document) => {
                let request = self.request(&fields, document);
                match self.adapter.infer(&request, cancel).await {
                    | Ok(response) => Assistance::Answered(Box::new(ProposalAnswer::new(document, &request, response))),
                    | Err(why) => Assistance::Unavailable(Unavailability::Request(why.to_string())),
                }
            }
        };
        AssistedReport { assistance, report }
    }
}
/// Whether a passage is in the text as whole words.
fn has_passage(text: &str, passage: &str) -> bool {
    text.match_indices(passage).any(|(start, found)| {
        let before = text.get(..start).unwrap_or_default();
        let after = text.get(start..).and_then(|rest| rest.strip_prefix(found)).unwrap_or_default();
        !before.ends_with(char::is_alphanumeric) && !after.starts_with(char::is_alphanumeric)
    })
}

#[cfg(test)]
mod tests;
