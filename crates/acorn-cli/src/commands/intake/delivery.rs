//! Explicit callback review, exact selection and durable delivery receipts.
use crate::io::write_stdout;
use acorn::io::api::webhooks::{
    store::{
        reviewed::{checksum, destination_checksum, destination_origin, Snapshot},
        CallbackWorker, OperationQueue,
    },
    CallbackDestination, CallbackResolver, CallbackTarget, ErrorKind, WebhookError,
};
use acorn::io::config::ApplicationConfiguration;
use acorn::io::http::ReqwestHttpService;
use acorn_schema::validation::Validate;
use alloc::collections::BTreeSet;
use color_eyre::eyre::{eyre, Result};
use jiff::SignedDuration;
use serde::Serialize;
use serde_json::json;
use std::{
    env,
    fs::File,
    io::Read,
    path::{Path, PathBuf},
};

#[derive(Clone, eserde::Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct Candidate {
    origin: String,
    snapshot: Snapshot,
    target_sha256: String,
}
struct Context {
    binding: String,
    queue: OperationQueue,
    resolver: Resolver,
}
#[derive(eserde::Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct Envelope {
    plan: Plan,
    sha256: String,
}
#[derive(eserde::Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct Plan {
    configuration_sha256: String,
    records: Vec<Candidate>,
    version: u8,
}
struct Resolver {
    name: String,
    target: CallbackTarget,
}
impl Context {
    fn read(path: &Path) -> Result<Self> {
        text(path, 256 * 1024)
            .and_then(|content| ApplicationConfiguration::parse(&content).map(|document| (content, document)))
            .and_then(|(content, document)| document.validate().map_err(Into::into).map(|()| (content, document)))
            .and_then(|(content, document)| {
                document
                    .power_automate()
                    .ok_or_else(|| eyre!("PowerAutomate callback configuration is required"))
                    .and_then(|settings| {
                        let name = settings.callback_destination.clone();
                        let target = match env::var("ACORN_REVIEW_CALLBACK_URL") {
                            | Ok(url) => CallbackTarget::new(url).map_err(|_| eyre!("Protected callback URL is invalid")),
                            | Err(_) => document
                                .registry()
                                .variable(acorn::util::constants::env::POWER_AUTOMATE_CALLBACK_URL)
                                .and_then(|key| env::var(key).ok())
                                .ok_or_else(|| eyre!("Configured callback URL is unavailable"))
                                .and_then(|url| CallbackTarget::new(url).map_err(|_| eyre!("Invalid callback URL"))),
                        };
                        target.and_then(|target| {
                            env::var_os("ACORN_DATABASE_PATH")
                                .map(PathBuf::from)
                                .filter(|path| path.is_file())
                                .ok_or_else(|| eyre!("ACORN_DATABASE_PATH must name an existing operation database"))
                                .and_then(|database| {
                                    database
                                        .canonicalize()
                                        .and_then(|database| path.canonicalize().map(|config| (database, config)))
                                        .map_err(Into::into)
                                })
                                .and_then(|(database, config)| {
                                    let resolver = Resolver { name, target };
                                    resolver
                                        .resolve(&resolver.name)
                                        .map_err(|_| eyre!("Callback destination is unavailable"))
                                        .and_then(|destination| {
                                            serde_json::to_vec(&(
                                                config,
                                                database.clone(),
                                                checksum(content.as_bytes()),
                                                destination_checksum(&destination),
                                            ))
                                            .map_err(Into::into)
                                        })
                                        .map(|bytes| Context {
                                            binding: checksum(&bytes),
                                            queue: OperationQueue::from(database),
                                            resolver,
                                        })
                                })
                        })
                    })
            })
    }
}
impl Context {
    fn preview(&self) -> Result<Envelope> {
        self.queue
            .review_callbacks()
            .and_then(|snapshots| {
                snapshots
                    .into_iter()
                    .map(|snapshot| {
                        self.resolver
                            .resolve(&snapshot.destination)
                            .map_err(|_| eyre!("A queued callback has no configured destination"))
                            .and_then(|destination| {
                                destination_origin(&destination).map(|origin| Candidate {
                                    origin,
                                    snapshot,
                                    target_sha256: destination_checksum(&destination),
                                })
                            })
                    })
                    .collect::<Result<Vec<_>>>()
            })
            .and_then(|records| {
                let plan = Plan {
                    configuration_sha256: self.binding.clone(),
                    records,
                    version: 1,
                };
                serde_json::to_vec(&plan).map_err(Into::into).map(|bytes| Envelope {
                    plan,
                    sha256: checksum(&bytes),
                })
            })
    }
}
impl Envelope {
    fn selection(&self, sha256: &str, ids: &[String], binding: &str) -> Result<Vec<Candidate>> {
        serde_json::to_vec(&self.plan).map_err(Into::into).and_then(|bytes| {
            let stale_delivery_review = self.plan.version != 1
                || self.plan.records.len() > 64
                || sha256 != self.sha256
                || checksum(&bytes) != sha256
                || self.plan.configuration_sha256 != binding;
            if stale_delivery_review {
                Err(eyre!("Callback review or configuration changed; preview again"))
            } else if ids.is_empty() || ids.len() > 64 || ids.iter().collect::<BTreeSet<_>>().len() != ids.len() {
                Err(eyre!("Select 1–64 distinct reviewed callbacks"))
            } else {
                ids.iter()
                    .map(|id| {
                        self.plan
                            .records
                            .iter()
                            .find(|record| record.snapshot.key == *id)
                            .cloned()
                            .ok_or_else(|| eyre!("Callback was not included in this review"))
                    })
                    .collect()
            }
        })
    }
}
impl CallbackResolver for Resolver {
    fn resolve(&self, name: &str) -> Result<CallbackDestination, WebhookError> {
        if name == self.name {
            Ok(CallbackDestination::new(self.target.clone(), Vec::new()))
        } else {
            Err(WebhookError::new(ErrorKind::InvalidTarget, "Unknown reviewed callback destination"))
        }
    }
}
/// Run the additive reviewed delivery path; legacy unreviewed CLI delivery is unchanged.
pub async fn execute(
    config: &Path,
    preview_only: bool,
    review: Option<&Path>,
    sha256: Option<&str>,
    ids: &[String],
    yes: bool,
    offline: bool,
) -> Result<()> {
    let ready = if preview_only && review.is_none() && sha256.is_none() && ids.is_empty() && !yes {
        Context::read(config).map(|context| (context, None))
    } else if !preview_only && !offline && yes {
        review
            .zip(sha256)
            .ok_or_else(|| eyre!("Reviewed delivery requires --review, --sha256, --callback-id and --yes"))
            .and_then(|(path, digest)| {
                text(path, 1024 * 1024)
                    .and_then(|content| eserde::json::from_str::<Envelope>(&content).map_err(|_| eyre!("Invalid callback review")))
                    .map(|envelope| (envelope, digest))
            })
            .and_then(|(envelope, digest)| {
                Context::read(config).and_then(|context| {
                    envelope
                        .selection(digest, ids, &context.binding)
                        .map(|selected| (context, Some(selected)))
                })
            })
    } else {
        Err(eyre!(
            "Use --preview for read-only review, or explicitly confirm online reviewed delivery with --yes"
        ))
    };
    let result = match ready {
        | Ok((context, None)) => context.preview().and_then(|review| serde_json::to_value(review).map_err(Into::into)),
        | Ok((context, Some(selected))) => {
            let verified = selected
                .iter()
                .try_for_each(|candidate| context.queue.verify_callback_review(&candidate.snapshot, &candidate.target_sha256));
            match verified {
                | Ok(()) => {
                    let worker = CallbackWorker::new(
                        context.queue,
                        ReqwestHttpService::default(),
                        context.resolver,
                        SignedDuration::from_mins(5),
                    );
                    let mut outcomes = Vec::new();
                    let mut stopped = false;
                    for candidate in selected {
                        if stopped {
                            outcomes.push(json!({"key":candidate.snapshot.key,"state":"pending"}));
                        } else {
                            let fresh = Context::read(config).map(|current| current.binding == context.binding).unwrap_or(false);
                            let delivered = if fresh {
                                worker.run_reviewed(&candidate.snapshot, &candidate.target_sha256).await
                            } else {
                                Err(eyre!("Configuration changed; preview again"))
                            };
                            match delivered {
                                | Ok(receipt) => outcomes.push(json!({"key":candidate.snapshot.key,"state":"delivered","receipt":receipt})),
                                | Err(_) => {
                                    stopped = true;
                                    outcomes.push(json!({"key":candidate.snapshot.key,"state":"failed","message":"Delivery failed or the review became stale. Inspect the durable queue before retrying."}));
                                }
                            }
                        }
                    }
                    Ok(json!({"outcomes":outcomes,"stopped":stopped}))
                }
                | Err(why) => Err(why),
            }
        }
        | Err(why) => Err(why),
    };
    result
        .and_then(|value| serde_json::to_string_pretty(&value).map_err(Into::into))
        .map(|value| write_stdout(format!("{value}\n")))
}
/// Inspect durable results for an exact retained review without network activity.
pub fn receipts(config: &Path, review: Option<&Path>, sha256: Option<&str>, ids: &[String]) -> Result<()> {
    review
        .zip(sha256)
        .ok_or_else(|| eyre!("Receipt inspection requires --review and --sha256"))
        .and_then(|(path, digest)| {
            text(path, 1024 * 1024)
                .and_then(|content| eserde::json::from_str::<Envelope>(&content).map_err(|_| eyre!("Invalid callback review")))
                .map(|envelope| (envelope, digest))
        })
        .and_then(|(envelope, digest)| {
            Context::read(config).and_then(|context| envelope.selection(digest, ids, &context.binding).map(|selected| (context, selected)))
        })
        .map(|(context, selected)| {
            selected
                .iter()
                .map(|candidate| context.queue.reviewed_callback_outcome(&candidate.snapshot, &candidate.target_sha256)
                    .unwrap_or_else(|_|json!({"key":candidate.snapshot.key,"state":"unavailable","message":"No matching durable outcome is available; inspect the queue before retrying."})))
                .collect::<Vec<_>>()
        })
        .map(|outcomes| json!({"outcomes":outcomes,"read_only":true}))
        .and_then(|value| serde_json::to_string_pretty(&value).map_err(Into::into))
        .map(|value| write_stdout(format!("{value}\n")))
}
fn text(path: &Path, limit: u64) -> Result<String> {
    File::open(path)
        .map_err(|_| eyre!("Selected review/configuration file is unavailable"))
        .and_then(|file| {
            let mut content = String::new();
            file.take(limit.saturating_add(1))
                .read_to_string(&mut content)
                .map_err(|_| eyre!("Selected file is not UTF-8"))
                .and_then(|_| {
                    if content.len() as u64 <= limit {
                        Ok(content)
                    } else {
                        Err(eyre!("Selected file exceeds review limits"))
                    }
                })
        })
}

#[cfg(test)]
mod tests;
