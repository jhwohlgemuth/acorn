use super::*;
use crate::io::enrichment::EnrichmentMetadata;
use crate::io::workflow::{EnrichmentCandidate, EnrichmentCandidateKey, EnrichmentOrigin};
use acorn_schema::vocabulary::VocabularyKind;
use core::future::{pending, ready};
use serde_json::json;
use std::sync::Mutex;

const OSTI: Capability = Capability::Provider(Provider::Osti);
const OPENALEX: Capability = Capability::Provider(Provider::OpenAlex);
const ROR: Capability = Capability::Provider(Provider::Ror);
type Answer = fn(ResearchActivity) -> ApiResult<EnrichmentResult<ResearchActivity>>;
/// Answers from a script and records which capabilities ran.
#[derive(Default)]
struct Script {
    answers: Vec<(Capability, Answer)>,
    calls: Mutex<Vec<Capability>>,
    hangs: Option<Capability>,
}
#[async_trait]
impl CapabilityRunner for Script {
    async fn run(
        &self,
        capability: Capability,
        _: &EnrichmentPlan,
        _: &Location,
        data: ResearchActivity,
    ) -> ApiResult<EnrichmentResult<ResearchActivity>> {
        self.calls.lock().unwrap().push(capability);
        match self.hangs == Some(capability) {
            | true => pending().await,
            | false => match self.answers.iter().find(|(known, _)| *known == capability) {
                | Some((_, answer)) => answer(data),
                | None => unchanged(data),
            },
        }
    }
}
fn activity() -> ResearchActivity {
    serde_json::from_value(json!({
        "title": "River Survey",
        "meta": {"identifier": "river-survey", "pid": ["10.1234/river-survey"], "keywords": ["ai"]},
        "contact": {
            "jobTitle": "Scientist",
            "givenName": "Ada",
            "familyName": "Lake",
            "email": "ada@example.org",
            "telephone": "865-555-0100",
            "url": "https://example.org",
            "organization": "Example Laboratory",
        },
        "sections": {"mission": "Map every river in the region", "challenge": "", "approach": [], "impact": [], "research": {"focus": "", "areas": []}},
    }))
    .unwrap()
}
fn plan(capabilities: &[Capability], goals: &[&str], offline: bool) -> EnrichmentPlan {
    EnrichmentPlan::new(PlanOptions {
        capabilities: capabilities.to_vec(),
        goals: goals.iter().map(ToString::to_string).collect(),
        offline,
        ..PlanOptions::default()
    })
    .unwrap()
}
async fn run(plan: &EnrichmentPlan, script: &Script) -> EnrichmentReport {
    plan.run(script, &Location::from("rad.json"), activity(), pending()).await
}
fn outcomes(report: &EnrichmentReport) -> Vec<(Capability, StepOutcome)> {
    report.steps.iter().map(|step| (step.capability, step.outcome)).collect()
}
/// Fields that the first step changed.
fn changed(report: &EnrichmentReport) -> &[String] {
    &report.steps.first().unwrap().changed
}
fn unresolved(report: &EnrichmentReport) -> Vec<(&str, UnresolvedReason)> {
    report.unresolved.iter().map(|field| (field.path.as_str(), field.reason)).collect()
}
fn unchanged(data: ResearchActivity) -> ApiResult<EnrichmentResult<ResearchActivity>> {
    Ok(EnrichmentResult::builder().data(data).build())
}
fn with_subtitle(data: ResearchActivity) -> ApiResult<EnrichmentResult<ResearchActivity>> {
    let subtitle = data.subtitle.clone().or(Some("Water at scale".to_string()));
    unchanged(ResearchActivity { subtitle, ..data })
}

#[tokio::test]
async fn test_a_failed_provider_does_not_stop_the_rest() {
    let script = Script {
        answers: vec![(OSTI, |_| Err(eyre!("no answer"))), (OPENALEX, with_subtitle)],
        ..Script::default()
    };
    let report = run(&plan(&[OSTI, OPENALEX], &[], false), &script).await;
    assert_eq!(outcomes(&report), [(OSTI, StepOutcome::Failed), (OPENALEX, StepOutcome::Applied)]);
    assert_eq!(report.failures().collect::<Vec<_>>(), ["osti: no answer"]);
    assert_eq!(report.data.subtitle.as_deref(), Some("Water at scale"));
    assert!(report.next_actions().contains(&NextAction::RetryProviders));
}
#[tokio::test]
async fn test_a_provider_cannot_replace_a_received_value() {
    let replaces_title: Answer = |data| {
        let title = "Another title".to_string();
        let subtitle = Some("Added".to_string());
        unchanged(ResearchActivity { subtitle, title, ..data })
    };
    let removes_identifier: Answer = |data| {
        let mut data = data;
        data.meta.pid = Vec::new();
        unchanged(data)
    };
    for (answer, path) in [(replaces_title, "title"), (removes_identifier, "meta.pid")] {
        let script = Script {
            answers: vec![(OSTI, answer)],
            ..Script::default()
        };
        let report = run(&plan(&[OSTI], &[], false), &script).await;
        assert_eq!(outcomes(&report), [(OSTI, StepOutcome::Rejected)]);
        assert_eq!(serde_json::to_value(&report.data).unwrap(), serde_json::to_value(activity()).unwrap());
        assert!(changed(&report).is_empty());
        assert!(report.conflicts().next().unwrap().starts_with(&format!("osti: {path} keeps its value")));
        assert!(report.next_actions().contains(&NextAction::ResolveConflicts));
    }
}
#[tokio::test]
async fn test_a_repeated_or_reordered_selection_changes_nothing() {
    let script = Script {
        answers: vec![(OSTI, with_subtitle)],
        ..Script::default()
    };
    let ordered = run(&plan(&[OSTI, OPENALEX, ROR], &[], false), &script).await;
    let mixed = run(&plan(&[ROR, OSTI, ROR, OPENALEX, OSTI], &[], false), &script).await;
    assert_eq!(serde_json::to_value(&ordered).unwrap(), serde_json::to_value(&mixed).unwrap());
    let calls = script.calls.lock().unwrap().clone();
    assert_eq!(calls, [OSTI, OPENALEX, ROR, OSTI, OPENALEX, ROR]);
    let names = plan(&[], &[], false).capabilities().iter().map(ToString::to_string).collect::<Vec<_>>();
    assert_eq!(names, ["vocabulary", "osti", "openalex", "citeas", "orcid", "ror"]);
}
#[tokio::test]
async fn test_added_terms_are_resolved_again() {
    let script = Script {
        answers: vec![(OSTI, with_subtitle)],
        ..Script::default()
    };
    run(&plan(&[Capability::Vocabulary, OSTI], &[], false), &script).await;
    run(&plan(&[Capability::Vocabulary, ROR], &[], false), &script).await;
    let calls = script.calls.lock().unwrap().clone();
    assert_eq!(calls, [Capability::Vocabulary, OSTI, Capability::Vocabulary, Capability::Vocabulary, ROR]);
}
#[tokio::test]
async fn test_cancellation_keeps_finished_steps() {
    let script = Script {
        answers: vec![(OSTI, with_subtitle)],
        hangs: Some(OPENALEX),
        ..Script::default()
    };
    let cancel = async {
        while script.calls.lock().unwrap().len() < 2 {
            tokio::task::yield_now().await;
        }
    };
    let selected = plan(&[OSTI, OPENALEX, ROR], &[], false);
    let report = selected.run(&script, &Location::from("rad.json"), activity(), cancel).await;
    let cancelled = StepOutcome::Skipped(SkipReason::Cancelled);
    assert_eq!(outcomes(&report), [(OSTI, StepOutcome::Applied), (OPENALEX, cancelled), (ROR, cancelled)]);
    assert_eq!(report.data.subtitle.as_deref(), Some("Water at scale"));
    let stopped = selected.run(&Script::default(), &Location::from("rad.json"), activity(), ready(())).await;
    assert!(stopped.steps.iter().all(|step| step.outcome == cancelled));
}
#[tokio::test]
async fn test_an_added_ror_keeps_an_organization_written_as_text() {
    let identified: Answer = |data| {
        let mut data = data;
        data.meta.organizations =
            serde_json::from_value(json!([{"name": "Example Laboratory", "identifiers": [{"value": "https://ror.org/01qz5mb56"}]}])).unwrap();
        unchanged(data)
    };
    let script = Script {
        answers: vec![(ROR, identified)],
        ..Script::default()
    };
    let mut data = activity();
    data.meta.organizations = serde_json::from_value(json!(["Example Laboratory"])).unwrap();
    let report = plan(&[ROR], &[], false).run(&script, &Location::from("rad.json"), data, pending()).await;
    assert_eq!(outcomes(&report), [(ROR, StepOutcome::Applied)]);
    assert_eq!(changed(&report), ["meta.organizations"]);
}
#[tokio::test]
async fn test_candidates_are_unresolved_but_not_eligible() {
    let choice: Answer = |data| {
        let source = Location::from("rad.json");
        let origin = EnrichmentOrigin::Provider(Provider::Ror);
        let key = EnrichmentCandidateKey {
            field: "subtitle".to_string(),
            origin,
            source: source.clone(),
            value: "https://ror.org/01qz5mb56".to_string(),
        };
        let candidate = EnrichmentCandidate {
            key,
            label: "Example Laboratory".to_string(),
            evidence_source: "ror".to_string(),
        };
        EnrichmentDecision::new(origin, source, "subtitle".into(), String::new(), "two records".into(), vec![candidate])
            .map(|decision| EnrichmentResult::builder().data(data).decisions(vec![decision]).build())
    };
    let script = Script {
        answers: vec![(ROR, choice)],
        ..Script::default()
    };
    let report = run(&plan(&[ROR], &["subtitle"], false), &script).await;
    assert_eq!(unresolved(&report), [("subtitle", UnresolvedReason::Ambiguous)]);
    assert!(report.eligible_fields().is_empty());
    assert!(report.next_actions().contains(&NextAction::ChooseCandidates));
}
#[tokio::test]
async fn test_choices_name_the_position_in_the_result() {
    let meta = json!({
        "identifier": "river-survey",
        "keywords": ["ai", "artificial-intelligence", "learning"],
    });
    let data = ResearchActivity {
        meta: serde_json::from_value(meta).unwrap(),
        ..activity()
    };
    let options = PlanOptions {
        capabilities: vec![Capability::Vocabulary],
        fuzzy: VocabularyFuzzyMode::Strict,
        ..PlanOptions::default()
    };
    let selected = EnrichmentPlan::new(options).unwrap();
    let report = selected.run(&HostCapabilities, &Location::from("rad.json"), data, pending()).await;
    let fields = report
        .decisions
        .iter()
        .map(|decision| (decision.field.as_str(), decision.original.as_str()))
        .collect::<Vec<_>>();
    assert_eq!(report.data.meta.keywords.len(), 2);
    assert_eq!(fields, [("meta.keywords[1]", "learning"), ("contact.organization", "Example Laboratory")]);
}
#[tokio::test]
async fn test_host_vocabulary_changes_only_declared_fields() {
    let selected = plan(&[Capability::Vocabulary], &[], true);
    let source = Location::from("rad.json");
    let report = selected.run(&HostCapabilities, &source, activity(), pending()).await;
    assert_eq!(outcomes(&report), [(Capability::Vocabulary, StepOutcome::Applied)]);
    assert_eq!(changed(&report), ["contact.telephone", "meta.keywords"]);
    let outputs = Capability::Vocabulary.profile().outputs;
    assert!(changed(&report).iter().all(|path| outputs.contains(&path.as_str())));
    let replayed = selected.run(&HostCapabilities, &source, activity(), pending()).await;
    assert_eq!(serde_json::to_value(&replayed).unwrap(), serde_json::to_value(&report).unwrap());
    let broader = plan(&[Capability::Vocabulary], &["title"], true);
    let other = broader.run(&HostCapabilities, &source, activity(), pending()).await;
    assert_ne!(other.input_fingerprint, report.input_fingerprint);
    let exact_only = EnrichmentPlan {
        fuzzy: VocabularyFuzzyMode::Off,
        ..selected.clone()
    };
    let exact = exact_only.run(&HostCapabilities, &source, activity(), pending()).await;
    assert_ne!(selected.fuzzy, exact_only.fuzzy);
    assert_ne!(exact.input_fingerprint, report.input_fingerprint);
    let kinds = [VocabularyKind::Keywords, VocabularyKind::Organizations];
    assert!(report
        .decisions
        .iter()
        .all(|decision| kinds.map(EnrichmentOrigin::Vocabulary).contains(&decision.origin)));
}
#[test]
fn test_inputs_and_plan_decide_whether_a_step_runs() {
    let online = plan(&[], &[], false);
    let contact = acorn_schema::ContactPoint {
        organization: " ".to_string(),
        ..activity().contact
    };
    let without_organization = ResearchActivity { contact, ..activity() };
    let related =
        json!({"identifier": "river-survey", "related": [{"identifier": {"value": "10.1234/river-data"}, "relationType": "IsSupplementTo"}]});
    let with_related = ResearchActivity {
        meta: serde_json::from_value(related).unwrap(),
        ..activity()
    };
    assert_eq!(online.skip_reason(OSTI, &activity()), None);
    assert_eq!(online.skip_reason(OPENALEX, &with_related), None);
    assert_eq!(online.skip_reason(Capability::Provider(Provider::CiteAs), &with_related), None);
    assert_eq!(online.skip_reason(ROR, &without_organization), Some(SkipReason::MissingInput));
    assert_eq!(plan(&[], &[], true).skip_reason(OSTI, &activity()), Some(SkipReason::Offline));
}
#[tokio::test]
async fn test_no_agent_report_lists_goals_without_a_value() {
    let report = run(&plan(&[OSTI], &[], false), &Script::default()).await;
    let missing = ["sections.challenge", "sections.approach", "sections.impact"].map(|path| (path, UnresolvedReason::Missing));
    assert_eq!(unresolved(&report), missing);
    assert_eq!(report.eligible_fields(), [Field::Challenge, Field::Approach, Field::Impact]);
    assert_eq!(outcomes(&report), [(OSTI, StepOutcome::Unchanged)]);
    assert!(!report.invalid.is_empty());
    let actions = [NextAction::CorrectValues, NextAction::FillFields, NextAction::RequestProposals];
    assert_eq!(report.next_actions(), actions);
}
#[tokio::test]
async fn test_offline_plans_send_nothing() {
    let script = Script::default();
    let report = run(&plan(&[], &[], true), &script).await;
    assert_eq!(*script.calls.lock().unwrap(), [Capability::Vocabulary]);
    let skipped = report
        .steps
        .iter()
        .filter(|step| step.outcome == StepOutcome::Skipped(SkipReason::Offline));
    assert_eq!(skipped.count(), 5);
    assert!(report.next_actions().contains(&NextAction::RunOnline));
    assert!(!report.next_actions().contains(&NextAction::RequestProposals));
}
#[tokio::test]
async fn test_partial_evidence_is_applied_with_its_failures() {
    let partial: Answer = |data| {
        with_subtitle(data).map(|result| EnrichmentResult {
            conflicts: vec!["osti: meta.typedDates keeps 2020".to_string()],
            data: result.data.with_enrichment_provenance(Provider::Osti, None, vec!["subtitle".to_string()]),
            failures: vec!["osti: one lookup failed".to_string()],
            ..result
        })
    };
    let script = Script {
        answers: vec![(OSTI, partial)],
        ..Script::default()
    };
    let report = run(&plan(&[OSTI], &["subtitle"], false), &script).await;
    assert_eq!(outcomes(&report), [(OSTI, StepOutcome::Applied)]);
    assert_eq!(changed(&report), ["subtitle"]);
    assert_eq!(report.conflicts().count(), 1);
    assert_eq!(report.data.meta.enrichment.as_ref().map(|entries| entries.iter().count()), Some(1));
    assert_eq!(report.failures().count(), 1);
    assert!(report.unresolved.is_empty());
}
#[tokio::test]
async fn test_report_writes_versions_as_text() {
    let report = run(&plan(&[Capability::Vocabulary], &[], true), &Script::default()).await;
    let written = serde_json::to_value(&report).unwrap();
    assert_eq!(written.pointer("/contractVersion"), Some(&json!(env!("CARGO_PKG_VERSION"))));
    assert_eq!(written.pointer("/steps/0/version"), Some(&json!("1.0.0")));
    assert_eq!(written.pointer("/steps/0/capability"), Some(&json!("vocabulary")));
}
#[tokio::test]
async fn test_repeated_vocabulary_run_replaces_its_choices() {
    let choice: Answer = |data| {
        let position = if data.subtitle.is_some() { 1 } else { 2 };
        let (field, source) = (format!("meta.keywords[{position}]"), Location::from("rad.json"));
        let origin = EnrichmentOrigin::Vocabulary(VocabularyKind::Keywords);
        let key = EnrichmentCandidateKey {
            field: field.clone(),
            origin,
            source: source.clone(),
            value: "geospatial".to_string(),
        };
        let candidate = EnrichmentCandidate {
            key,
            label: "geospatial".to_string(),
            evidence_source: "keywords".to_string(),
        };
        EnrichmentDecision::new(origin, source, field, "geospatail".into(), "unmatched".into(), vec![candidate])
            .map(|decision| EnrichmentResult::builder().data(data).decisions(vec![decision]).build())
    };
    let script = Script {
        answers: vec![(Capability::Vocabulary, choice), (OSTI, with_subtitle)],
        ..Script::default()
    };
    let report = run(&plan(&[Capability::Vocabulary, OSTI], &["title"], false), &script).await;
    assert_eq!(unresolved(&report), [("meta.keywords[1]", UnresolvedReason::Ambiguous)]);
}
#[test]
fn test_retained_values_may_gain_details() {
    let retained = |before: Value, after: Value| is_retained(Some(&before), Some(&after));
    assert!(retained(json!({"name": "A"}), json!([{"name": "B"}, {"name": "A", "orcid": "1"}])));
    assert!(retained(json!(["", null]), json!([])));
    assert!(retained(json!(["A"]), json!([{"name": "A", "identifiers": []}])));
    assert!(!retained(json!(["A"]), json!([{"name": "B"}])));
    assert!(retained(json!([{"name": "A"}]), json!({"name": "A", "orcid": "1"})));
    assert!(!retained(json!([{"name": "A"}, {"name": "B"}]), json!([{"name": "A"}])));
    assert!(!retained(json!({"name": "A", "year": 2020}), json!({"name": "A", "year": 2021})));
    assert!(!is_retained(Some(&json!("A")), None));
}
#[test]
fn test_unknown_goals_are_errors() {
    let options = |goal: &str| PlanOptions {
        goals: vec![goal.to_string()],
        ..PlanOptions::default()
    };
    assert!(EnrichmentPlan::new(options("meta.media")).is_err());
    assert!(EnrichmentPlan::new(options("rm -rf")).is_err());
    assert_eq!(EnrichmentPlan::new(options("meta.funders")).unwrap().goals(), ["meta.funders"]);
}
