//! Separate manifest inspection, consented evaluation and transactional proposal application.
use super::{config::Resolved, hooks::HookExecution, manifest::ScriptManifest};
use crate::io::{
    config::application::Hook,
    workflow::{Artifact, Artifacts},
    ApiResult, ContentDigest,
};
use acorn_acre::WorkflowAction;
use acorn_host::fs::read_text_bounded;
use color_eyre::eyre::eyre;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::{
    fs,
    path::{Path, PathBuf},
};

#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct Plan {
    root: PathBuf,
    sources: Vec<Source>,
    proposals: Vec<Proposal>,
    audit: Value,
    findings: Value,
    applicable: bool,
}
#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct Proposal {
    path: PathBuf,
    before: Option<String>,
    content: String,
}
#[derive(Clone, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct Source {
    path: PathBuf,
    digest: String,
}
/// Apply retained proposals without re-evaluation or network access after checking every source and target.
pub fn apply(review: &Value) -> ApiResult<Value> {
    serde_json::from_value::<Plan>(review.clone()).map_err(Into::into).and_then(|plan| {
        if !plan.applicable || plan.proposals.len() > 64 {
            Err(eyre!("The reviewed hook has failures or too many proposals"))
        } else {
            fresh(&plan.sources)
                .and_then(|()| {
                    plan.proposals
                        .into_iter()
                        .map(|proposal| {
                            confined(&plan.root, &proposal.path).and_then(|path| {
                                before(&path).and_then(|current| {
                                    if current == proposal.before {
                                        Ok(Artifact {
                                            path,
                                            content: proposal.content,
                                        })
                                    } else {
                                        Err(eyre!("Proposal destination changed; evaluate and review again"))
                                    }
                                })
                            })
                        })
                        .collect::<ApiResult<Vec<_>>>()
                })
                .and_then(|files| Artifacts::from(files).apply())
                .map(|written| json!({"written":written,"audit":plan.audit,"message":"Applied reviewed hook proposals without re-evaluation"}))
        }
    })
}
fn before(path: &Path) -> ApiResult<Option<String>> {
    match fs::symlink_metadata(path) {
        | Ok(_) => read(path, 2 * 1024 * 1024).map(Some),
        | Err(why) if why.kind() == std::io::ErrorKind::NotFound => Ok(None),
        | Err(why) => Err(why.into()),
    }
}
fn capture(path: &Path, limit: usize) -> ApiResult<Source> {
    read(path, limit).and_then(|content| {
        path.canonicalize().map_err(Into::into).map(|path| Source {
            path,
            digest: content.digest(),
        })
    })
}
fn confined(root: &Path, path: &Path) -> ApiResult<PathBuf> {
    path.parent()
        .zip(path.file_name())
        .ok_or_else(|| eyre!("Invalid proposal destination"))
        .and_then(|(parent, name)| {
            root.canonicalize().map_err(Into::into).and_then(|root| {
                parent.canonicalize().map_err(Into::into).and_then(|parent| {
                    if path.is_absolute() && parent.starts_with(root) {
                        Ok(parent.join(name))
                    } else {
                        Err(eyre!("Hook destination escapes the selected root"))
                    }
                })
            })
        })
}
/// Evaluate only the reviewed source/capabilities, retaining proposals without applying them.
pub fn evaluate(script: &Path, manifest: &Path, input: &Path, root: &Path, hook: Hook, expected: &Value, network: bool) -> ApiResult<Value> {
    inspect(script, manifest, input, root, hook).and_then(|current| {
        if &current != expected {
            Err(eyre!("Source or capability review changed; inspect again"))
        } else {
            let sources = current
                .get("sources")
                .cloned()
                .ok_or_else(|| eyre!("Missing source review"))
                .and_then(|value| serde_json::from_value::<Vec<Source>>(value).map_err(Into::into));
            sources.and_then(|sources| {
                HookExecution::check(script, &manifest.to_string_lossy(), hook, input, !network).and_then(|execution| {
                    let mut proposed = execution
                        .files
                        .into_iter()
                        .map(|file| (file.path, file.content))
                        .chain(execution.document.into_iter().map(|content| (input.to_path_buf(), content)));
                    proposed
                        .try_fold((Vec::new(), 0usize), |(mut proposals, bytes), (path, content)| {
                            confined(root, &path)
                                .and_then(|path| before(&path).map(|before| (path, before)))
                                .and_then(|(path, before)| {
                                    let bytes = bytes.saturating_add(content.len()).saturating_add(before.as_ref().map_or(0, String::len));
                                    if proposals.len() >= 64 || bytes > 8 * 1024 * 1024 {
                                        Err(eyre!("Hook proposals exceed 64 files or 8 MiB of before/after content"))
                                    } else {
                                        proposals.push(Proposal { path, before, content });
                                        Ok((proposals, bytes))
                                    }
                                })
                        })
                        .and_then(|(proposals, _)| {
                            fresh(&sources).and_then(|()| {
                                let applicable = !execution.checks.iter().any(|check| check.is_failure());
                                serde_json::to_value(Plan {
                                    root: root.to_path_buf(),
                                    sources,
                                    proposals,
                                    audit: serde_json::to_value(execution.audit).unwrap_or(Value::Null),
                                    findings: Value::Array(execution.checks.iter().map(|check|json!({"success":check.success,"severity":check.severity,"message":check.message,"category":check.category.to_string(),"rule_id":check.rule_id,"uri":check.uri})).collect()),
                                    applicable,
                                })
                                .map_err(Into::into)
                            })
                        })
                })
            })
        }
    })
}
fn fresh(sources: &[Source]) -> ApiResult<()> {
    sources.iter().try_for_each(|source| {
        read(&source.path, 2 * 1024 * 1024).and_then(|content| {
            if content.digest() == source.digest {
                Ok(())
            } else {
                Err(eyre!("Selected source changed; inspect and evaluate again"))
            }
        })
    })
}
/// Inspect selected files, digest authorization and named roots without evaluating the script.
pub fn inspect(script: &Path, manifest: &Path, input: &Path, root: &Path, hook: Hook) -> ApiResult<Value> {
    root.canonicalize().map_err(Into::into).and_then(|root| {
        if !root.is_dir(){Err(eyre!("Select an existing capability root"))}else{
            capture(script,512*1024).and_then(|script_source|capture(manifest,512*1024).map(|manifest_source|(script_source,manifest_source)))
                .and_then(|(script_source,manifest_source)|capture(input,2*1024*1024).map(|input_source|vec![script_source,manifest_source,input_source]))
                .and_then(|sources|ScriptManifest::read(manifest).and_then(|manifest|Resolved::direct(script).map(|resolved|(sources,manifest,resolved))))
                .and_then(|(sources,manifest,resolved)| {
                    confined(&root,input).and_then(|_| {
                        let action=WorkflowAction::from(hook);
                        let matches=manifest.scripts.iter().filter(|entry|entry.digest==resolved.digest&&entry.hooks.iter().any(|hook|hook==&action)).collect::<Vec<_>>();
                        match matches.as_slice() {
                            | [authorization]=>authorization.capabilities.read.iter().chain(authorization.capabilities.write.iter()).flat_map(|capability|capability.roots.values()).try_for_each(|path| {
                                path.canonicalize().map_err(Into::into).and_then(|path|if path.starts_with(&root){Ok(())}else{Err(eyre!("Manifest capability root escapes the native-selected root"))})
                            }).map(|()|json!({"root":root,"sources":sources,"hook":action,"authorization":authorization,"effects":authorization.granted_effects()})),
                            | _=>Err(eyre!("Manifest must authorize exactly one script digest and selected hook")),
                        }
                    })
                })
        }
    })
}
fn read(path: &Path, limit: usize) -> ApiResult<String> {
    fs::symlink_metadata(path).map_err(Into::into).and_then(|metadata| {
        if metadata.file_type().is_file() {
            read_text_bounded(path, limit).map_err(Into::into)
        } else {
            Err(eyre!("Choose a regular file without a symbolic link"))
        }
    })
}

#[cfg(test)]
mod tests;
