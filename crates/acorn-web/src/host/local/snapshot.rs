//! Offline diagnostics for the exact loaded files in a workspace or repository bucket.
use crate::{
    script,
    syntax::CodeBlock,
    ui::{ChoiceField, Icon},
};
use acorn_web::session::{SuppliedFile, Workspace, WorkspaceSource};
use dioxus::prelude::*;
use serde_json::{json, Value};

#[derive(Clone, PartialEq)]
struct Selection {
    source: Option<WorkspaceSource>,
    files: Vec<SuppliedFile>,
}
fn selection(workspace: &Workspace, bucket: &str) -> Option<Selection> {
    if bucket.is_empty() {
        Some(Selection {
            source: None,
            files: workspace.files.clone(),
        })
    } else {
        workspace.bucket_list().get(bucket).map(|bucket| Selection {
            source: Some(bucket.source.clone()),
            files: workspace
                .files
                .iter()
                .filter_map(|file| {
                    workspace
                        .source_for(&file.path)
                        .filter(|(source, _)| *source == &bucket.source)
                        .map(|(_, path)| SuppliedFile {
                            path: path.into(),
                            content: file.content.clone(),
                        })
                })
                .collect(),
        })
    }
}
#[component]
pub(super) fn SnapshotChecks(request: Value, disabled: bool) -> Element {
    let workspace = use_context::<Signal<Workspace>>();
    let mut bucket = use_signal(String::new);
    let mut busy = use_signal(|| false);
    let mut error = use_signal(String::new);
    let mut result = use_signal(|| None::<((Value, Option<Selection>), Value)>);
    let selected = selection(&workspace.read(), &bucket());
    let identity = (request.clone(), selected.clone());
    let choices = core::iter::once((String::new(), "All loaded files".into(), ""))
        .chain(workspace.read().bucket_list().into_iter().map(|(key, bucket)| {
            (
                key,
                format!("{}/{} · {}", bucket.source.host, bucket.source.project, bucket.source.path),
                "",
            )
        }))
        .collect();
    let offline = request.get("offline") == Some(&Value::Bool(true)) && request.get("websites") == Some(&Value::Bool(false));
    rsx! {
        details { class:"settings-section",
            summary { Icon { name: "folder-open" } "Check loaded repositories" }
            p { "Use the check standard and categories above. Checks run offline against a private copy of the loaded files, including sibling documents and images. No repository fetch or write occurs. Unloaded or filtered files and Git history are excluded; local workspace edits are included." }
            ChoiceField { label:"Source", value:bucket(), disabled:disabled||busy(), choices, width:100, widths:Vec::new(), onchange:move|value|bucket.set(value) }
            if let Some(selected)=&selected {
                p { "{selected.files.len()} loaded files · {selected.files.iter().map(|file|file.size()).fold(0, usize::saturating_add)} stored bytes" }
                if let Some(source)=&selected.source { p { "Loaded revision: {source.revision}" } }
                details { summary { Icon { name: "folder-open" } "Included files" } ul { for file in &selected.files { li { "{file.path}" } } } }
            }
            if !offline { p { "Enable Offline checks above to check loaded repositories." } }
            button { disabled:disabled||busy()||!offline||selected.as_ref().is_none_or(|selected|selected.files.is_empty()), onclick:{let identity=identity.clone();move |_|{
                if let Some(selected)=&identity.1 {
                    let files=json!(selected.files);let identity=identity.clone();
                    busy.set(true);error.set(String::new());result.set(None);
                    spawn(async move {
                        match script::run_desktop_snapshot_checks(&identity.0,&files).await {
                            Ok(report)=>{
                                let report=if report==Value::Null {report}else{json!({"source":identity.1.as_ref().and_then(|selected|selected.source.as_ref()),"options":identity.0,"diagnostics":report})};
                                result.set(Some((identity,report)));
                            },
                            Err(why)=>error.set(why),
                        }
                        busy.set(false);
                    });
                }
            }}, "Check loaded files" }
            if busy(){p {role:"status","Checking loaded snapshot…"}button {onclick:move |_|script::cancel_desktop_ask(),"Cancel snapshot checks"}}
            if let Some((bound,report))=result(){
                if bound!=identity { p {role:"status","Snapshot or settings changed. Run checks again for the current files."} }
                else if report==Value::Null {p {role:"status","Snapshot checks cancelled."}}
                else {
                    CodeBlock {text:serde_json::to_string_pretty(&report).unwrap_or_default(),language:"json",label:"Copy snapshot check report"}
                    button {onclick:move |_|script::download_result(&serde_json::to_string_pretty(&report).unwrap_or_default(),"snapshot-check-report.json","application/json"),"Save report…"}
                }
            }
            if !error().is_empty(){p {role:"alert","{error}"}}
        }
    }
}

#[cfg(test)]
#[path = "../../tests/snapshot_checks.rs"]
mod tests;
