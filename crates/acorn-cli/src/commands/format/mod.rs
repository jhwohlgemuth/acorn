use crate::{
    cli::{arguments::EnrichArgs, resolve_paths, CommandOptions},
    commands::{preflight, review::DocumentReview},
    io::interactive::{PromptOutcome, Viewport},
};
#[cfg(feature = "exec")]
use acorn::exec::config::ExecutionOrigin;
use acorn::{
    fail,
    io::{
        config::application::{ApplicationConfiguration, Hook},
        enrichment::{
            agent::AssistedPlan,
            planner::{Capability, EnrichmentPlan, HostCapabilities, PlanOptions},
            Enrich, EnrichmentMetadata, Pipeline,
        },
        mcp::normalize_metadata_file,
        slice_path,
        vocabulary::write_vocabulary_report_audits,
        workflow::{self, Change, EnrichmentResult, EnrichmentSelection, Plan, ProposalReview, Workflow, WorkflowExtension},
        ApiResult, InputOutput,
    },
    util::{constants::app::DISPLAY_PATH_CHARACTER_COUNT, StringConversion},
};
#[cfg(feature = "exec")]
use acorn_acre::WorkflowAction;
use acorn_core::{options::CommonRuntime, Location};
use acorn_diff::UnifiedDiffOptions;
use acorn_host::terminal::{escape_controls, stdout_text, Label};
use acorn_schema::{
    enrichment::Provider,
    standard::rads::ResearchActivity,
    standard::Standard,
    standard::{cff::Cff, datacite, dublin_core::DublinCoreDocument, invenio},
    validation::Validate,
    vocabulary::VocabularyReport,
};
use clap_verbosity_flag::log::Level;
use color_eyre::eyre::{eyre, Report, Result};
use core::iter::once;
use owo_colors::OwoColorize;
use rayon::iter::{IntoParallelRefIterator, ParallelIterator};
use serde::{de::DeserializeOwned, Serialize};
use std::{
    fs::write,
    io::{self, IsTerminal},
    path::{Path, PathBuf},
};
use tracing::info;

mod acre;
/// Enrichment that a workflow runs on each document of one standard.
type Capabilities<T> = Box<dyn Enrich<(Location, T), Output = ApiResult<EnrichmentResult<T>>>>;
struct FormatResult {
    audit: Option<VocabularyAudit>,
    feedback: String,
}
struct StandardOptions<'a> {
    command: &'a CommandOptions,
    configuration: &'a ApplicationConfiguration,
    enrichment: &'a EnrichArgs,
    explicit_configuration: bool,
    path: &'a Option<PathBuf>,
    root: &'a Path,
    standard: Standard,
}
struct VocabularyAudit {
    after: String,
    before: String,
    path: PathBuf,
    reports: Vec<VocabularyReport>,
    source: String,
}
impl EnrichArgs {
    /// Leave out an earlier report. Refuse several documents with one evidence document, and a report that would replace an input.
    fn checked_paths(&self, paths: Vec<PathBuf>) -> Result<Vec<PathBuf>, Report> {
        self.review
            .checked_inputs(paths)
            .and_then(|paths| match self.inference.is_some() && paths.len() > 1 {
                | true => Err(eyre!("--inference works on one file at a time, but {} files are selected", paths.len())),
                | false => Ok(paths),
            })
    }
}
impl StandardOptions<'_> {
    /// Look people up in ORCID, the only enrichment that other standards support.
    fn person_lookup<T>(&self) -> Result<Capabilities<T>, Report>
    where
        T: EnrichmentMetadata + 'static,
    {
        let EnrichArgs {
            inference, provider, review, ..
        } = self.enrichment;
        let standard = self.standard;
        let is_orcid = provider.iter().all(|selected| *selected == Provider::Orcid);
        match (is_orcid, inference.is_some() || review.report.is_some()) {
            | (false, _) => Err(eyre!("Only the ORCID provider supports enrichment for the {standard} standard")),
            | (true, true) => Err(eyre!("--inference and --report are not supported for the {standard} standard")),
            | (true, false) => Ok(Box::new(Pipeline::new(vec![Provider::Orcid]))),
        }
    }
    /// Plan the selected providers for a research activity, and a model only when it was asked for.
    fn reviewed_plan(&self) -> Result<Capabilities<ResearchActivity>, Report> {
        let EnrichArgs {
            enrich,
            inference,
            model,
            provider,
            review,
        } = self.enrichment;
        let providers = provider.iter().copied().map(Capability::Provider);
        let selected = match provider.is_empty() {
            | true => Vec::new(),
            | false => once(Capability::Vocabulary).chain(providers).collect(),
        };
        let planned = EnrichmentPlan::new(PlanOptions {
            capabilities: selected,
            fuzzy: self.command.fuzzy,
            offline: self.command.offline,
            ..PlanOptions::default()
        });
        let agent = match enrich {
            | true => review.agent(*inference, model, self.command.offline),
            | false => Ok(None),
        };
        planned.and_then(|plan| {
            agent.map(|agent| {
                let assisted = AssistedPlan {
                    agent,
                    plan,
                    runner: Box::new(HostCapabilities),
                };
                Box::new(assisted) as Capabilities<ResearchActivity>
            })
        })
    }
    fn config_is_unsupported(&self) -> Option<Report> {
        match (self.explicit_configuration, self.configuration.has_hook(Hook::Format)) {
            #[cfg(not(feature = "exec"))]
            | (true, _) => Some(eyre!("--config requires the `exec` feature")),
            #[cfg(not(feature = "exec"))]
            | (false, true) => Some(eyre!("configured Rhai format hooks require the `exec` feature")),
            | _ => None,
        }
    }
}
fn finish_format_results(results: Vec<Result<FormatResult, Report>>) -> Result<(), Report> {
    let audits = results
        .iter()
        .filter_map(|result| result.as_ref().ok().and_then(|result| result.audit.as_ref()))
        .collect::<Vec<_>>();
    write_vocabulary_report_audits(audits.iter().map(|audit| {
        (
            audit.source.as_str(),
            audit.before.as_str(),
            audit.after.as_str(),
            audit.reports.as_slice(),
        )
    }))
    .map_err(Report::msg)
    .or_else(|audit_error| {
        audits
            .iter()
            .try_for_each(|audit| write(&audit.path, &audit.before))
            .map_err(|rollback_error| eyre!("{audit_error}; rollback failed — {rollback_error}"))
            .and_then(|()| Err(audit_error))
    })
    .and_then(|_| results.into_iter().collect::<Result<Vec<_>, _>>().map(|_| ()))
}
async fn format<T>(path: &Option<PathBuf>, options: &CommandOptions) -> Result<(), Report>
where
    T: InputOutput + Serialize,
{
    resolve_paths(path, options).await.and_then(|paths| {
        let viewport = match options.interactive {
            | true => Viewport::open().map(Some),
            | false => Ok(None),
        };
        viewport.and_then(|mut viewport| {
            viewport
                .as_mut()
                .map_or(Ok(()), |viewport| viewport.push("Formatting selected files"))
                .and_then(|()| {
                    let results = paths.par_iter().map(|path| format_file::<T>(path, options)).collect::<Vec<_>>();
                    viewport
                        .as_mut()
                        .map_or(Ok(()), |viewport| {
                            paths.iter().zip(&results).try_for_each(|(path, result)| {
                                viewport.push(match result {
                                    | Ok(result) => result.feedback.clone(),
                                    | Err(why) => format!("{}: failed — {why}", path.display()),
                                })
                            })
                        })
                        .and_then(|()| finish_format_results(results))
                })
        })
    })
}
fn format_diff(old: &str, new: &str, path: &Path, color: bool) -> String {
    let before_label = format!("a/{}", path.display());
    let after_label = format!("b/{}", path.display());
    let diff = UnifiedDiffOptions::new()
        .diff(old, new, &before_label, &after_label)
        .unwrap_or_else(|why| format!("Diff omitted: {why}\n"));
    let colorize = |line: &str| match line {
        | line if line.starts_with("--- ") || line.starts_with('-') => line.red().to_string(),
        | line if line.starts_with("+++ ") || line.starts_with('+') => line.green().to_string(),
        | line if line.starts_with("@@") => line.cyan().to_string(),
        | line => line.dimmed().to_string(),
    };
    match color {
        | false => stdout_text(diff),
        | true => escape_controls(&diff).split_inclusive('\n').map(colorize).collect(),
    }
}
fn format_file<T>(path: &Path, options: &CommandOptions) -> Result<FormatResult, Report>
where
    T: InputOutput + Serialize,
{
    normalize_metadata_file::<T>(path, options.fuzzy)
        .map_err(|why| {
            if !options.interactive {
                fail!("Read metadata — {why}");
            }
            eyre!("Read metadata — {why}")
        })
        .and_then(|normalized| {
            let feedback = match normalized.before == normalized.content {
                | true => format!("No format changes for {}", path.display()),
                | false if options.dry_run => format!(
                    "Dry run: {}\n{}",
                    path.display(),
                    format_diff(&normalized.before, &normalized.content, path, !options.no_color)
                ),
                | false => format!("Formatted {}", path.display()),
            };
            write_formatted_content(path, options, &normalized.before, &normalized.content).map(|applied| FormatResult {
                audit: match applied {
                    | false => None,
                    | true => Some(VocabularyAudit {
                        after: normalized.content,
                        before: normalized.original,
                        path: path.to_path_buf(),
                        reports: normalized.reports,
                        source: path.display().to_string(),
                    }),
                },
                feedback,
            })
        })
}
pub async fn run(config: &Option<PathBuf>, enrichment: &EnrichArgs, standard: Standard, options: &CommandOptions) -> Result<(), Report> {
    match options.interactive && !(io::stdin().is_terminal() && io::stdout().is_terminal()) {
        | true => Err(eyre!("--interactive requires terminal input and output")),
        | false => run_validated(config, enrichment, standard, options).await,
    }
}
async fn run_as<T>(options: StandardOptions<'_>, capabilities: Result<Capabilities<T>, Report>) -> Result<(), Report>
where
    T: Clone + DeserializeOwned + EnrichmentMetadata + InputOutput + Send + Serialize + Sync + Validate + 'static,
{
    let is_planned = options.enrichment.enrich || options.configuration.has_hook(Hook::Format) || options.command.interactive;
    match (options.config_is_unsupported(), capabilities) {
        | (Some(why), _) | (None, Err(why)) => Err(why),
        | (None, Ok(capabilities)) if is_planned => run_workflow::<T>(options, capabilities).await,
        | (None, Ok(_)) => format::<T>(options.path, options.command).await,
    }
}
async fn run_format_only<T>(options: StandardOptions<'_>) -> Result<(), Report>
where
    T: InputOutput + Serialize,
{
    let has_unsupported_hook = options.explicit_configuration || options.configuration.has_hook(Hook::Format);
    match (options.enrichment.enrich, has_unsupported_hook) {
        | (true, _) => Err(eyre!("Enrichment is not supported for the {} standard", options.standard)),
        | (false, true) => Err(eyre!("Format hooks are not supported for the {} standard", options.standard)),
        | (false, false) => format::<T>(options.path, options.command).await,
    }
}
async fn run_validated(config: &Option<PathBuf>, enrichment: &EnrichArgs, standard: Standard, options: &CommandOptions) -> Result<(), Report> {
    preflight!(options);
    match standard {
        | Standard::ApplicationConfigurationResearchEnablement => acre::run(&options.path, options, config, enrichment).await,
        | _ => match enrichment.enrich && options.offline {
            | true => Err(eyre!("--enrich cannot be used with --offline")),
            | false => match ApplicationConfiguration::load_with_path(config) {
                | Err(why) => Err(why),
                | Ok((configuration, resolved)) => {
                    let root = ApplicationConfiguration::root(&resolved);
                    let standard_options = StandardOptions {
                        command: options,
                        configuration: &configuration,
                        enrichment,
                        explicit_configuration: config.is_some(),
                        path: &options.path,
                        root: &root,
                        standard,
                    };
                    match standard {
                        | Standard::CitationFileFormat => {
                            let capabilities = standard_options.person_lookup();
                            run_as::<Cff>(standard_options, capabilities).await
                        }
                        | Standard::Datacite => {
                            let capabilities = standard_options.person_lookup();
                            run_as::<datacite::Record>(standard_options, capabilities).await
                        }
                        | Standard::DublinCore => run_format_only::<DublinCoreDocument>(standard_options).await,
                        | Standard::Invenio => {
                            let capabilities = standard_options.person_lookup();
                            run_as::<invenio::Record>(standard_options, capabilities).await
                        }
                        | Standard::ResearchActivityData => {
                            let capabilities = standard_options.reviewed_plan();
                            run_as::<ResearchActivity>(standard_options, capabilities).await
                        }
                        | _ => Err(eyre!("Formatting is not supported for the {standard} standard")),
                    }
                }
            },
        },
    }
}
async fn run_workflow<T>(standard: StandardOptions<'_>, capabilities: Capabilities<T>) -> Result<(), Report>
where
    T: Clone + DeserializeOwned + EnrichmentMetadata + InputOutput + Send + Serialize + Sync + Validate + 'static,
{
    let StandardOptions {
        command: options,
        configuration,
        enrichment,
        explicit_configuration,
        path,
        root,
        ..
    } = standard;
    let enrich = enrichment.enrich;
    let workflow_options = workflow::Options::init()
        .common(CommonRuntime {
            dry_run: options.dry_run,
            no_color: options.no_color,
            offline: options.offline,
            threads: options.threads,
            ..CommonRuntime::default()
        })
        .extension(WorkflowExtension {
            check: false,
            enrich,
            format: true,
            fuzzy: options.fuzzy,
            show_changes: options.verbose.log_level().is_some(),
            ..WorkflowExtension::default()
        })
        .build();
    match resolve_paths(path, options).await.and_then(|paths| enrichment.checked_paths(paths)) {
        | Ok(paths) => {
            let canonical = paths
                .iter()
                .map(|path| path.canonicalize())
                .collect::<std::io::Result<Vec<_>>>()
                .map_err(|why| eyre!("Resolve formatting inputs — {why}"))?;
            let sources = canonical
                .iter()
                .map(|path| Location::from(&path.display().to_string()))
                .collect::<Vec<_>>();
            let viewport = match options.interactive {
                | true => Viewport::open().map(Some),
                | false => Ok(None),
            };
            match viewport {
                | Err(why) => Err(why),
                | Ok(mut viewport) => {
                    let planned = match viewport.as_mut() {
                        | Some(viewport) => {
                            let options = workflow_options.clone();
                            let operation = Workflow::<T>::plan(&sources, options, Some(capabilities.as_ref()));
                            viewport.spin("Planning format", operation).await
                        }
                        | None => {
                            let plan = Workflow::<T>::plan(&sources, workflow_options.clone(), Some(capabilities.as_ref())).await;
                            plan.map(PromptOutcome::Selected)
                        }
                    };
                    let reviewed = planned.and_then(|outcome| match outcome {
                        | PromptOutcome::Cancelled => Err(eyre!("Interactive formatting cancelled")),
                        | PromptOutcome::Selected(mut plan) => viewport
                            .as_mut()
                            .map_or(Ok(()), |viewport| {
                                plan.changes
                                    .iter()
                                    .try_for_each(|change| match change {
                                        | Change::Document {
                                            changed,
                                            content,
                                            original,
                                            source,
                                            ..
                                        } => viewport.push(match (*changed, options.dry_run) {
                                            | (false, _) => format!("No format changes for {source}"),
                                            | (true, true) => format!(
                                                "Dry run: {source}\n{}",
                                                format_diff(original, content, &PathBuf::from(source.to_string()), !options.no_color)
                                            ),
                                            | (true, false) => format!("Planned format changes for {source}"),
                                        }),
                                        | _ => Ok(()),
                                    })
                                    .and_then(|()| review_proposals(&mut plan, viewport, options.no_color))
                                    .and_then(|()| {
                                        (0..plan.changes.len()).try_for_each(|index| loop {
                                            match plan.changes.get(index).and_then(|change| change.decisions().first()).cloned() {
                                                | None => break Ok(()),
                                                | Some(decision) => {
                                                    let mut choices = decision
                                                        .candidates
                                                        .iter()
                                                        .map(|candidate| {
                                                            format!("{} — {} [{}]", candidate.label, candidate.key.value, candidate.evidence_source)
                                                        })
                                                        .collect::<Vec<_>>();
                                                    choices.push("Skip — leave this field unchanged".to_string());
                                                    let prompt = decision.summary();
                                                    let outcome =
                                                        viewport.choose(&prompt, &choices, options.no_color).and_then(|outcome| match outcome {
                                                            | PromptOutcome::Cancelled => Err(eyre!("Interactive formatting cancelled")),
                                                            | PromptOutcome::Selected(selected) if selected == decision.candidates.len() => {
                                                                plan.apply_decision(index, EnrichmentSelection::Skip)
                                                            }
                                                            | PromptOutcome::Selected(selected) => decision
                                                                .candidates
                                                                .get(selected)
                                                                .ok_or_else(|| eyre!("Selected enrichment candidate is unavailable"))
                                                                .and_then(|candidate| {
                                                                    plan.apply_decision(index, EnrichmentSelection::Choose(candidate.key.clone()))
                                                                }),
                                                        });
                                                    match outcome {
                                                        | Ok(()) => {}
                                                        | Err(why) => break Err(why),
                                                    }
                                                }
                                            }
                                        })
                                    })
                            })
                            .map(|()| plan),
                    });
                    drop(viewport);
                    let shown = reviewed.and_then(|plan| {
                        let reviews = plan.changes.iter().filter_map(reviewed_change).collect::<Vec<_>>();
                        // An interactive run has shown each review in the viewport.
                        if !options.interactive && options.verbose.log_level().is_some() {
                            reviews.iter().for_each(DocumentReview::print);
                        }
                        enrichment.review.write_report(&reviews).map(|()| plan)
                    });
                    match shown {
                        #[cfg(feature = "exec")]
                        | Ok(plan) => {
                            let hooks = match enrich {
                                | true => vec![WorkflowAction::Enrich, WorkflowAction::Format],
                                | false => vec![WorkflowAction::Format],
                            };
                            plan.apply(
                                workflow_options,
                                configuration,
                                root,
                                &hooks,
                                ExecutionOrigin::Local,
                                explicit_configuration,
                            )
                        }
                        #[cfg(not(feature = "exec"))]
                        | Ok(plan) => {
                            let _ = (configuration, explicit_configuration, root);
                            plan.apply_enriched(workflow_options)
                        }
                        | Err(why) => Err(why),
                    }
                }
            }
        }
        | Err(why) => Err(why),
    }
}
/// Show what enrichment found, then ask about each proposal. Nothing is written here.
fn review_proposals<T>(plan: &mut Plan<T>, viewport: &mut Viewport, no_color: bool) -> Result<(), Report>
where
    T: DeserializeOwned + InputOutput + Serialize + Validate,
{
    let options = ["Decline — leave this field empty", "Accept — add this text"].map(str::to_string);
    (0..plan.changes.len()).try_for_each(|index| {
        let review = plan.changes.get(index).and_then(reviewed_change).map(|found| found.to_string());
        review.map_or(Ok(()), |text| viewport.push(text)).and_then(|()| loop {
            let waiting = plan.changes.get(index).and_then(|change| change.proposals().first());
            let asked = waiting.map(|proposal| viewport.choose(&proposal.to_string(), &options, no_color));
            let settled = match asked {
                | None => Ok(false),
                | Some(Ok(PromptOutcome::Cancelled)) => Err(eyre!("Interactive formatting cancelled")),
                | Some(Ok(PromptOutcome::Selected(0))) => plan.review_proposal(index, ProposalReview::Decline).map(|()| true),
                | Some(Ok(PromptOutcome::Selected(_))) => plan.review_proposal(index, ProposalReview::Accept).map(|()| true),
                | Some(Err(why)) => Err(why),
            };
            match settled {
                | Ok(true) => {}
                | Ok(false) => break Ok(()),
                | Err(why) => break Err(why),
            }
        })
    })
}
fn reviewed_change<T>(change: &Change<T>) -> Option<DocumentReview<'_>>
where
    T: InputOutput + Serialize,
{
    let source = match change {
        | Change::Document { source, .. } => source.to_string(),
        | Change::Check(_) => String::new(),
    };
    change.report().map(|result| DocumentReview::new(&source, change.is_changed(), result))
}
fn write_formatted_content(path: &Path, options: &CommandOptions, old_content: &str, new_content: &str) -> Result<bool, Report> {
    match old_content == new_content {
        | true => {
            let display_path = slice_path(path, DISPLAY_PATH_CHARACTER_COUNT);
            if !options.interactive {
                info!("=> {} No format changes for {display_path}", Label::skip());
            }
            Ok(false)
        }
        | false => {
            let CommandOptions {
                dry_run, no_color, verbose, ..
            } = options;
            if *dry_run && !options.interactive {
                let absolute_path = path.to_path_buf().to_absolute_path();
                match no_color {
                    | true => println!("{} Format {absolute_path}", Label::DRY_RUN),
                    | false => println!("{} Format {}", Label::dry_run(), absolute_path.yellow()),
                }
            }
            let should_show_changes = matches!(
                verbose.log_level(),
                Some(Level::Warn) | Some(Level::Info) | Some(Level::Debug) | Some(Level::Trace)
            );
            if (*dry_run || should_show_changes) && !options.interactive {
                print!("{}", format_diff(old_content, new_content, path, !options.no_color));
            }
            match *dry_run {
                | true => Ok(false),
                | false => write(path, new_content.as_bytes())
                    .map_err(|why| {
                        fail!("Write — {why}");
                        eyre!("Write — {why}")
                    })
                    .map(|_| {
                        if !options.interactive {
                            let label = match no_color {
                                | true => path.display().to_string(),
                                | false => path.display().cyan().to_string(),
                            };
                            info!("=> {} Formatted {label}", Label::pass());
                        }
                        true
                    }),
            }
        }
    }
}

#[cfg(test)]
mod tests;
