use super::transaction::{Artifacts, StagedFile, StagedFiles};
use super::*;
#[cfg(feature = "analysis")]
use crate::analyzer::{Check, CheckCategory};
use acorn_acre::WorkflowAction;
use acorn_core::options::CommonRuntime;
use acorn_schema::enrichment::Provider;
use acorn_schema::standard::cff::Cff;
use acorn_schema::standard::rads::{ResearchActivity, ResearchActivityMetadata, ResearchOutput};
use acorn_schema::vocabulary::{VocabularyKind, VocabularyOptions, VocabularyOutcome, VocabularyResolver};
use acorn_schema::OneOrMany;
use async_trait::async_trait;
use core::sync::atomic::{AtomicUsize, Ordering};
use core::time::Duration;
use std::fs;
use tempfile::tempdir;

struct CffEnrichment;
struct DecisionEnrichment;
struct OutputEnrichment;
#[derive(Default)]
struct TrackingEnrichment {
    active: AtomicUsize,
    maximum: AtomicUsize,
}
#[async_trait]
impl Enrich<(Location, Cff)> for CffEnrichment {
    type Output = ApiResult<EnrichmentResult<Cff>>;
    async fn enrich(&self, (_, data): (Location, Cff)) -> Self::Output {
        Ok(EnrichmentResult {
            data: Cff {
                title: "Enriched CFF".to_string(),
                ..data
            },
            conflicts: Vec::new(),
            decisions: Vec::new(),
            failures: Vec::new(),
        })
    }
}
#[async_trait]
impl Enrich<(Location, ResearchActivity)> for DecisionEnrichment {
    type Output = ApiResult<EnrichmentResult<ResearchActivity>>;
    async fn enrich(&self, (source, data): (Location, ResearchActivity)) -> Self::Output {
        let field = "title".to_string();
        let candidate = EnrichmentCandidate {
            key: EnrichmentCandidateKey {
                field: field.clone(),
                origin: EnrichmentOrigin::Provider(Provider::OpenAlex),
                source: source.clone(),
                value: "Suggested title".to_string(),
            },
            label: "Suggested title".to_string(),
            evidence_source: "https://openalex.org/W1".to_string(),
        };
        let decision = EnrichmentDecision::new(
            EnrichmentOrigin::Provider(Provider::OpenAlex),
            source,
            field,
            data.title.clone(),
            "multiple matches".to_string(),
            vec![candidate],
        )?;
        Ok(EnrichmentResult {
            data,
            conflicts: vec!["ambiguous title".to_string()],
            decisions: vec![decision],
            failures: Vec::new(),
        })
    }
}
#[async_trait]
impl Enrich<(Location, ResearchActivity)> for OutputEnrichment {
    type Output = ApiResult<EnrichmentResult<ResearchActivity>>;
    async fn enrich(&self, (_, data): (Location, ResearchActivity)) -> Self::Output {
        let output = ResearchOutput::init()
            .identifier("https://openalex.org/W2741809807".to_string())
            .doi("10.1038/nature12373".to_string())
            .title("Enriched output".to_string())
            .kind("article".to_string())
            .build();
        Ok(EnrichmentResult {
            data: ResearchActivity {
                meta: ResearchActivityMetadata {
                    outputs: Some(vec![output].into()),
                    ..data.meta
                },
                ..data
            },
            conflicts: Vec::new(),
            decisions: Vec::new(),
            failures: Vec::new(),
        })
    }
}
#[async_trait]
impl Enrich<(Location, ResearchActivity)> for TrackingEnrichment {
    type Output = ApiResult<EnrichmentResult<ResearchActivity>>;
    async fn enrich(&self, (source, data): (Location, ResearchActivity)) -> Self::Output {
        let active = self.active.fetch_add(1, Ordering::SeqCst).saturating_add(1);
        self.maximum.fetch_max(active, Ordering::SeqCst);
        let delay = source
            .local_path()
            .and_then(|path| {
                path.file_stem()
                    .and_then(|value| value.to_str())
                    .and_then(|value| value.parse::<u64>().ok())
            })
            .unwrap_or_default();
        tokio::time::sleep(Duration::from_millis(delay)).await;
        self.active.fetch_sub(1, Ordering::SeqCst);
        Ok(EnrichmentResult {
            data,
            conflicts: Vec::new(),
            decisions: Vec::new(),
            failures: Vec::new(),
        })
    }
}
impl TrackingEnrichment {
    fn maximum(&self) -> usize {
        self.maximum.load(Ordering::SeqCst)
    }
}
fn options(common: CommonRuntime, extension: WorkflowExtension) -> Options {
    Options::init().common(common).extension(extension).build()
}
fn source_file() -> (tempfile::TempDir, Location) {
    let temporary = tempdir().expect("temporary workflow directory should be created");
    let path = temporary.path().join("activity.json");
    ResearchActivity::default()
        .write_json(path.clone())
        .expect("research activity fixture should be written");
    let source = Location::from(&path.display().to_string());
    (temporary, source)
}

#[tokio::test]
async fn test_apply_decision_applies_choice_and_rejects_stale_source() {
    let (_temporary, source) = source_file();
    let path = source.local_path().expect("local source");
    let options = options(
        CommonRuntime::default(),
        WorkflowExtension {
            enrich: true,
            ..WorkflowExtension::default()
        },
    );
    let before = fs::read_to_string(&path).expect("original source");
    let mut plan = Workflow::<ResearchActivity>::plan(core::slice::from_ref(&source), options.clone(), Some(&DecisionEnrichment))
        .await
        .expect("plan with choice");
    let choice = plan
        .changes
        .first()
        .expect("planned document")
        .decisions()
        .first()
        .expect("pending decision")
        .candidates
        .first()
        .expect("candidate")
        .key
        .clone();
    let mut invalid = plan.clone();
    let mut foreign = choice.clone();
    foreign.value = "unoffered value".to_string();
    assert!(invalid.apply_decision(0, EnrichmentSelection::Choose(foreign)).is_err());
    assert_eq!(invalid.changes.first().expect("planned document").decisions().len(), 1);
    let mut skipped = plan.clone();
    skipped.apply_decision(0, EnrichmentSelection::Skip).expect("skip choice");
    assert!(skipped.changes.first().expect("planned document").decisions().is_empty());
    plan.apply_decision(0, EnrichmentSelection::Choose(choice)).expect("apply choice");
    assert!(plan.changes.first().expect("planned document").decisions().is_empty());
    assert_eq!(
        plan.changes.first().expect("planned document").data().expect("reviewed data").title,
        "Suggested title"
    );
    assert_eq!(fs::read_to_string(&path).expect("source remains unchanged"), before);
    let mut stale = Workflow::<ResearchActivity>::plan(core::slice::from_ref(&source), options.clone(), Some(&DecisionEnrichment))
        .await
        .expect("new plan");
    fs::write(&path, "{}").expect("change source");
    assert!(stale.apply_decision(0, EnrichmentSelection::Skip).is_err());
    let validation = stale.validate().expect_err("stale source should fail plan validation");
    let issue = validation.iter().next().expect("stale source issue");
    assert_eq!(issue.path, "changes[0].source");
    assert_eq!(issue.error.code, "stale-source");
    assert!(Workflow::<ResearchActivity>::apply(stale, options).is_err());
}
#[cfg(feature = "analysis")]
#[test]
fn test_change_preserves_check_for_future_fix_resolution() {
    let change: Change<ResearchActivity> = Change::from(
        Check::init()
            .category(CheckCategory::Quality)
            .message("Normalize the output title")
            .build(),
    );
    assert!(matches!(change, Change::Check(_)));
    assert!(!change.is_changed());
    assert!(change.data().is_none());
}
#[test]
fn test_decision_rejects_duplicate_or_foreign_candidates() {
    let source = Location::from("activity.json");
    let candidate = EnrichmentCandidate {
        key: EnrichmentCandidateKey {
            field: "title".to_string(),
            origin: EnrichmentOrigin::Provider(Provider::OpenAlex),
            source: source.clone(),
            value: "Suggested".to_string(),
        },
        label: "Suggested".to_string(),
        evidence_source: "work".to_string(),
    };
    let create = |candidates| {
        EnrichmentDecision::new(
            EnrichmentOrigin::Provider(Provider::OpenAlex),
            source.clone(),
            "title".to_string(),
            "Original".to_string(),
            "ambiguous".to_string(),
            candidates,
        )
    };
    assert!(create(vec![candidate.clone(), candidate.clone()]).is_err());
    assert!(create(vec![candidate.clone(); 6]).is_err());
    let foreign = EnrichmentCandidate {
        key: EnrichmentCandidateKey {
            field: "subtitle".to_string(),
            ..candidate.key.clone()
        },
        ..candidate.clone()
    };
    assert!(create(vec![foreign]).is_err());
    let decision = create(vec![candidate]).unwrap();
    let missing = EnrichmentCandidateKey {
        value: "Missing".to_string(),
        ..decision.candidates.first().expect("decision should contain one candidate").key.clone()
    };
    assert!(decision.validate_selection(&EnrichmentSelection::Choose(missing), "Original").is_err());
}
#[test]
fn test_decision_round_trip_and_selection_validation() {
    let source = Location::from("activity.json");
    let key = EnrichmentCandidateKey {
        field: "meta.organizations".to_string(),
        origin: EnrichmentOrigin::Provider(Provider::Ror),
        source: source.clone(),
        value: "https://ror.org/01abc".to_string(),
    };
    let candidate = EnrichmentCandidate {
        key: key.clone(),
        label: "Oak Ridge".to_string(),
        evidence_source: "https://ror.org/01abc".to_string(),
    };
    let decision = EnrichmentDecision::new(
        EnrichmentOrigin::Provider(Provider::Ror),
        source,
        key.field.clone(),
        String::new(),
        "ambiguous exact match".to_string(),
        vec![candidate.clone()],
    )
    .unwrap();
    let encoded = serde_json::to_string(&decision).unwrap();
    let decoded: EnrichmentDecision = serde_json::from_str(&encoded).unwrap();
    assert_eq!(decoded, decision);
    assert_eq!(serde_json::to_string(&EnrichmentSelection::Skip).unwrap(), "\"skip\"");
    assert_eq!(decision.validate_selection(&EnrichmentSelection::Skip, "changed").unwrap(), None);
    assert_eq!(
        decision.validate_selection(&EnrichmentSelection::Choose(key.clone()), "").unwrap(),
        Some(&candidate)
    );
    assert!(decision.validate_selection(&EnrichmentSelection::Choose(key), "stale").is_err());
}
#[test]
fn test_default_options_only_check() {
    let options = Options::default();
    assert!(options.extension.check);
    assert!(!options.extension.format);
    assert!(!options.extension.enrich);
    assert!(!options.extension.link);
    assert!(!options.common.dry_run);
    assert!(!options.common.offline);
    assert!(!options.common.no_color);
    assert!(!options.extension.show_changes);
}
#[tokio::test]
async fn test_dry_run_applies_no_changes() {
    let (_temporary, source) = source_file();
    let path = source.local_path().expect("source should have a local path");
    let before = read_file(path.clone()).expect("source should be readable");
    let plan_options = options(
        CommonRuntime::default(),
        WorkflowExtension {
            enrich: true,
            link: true,
            ..WorkflowExtension::default()
        },
    );
    let plan = Workflow::<ResearchActivity>::plan(core::slice::from_ref(&source), plan_options, Some(&OutputEnrichment))
        .await
        .expect("workflow plan should succeed");
    let report = Workflow::<ResearchActivity>::apply(
        plan,
        options(
            CommonRuntime {
                dry_run: true,
                ..CommonRuntime::default()
            },
            WorkflowExtension::default(),
        ),
    )
    .expect("dry run should succeed");
    assert_eq!(report.processed, 1);
    assert_eq!(report.changed, 1);
    assert_eq!(report.linked, 1);
    assert_eq!(report.written, 0);
    assert_eq!(read_file(path.clone()).expect("source should remain readable"), before);
    assert!(!path.with_extension("jsonld").exists());
}
#[tokio::test]
async fn test_enrichment_requires_capability_and_online_mode() {
    let (_temporary, source) = source_file();
    let extension = WorkflowExtension {
        enrich: true,
        ..WorkflowExtension::default()
    };
    let missing =
        Workflow::<ResearchActivity>::plan(core::slice::from_ref(&source), options(CommonRuntime::default(), extension.clone()), None).await;
    let offline = Workflow::<ResearchActivity>::plan(
        &[source],
        options(
            CommonRuntime {
                offline: true,
                ..CommonRuntime::default()
            },
            extension,
        ),
        Some(&OutputEnrichment),
    )
    .await;
    assert!(missing.is_err());
    assert!(offline.is_err());
}
#[tokio::test]
async fn test_parallel_enrichment_honors_limit_and_preserves_order() {
    let temporary = tempdir().expect("temporary workflow directory should be created");
    let sources = [50_u64, 20, 1]
        .into_iter()
        .map(|delay| {
            let path = temporary.path().join(format!("{delay}.json"));
            ResearchActivity::default()
                .write_json(path.clone())
                .expect("research activity fixture should be written");
            Location::from(&path.display().to_string())
        })
        .collect::<Vec<_>>();
    let enrichment = TrackingEnrichment::default();
    let plan = Workflow::<ResearchActivity>::plan(
        &sources,
        options(
            CommonRuntime {
                threads: 2,
                ..CommonRuntime::default()
            },
            WorkflowExtension {
                enrich: true,
                ..WorkflowExtension::default()
            },
        ),
        Some(&enrichment),
    )
    .await
    .expect("parallel workflow plan should succeed");
    let planned_sources = plan
        .changes
        .iter()
        .filter_map(|change| match change {
            | Change::Document { source, .. } => Some(source.to_string()),
            #[cfg(feature = "analysis")]
            | Change::Check(_) => None,
        })
        .collect::<Vec<_>>();
    assert_eq!(enrichment.maximum(), 2);
    assert_eq!(planned_sources, sources.iter().map(ToString::to_string).collect::<Vec<_>>());
}
#[tokio::test]
async fn test_parallel_enrichment_treats_zero_threads_as_one() {
    let temporary = tempdir().expect("temporary workflow directory should be created");
    let sources = [20_u64, 10]
        .into_iter()
        .map(|delay| {
            let path = temporary.path().join(format!("{delay}.json"));
            ResearchActivity::default()
                .write_json(path.clone())
                .expect("research activity fixture should be written");
            Location::from(&path.display().to_string())
        })
        .collect::<Vec<_>>();
    let enrichment = TrackingEnrichment::default();
    let plan = Workflow::<ResearchActivity>::plan(
        &sources,
        options(
            CommonRuntime {
                threads: 0,
                ..CommonRuntime::default()
            },
            WorkflowExtension {
                enrich: true,
                ..WorkflowExtension::default()
            },
        ),
        Some(&enrichment),
    )
    .await;
    assert!(plan.is_ok());
    assert_eq!(enrichment.maximum(), 1);
}
#[tokio::test]
async fn test_plan_enriches_without_writing_source() {
    let (_temporary, source) = source_file();
    let path = source.local_path().expect("source should have a local path");
    let before = read_file(path.clone()).expect("source should be readable");
    let options = options(
        CommonRuntime::default(),
        WorkflowExtension {
            enrich: true,
            ..WorkflowExtension::default()
        },
    );
    let plan = Workflow::<ResearchActivity>::plan(core::slice::from_ref(&source), options, Some(&OutputEnrichment))
        .await
        .expect("workflow plan should succeed");
    let after = read_file(path).expect("source should remain readable");
    assert_eq!(before, after);
    assert_eq!(plan.changes.len(), 1);
    let change = plan.changes.first().expect("plan should contain one change");
    assert!(change.is_changed());
    assert_eq!(change.data().and_then(|data| data.meta.outputs.as_ref().map(OneOrMany::len)), Some(1));
}
#[tokio::test]
async fn test_plan_retains_unresolved_decision_without_auto_choice() {
    let (_temporary, source) = source_file();
    let path = source.local_path().unwrap();
    let before = fs::read_to_string(&path).unwrap();
    let options = options(
        CommonRuntime::default(),
        WorkflowExtension {
            enrich: true,
            ..WorkflowExtension::default()
        },
    );
    let plan = Workflow::<ResearchActivity>::plan(&[source], options, Some(&DecisionEnrichment))
        .await
        .unwrap();
    assert_eq!(plan.changes.len(), 1);
    let change = plan.changes.first().expect("plan should contain one change");
    assert_eq!(change.decisions().len(), 1);
    assert_eq!(change.conflicts(), &["ambiguous title".to_string()]);
    assert_eq!(fs::read_to_string(path).unwrap(), before);
}
#[test]
fn test_repository_accepts_every_registered_flat_file_format() {
    let activity = serde_json::to_string(&ResearchActivity::default()).unwrap();
    let files = vec![
        RepositoryFileInput {
            content: "cff-version: 1.2.0\nmessage: Cite this work.\ntitle: Example\nauthors:\n  - family-names: Doe\n".to_string(),
            format: Some(MimeType::Cff),
            path: "CITATION.cff".to_string(),
        },
        RepositoryFileInput {
            content: "{\"value\":1}".to_string(),
            format: Some(MimeType::Json),
            path: "metadata.json".to_string(),
        },
        RepositoryFileInput {
            content: "// note\n{\"value\":1}".to_string(),
            format: Some(MimeType::Jsonc),
            path: "metadata.jsonc".to_string(),
        },
        RepositoryFileInput {
            content: "# Research notes\n".to_string(),
            format: Some(MimeType::Markdown),
            path: "notes.md".to_string(),
        },
        RepositoryFileInput {
            content: activity,
            format: Some(MimeType::Json),
            path: "activity.rad.json".to_string(),
        },
        RepositoryFileInput {
            content: "value: 1\n".to_string(),
            format: Some(MimeType::Yaml),
            path: "metadata.yaml".to_string(),
        },
        RepositoryFileInput {
            content: "value:1".to_string(),
            format: Some(MimeType::Zon),
            path: "metadata.zonf".to_string(),
        },
    ];
    let input = ProcessRepositoryRequest {
        actions: vec![WorkflowAction::Format, WorkflowAction::Validate],
        files,
        project: "30".to_string(),
        revision: "abc123".to_string(),
    };
    let result = RepositoryWorkflowRegistry::acorn().unwrap().process("repository-quality", input).unwrap();
    assert_eq!(result.reports.len(), 7);
    assert_eq!(result.reports.iter().map(|report| report.format.clone()).collect::<Vec<_>>().len(), 7);
}
#[test]
fn test_repository_processes_supported_flat_files_deterministically() {
    let input = ProcessRepositoryRequest {
        actions: vec![WorkflowAction::Format, WorkflowAction::Validate],
        files: vec![
            RepositoryFileInput {
                content: "cff-version: 1.2.0\nmessage: Cite this work.\ntitle: Example\nauthors:\n  - family-names: Doe\n".to_string(),
                format: Some(MimeType::Cff),
                path: "CITATION.cff".to_string(),
            },
            RepositoryFileInput {
                content: "{\"z\":1,\"a\":2}".to_string(),
                format: Some(MimeType::Json),
                path: "metadata.json".to_string(),
            },
        ],
        project: "30".to_string(),
        revision: "abc123".to_string(),
    };
    let result = RepositoryWorkflowRegistry::acorn().unwrap().process("repository-quality", input).unwrap();
    assert_eq!(result.base_revision, "abc123");
    assert_eq!(result.reports.first().map(|report| report.path.as_str()), Some("CITATION.cff"));
    assert_eq!(result.reports.get(1).map(|report| report.path.as_str()), Some("metadata.json"));
    assert_eq!(result.files.len(), 2);
}
#[test]
fn test_repository_rejects_unknown_workflows_unsafe_paths_and_unconfigured_enrichment() {
    let registry = RepositoryWorkflowRegistry::acorn().unwrap();
    let base = ProcessRepositoryRequest {
        actions: vec![WorkflowAction::Validate],
        files: vec![RepositoryFileInput {
            content: "# Example\n".to_string(),
            format: Some(MimeType::Markdown),
            path: "../README.md".to_string(),
        }],
        project: "30".to_string(),
        revision: "abc123".to_string(),
    };
    assert!(registry.process("missing", base.clone()).is_err());
    assert!(registry.process("repository-quality", base.clone()).is_err());
    let enrichment = ProcessRepositoryRequest {
        actions: vec![WorkflowAction::Enrich],
        files: vec![RepositoryFileInput {
            content: "# Example\n".to_string(),
            format: Some(MimeType::Markdown),
            path: "README.md".to_string(),
        }],
        ..base
    };
    assert!(registry.process("repository-quality", enrichment).is_err());
}
#[tokio::test]
async fn test_run_writes_enrichment_and_linked_artifact() {
    let (_temporary, source) = source_file();
    let options = options(
        CommonRuntime::default(),
        WorkflowExtension {
            enrich: true,
            link: true,
            ..WorkflowExtension::default()
        },
    );
    let report = Workflow::<ResearchActivity>::run(core::slice::from_ref(&source), options, Some(&OutputEnrichment))
        .await
        .expect("workflow run should succeed");
    let path = source.local_path().expect("source should have a local path");
    let written = ResearchActivity::read(path.clone()).expect("updated source should parse");
    assert_eq!(written.meta.outputs.as_ref().map(OneOrMany::len), Some(1));
    assert!(path.with_extension("jsonld").exists());
    assert_eq!(report.processed, 1);
    assert_eq!(report.changed, 1);
    assert_eq!(report.linked, 1);
    assert_eq!(report.written, 2);
}
#[test]
fn test_transaction_rejects_conflicting_destinations_before_writing() {
    let temporary = tempdir().expect("temporary directory");
    let target = temporary.path().join("target.txt");
    let result = Artifacts::from(vec![
        Artifact {
            content: "first".to_string(),
            path: target.clone(),
        },
        Artifact {
            content: "second".to_string(),
            path: target.clone(),
        },
    ])
    .apply();
    assert!(result.is_err());
    assert!(!target.exists());
}
#[test]
fn test_transaction_replaces_all_staged_files() {
    let temporary = tempdir().expect("temporary directory");
    let first = temporary.path().join("first.txt");
    let second = temporary.path().join("second.txt");
    fs::write(&first, "old").expect("existing file");
    let written = Artifacts::from(vec![
        Artifact {
            content: "new".to_string(),
            path: first.clone(),
        },
        Artifact {
            content: "created".to_string(),
            path: second.clone(),
        },
    ])
    .apply()
    .expect("transaction");
    assert_eq!(written, 2);
    assert_eq!(fs::read_to_string(first).expect("replacement"), "new");
    assert_eq!(fs::read_to_string(second).expect("creation"), "created");
}
#[test]
fn test_transaction_rolls_back_a_committed_replacement() {
    let temporary = tempdir().expect("temporary directory");
    let first = temporary.path().join("first.txt");
    let first_stage = temporary.path().join("first.stage");
    let first_backup = temporary.path().join("first.backup");
    let second = temporary.path().join("second.txt");
    let missing_stage = temporary.path().join("missing.stage");
    fs::write(&first, "old").expect("existing file");
    fs::write(&first_stage, "new").expect("first stage");
    let result = StagedFiles::from(vec![
        StagedFile {
            backup: Some(first_backup.clone()),
            stage: first_stage,
            target: first.clone(),
        },
        StagedFile {
            backup: None,
            stage: missing_stage,
            target: second.clone(),
        },
    ])
    .commit();
    assert!(result.is_err());
    assert_eq!(fs::read_to_string(first).expect("rolled back file"), "old");
    assert!(!first_backup.exists());
    assert!(!second.exists());
}
#[test]
fn test_vocabulary_decisions_keep_complete_source_backed_suggestions() {
    let source = Location::from("activity.json");
    let resolver = VocabularyResolver::embedded(VocabularyKind::Partners).expect("partners vocabulary");
    let mut report = resolver
        .resolve_located([("meta.partners[0]", "OSU")], VocabularyOptions::default())
        .expect("ambiguous report");
    assert_eq!(
        report.resolutions.first().expect("resolved partner").outcome,
        VocabularyOutcome::Ambiguous
    );
    let decisions = vocabulary_decisions(&source, &[report.clone(), report.clone()]).expect("decisions");
    assert_eq!(decisions.len(), 1);
    let decision = decisions.first().expect("partner decision");
    assert_eq!(decision.origin, EnrichmentOrigin::Vocabulary(VocabularyKind::Partners));
    assert_eq!(decision.field, "meta.partners[0]");
    assert_eq!(decision.original, "OSU");
    assert!(!decision.candidates.is_empty());
    assert!(decision
        .candidates
        .iter()
        .all(|candidate| candidate.evidence_source.contains(&report.vocabulary_revision)));
    report.resolutions.first_mut().expect("resolved partner").outcome = VocabularyOutcome::Unmatched;
    assert_eq!(vocabulary_decisions(&source, &[report.clone()]).expect("unmatched").len(), 1);
    report.resolutions.first_mut().expect("resolved partner").complete = false;
    assert!(vocabulary_decisions(&source, &[report]).expect("incomplete").is_empty());
}
#[tokio::test]
async fn test_workflow_plans_vocabulary_choices_without_applying_them() {
    let (_temporary, source) = source_file();
    let activity = ResearchActivity {
        meta: ResearchActivityMetadata {
            partners: Some(vec!["OSU".to_string()].into()),
            ..ResearchActivityMetadata::default()
        },
        ..ResearchActivity::default()
    };
    activity.write_json(source.local_path().expect("local path")).expect("write activity");
    let mut plan = Workflow::<ResearchActivity>::plan(
        core::slice::from_ref(&source),
        options(
            CommonRuntime::default(),
            WorkflowExtension {
                check: false,
                enrich: false,
                format: true,
                ..WorkflowExtension::default()
            },
        ),
        None,
    )
    .await
    .expect("plan workflow");
    let change = plan.changes.first().expect("planned change");
    let decision = change
        .decisions()
        .iter()
        .find(|decision| decision.field == "meta.partners[0]")
        .expect("partner choice");
    assert_eq!(decision.original, "OSU");
    assert_eq!(
        serde_json::to_value(change.data().expect("planned data"))
            .expect("serialized data")
            .pointer("/meta/partners")
            .cloned(),
        Some(serde_json::Value::Array(vec![serde_json::Value::String("OSU".to_string())]))
    );
    let selected = decision.candidates.first().expect("partner candidate").key.clone();
    let selected_value = selected.value.clone();
    assert_eq!(
        ResearchActivity::read(source.local_path().expect("source path"))
            .expect("source after plan")
            .meta
            .partners
            .unwrap()
            .into_vec(),
        vec!["OSU".to_string()]
    );
    while plan
        .changes
        .first()
        .expect("planned change")
        .decisions()
        .first()
        .expect("partner choice remains")
        .field
        != "meta.partners[0]"
    {
        plan.apply_decision(0, EnrichmentSelection::Skip).expect("skip preceding choice");
    }
    plan.apply_decision(0, EnrichmentSelection::Choose(selected))
        .expect("review partner choice");
    assert!(plan
        .changes
        .first()
        .expect("reviewed change")
        .decisions()
        .iter()
        .all(|decision| decision.field != "meta.partners[0]"));
    assert_eq!(
        plan.changes
            .first()
            .expect("reviewed change")
            .data()
            .expect("reviewed data")
            .meta
            .partners
            .clone()
            .expect("reviewed partners")
            .into_vec(),
        vec![selected_value]
    );
}
#[tokio::test]
async fn test_workflow_processes_and_enriches_non_rad_standard() {
    let temporary = tempdir().expect("temporary workflow directory should be created");
    let path = temporary.path().join("CITATION.cff");
    Cff {
        title: "Original CFF".to_string(),
        ..Cff::default()
    }
    .write_cff(path.clone())
    .expect("CFF fixture should be written");
    let source = Location::from(&path.display().to_string());
    let options = options(
        CommonRuntime::default(),
        WorkflowExtension {
            check: false,
            enrich: true,
            ..WorkflowExtension::default()
        },
    );
    let report = Workflow::<Cff>::run(core::slice::from_ref(&source), options, Some(&CffEnrichment))
        .await
        .expect("generic workflow should process CFF");
    let written = Cff::read(path).expect("updated CFF should parse");
    assert_eq!(written.title, "Enriched CFF");
    assert_eq!(report.processed, 1);
    assert_eq!(report.changed, 1);
    assert_eq!(report.written, 1);
    assert_eq!(report.linked, 0);
}

mod logbook;
