//! Review native formatting, artifacts, checks and diagnostic reports.
use crate::{
    abbreviation::Abbreviated,
    script,
    ui::{ChoiceField, Icon, ToggleField},
};
use acorn_analysis::{CheckCategory, StandardCheckCapabilities};
use acorn_schema::standard::Standard;
use acorn_web::session::{SuppliedFile, Workspace};
use dioxus::prelude::*;
use serde_json::{json, Value};

mod configuration;
mod doctor;
mod enrichment;
mod fixes;
mod repository;
mod snapshot;

#[derive(Clone)]
struct CompletedReport {
    source: Option<SuppliedFile>,
    options: String,
    text: String,
}
#[component]
pub(super) fn LocalArtifacts() -> Element {
    let workspace = use_context::<Signal<Workspace>>();
    let selected = workspace
        .read()
        .files
        .iter()
        .find(|file| Some(&file.path) == workspace.read().selected.as_ref())
        .cloned();
    let mut api_name = use_signal(String::new);
    let mut api_domain = use_signal(String::new);
    let mut busy = use_signal(|| false);
    let mut error = use_signal(String::new);
    let mut preview = use_signal(|| None::<(SuppliedFile, Value)>);
    let completed = preview();
    let current = completed.as_ref().is_some_and(|(source, _)| selected.as_ref() == Some(source));
    rsx! {
        details { class: "desktop-section settings-section",
            summary { class: "settings-section-summary", h2 { Icon { name: "code" } "Local artifacts" } }
            p { "Generate linked data, calculate a content SWHID, or import a selected OpenAPI specification as an endpoint template. These run offline on temporary copies. Review the result before saving; your selected source stays unchanged." }
            p { if let Some(file) = &selected { "Selected: {file.path}" } else { "Select a text file in the workspace first." } }
            details { summary { Icon { name: "settings" } "OpenAPI import options" }
                label { class: "field", "Endpoint name" input { value: api_name(), disabled: busy(), oninput: move |event| { api_name.set(event.value()); preview.set(None); } } }
                label { class: "field", "API domain" input { value: api_domain(), disabled: busy(), placeholder: "https://api.example.org", oninput: move |event| { api_domain.set(event.value()); preview.set(None); } } }
                p { "The domain is recorded in the template; this preview does not contact it or configure authentication." }
            }
            for (kind, label) in [("link", "Preview linked data"), ("swhid", "Calculate content SWHID"), ("importspec", "Preview API endpoint")] {
                {
                    let source = selected.clone();
                    rsx! { button { disabled: busy() || source.is_none() || (kind == "importspec" && (api_name().trim().is_empty() || api_domain().trim().is_empty())), onclick: move |_| {
                        if let Some(file) = source.clone() {
                            let format = acorn_core::util::MimeType::from(file.path.as_str());
                            let request = if kind == "importspec" { json!({"kind":"importspec","content":file.content,"name":api_name(),"domain":api_domain()}) } else if kind == "link" { json!({"kind":"link","content":file.content,"format":format.metadata_format_key()}) } else { json!({"kind":"swhid","content":file.content}) };
                            busy.set(true); error.set(String::new()); preview.set(None);
                            spawn(async move {
                                match script::run_desktop_local(&request).await {
                                    Ok(value) => preview.set(Some((file, value))),
                                    Err(message) => error.set(message),
                                }
                                busy.set(false);
                            });
                        }
                    }, "{label}" } }
                }
            }
            if busy() { p { role: "status", "Preparing artifact…" } button { onclick: move |_| script::cancel_desktop_ask(), "Cancel" } }
            if !error().is_empty() { p { role: "alert", "{error}" } }
            if let Some((source, result)) = completed {
                if !current {
                    p { role: "status", "Selection changed. Prepare the artifact again for the current source." }
                } else if let Some(content) = result.get("content").and_then(Value::as_str) {
                    crate::syntax::CodeBlock { text: content.to_string(), language: "json" }
                    {
                        let content = content.to_string();
                        let endpoint = result.get("format").and_then(Value::as_str) == Some("json");
                        rsx! { button { disabled: busy(), onclick: move |_| {
                            let unchanged = workspace.read().selected.as_ref() == Some(&source.path) && workspace.read().files.iter().any(|file| file == &source);
                            if unchanged { script::download_result(&content, if endpoint { "endpoint.json" } else { "activity.jsonld" }, if endpoint { "application/json" } else { "application/ld+json" }); }
                            else { error.set("Source changed. Prepare the artifact again before saving.".into()); }
                        }, if endpoint { "Save endpoint template…" } else { "Save linked data…" } } }
                    }
                } else if let Some(identifier) = result.get("identifier").and_then(Value::as_str) {
                    crate::syntax::CodeBlock { text: identifier.to_string(), language: "text", label: "Copy SWHID" }
                    p { "This identifier describes the selected UTF-8 content, not its folder or Git history." }
                }
            }
        }
    }
}
#[component]
pub(super) fn LocalChecks() -> Element {
    const CATEGORIES: [(&str, &str, &str); 8] = [
        ("schema", "Schema", "filecheck"),
        ("link", "Links", "link"),
        ("prose", "Prose", "book"),
        ("quality", "Quality", "check"),
        ("compute", "Compute", "code"),
        ("fair", "FAIR", "shield"),
        ("readability", "Readability", "chart"),
        ("crosswalk", "Crosswalk", "shuffle"),
    ];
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
    let all_selected = CATEGORIES.iter().all(|(category, _, _)| {
        !selected_standard.is_some_and(|value| value.supports_check(&CheckCategory::from(*category))) || !skip().iter().any(|value| value == category)
    });
    let consent_key = json!({"source":selected,"options":report_options}).to_string();
    let confirmed = consent() == consent_key;
    let completed = result();
    let stale = completed.as_ref().is_some_and(|report| {
        (report.source.is_some() && report.source != selected) || (!report.options.is_empty() && report.options != report_options)
    });
    rsx! {
        fixes::Fixes {}
        details { class: "desktop-section settings-section",
        summary { class: "settings-section-summary", h2 { Icon { name: "filecheck" } "Local checks" } }
        p { "Checks use a temporary copy of the selected content. Original files are unchanged. Reports show the CLI’s findings and executed, skipped or unsupported categories. An executed check can still report failures. Disabled categories are unsupported by the selected standard. Select the categories to run; unselected categories are skipped." }
        p { if let Some(file) = &selected { "Selected: {file.path}" } else { "Select a text file in the workspace first." } }
        ChoiceField { label: "Check standard", value: standard(), disabled: busy(), choices: [("acre", "ACRE", "Application Configuration for Research Enablement"), ("cff", "CFF", "Citation File Format"), ("czml", "CZML", "Cesium Language"), ("datacite", "DCITE", "DataCite Metadata Schema"), ("dcat", "DCAT", "Data Catalog Vocabulary"), ("dcmi", "DC", "Dublin Core"), ("huwise", "HUW", "Huwise"), ("invenio", "INV", "Invenio"), ("kitfile", "KIT", "Kitfile"), ("modelkit", "MK", "ModelKit"), ("rads", "RADS", "Research Activity Data"), ("raid", "RAiD", "Research Activity Identifier"), ("text", "TXT", "Plain text")].into_iter().map(|(value, label, title)| (value.into(), label.into(), title)).collect(), width: 50, widths: Vec::new(), onchange: move |value: String| standard.set(value) }
        ChoiceField { label: "Check source format", value: format(), disabled: busy(), choices: ["cff", "json", "jsonc", "jsonld", "md", "rdf", "ron", "ttl", "txt", "yaml", "yml", "zon"].into_iter().map(|value| (value.into(), value.to_uppercase(), "")).collect(), width: 60, widths: Vec::new(), onchange: move |value: String| format.set(value) }
        fieldset { class: "skip-checks desktop-categories", disabled: busy(), legend { "Categories to run" }
            div { class: "skip-check-choices", role: "group", "aria-label": "Categories to run",
                button { r#type: "button", "aria-pressed": all_selected, title: if all_selected { "Deselect all categories" } else { "Select all supported categories" },
                    onclick: move |_| {
                        let values = CATEGORIES.iter().filter(|(category, _, _)| {
                            if selected_standard.is_some_and(|value| value.supports_check(&CheckCategory::from(*category))) { all_selected }
                            else { skip().iter().any(|value| value == category) }
                        }).map(|(category, _, _)| (*category).to_string()).collect();
                        skip.set(values);
                    }, Icon { name: "check" } span { "All" } }
                for (category, label, icon) in CATEGORIES {
                    button { r#type: "button", "aria-label": label, disabled: !selected_standard.is_some_and(|value| value.supports_check(&CheckCategory::from(category))),
                        "aria-pressed": !effective_skip.iter().any(|value| value == category),
                        title: if effective_skip.iter().any(|value| value == category) { format!("Run {label} checks") } else { format!("Skip {label} checks") },
                        onclick: move |_| {
                            let skipped = skip().iter().any(|value| value == category);
                            let values = skip().into_iter().filter(|value| value != category).chain((!skipped).then(|| category.to_string())).collect();
                            skip.set(values);
                        }, Icon { name: icon } span { class: "skip-check-label", "{label}" } }
                }
            }
        }
        p { Abbreviated { text: "Prose is initially off. Enabling it opens a native dialog for an existing Vale installation and .vale.ini; ACORN will not install or synchronize it." } }
        ToggleField { label: "Offline checks", checked: offline(), disabled: busy(), onchange: move |checked: bool| { offline.set(checked); websites.set(false); consent.set(String::new()); } }
        ToggleField { label: "Check websites", checked: websites(), disabled: busy() || offline(), onchange: move |checked: bool| { websites.set(checked); consent.set(String::new()); } }
        if !offline() { ToggleField { label: "Allow network checks using links in the selected content", checked: confirmed, disabled: busy(), onchange: move |checked: bool| consent.set(if checked { consent_key.clone() } else { String::new() }) } }
        button { disabled: busy() || selected.is_none() || (!offline() && !confirmed), onclick: {
            let report_options = report_options.clone(); let effective_skip = effective_skip.clone();
            move |_| {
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
        } }, "Check selected content" }
        p { "Folder checks use a native picker and a complete private snapshot, including local repository checkouts. CLI discovery selects files supported by the chosen standard; the source-format selector applies only to selected text. Folder checks require offline mode. Limits: 500 regular files, 2 MiB each, 32 MiB total and 20 path components. Links or unreadable/excluded entries stop preparation." }
        button { disabled: busy() || !offline(), onclick: {
            let options = report_options.clone(); let skip = effective_skip.clone();
            move |_| {
                let options = options.clone();
                let request = json!({"kind":"check","content":"selected folder","format":format(),"standard":standard(),"skip":skip,"offline":true,"websites":false,"consent":false});
                busy.set(true); error.set(String::new()); result.set(None);
                spawn(async move {
                    match script::run_desktop_folder_checks(&request).await {
                        Ok(value) => result.set(Some(CompletedReport { source: None, options, text: if value == Value::Null { "Folder selection cancelled.".into() } else { serde_json::to_string_pretty(&value).unwrap_or_default() } })),
                        Err(message) => error.set(message),
                    }
                    busy.set(false);
                });
            }
        }, "Check local folder" }
        snapshot::SnapshotChecks { request: json!({"kind":"check","content":"loaded snapshot","format":format(),"standard":standard(),"skip":effective_skip,"offline":offline(),"websites":websites(),"consent":false}), disabled: busy() }
        repository::RepositoryChecks { request: json!({"kind":"check","content":"repository revision","format":format(),"standard":standard(),"skip":effective_skip,"offline":offline(),"websites":websites(),"consent":false}), disabled: busy() }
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
        doctor::Repairs {}
        if busy() { p { role: "status", "Running local operation…" } button { onclick: move |_| script::cancel_desktop_ask(), "Cancel local operation" } }
        if !error().is_empty() { p { role: "alert", "{error}" } }
        if let Some(report) = completed {
            if stale {
                p { role: "status", "Check report is stale. Run checks again for the current file and settings." }
            } else {
                details { open: true, summary { Icon { name: "filecheck" } "CLI report" }
                    if let Some(source) = &report.source { p { "Checked: {source.path}" } }
                    crate::syntax::CodeBlock { text: report.text, language: "json", label: "Copy check report" }
                }
            }
        }
        }
    }
}
/// Desktop review of configuration and enrichment copies.
#[component]
pub(crate) fn LocalFormats() -> Element {
    rsx! {
        section { class: "card desktop-settings", "aria-label": "Desktop formatting",
            configuration::Configuration {}
            enrichment::Enrichment {}
        }
    }
}
fn selected_file(workspace: &Workspace) -> Option<SuppliedFile> {
    workspace
        .files
        .iter()
        .find(|file| Some(&file.path) == workspace.selected.as_ref())
        .cloned()
}
