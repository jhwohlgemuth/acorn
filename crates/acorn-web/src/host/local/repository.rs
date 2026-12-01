//! Offline history checks without importing or modifying a repository checkout.
use crate::{script, syntax::CodeBlock, ui::Icon};
use dioxus::prelude::*;
use serde_json::{json, Value};

#[component]
pub(super) fn RepositoryChecks(request: Value, disabled: bool) -> Element {
    let mut revision = use_signal(|| "HEAD".to_string());
    let mut base = use_signal(String::new);
    let mut busy = use_signal(|| false);
    let mut error = use_signal(String::new);
    let mut result = use_signal(|| None::<((Value, Value), Value)>);
    let identity = (request.clone(), json!({"revision":revision(),"base":base()}));
    let offline = request.get("offline") == Some(&Value::Bool(true)) && request.get("websites") == Some(&Value::Bool(false));
    rsx! {
        details { class:"settings-section",
            summary { Icon { name: "folder-open" } "Check repository history" }
            p { "Choose a local Git repository without loading it into the workspace. Checks use committed files at a pinned revision. Leave the earlier revision blank to check the whole revision, or enter one to check changed files that still exist. Deleted paths are reported separately. Uncommitted edits are excluded." }
            p { "Offline only; no fetch, checkout or repository writes. Limits: 500 files, 2 MiB each, 32 MiB total. Symbolic links and submodules in the selected scope are refused. Checks use the standard and categories above; sibling files outside a changed-file selection are not included." }
            label { "Revision" input { value:revision(), disabled:disabled||busy(), placeholder:"HEAD", oninput:move|event|revision.set(event.value()) } }
            label { "Earlier revision (optional)" input { value:base(), disabled:disabled||busy(), placeholder:"HEAD~1", oninput:move|event|base.set(event.value()) } }
            button { disabled:disabled||busy()||!offline||revision().trim().is_empty(), onclick:{let identity=identity.clone(); move |_|{
                let identity=identity.clone();busy.set(true);error.set(String::new());result.set(None);
                spawn(async move {
                    match script::run_desktop_repository_checks(&identity.0,&identity.1).await {
                        Ok(report)=>result.set(Some((identity,report))),
                        Err(why)=>error.set(why),
                    }
                    busy.set(false);
                });
            }}, "Choose repository and check" }
            if !offline { p { "Enable Offline checks above to inspect a repository." } }
            if busy() { p {role:"status","Checking repository revision…"} button {onclick:move |_|script::cancel_desktop_ask(),"Cancel repository checks"} }
            if !error().is_empty() {p {role:"alert","{error}"}}
            if let Some((bound,report))=result() {
                if bound!=identity { p {role:"status","Revision or check settings changed. Run checks again."} }
                else if report==Value::Null { p {role:"status","Repository selection cancelled."} }
                else { CodeBlock {text:serde_json::to_string_pretty(&report).unwrap_or_default(),language:"json",label:"Copy repository check report"} }
            }
        }
    }
}
