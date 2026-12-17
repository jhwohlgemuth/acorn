//! Explicit Rhai source review and source-bound restricted evaluation.
use crate::{
    script,
    syntax::CodeBlock,
    ui::{ChoiceField, Icon, ToggleField},
    workspace::LoadedFiles,
};
use acorn_core::util::MimeType;
use acorn_web::{
    operations::Tool,
    session::{SuppliedFile, Workspace},
};
use dioxus::prelude::*;
use serde_json::{json, Value};

mod automation;
mod effects;

#[component]
pub(super) fn Extensions() -> Element {
    let workspace = use_context::<Signal<Workspace>>();
    let selected = workspace
        .read()
        .files
        .iter()
        .find(|file| Some(&file.path) == workspace.read().selected.as_ref())
        .cloned();
    let mut hook_manifest = use_signal(|| None::<SuppliedFile>);
    let mut mode = use_signal(|| "check".to_string());
    let mut manifest_report = use_signal(|| None::<(SuppliedFile, Value)>);
    let manifest_format = selected
        .as_ref()
        .and_then(|file| MimeType::from(file.path.as_str()).format_name())
        .filter(|format| ["json", "jsonc", "yaml"].contains(&format.as_str()));
    let mut source = use_signal(|| None::<(String, String)>);
    let mut checked = use_signal(|| None::<(String, Value)>);
    let mut evaluated = use_signal(|| None::<(String, Value)>);
    let mut consent = use_signal(String::new);
    let mut busy = use_signal(|| false);
    let mut error = use_signal(String::new);
    let script_text = source().map(|(_, content)| content).unwrap_or_default();
    let checked_current = checked().filter(|(content, _)| content == &script_text);
    let ready = checked_current
        .as_ref()
        .is_some_and(|(_, report)| report.get("success").and_then(Value::as_bool) == Some(true));
    let manifest = hook_manifest();
    let input_format = selected
        .as_ref()
        .and_then(|file| MimeType::from(file.path.as_str()).format_name())
        .unwrap_or_else(|| "text".to_owned());
    let hook_ready = mode() == "check" || (manifest.is_some() && ["json", "jsonc", "yaml", "text"].iter().any(|format| *format == input_format));
    let consent_key =
        json!({"script":script_text,"input":selected,"mode":mode(),"manifest":if mode() == "hook-check" {manifest.as_ref()} else {None}}).to_string();
    let confirmed = consent() == consent_key;
    rsx! {
        details { class: "desktop-section settings-section", open: true,
            summary { class: "settings-section-summary", h2 { Icon { name: "code" } "Rhai extensions" } }
            h3 { class: "section-heading", Icon { name: "folder-open" } "Deployment manifest" }
            p { "Validate a selected JSON, JSONC or YAML manifest without installing it or running any script. Declared capabilities are reported as configuration, not granted by this check." }
            LoadedFiles { summary: "Select manifest or evaluation input", selected_tool: Some(Tool::Format) }
            p { if let Some(file) = &selected { "Selected workspace content: {file.path}" } else { "Load a manifest into the workspace to validate it here." } }
            button { disabled: busy() || manifest_format.is_none(), onclick: {
                let selected = selected.clone();
                move |_| {
                    if let (Some(file), Some(format)) = (selected.clone(), manifest_format.clone()) {
                        busy.set(true); error.set(String::new()); manifest_report.set(None);
                        spawn(async move {
                            let request = json!({"kind":"extension","request":{"action":"manifest-check","manifest":file.content,"format":format}});
                            match script::run_desktop_local(&request).await {
                                Ok(report) => manifest_report.set(Some((file, report))),
                                Err(why) => error.set(why),
                            }
                            busy.set(false);
                        });
                    }
                }
            }, "Validate selected manifest" }
            if let Some((file, report)) = manifest_report() {
                if selected.as_ref() == Some(&file) {
                    p { role: "status", if report.get("success").and_then(Value::as_bool) == Some(true) { "Manifest validation passed. No capabilities were granted or scripts evaluated." } else { "Manifest validation failed. See the report." } }
                    CodeBlock { text: serde_json::to_string_pretty(&report).unwrap_or_default(), language: "json", label: "Copy manifest report" }
                    if manifest_format.as_deref() == Some("json") && report.get("success").and_then(Value::as_bool) == Some(true) {
                        button { disabled: busy(), onclick: move |_| {hook_manifest.set(Some(file.clone())); consent.set(String::new());}, "Use this manifest for hook checks" }
                    }
                } else { p { class: "muted", "Manifest selection changed. Validate the current file for an updated report." } }
            }
            automation::Automation {}
            effects::Effects {}
            h3 { class: "section-heading", Icon { name: "code" } "Script review and evaluation" }
            p { "Select a local script, inspect its source, and check it without evaluation. A separate confirmation enables a restricted check against the selected workspace text. This checker has no filesystem, network or process functions; it cannot apply changes." }
            p { "Scripts are limited to 512 KiB, input to 2 MiB, and each operation to 30 seconds. The CLI also enforces its Rhai operation, recursion and collection limits." }
            button { disabled: busy(), onclick: move |_| {
                busy.set(true); error.set(String::new());
                spawn(async move {
                    match script::open_desktop_extension().await {
                        Ok(Some(value)) => {
                            match (value.get("name").and_then(Value::as_str), value.get("content").and_then(Value::as_str)) {
                                (Some(name), Some(content)) => {source.set(Some((name.into(), content.into()))); checked.set(None); evaluated.set(None); consent.set(String::new());}
                                _ => error.set("Selected script response is incomplete".into()),
                            }
                        }
                        Ok(None) => {}
                        Err(why) => error.set(why),
                    }
                    busy.set(false);
                });
            }, "Select Rhai script" }
            if let Some((name, content)) = source() {
                details { open: true, summary { Icon { name: "code" } "Source: {name}" } CodeBlock { text: content, language: "text", label: "Copy Rhai source" } }
            }
            button { disabled: busy() || script_text.is_empty(), onclick: {
                let content = script_text.clone();
                move |_| {
                    let content = content.clone();
                    busy.set(true); error.set(String::new()); checked.set(None); evaluated.set(None); consent.set(String::new());
                    spawn(async move {
                        let request = json!({"kind":"extension","request":{"action":"check-safe","script":content}});
                        match script::run_desktop_local(&request).await {
                            Ok(report) => checked.set(Some((content, report))),
                            Err(why) => error.set(why),
                        }
                        busy.set(false);
                    });
                }
            }, "Check script without evaluation" }
            if let Some((_, report)) = checked_current {
                p { role: "status", if ready { "Static check passed. No script was evaluated." } else { "Static check failed. Evaluation is disabled." } }
                CodeBlock { text: serde_json::to_string_pretty(&report).unwrap_or_default(), language: "json", label: "Copy static report" }
            }
            ChoiceField { label: "Evaluation mode", value: mode(), choices: vec![("check".into(), "Restricted check".into(), "Evaluate without a manifest"), ("hook-check".into(), "Manifest hook check".into(), "Verify the script digest and check-hook authorization")], width: 130, widths: Vec::new(), disabled: busy(), onchange: move |value: String| {mode.set(value); consent.set(String::new());} }
            if mode() == "hook-check" {
                p { "Hook checks accept JSON manifests without filesystem, network or mutation capabilities. The companion verifies the source digest, check hook and resource limits. No proposals are applied." }
                if let Some(manifest) = &manifest { p { "Captured manifest: {manifest.path}" } }
                else { p { "Validate a JSON manifest above, then choose Use this manifest for hook checks." } }
            }
            p { if let Some(file) = &selected { "Evaluation input: {file.path}" } else { "Select workspace text before evaluating a script." } }
            ToggleField { label: "I reviewed this script and allow it to check the selected text", checked: confirmed, disabled: busy() || !ready || !hook_ready || selected.is_none(), onchange: { let key = consent_key.clone(); move |allow: bool| consent.set(if allow { key.clone() } else { String::new() }) } }
            button { disabled: busy() || !ready || !hook_ready || !confirmed || selected.is_none(), onclick: {
                let content = script_text.clone(); let selected = selected.clone(); let key = consent_key.clone(); let manifest = manifest.clone();
                move |_| {
                    if let Some(file) = selected.clone() {
                        let content = content.clone(); let key = key.clone(); let manifest = manifest.clone(); let mode = mode(); let input_format = input_format.clone();
                        busy.set(true); error.set(String::new()); evaluated.set(None);
                        spawn(async move {
                            let operation = if mode == "hook-check" {
                                json!({"action":"hook-check","script":content,"input":file.content,"input_format":input_format,"manifest":manifest.map(|file| file.content).unwrap_or_default(),"consent":true})
                            } else { json!({"action":"check","script":content,"input":file.content,"consent":true}) };
                            let request = json!({"kind":"extension","request":operation});
                            match script::run_desktop_local(&request).await {
                                Ok(report) => evaluated.set(Some((key, report))),
                                Err(why) => error.set(why),
                            }
                            busy.set(false);
                        });
                    }
                }
            }, if mode() == "hook-check" { "Evaluate authorized hook check" } else { "Evaluate restricted check" } }
            if let Some((key, report)) = evaluated() {
                if key != consent_key {
                    p { role: "status", "Script, manifest, input or mode changed. Review and evaluate the current selection again." }
                } else {
                    p { role: "status", if report.get("success").and_then(Value::as_bool) == Some(true) { "Script check completed successfully." } else { "Script check reported failures or could not complete. See the report." } }
                    CodeBlock { text: serde_json::to_string_pretty(&report).unwrap_or_default(), language: "json", label: "Copy evaluation report" }
                }
            }
            if busy() { p { role: "status", "Selecting or checking script…" } button { onclick: move |_| script::cancel_desktop_ask(), "Cancel script check" } }
            if !error().is_empty() { p { role: "alert", "{error}" } }
        }
    }
}
