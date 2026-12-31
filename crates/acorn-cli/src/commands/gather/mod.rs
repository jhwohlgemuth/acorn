use crate::{
    cli::{
        arguments::{Gather as GatherArgs, ReviewArgs},
        WatchOptions,
    },
    commands::{
        infer::ConfiguredInference,
        review::DocumentReview,
        watch::{self, Prepared},
    },
    io::{is_stdin_piped, read_stdin},
};
use acorn::{
    analyzer::host::{
        context::OutputFormat,
        discovery::{finalize_report, DiscoveryExtension, GatherOutputPolicy, Options, Records, RemoteSearchResponse, Report},
    },
    io::{
        config::FilterSet,
        database::{schema::Table, Database},
        document::{SourceDocument, SourceDocuments},
        enrichment::{
            agent::{AssistedPlan, EvidenceDocument},
            planner::{EnrichmentPlan, HostCapabilities, PlanOptions},
            EnrichedSource,
        },
        files_all_with_max_depth, files_from_gitlab_merge_request,
        gather::{backend::BackendTransport, extraction::Field, pipeline::Extraction},
        remove_fields, ApiResult, Fingerprint, InputOutput, PathExt,
    },
};
use acorn_analysis::{check_err, CheckBatch, CheckCategory};
use acorn_core::Location;
use acorn_host::{fs::file_uri_to_path, terminal::Label};
use acorn_schema::standard::rads::ResearchActivity;
use color_eyre::eyre::eyre;
use core::iter::once;
use futures::future::join_all;
use itertools::Itertools;
use serde_json::json;
use std::{
    fs::remove_file,
    path::{Path, PathBuf},
};
use tracing::warn;

mod scrape;

pub(crate) use scrape::Scrape;

trait Process {
    async fn process(self, load_checks: CheckBatch, failures: Vec<String>, options: &Options, gathered: Gathered) -> ApiResult<()>;
}
enum Input {
    Documents {
        values: Vec<ApiResult<SourceDocument>>,
        gathered: Gathered,
    },
    Remote(Vec<RemoteSearchResponse>),
}
/// Enrichment of gathered research activities, with a model only when it was asked for.
pub(crate) struct Enrichment {
    capabilities: AssistedPlan<BackendTransport<ConfiguredInference>>,
    review: ReviewArgs,
}
/// Results obtained while loading inputs, before analysis and persistence.
#[derive(Default)]
struct Gathered {
    evidence: Option<EvidenceDocument>,
    extractions: Vec<Extraction>,
    resolved: Option<Records>,
}
impl Enrichment {
    /// Check the enrichment options before anything is read; returns `None` without `--enrich`.
    pub(crate) fn from_args(arguments: &GatherArgs, offline: bool) -> ApiResult<Option<Self>> {
        let GatherArgs {
            enrich,
            fuzzy,
            osti,
            output,
            review,
            scrape,
            ..
        } = arguments;
        let is_model = scrape.inference.is_some();
        let is_shared = output
            .as_ref()
            .is_some_and(|output| review.report.as_ref().is_some_and(|report| report.same_as(output)));
        let is_unused = osti.is_some() && (is_model || review.report.is_some());
        match (*enrich, offline, is_unused, is_shared) {
            | (false, ..) => Ok(None),
            | (true, true, ..) => Err(eyre!("--enrich cannot be used with --offline")),
            | (true, false, true, _) => Err(eyre!("--report and --inference cannot be used with --osti")),
            | (true, false, false, true) => Err(eyre!("--report and --output need different files")),
            | (true, false, false, false) => {
                let planned = EnrichmentPlan::new(PlanOptions {
                    fuzzy: (*fuzzy).into(),
                    ..PlanOptions::default()
                });
                planned.and_then(|plan| {
                    let agent = review.agent(scrape.inference, &scrape.model, offline);
                    agent.map(|agent| {
                        let capabilities = AssistedPlan {
                            agent,
                            plan,
                            runner: Box::new(HostCapabilities),
                        };
                        Some(Self {
                            capabilities,
                            review: review.clone(),
                        })
                    })
                })
            }
        }
    }
    /// Capabilities for one run, with the evidence that was read for it.
    fn capabilities_with(&self, evidence: Option<EvidenceDocument>) -> AssistedPlan<BackendTransport<ConfiguredInference>> {
        let AssistedPlan { agent, plan, .. } = &self.capabilities;
        AssistedPlan {
            agent: agent.clone().map(|(pass, document)| (pass, evidence.unwrap_or(document))),
            plan: plan.clone(),
            runner: Box::new(HostCapabilities),
        }
    }
    /// Refuse proposals that nobody would see.
    fn check_output(&self, policy: GatherOutputPolicy<'_>) -> ApiResult<()> {
        let is_visible = self.review.report.is_some() || policy.prints_text();
        match self.capabilities.agent.is_some() && !is_visible {
            | true => Err(eyre!("This output leaves out proposals from a model. Add --report to keep them")),
            | false => Ok(()),
        }
    }
    /// Refuse several research activities with one evidence document.
    fn check_sources(&self, documents: &SourceDocuments) -> ApiResult<()> {
        let activities = documents.0.iter().filter(|document| ResearchActivity::parse(&document.content).is_some());
        match (self.capabilities.agent.is_some(), activities.count()) {
            | (true, count) if count > 1 => Err(eyre!("--inference works on one research activity at a time, but {count} were gathered")),
            | _ => Ok(()),
        }
    }
    /// Read the evidence for one run, because it can change between the runs of `--watch`.
    fn current_evidence(&self) -> ApiResult<Option<EvidenceDocument>> {
        let path = self.review.evidence.as_deref().filter(|_| self.capabilities.agent.is_some());
        path.map(EvidenceDocument::from_path).transpose()
    }
    /// Write the report, then show each review or log the conflicts that it would have shown.
    fn present(&self, sources: &[EnrichedSource], policy: GatherOutputPolicy<'_>) -> ApiResult<()> {
        let results = sources
            .iter()
            .filter_map(|source| source.report.as_deref().map(|result| (source, result)));
        let reviews = results
            .map(|(source, result)| DocumentReview::new(&source.document.source, source.is_changed, result))
            .collect::<Vec<_>>();
        self.review.write_report(&reviews).map(|()| match policy.prints_text() {
            | true => reviews.iter().for_each(DocumentReview::print),
            | false => {
                let conflicts = sources.iter().flat_map(|source| &source.conflicts);
                conflicts.for_each(|conflict| warn!("=> {} Enrichment conflict — {conflict}", Label::using()));
            }
        })
    }
}
impl Process for SourceDocuments {
    async fn process(self, load_checks: CheckBatch, failures: Vec<String>, options: &Options, gathered: Gathered) -> ApiResult<()> {
        let Gathered { extractions, resolved, .. } = gathered;
        let output_policy = GatherOutputPolicy::from(options);
        let DiscoveryExtension {
            citation_format,
            database_path,
            fuzzy,
            no_local_database,
            resolve,
            ..
        } = &options.extension;
        let inputs = self.0.len();
        let enrichment_checks = failures
            .iter()
            .map(|why| check_err!(CheckCategory::Link, message: why.clone()))
            .collect::<CheckBatch>();
        let sources: Vec<SourceDocument> = self.into();
        let discoveries = match (resolved, options.extension.enrich, *resolve) {
            | (Some(discoveries), false, _) => discoveries,
            | (_, _, true) => Records::from(sources).resolve().await,
            | _ => Records::from(sources),
        };
        let (candidate_results, persistence_checks) = if *no_local_database {
            (Vec::new(), CheckBatch::empty())
        } else {
            let (candidates, checks) = discoveries.admit(*fuzzy, database_path);
            let database = Database::<Table>::from_path(database_path.clone());
            let (stored, failed): (Vec<_>, Vec<_>) = extractions.iter().map(|value| value.persist(&database)).partition_result();
            let failed = failed.iter().map(|why| check_err!(CheckCategory::Schema, message: why.to_string()));
            (
                candidates.into_iter().chain(stored.into_iter().flatten()).collect(),
                checks.combine(failed.collect()),
            )
        };
        let (analysis_checks, temporary_paths) = discoveries.analyze(options).await;
        let checks = load_checks
            .combine(enrichment_checks)
            .combine(analysis_checks)
            .combine(persistence_checks);
        temporary_paths.iter().for_each(|path| {
            let _ = remove_file(path);
        });
        let report = Report::new(checks.as_slice(), discoveries, inputs)
            .with_candidates(candidate_results)
            .with_citation_format(*citation_format)
            .with_extractions(extractions);
        let report = if options.extension.drafts {
            report.with_drafts(*fuzzy, None)
        } else {
            report
        };
        finalize_report(checks.as_slice(), &report, output_policy, !failures.is_empty())
    }
}
async fn execute(input: Input, options: &Options, enrichment: Option<&Enrichment>) -> ApiResult<()> {
    match (input, options.extension.remote.as_ref()) {
        | (Input::Documents { values, gathered }, _) => process(values, gathered, options, enrichment).await,
        | (Input::Remote(responses), Some(remote)) => remote.process(responses, options),
        | (Input::Remote(_), None) => Err(eyre!("Missing remote gather request")),
    }
}
fn expand(inputs: &[String], filters: &FilterSet, max_depth: Option<usize>) -> Vec<String> {
    inputs
        .iter()
        .flat_map(|value| {
            let path = file_uri_to_path(value).unwrap_or_else(|_| PathBuf::from(value));
            match path.exists() {
                | true => files_all_with_max_depth(path, None::<Vec<String>>, max_depth)
                    .into_iter()
                    .filter(|path| path.is_file())
                    .map(|path| path.display().to_string())
                    .collect(),
                | false => vec![value.clone()],
            }
        })
        .filter(|value| filters.matches(value))
        .collect()
}
fn is_excluded(value: &str, options: &Options) -> bool {
    let path = Path::new(value);
    let output = options.output.as_ref().is_some_and(|output| output.same_as(path));
    let database = options.extension.database_path.as_ref().is_some_and(|database| {
        let wal = PathBuf::from(format!("{}-wal", database.display()));
        let shm = PathBuf::from(format!("{}-shm", database.display()));
        database.same_as(path) || wal.as_path().same_as(path) || shm.as_path().same_as(path)
    });
    output || database
}
async fn prepare(options: &Options, scrape: Option<&Scrape>, enrichment: Option<&Enrichment>) -> ApiResult<Prepared<Input>> {
    match (options.extension.remote.as_ref(), scrape) {
        | (Some(remote), _) => remote
            .fetch(options.extension.resolve, options.common.offline)
            .await
            .and_then(|responses| {
                responses
                    .iter()
                    .flat_map(|response| {
                        let RemoteSearchResponse {
                            provider,
                            total,
                            offset,
                            has_more,
                            matches,
                            ..
                        } = response;
                        let metadata = serde_json::to_vec(&(total, offset, has_more)).map(|content| (format!("{provider}:metadata"), content));
                        once(metadata).chain(
                            matches
                                .iter()
                                .map(move |value| serde_json::to_vec(value).map(|content| (format!("{provider}:{}", value.identifier), content))),
                        )
                    })
                    .collect::<serde_json::Result<Vec<_>>>()
                    .map(|entries| Prepared::new(Input::Remote(responses), Fingerprint::from_entries(entries)))
                    .map_err(Into::into)
            }),
        | (None, Some(scrape)) => match scrape.load(&options.extension.input, options.common.offline).await {
            | Ok((values, extractions)) => {
                let gathered = Gathered {
                    extractions,
                    ..Gathered::default()
                };
                prepare_values(values, gathered, options.extension.resolve).await
            }
            | Err(why) => Err(why),
        },
        | (None, None) => prepare_documents(options, enrichment).await,
    }
}
async fn prepare_documents(options: &Options, enrichment: Option<&Enrichment>) -> ApiResult<Prepared<Input>> {
    let common = &options.common;
    let DiscoveryExtension {
        enrich,
        input,
        max_depth,
        merge_request,
        resolve,
        text,
        watching,
        ..
    } = &options.extension;
    let offline = common.offline;
    let stdin_watched = *watching && (input.iter().any(|value| value == "-") || is_stdin_piped());
    let enrich_offline = offline && *enrich;
    let merge_request_offline = offline && *merge_request;
    let resolve_offline = offline && *resolve;
    match (stdin_watched, enrich_offline, resolve_offline, merge_request_offline) {
        | (true, _, _, _) => Err(eyre!("Standard input cannot be used with --watch")),
        | (_, true, _, _) => Err(eyre!("--enrich cannot be used with --offline")),
        | (_, _, true, _) => Err(eyre!("--resolve cannot be used with --offline")),
        | (_, _, _, true) => Err(eyre!("--merge-request cannot be used with --offline")),
        | (false, false, false, false) => {
            let stdin = read_stdin().filter(|content| !content.trim().is_empty());
            match (input.iter().any(|value| value == "-"), stdin) {
                | (true, None) => Err(eyre!("No content received from standard input")),
                | (_, stdin) => {
                    let has_content = !text.is_empty() || stdin.is_some();
                    let inputs = match (*merge_request, input.is_empty(), has_content) {
                        | (true, _, _) => files_from_gitlab_merge_request(None::<Vec<String>>)
                            .await
                            .into_iter()
                            .map(|path| path.display().to_string())
                            .collect(),
                        | (false, true, false) => vec![".".to_string()],
                        | (false, _, _) => input.iter().filter(|value| value.as_str() != "-").cloned().collect(),
                    };
                    let items = text
                        .iter()
                        .enumerate()
                        .map(|(index, content)| {
                            Ok(SourceDocument::init()
                                .content(content)
                                .format("text")
                                .source(format!("<text:{}>", index.saturating_add(1)))
                                .build())
                        })
                        .chain(stdin.map(|content| Ok(SourceDocument::init().content(content).format("text").source("<stdin>").build())))
                        .collect::<Vec<_>>();
                    match FilterSet::try_from((common.ignore.as_slice(), common.filter.as_slice())) {
                        | Ok(filters) => {
                            let expanded = expand(&inputs, &filters, *max_depth)
                                .into_iter()
                                .filter(|value| !is_excluded(value, options))
                                .collect::<Vec<_>>();
                            let inputs = match enrichment {
                                | Some(enrichment) => enrichment.review.checked_inputs(expanded),
                                | None => Ok(expanded),
                            };
                            let evidence = enrichment.map_or(Ok(None), Enrichment::current_evidence);
                            match (inputs, evidence) {
                                | (Ok(inputs), Ok(evidence)) => {
                                    let loaded = join_all(inputs.iter().map(|value| SourceDocument::load(value.as_str(), offline))).await;
                                    let values = items.into_iter().chain(loaded).collect::<Vec<_>>();
                                    let gathered = Gathered {
                                        evidence,
                                        ..Gathered::default()
                                    };
                                    prepare_values(values, gathered, *resolve).await
                                }
                                | (Err(why), _) | (_, Err(why)) => Err(why),
                            }
                        }
                        | Err(why) => Err(why),
                    }
                }
            }
        }
    }
}
/// Resolve identifiers when asked and fingerprint everything that can change the report.
async fn prepare_values(values: Vec<ApiResult<SourceDocument>>, gathered: Gathered, resolve: bool) -> ApiResult<Prepared<Input>> {
    let entries = values
        .iter()
        .enumerate()
        .map(|(index, value)| match value {
            | Ok(document) => (
                format!("{}:{}:{}", document.source, document.format, index),
                document.content.as_bytes().to_vec(),
            ),
            | Err(why) => (format!("error:{index}"), why.to_string().into_bytes()),
        })
        .collect::<Vec<_>>();
    let extracted = gathered.extractions.iter().map(|value| {
        let unresolved = value.unresolved().into_iter().map(Field::path).collect::<Vec<_>>();
        (
            format!("{}:fields", value.source().final_uri),
            json!([value.data(), unresolved]).to_string().into_bytes(),
        )
    });
    let evidence = gathered
        .evidence
        .iter()
        .map(|document| (format!("<evidence>:{}", document.source.uri), document.content.as_bytes().to_vec()));
    let entries = entries.into_iter().chain(extracted).chain(evidence).collect::<Vec<_>>();
    let resolved = match resolve {
        | true => {
            let sources = values.iter().filter_map(|value| value.as_ref().ok().cloned()).collect::<Vec<_>>();
            Some(Records::from(sources).resolve().await)
        }
        | false => None,
    };
    match resolved.as_ref() {
        | Some(records) => serde_json::to_value(records)
            .map(|value| remove_fields(value, &["observed_at"]))
            .and_then(|value| serde_json::to_vec(&value))
            .map(|content| entries.into_iter().chain([("<resolved>".to_string(), content)]).collect())
            .map_err(color_eyre::Report::from),
        | None => Ok(entries),
    }
    .map(|entries| {
        let input = Input::Documents {
            values,
            gathered: Gathered { resolved, ..gathered },
        };
        Prepared::new(input, Fingerprint::from_entries(entries))
    })
}
async fn process(values: Vec<ApiResult<SourceDocument>>, gathered: Gathered, options: &Options, enrichment: Option<&Enrichment>) -> ApiResult<()> {
    let load_checks = values
        .iter()
        .filter_map(|value| {
            value
                .as_ref()
                .err()
                .map(|why| check_err!(CheckCategory::Schema, message: why.to_string()))
        })
        .collect::<CheckBatch>();
    let sources = SourceDocuments::from(values.into_iter().filter_map(core::result::Result::ok).collect::<Vec<_>>());
    match enrichment.map_or(Ok(()), |enrichment| enrichment.check_sources(&sources)) {
        | Ok(()) => {
            let policy = GatherOutputPolicy::from(options);
            let capabilities = enrichment.map(|enrichment| enrichment.capabilities_with(gathered.evidence.clone()));
            let enriched = sources.enrich_with(capabilities.as_ref()).await;
            let presented = enrichment.map_or(Ok(()), |enrichment| enrichment.present(&enriched, policy));
            let lines = enriched.iter().filter_map(|source| source.json.as_ref()).collect::<Vec<_>>();
            let failures = enriched.iter().flat_map(|source| source.failures.clone()).collect::<Vec<_>>();
            let is_raw = options.extension.format == Some(OutputFormat::Raw) && !lines.is_empty();
            match (presented, is_raw) {
                | (Ok(()), true) => {
                    lines.iter().for_each(|line| println!("{line}"));
                    match failures.is_empty() {
                        | true => Ok(()),
                        | false => Err(eyre!("Enrichment completed with {} provider failure(s)", failures.len())),
                    }
                }
                | (Ok(()), false) => {
                    let documents = enriched.into_iter().map(|source| source.document).collect::<Vec<_>>();
                    SourceDocuments::from(documents).process(load_checks, failures, options, gathered).await
                }
                | (Err(why), _) => Err(why),
            }
        }
        | Err(why) => Err(why),
    }
}
pub(crate) async fn run(options: Options, watch: Option<WatchOptions>, scrape: Option<Scrape>, enrichment: Option<Enrichment>) -> ApiResult<()> {
    let requested = enrichment.as_ref();
    let checked = requested.map_or(Ok(()), |enrichment| enrichment.check_output(GatherOutputPolicy::from(&options)));
    match (checked, watch) {
        | (Ok(()), Some(watch)) => {
            let has_remote_input = options
                .extension
                .input
                .iter()
                .map(|value| Location::from(value.as_str()).scheme())
                .any(|scheme| scheme.is_http() || scheme.is_https());
            let network = options.extension.enrich
                || options.extension.remote.is_some()
                || options.extension.merge_request
                || options.extension.resolve
                || has_remote_input;
            let roots = options.extension.roots();
            let watch = WatchOptions { network, ..watch };
            watch::run(
                "gather",
                &roots,
                watch,
                || prepare(&options, scrape.as_ref(), requested),
                |input| execute(input, &options, requested),
            )
            .await
        }
        | (Ok(()), None) => match prepare(&options, scrape.as_ref(), requested).await {
            | Ok(prepared) => execute(prepared.value, &options, requested).await,
            | Err(why) => Err(why),
        },
        | (Err(why), _) => Err(why),
    }
}

#[cfg(test)]
mod tests;
