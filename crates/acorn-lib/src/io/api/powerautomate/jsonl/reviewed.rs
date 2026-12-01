//! Read-only preparation and exact-payload admission for manually reviewed remote intake.
use super::{config, form, gitlab, source_identity, validate_bucket, AdmittedSubmission, ApiResult, IntakeRecord, OperationQueue, PackageLifecycle};
use crate::io::api::Configuration;
use crate::io::config::application;
use color_eyre::eyre::eyre;
use std::env;

/// Admit one retained prepared record with an exact-payload transaction and no worker effects.
///
/// The caller owns review freshness, exact selection, configuration/database identity and
/// consent. An existing identity with different raw bytes or normalized payload is refused.
pub fn admit_record(queue: &OperationQueue, record: &IntakeRecord) -> ApiResult<IntakeRecord> {
    match record.admission.as_deref() {
        | Some(payload) => serde_json::from_str::<AdmittedSubmission>(payload)
            .map_err(Into::into)
            .and_then(|admission| admission.operation())
            .and_then(|operation| queue.record_reviewed_intake(record, Some(&operation))),
        | None if record.rejection.is_some() => queue.record_reviewed_intake(record, None),
        | None => Err(eyre!("Review record has neither an admission nor an explicit rejection")),
    }
}
async fn prepare_record(
    record: IntakeRecord,
    config: &config::PowerAutomateConfig,
    routing: &application::FolderRegistry,
    options: &gitlab::Options,
) -> ApiResult<IntakeRecord> {
    match serde_json::from_str::<form::Submission>(&record.raw) {
        | Ok(submission) => {
            let record = IntakeRecord {
                selector: Some(submission.project_id.clone()),
                operation_key: Some(submission.operation_key()),
                ..record
            };
            let route = routing
                .resolve_folder(&submission.project_id)
                .and_then(|folder| match folder.destination {
                    | application::Destination::GitLab { project, path } if project.parse::<u64>().ok() == config.gitlab_project_id().ok() => {
                        Ok(path)
                    }
                    | _ => Err(eyre!("Folder must resolve into the configured GitLab project")),
                });
            let normalized = route.and_then(|path| {
                submission.admit(routing, &|name| env::var(name).ok(), None).map(|admission| {
                    (
                        path,
                        form::Submission {
                            project_id: admission.folder_id,
                            ..submission
                        },
                    )
                })
            });
            match normalized {
                | Ok((path, normalized)) => match validate_bucket(routing, &normalized.project_id, config, options).await {
                    | Ok(Ok(bucket)) => {
                        let package = gitlab::Package::new(options.clone(), gitlab::PackageOptions::new(&config.package, &normalized.project_id));
                        let latest = match package {
                            | Ok(package) => package.download().await,
                            | Err(why) => Err(why),
                        };
                        match latest {
                            | Ok(latest) => {
                                let admission = normalized.admit(
                                    routing,
                                    &|name| env::var(name).ok(),
                                    latest.as_ref().map(|manifest| manifest.through.as_str()),
                                );

                                let admission_parts = (
                                    admission,
                                    normalized.intake_branch(),
                                    config.gitlab_project_id(),
                                    gitlab::service_url(options),
                                );
                                match admission_parts {
                                    | (Ok(admission), Ok(branch), Ok(project), Ok(domain)) => {
                                        let payload = AdmittedSubmission {
                                            submission: normalized,
                                            entry: admission.entry,
                                            domain,
                                            project,
                                            path,
                                            branch,
                                            bucket,
                                        };
                                        serde_json::to_string(&payload).map_err(Into::into).map(|payload| IntakeRecord {
                                            operation_key: Some(admission.operation_key),
                                            admission: Some(payload),
                                            rejection: None,
                                            ..record
                                        })
                                    }
                                    | (Err(why), _, _, _) | (_, Err(why), _, _) | (_, _, Err(why), _) | (_, _, _, Err(why)) => {
                                        Ok(rejection(record, why))
                                    }
                                }
                            }
                            | Err(why) => Err(why),
                        }
                    }
                    | Ok(Err(reason)) => Ok(rejection(record, reason)),
                    | Err(why) => Err(why),
                },
                | Err(why) => Ok(rejection(record, why)),
            }
        }
        | Err(why) => Ok(rejection(record, format!("Invalid PowerAutomate form — {why}"))),
    }
}
/// Prepare a bounded captured JSONL snapshot without opening or modifying an operation queue.
///
/// Route authorization, bucket identity and published cutoff checks use the same rules as
/// ordinary admission. Remote reads can occur; no inbox cleanup, cursor, worker or callback
/// is invoked. The caller must retain this exact result and bind it to configuration/source
/// identity before offering a separate selected-record admission action.
pub async fn prepare_snapshot(
    snapshot: &gitlab::jsonl::Snapshot,
    config: &config::PowerAutomateConfig,
    routing: &application::FolderRegistry,
    options: &gitlab::Options,
) -> ApiResult<Vec<ApiResult<IntakeRecord>>> {
    let source = match (config.gitlab_project_id(), config.intake.as_ref()) {
        | (Ok(project), Some(intake)) if options.identifier().and_then(|value| value.parse::<u64>().ok()) == Some(project) => {
            source_identity(intake, options)
        }
        | _ => Err(eyre!("Reviewed JSONL source must name the configured numeric project and inbox")),
    };
    match source {
        | Ok(_) if snapshot.lines.len() > 500 || snapshot.content.len() > 2 * 1024 * 1024 => {
            Err(eyre!("Reviewed capture exceeds 500 records or 2 MiB"))
        }
        | Ok(source) => {
            let mut records = Vec::new();
            for line in &snapshot.lines {
                let record = IntakeRecord::builder()
                    .source(source.clone())
                    .commit(snapshot.commit.clone())
                    .line(line.line)
                    .byte_offset(line.byte_offset)
                    .raw(line.raw.clone())
                    .digest(line.digest.clone())
                    .build();
                records.push(prepare_record(record, config, routing, options).await);
            }
            Ok(records)
        }
        | Err(why) => Err(why),
    }
}
fn rejection(record: IntakeRecord, why: impl ToString) -> IntakeRecord {
    IntakeRecord {
        admission: None,
        rejection: Some(why.to_string()),
        ..record
    }
}
