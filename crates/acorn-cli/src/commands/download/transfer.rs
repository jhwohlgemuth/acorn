//! Opt-in CLI adapter for the shared native transfer contract.
use crate::{cli::arguments::transfer::Reviewed, io::write_stdout};
use acorn_cmd::CancellationToken;
use acorn_host::command::transfer::{self, Plan, Provider, Request};
use color_eyre::eyre::{eyre, Result};
use secrecy::SecretString;
use serde::Serialize;
use std::{env, fs::File, io::Read, path::Path};

#[derive(eserde::Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct Envelope {
    plan: Plan,
    sha256: String,
    #[serde(default)]
    bytes: Option<u64>,
    #[serde(default)]
    disabled_reason: Option<String>,
}
async fn apply(path: &Path, review: &str, destination: &Path, consent: bool) -> Result<()> {
    let prepared = if !consent {
        Err(eyre!(
            "Review the complete plan, new destination and license evidence, then pass --consent"
        ))
    } else {
        text(path)
            .and_then(|text| eserde::json::from_str::<Envelope>(&text).map_err(Into::into))
            .and_then(|envelope| {
                if envelope.sha256 != review {
                    Err(eyre!("The supplied review does not match the selected plan"))
                } else {
                    envelope.plan.digest().map_err(|why| eyre!(why)).and_then(|actual| {
                        if actual != review {
                            Err(eyre!("Transfer plan contents changed after review"))
                        } else {
                            Ok(envelope.plan)
                        }
                    })
                }
            })
    };
    match prepared.and_then(|plan| secret(&plan.source).map(|secret| (plan, secret))) {
        | Ok((plan, secret)) => match destination.file_name().and_then(|name| name.to_str()).zip(destination.parent()) {
            | None => Err(eyre!("Choose a new named destination directory")),
            | Some((name, parent)) => match std::fs::canonicalize(if parent.as_os_str().is_empty() { Path::new(".") } else { parent }) {
                | Ok(parent) => {
                    let cancellation = CancellationToken::new();
                    let signal = cancellation.clone();
                    let handler = tokio::spawn(async move {
                        if tokio::signal::ctrl_c().await.is_ok() {
                            signal.cancel();
                        }
                    });
                    let result = transfer::apply(&plan, review, &parent, name, secret.as_ref(), false, cancellation).await;
                    handler.abort();
                    result.map_err(|why| eyre!(why)).map(|receipt| write_stdout(format!("{receipt}\n")))
                }
                | Err(_) => Err(eyre!("Destination parent must already exist")),
            },
        },
        | Err(why) => Err(why),
    }
}
async fn plan(path: &Path) -> Result<()> {
    let source = text(path)
        .and_then(|text| eserde::json::from_str::<Request>(&text).map_err(Into::into))
        .and_then(|source| {
            source
                .validate()
                .map_err(|why| eyre!(why))
                .and_then(|()| secret(&source).map(|secret| (source, secret)))
        });
    match source {
        | Ok((source, secret)) => transfer::preview(source, secret.as_ref(), false)
            .await
            .map_err(|why| eyre!(why))
            .and_then(|plan| {
                plan.digest().map_err(|why| eyre!(why)).map(|sha256| {
                    let ready = plan.ready_bytes();
                    Envelope {
                        bytes: ready.as_ref().ok().copied(),
                        disabled_reason: ready.err(),
                        plan,
                        sha256,
                    }
                })
            })
            .and_then(|envelope| serde_json::to_string_pretty(&envelope).map_err(Into::into))
            .map(|text| write_stdout(format!("{text}\n"))),
        | Err(why) => Err(why),
    }
}
/// Execute an explicitly requested reviewed transfer without initializing the ordinary CLI database.
pub async fn run(command: &Reviewed, offline: bool) -> Result<()> {
    if offline {
        Err(eyre!("Reviewed acquisition requires network access; offline mode refuses it"))
    } else {
        match command {
            | Reviewed::Plan { source } => plan(source).await,
            | Reviewed::Apply {
                plan,
                review,
                destination,
                consent,
            } => apply(plan, review, destination, *consent).await,
        }
    }
}
fn secret(source: &Request) -> Result<Option<SecretString>> {
    if source.provider == Provider::Huggingface {
        Ok(None)
    } else {
        match env::var("ACORN_TRANSFER_TOKEN") {
            | Ok(value) if !value.is_empty() => {
                if env::var("ACORN_TRANSFER_ORIGIN").ok().as_deref() == Some(source.origin.as_str()) {
                    Ok(Some(value.into()))
                } else {
                    Err(eyre!(
                        "ACORN_TRANSFER_ORIGIN must match the exact reviewed HTTPS origin before using ACORN_TRANSFER_TOKEN"
                    ))
                }
            }
            | Ok(_) | Err(env::VarError::NotPresent) => Ok(None),
            | Err(_) => Err(eyre!("ACORN_TRANSFER_TOKEN must be UTF-8")),
        }
    }
}
fn text(path: &Path) -> Result<String> {
    File::open(path)
        .map_err(|_| eyre!("Cannot open selected transfer JSON"))
        .and_then(|file| {
            let mut text = String::new();
            file.take(2 * 1024 * 1024 + 1)
                .read_to_string(&mut text)
                .map_err(|_| eyre!("Transfer JSON must be UTF-8"))
                .and_then(|_| {
                    if text.len() > 2 * 1024 * 1024 {
                        Err(eyre!("Transfer JSON exceeds 2 MiB"))
                    } else {
                        Ok(text)
                    }
                })
        })
}

#[cfg(test)]
mod tests;
