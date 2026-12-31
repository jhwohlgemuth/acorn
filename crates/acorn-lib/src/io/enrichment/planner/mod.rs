//! Plans and runs the deterministic part of enrichment.
//!
//! An [`EnrichmentPlan`] holds the selected capabilities in their fixed order.
//! Running it gives an [`EnrichmentReport`] that lists what each step changed, what conflicts, and which goals still have no value.
//! No plan can contain a model. The [capability contract] defines the order, outcomes and evidence.
//!
//! [capability contract]: https://code.ornl.gov/research-enablement/acorn/-/blob/main/crates/acorn-lib/src/io/enrichment/capability-contract.md
use super::{vocabulary_decisions, Enrich, Pipeline};
use crate::io::fingerprint::Fingerprint;
use crate::io::gather::extraction::Field;
use crate::io::workflow::{EnrichmentDecision, EnrichmentOrigin, EnrichmentResult};
use crate::io::ApiResult;
use crate::util::constants::enrichment::{
    CITEAS_CAPABILITY, DEFAULT_GOALS, ENRICHMENT_CONTRACT_VERSION, NESTED_FIELDS, OPENALEX_CAPABILITY, ORCID_CAPABILITY, OSTI_CAPABILITY,
    PROVENANCE_FIELD, ROR_CAPABILITY, VOCABULARY_CAPABILITY,
};
use acorn_core::util::SemanticVersion;
use acorn_core::Location;
use acorn_schema::enrichment::Provider;
use acorn_schema::standard::rads::ResearchActivity;
use acorn_schema::validation::Validate;
use acorn_schema::vocabulary::VocabularyFuzzyMode;
use async_trait::async_trait;
use color_eyre::eyre::eyre;
use core::fmt;
use core::future::Future;
use futures::future::{select, BoxFuture, Either, FutureExt, Shared};
use futures::stream::{self, StreamExt};
use itertools::Itertools;
use serde::Serialize;
use serde_json::Value;
use serde_with::{As, DisplayFromStr};
use strum::{Display, IntoEnumIterator};

/// Completes when the caller cancels a run.
type Stop<'a> = Shared<BoxFuture<'a, ()>>;
/// Runs one capability on a research activity.
///
/// The planner owns order, conflicts and cancellation. A runner only calls the capability, and takes every setting that can change a result from the plan.
#[async_trait]
pub trait CapabilityRunner: Send + Sync {
    /// Return the activity after the capability, with the conflicts, choices and failures it met.
    async fn run(
        &self,
        capability: Capability,
        plan: &EnrichmentPlan,
        source: &Location,
        data: ResearchActivity,
    ) -> ApiResult<EnrichmentResult<ResearchActivity>>;
}
/// One deterministic enrichment step.
#[derive(Clone, Copy, Debug, Display, Eq, PartialEq, Serialize)]
#[serde(into = "String")]
#[strum(serialize_all = "lowercase")]
pub enum Capability {
    /// Resolve terms against the embedded controlled vocabularies.
    Vocabulary,
    /// Look the activity up at one provider.
    #[strum(transparent)]
    Provider(Provider),
}
/// What a capability spends when it runs.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum Cost {
    /// Uses no network.
    Local,
    /// Sends a bounded number of requests to the provider.
    Requests,
}
/// What a capability's values rest on, from strongest to weakest.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum EvidenceStrength {
    /// The provider record has the exact identifier that was looked up.
    Identifier,
    /// One provider record matches a name and its context without ambiguity.
    Match,
    /// An embedded vocabulary contains the term.
    Vocabulary,
}
/// Something a person can do about an enrichment result. It describes a choice and is never a command.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum NextAction {
    /// Choose between the candidates of a field.
    ChooseCandidates,
    /// Correct values that break the schema.
    CorrectValues,
    /// Fill fields that no capability could fill.
    FillFields,
    /// Ask a configured agent for proposals.
    RequestProposals,
    /// Compare authored values with the provider values that contradict them.
    ResolveConflicts,
    /// Run the providers that failed again.
    RetryProviders,
    /// Accept or decline the proposals of an agent.
    ReviewProposals,
    /// Run the skipped providers with network access.
    RunOnline,
}
/// Why a step did not run.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum SkipReason {
    /// The caller cancelled the run.
    Cancelled,
    /// Every input of the capability is empty.
    MissingInput,
    /// The capability needs the network and the plan is offline.
    Offline,
}
/// How a step ended.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum StepOutcome {
    /// The step changed the fields it lists.
    Applied,
    /// The step could not finish and its input was kept.
    Failed,
    /// The step would have changed a value it received, so its result was dropped.
    Rejected,
    /// The step did not run.
    Skipped(SkipReason),
    /// The step had nothing to add.
    Unchanged,
}
/// Why a field still needs attention.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum UnresolvedReason {
    /// Several candidates fit.
    Ambiguous,
    /// The field has no value.
    Missing,
}
/// Fixed description of a capability.
#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CapabilityProfile {
    /// What a run spends. Only [`Cost::Local`] works offline.
    pub cost: Cost,
    /// Environment variable of the optional credential.
    pub credential: Option<&'static str>,
    /// Fields that the capability reads.
    pub inputs: &'static [&'static str],
    /// Fields that the capability may change.
    pub outputs: &'static [&'static str],
    /// What the values rest on.
    pub strength: EvidenceStrength,
    /// Raised when the same input can give a different result.
    #[serde(serialize_with = "As::<DisplayFromStr>::serialize")]
    pub version: SemanticVersion,
}
/// Selected capabilities in their fixed order, with the goals of the caller.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct EnrichmentPlan {
    capabilities: Vec<Capability>,
    fuzzy: VocabularyFuzzyMode,
    goals: Vec<String>,
    offline: bool,
}
/// Result of the deterministic part of enrichment.
#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct EnrichmentReport {
    /// Version of the capability contract.
    #[serde(serialize_with = "As::<DisplayFromStr>::serialize")]
    pub contract_version: SemanticVersion,
    /// Activity after every applied step.
    pub data: ResearchActivity,
    /// Choices that only a person can make.
    pub decisions: Vec<EnrichmentDecision>,
    /// Digest of the input activity and the plan.
    pub input_fingerprint: String,
    /// Schema rules that the activity breaks.
    pub invalid: Vec<String>,
    /// Whether the plan was offline.
    pub offline: bool,
    /// What each capability did, in the order it ran.
    pub steps: Vec<StepReport>,
    /// Goals without a value and fields with several candidates.
    pub unresolved: Vec<UnresolvedField>,
}
/// Runs the embedded vocabularies and the live providers.
#[derive(Clone, Copy, Debug, Default)]
pub struct HostCapabilities;
/// Explicit choices for a plan.
#[derive(Clone, Debug, Default)]
pub struct PlanOptions {
    /// Capabilities to run. An empty list selects all of them.
    pub capabilities: Vec<Capability>,
    /// Matching policy of the controlled vocabularies.
    pub fuzzy: VocabularyFuzzyMode,
    /// Paths of the fields to fill. An empty list selects [`DEFAULT_GOALS`].
    pub goals: Vec<String>,
    /// Skip every capability that needs the network.
    pub offline: bool,
}
/// What one capability did.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct StepReport {
    /// Capability that ran.
    pub capability: Capability,
    /// Paths of the fields that changed.
    pub changed: Vec<String>,
    /// Contradictions that were left unchanged.
    pub conflicts: Vec<String>,
    /// Lookups that failed.
    pub failures: Vec<String>,
    /// How the step ended.
    pub outcome: StepOutcome,
    /// Version of the capability.
    #[serde(serialize_with = "As::<DisplayFromStr>::serialize")]
    pub version: SemanticVersion,
}
/// One field that still needs attention.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct UnresolvedField {
    /// Path of the field.
    pub path: String,
    /// Why it needs attention.
    pub reason: UnresolvedReason,
}
/// State carried from one step to the next.
struct Progress {
    data: ResearchActivity,
    decisions: Vec<EnrichmentDecision>,
    steps: Vec<StepReport>,
}
impl Capability {
    /// Return every capability in the order that plans use: the vocabularies, then each [`Provider`] as declared.
    pub fn all() -> impl Iterator<Item = Self> {
        [Self::Vocabulary].into_iter().chain(Provider::iter().map(Self::Provider))
    }
    /// Return the fixed description of this capability.
    pub const fn profile(self) -> CapabilityProfile {
        match self {
            | Self::Provider(Provider::CiteAs) => CITEAS_CAPABILITY,
            | Self::Provider(Provider::OpenAlex) => OPENALEX_CAPABILITY,
            | Self::Provider(Provider::Orcid) => ORCID_CAPABILITY,
            | Self::Provider(Provider::Osti) => OSTI_CAPABILITY,
            | Self::Provider(Provider::Ror) => ROR_CAPABILITY,
            | Self::Vocabulary => VOCABULARY_CAPABILITY,
        }
    }
}
#[async_trait]
impl CapabilityRunner for HostCapabilities {
    async fn run(
        &self,
        capability: Capability,
        plan: &EnrichmentPlan,
        source: &Location,
        data: ResearchActivity,
    ) -> ApiResult<EnrichmentResult<ResearchActivity>> {
        match capability {
            | Capability::Vocabulary => plan.resolve_terms(source, data),
            | Capability::Provider(provider) => Pipeline::new(vec![provider]).enrich((source.clone(), data)).await,
        }
    }
}
impl EnrichmentPlan {
    /// Return the capabilities in the order they run.
    pub fn capabilities(&self) -> &[Capability] {
        &self.capabilities
    }
    /// Return the paths of the fields to fill.
    pub fn goals(&self) -> &[String] {
        &self.goals
    }
    /// Make a plan. The order and repetition of the selected capabilities have no effect.
    pub fn new(options: PlanOptions) -> ApiResult<Self> {
        let PlanOptions {
            capabilities,
            fuzzy,
            goals,
            offline,
        } = options;
        let is_selected = |capability: &Capability| capabilities.is_empty() || capabilities.contains(capability);
        let is_known = |path: &str| {
            let is_output = Capability::all().any(|capability| capability.profile().outputs.contains(&path));
            is_output || path.parse::<Field>().is_ok()
        };
        match goals.iter().find(|path| !is_known(path)) {
            | Some(path) => Err(eyre!("{path} cannot be an enrichment goal")),
            | None => {
                let selected = Capability::all().filter(is_selected).collect();
                let defaults = DEFAULT_GOALS.iter().map(|field| field.path().to_string());
                let paths = match goals.is_empty() {
                    | true => defaults.collect(),
                    | false => goals.into_iter().unique().collect(),
                };
                Ok(Self {
                    capabilities: selected,
                    fuzzy,
                    goals: paths,
                    offline,
                })
            }
        }
    }
    /// Resolve terms, then read the result again, because dropping a repeated term moves the terms after it.
    fn resolve_terms(&self, source: &Location, data: ResearchActivity) -> ApiResult<EnrichmentResult<ResearchActivity>> {
        data.format_with_vocabulary_report(self.fuzzy)
            .and_then(|formatted| formatted.value.format_with_vocabulary_report(self.fuzzy))
            .map_err(|why| eyre!("Vocabulary lookup failed — {why}"))
            .and_then(|formatted| {
                vocabulary_decisions(source, &formatted.reports)
                    .map(|decisions| EnrichmentResult::builder().data(formatted.value).decisions(decisions).build())
            })
    }
    /// Run the plan. When `cancel` completes, the running step stops and the rest are skipped.
    ///
    /// The source is not written. A failed or rejected step leaves the activity as the step received it.
    pub async fn run(
        &self,
        runner: &dyn CapabilityRunner,
        source: &Location,
        data: ResearchActivity,
        cancel: impl Future<Output = ()> + Send,
    ) -> EnrichmentReport {
        let stop = cancel.boxed().shared();
        let plan = serde_json::to_vec(self).unwrap_or_default();
        let input = serde_json::to_vec(&data).unwrap_or_default();
        let input_fingerprint = Fingerprint::from_entries([("input", input), ("plan", plan)]).to_string();
        let start = Progress {
            data,
            decisions: Vec::new(),
            steps: Vec::new(),
        };
        let finished = stream::iter(self.capabilities.iter().copied())
            .fold(start, |progress, capability| {
                self.step(runner, source, capability, progress, stop.clone())
            })
            .await;
        let is_extended = finished
            .steps
            .iter()
            .any(|step| step.capability != Capability::Vocabulary && step.outcome == StepOutcome::Applied);
        let Progress { data, decisions, steps } = match is_extended && self.capabilities.contains(&Capability::Vocabulary) {
            | true => self.step(runner, source, Capability::Vocabulary, finished, stop).await,
            | false => finished,
        };
        let record = serde_json::to_value(&data).unwrap_or_default();
        let empty = self.goals.iter().filter(|path| is_blank(value_at(&record, path)));
        let missing = empty.map(|path| (path.clone(), UnresolvedReason::Missing));
        let ambiguous = decisions.iter().map(|decision| (decision.field.clone(), UnresolvedReason::Ambiguous));
        EnrichmentReport {
            contract_version: SemanticVersion::from(ENRICHMENT_CONTRACT_VERSION),
            input_fingerprint,
            invalid: data
                .validate()
                .err()
                .unwrap_or_default()
                .iter()
                .map(|issue| format!("{}: {}", issue.path, issue.error))
                .collect(),
            offline: self.offline,
            steps,
            unresolved: ambiguous
                .chain(missing)
                .unique_by(|(path, _)| path.clone())
                .map(|(path, reason)| UnresolvedField { path, reason })
                .collect(),
            data,
            decisions,
        }
    }
    /// Return why a capability would not run on this activity.
    pub fn skip_reason(&self, capability: Capability, data: &ResearchActivity) -> Option<SkipReason> {
        let CapabilityProfile { cost, inputs, .. } = capability.profile();
        let record = serde_json::to_value(data).unwrap_or_default();
        match cost {
            | Cost::Requests if self.offline => Some(SkipReason::Offline),
            | _ if inputs.iter().all(|path| is_blank(value_at(&record, path))) => Some(SkipReason::MissingInput),
            | _ => None,
        }
    }
    async fn step(&self, runner: &dyn CapabilityRunner, source: &Location, capability: Capability, progress: Progress, stop: Stop<'_>) -> Progress {
        let Progress { data, decisions, steps } = progress;
        let ran = match self.skip_reason(capability, &data) {
            | Some(reason) => Err(reason),
            | None => match select(stop, runner.run(capability, self, source, data.clone())).await {
                | Either::Left(_) => Err(SkipReason::Cancelled),
                | Either::Right((result, _)) => Ok(result),
            },
        };
        let report = StepReport {
            capability,
            changed: Vec::new(),
            conflicts: Vec::new(),
            failures: Vec::new(),
            outcome: StepOutcome::Unchanged,
            version: capability.profile().version,
        };
        let (data, found, report) = match ran {
            | Ok(Ok(result)) => report.settle(data, result),
            | Ok(Err(why)) => {
                let failures = vec![format!("{capability}: {why}")];
                let outcome = StepOutcome::Failed;
                (data, Vec::new(), StepReport { failures, outcome, ..report })
            }
            | Err(reason) => {
                let outcome = StepOutcome::Skipped(reason);
                (data, Vec::new(), StepReport { outcome, ..report })
            }
        };
        let is_accepted = matches!(report.outcome, StepOutcome::Applied | StepOutcome::Unchanged);
        let is_resolved = capability == Capability::Vocabulary && is_accepted;
        let is_current = |decision: &EnrichmentDecision| !is_resolved || !matches!(decision.origin, EnrichmentOrigin::Vocabulary(_));
        Progress {
            data,
            decisions: decisions.into_iter().filter(is_current).chain(found).collect(),
            steps: steps.into_iter().chain([report]).collect(),
        }
    }
}
impl EnrichmentReport {
    /// Return every contradiction in step order.
    pub fn conflicts(&self) -> impl Iterator<Item = &str> {
        self.steps.iter().flat_map(|step| step.conflicts.iter().map(String::as_str))
    }
    /// Return the empty text fields that an agent may propose values for.
    ///
    /// Identifiers, people, organizations, awards, dates and controlled terms are never included.
    pub fn eligible_fields(&self) -> Vec<Field> {
        self.unresolved
            .iter()
            .filter(|field| field.reason == UnresolvedReason::Missing)
            .filter_map(|field| field.path.parse().ok())
            .collect()
    }
    /// Return every failed lookup in step order.
    pub fn failures(&self) -> impl Iterator<Item = &str> {
        self.steps.iter().flat_map(|step| step.failures.iter().map(String::as_str))
    }
    /// Return what a person can do next.
    pub fn next_actions(&self) -> Vec<NextAction> {
        let is_missing = |field: &UnresolvedField| field.reason == UnresolvedReason::Missing;
        let is_offline = |step: &StepReport| step.outcome == StepOutcome::Skipped(SkipReason::Offline);
        [
            (self.conflicts().next().is_some(), NextAction::ResolveConflicts),
            (!self.decisions.is_empty(), NextAction::ChooseCandidates),
            (self.failures().next().is_some(), NextAction::RetryProviders),
            (self.steps.iter().any(is_offline), NextAction::RunOnline),
            (!self.invalid.is_empty(), NextAction::CorrectValues),
            (self.unresolved.iter().any(is_missing), NextAction::FillFields),
            (!self.offline && !self.eligible_fields().is_empty(), NextAction::RequestProposals),
        ]
        .into_iter()
        .filter_map(|(applies, action)| applies.then_some(action))
        .collect()
    }
}
impl fmt::Display for NextAction {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(match self {
            | Self::ChooseCandidates => "Choose between the listed candidates",
            | Self::CorrectValues => "Correct the invalid values",
            | Self::FillFields => "Fill the fields that are still empty",
            | Self::RequestProposals => "Ask a model for proposals from a source document",
            | Self::ResolveConflicts => "Compare your values with the ones that differ",
            | Self::RetryProviders => "Run the failed providers again",
            | Self::ReviewProposals => "Accept or decline the proposals",
            | Self::RunOnline => "Run the skipped providers with network access",
        })
    }
}
impl From<Capability> for String {
    fn from(capability: Capability) -> Self {
        capability.to_string()
    }
}
impl StepReport {
    /// Compare a result with what the step received, and drop it when a provider would replace a value.
    fn settle(self, data: ResearchActivity, result: EnrichmentResult<ResearchActivity>) -> (ResearchActivity, Vec<EnrichmentDecision>, Self) {
        let before = serde_json::to_value(&data).unwrap_or_default();
        let after = serde_json::to_value(&result.data).unwrap_or_default();
        let paths = field_paths(&before).chain(field_paths(&after)).unique().sorted().collect::<Vec<_>>();
        let is_changed = |path: &String| path != PROVENANCE_FIELD && value_at(&before, path) != value_at(&after, path);
        let is_lost = |path: &String| !is_retained(value_at(&before, path), value_at(&after, path));
        let may_replace = self.capability == Capability::Vocabulary;
        let changed = paths.iter().filter(|path| is_changed(path)).cloned().collect::<Vec<_>>();
        let lost = paths.iter().filter(|path| !may_replace && is_lost(path)).collect::<Vec<_>>();
        let outcome = match (lost.is_empty(), changed.is_empty(), result.failures.is_empty()) {
            | (false, _, _) => StepOutcome::Rejected,
            | (true, false, _) => StepOutcome::Applied,
            | (true, true, false) => StepOutcome::Failed,
            | (true, true, true) => StepOutcome::Unchanged,
        };
        let dropped = lost
            .iter()
            .map(|path| format!("{}: {path} keeps its value, which the provider would have replaced", self.capability));
        let conflicts = result.conflicts.into_iter().chain(dropped).collect();
        let report = Self {
            conflicts,
            failures: result.failures,
            outcome,
            ..self
        };
        match outcome {
            | StepOutcome::Rejected => (data, Vec::new(), report),
            | _ => (result.data, result.decisions, Self { changed, ..report }),
        }
    }
}
/// Paths of the fields in a record. The fields of the `contact`, `meta` and `sections` objects are listed one by one.
fn field_paths(record: &Value) -> impl Iterator<Item = String> + '_ {
    let fields = record.as_object().into_iter().flatten();
    fields.flat_map(|(name, value)| match (NESTED_FIELDS.contains(&name.as_str()), value) {
        | (true, Value::Object(nested)) => nested.keys().map(|key| format!("{name}.{key}")).collect(),
        | (true, _) => Vec::new(),
        | (false, _) => vec![name.clone()],
    })
}
/// Whether a value is absent or holds only blank text and empty lists.
pub(in crate::io) fn is_blank(value: Option<&Value>) -> bool {
    match value {
        | None | Some(Value::Null) => true,
        | Some(Value::String(text)) => text.trim().is_empty(),
        | Some(Value::Array(entries)) => entries.iter().all(|entry| is_blank(Some(entry))),
        | Some(Value::Object(fields)) => fields.values().all(|field| is_blank(Some(field))),
        | Some(_) => false,
    }
}
/// Whether everything stated in `before` is still stated in `after`.
///
/// A single value may become a list that contains it, and text may become an object that holds it, such as an organization name that gains a ROR.
fn is_retained(before: Option<&Value>, after: Option<&Value>) -> bool {
    match (before, after) {
        | (value, _) if is_blank(value) => true,
        | (Some(Value::Array(entries)), _) => entries.iter().all(|entry| is_retained(Some(entry), after)),
        | (value, Some(Value::Array(entries))) => entries.iter().any(|entry| is_retained(value, Some(entry))),
        | (Some(Value::String(_)), Some(Value::Object(kept))) => kept.values().any(|kept| before == Some(kept)),
        | (Some(Value::Object(fields)), Some(Value::Object(kept))) => fields.iter().all(|(name, value)| is_retained(Some(value), kept.get(name))),
        | (value, kept) => value == kept,
    }
}
fn value_at<'a>(record: &'a Value, path: &str) -> Option<&'a Value> {
    path.split('.').try_fold(record, |value, name| value.get(name))
}

#[cfg(test)]
mod tests;
