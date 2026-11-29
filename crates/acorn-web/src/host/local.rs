//! Explicit selected-content host checks and read-only diagnostic reports.
use crate::script;
use acorn_analysis::{CheckCategory, StandardCheckCapabilities};
use acorn_schema::standard::Standard;
use acorn_web::session::{SuppliedFile, Workspace};
use dioxus::prelude::*;
use serde_json::{json, Value};

#[derive(Clone)]
struct CompletedReport {
    source: Option<SuppliedFile>,
    options: String,
    text: String,
}
#[component]
pub(super) fn LocalChecks() -> Element {
    let workspace = use_context::<Signal<Workspace>>();
    let selected = workspace
        .read()
        .files
        .iter()
        .find(|file| Some(&file.path) == workspace.read().selected.as_ref())
        .cloned();
    let mut busy = use_signal(|| false);
    let mut error = use_signal(String::new);
    let mut result = use_signal(|| None::<CompletedReport>);
    let mut standard = use_signal(|| "rads".to_string());
    let mut format = use_signal(|| "json".to_string());
    let mut skip = use_signal(|| vec!["prose".to_string()]);
    let mut offline = use_signal(|| true);
    let mut websites = use_signal(|| false);
    let mut consent = use_signal(String::new);
    let selected_standard = match standard().as_str() {
        | "acre" => Some(Standard::ApplicationConfigurationResearchEnablement),
        | "cff" => Some(Standard::CitationFileFormat),
        | "dcmi" => Some(Standard::DublinCore),
        | "modelkit" => Some(Standard::ModelKit),
        | "rads" => Some(Standard::ResearchActivityData),
        | value => value.parse::<Standard>().ok(),
    };
    let effective_skip = ["schema", "link", "prose", "quality", "compute", "fair", "readability", "crosswalk"]
        .into_iter()
        .filter(|category| {
            skip().iter().any(|value| value == category)
                || !selected_standard.is_some_and(|value| value.supports_check(&CheckCategory::from(*category)))
        })
        .map(str::to_string)
        .collect::<Vec<_>>();
    let report_options = json!({"standard":standard(),"format":format(),"skip":effective_skip,"offline":offline(),"websites":websites()}).to_string();
    let consent_key = json!({"source":selected,"options":report_options}).to_string();
    let confirmed = consent() == consent_key;
    let completed = result();
    let stale = completed
        .as_ref()
        .is_some_and(|report| report.source.is_some() && (report.source != selected || report.options != report_options));
    rsx! {
        h2 { "Local checks" }
        p { "Checks use a temporary copy of the selected content. Original files are unchanged. Reports show the CLI’s findings and executed, skipped or unsupported categories. An executed check can still report failures. Disabled categories are unsupported by the selected standard. Unchecked categories are skipped." }
        p { if let Some(file) = &selected { "Selected: {file.path}" } else { "Select a text file in the workspace first." } }
        label { "Standard" select { "aria-label": "Check standard", value: standard(), disabled: busy(), onchange: move |event| standard.set(event.value()),
            for value in ["acre", "cff", "czml", "datacite", "dcat", "dcmi", "huwise", "invenio", "kitfile", "modelkit", "rads", "raid", "text"] { option { value, "{value}" } }
        } }
        label { "Source format" select { "aria-label": "Check source format", value: format(), disabled: busy(), onchange: move |event| format.set(event.value()),
            for value in ["cff", "json", "jsonc", "jsonld", "md", "rdf", "ron", "ttl", "txt", "yaml", "yml", "zon"] { option { value, "{value}" } }
        } }
        fieldset { disabled: busy(), legend { "Categories to run" }
            for category in ["schema", "link", "prose", "quality", "compute", "fair", "readability", "crosswalk"] {
                label { input { r#type: "checkbox", disabled: !selected_standard.is_some_and(|value| value.supports_check(&CheckCategory::from(category))), checked: !skip().iter().any(|value| value == category) && selected_standard.is_some_and(|value| value.supports_check(&CheckCategory::from(category))), onchange: move |event| {
                    let values = skip().into_iter().filter(|value| value != category).chain((!event.checked()).then(|| category.to_string())).collect();
                    skip.set(values);
                } } "{category}" if !selected_standard.is_some_and(|value| value.supports_check(&CheckCategory::from(category))) { " (unsupported by this standard)" } }
            }
        }
        p { "Prose is initially off. Enabling it opens a native dialog for an existing Vale installation and .vale.ini; ACORN will not install or synchronize it." }
        label { input { r#type: "checkbox", checked: offline(), disabled: busy(), onchange: move |event| { offline.set(event.checked()); websites.set(false); consent.set(String::new()); } } "Offline checks" }
        label { input { r#type: "checkbox", checked: websites(), disabled: busy() || offline(), onchange: move |event| { websites.set(event.checked()); consent.set(String::new()); } } "Check websites" }
        if !offline() { label { input { r#type: "checkbox", checked: confirmed, disabled: busy(), onchange: move |event| consent.set(if event.checked() { consent_key.clone() } else { String::new() }) } "Allow network checks using links in the selected content" } }
        button { disabled: busy() || selected.is_none() || (!offline() && !confirmed), onclick: move |_| {
            if let Some(file) = selected.clone() {
                let options = report_options.clone();
                let request = json!({"kind":"check","content":file.content,"format":format(),"standard":standard(),"skip":effective_skip,"offline":offline(),"websites":websites(),"consent":confirmed});
                busy.set(true); error.set(String::new()); result.set(None);
                spawn(async move {
                    match script::run_desktop_local(&request).await {
                        Ok(value) if workspace.read().files.iter().any(|current| current == &file) && workspace.read().selected.as_ref() == Some(&file.path) => result.set(Some(CompletedReport { source: Some(file), options, text: if value == Value::Null { "Cancelled".into() } else { serde_json::to_string_pretty(&value).unwrap_or_default() } })),
                        Ok(_) => error.set("Selection changed while checking. Run checks again for the current file.".into()),
                        Err(message) => error.set(message),
                    }
                    busy.set(false);
                });
            }
        }, "Check selected content" }
        button { disabled: busy(), onclick: move |_| {
            busy.set(true); error.set(String::new()); result.set(None);
            spawn(async move {
                match script::run_desktop_local(&json!({"kind":"doctor"})).await {
                    Ok(value) => result.set(Some(CompletedReport { source: None, options: String::new(), text: serde_json::to_string_pretty(&value).unwrap_or_default() })),
                    Err(message) => error.set(message),
                }
                busy.set(false);
            });
        }, "Run local diagnostics" }
        if busy() { p { role: "status", "Running local operation…" } button { onclick: move |_| script::cancel_desktop_ask(), "Cancel local operation" } }
        if !error().is_empty() { p { role: "alert", "{error}" } }
        if let Some(report) = completed {
            if stale {
                p { role: "status", "Check report is stale. Run checks again for the current file and settings." }
            } else {
                details { open: true, summary { "CLI report" }
                    if let Some(source) = &report.source { p { "Checked: {source.path}" } }
                    pre { "{report.text}" }
                }
            }
        }
    }
}
