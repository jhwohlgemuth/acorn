//! Prepare a selected snapshot, then save the native-held artifact explicitly.
use crate::script;
use acorn_web::session::Workspace;
use dioxus::prelude::*;
use serde_json::{json, Value};

#[component]
pub(super) fn NativeExport() -> Element {
    let workspace = use_context::<Signal<Workspace>>();
    let selected = workspace
        .read()
        .files
        .iter()
        .find(|file| Some(&file.path) == workspace.read().selected.as_ref())
        .cloned();
    let mut busy = use_signal(|| false);
    let mut message = use_signal(String::new);
    let mut error = use_signal(String::new);
    let mut renderer = use_signal(|| None::<bool>);
    let mut format = use_signal(|| "pdf".to_string());
    let mut source_format = use_signal(|| "json".to_string());
    let mut target = use_signal(|| "fact-sheet".to_string());
    let mut since = use_signal(String::new);
    let mut full_timestamp = use_signal(|| false);
    let mut labels = use_signal(|| false);
    let mut scores = use_signal(|| false);
    let mut prepared = use_signal(|| None::<(String, Value)>);
    let aspect = ["pdf", "powerpoint"].contains(&format().as_str()) && target() == "fact-sheet";
    let request = json!({"content":selected.as_ref().map(|file| file.content.as_str()).unwrap_or(""),"source_format":source_format(),"format":format(),"target":target(),"since":if target() == "updates" {Some(since())} else {None},"full_timestamp":format() == "pdf" && target() == "updates" && full_timestamp(),"show_aspect_labels":aspect && labels(),"show_aspect_scores":aspect && scores()});
    let snapshot = json!({"file":selected.as_ref().map(|file| &file.path),"request":request}).to_string();
    let fresh = prepared().is_some_and(|(key, _)| key == snapshot);
    let prepared_label = prepared()
        .map(|(_, metadata)| {
            format!(
                "Prepared {} ({} bytes).",
                metadata.get("name").and_then(Value::as_str).unwrap_or("document"),
                metadata.get("bytes").and_then(Value::as_u64).unwrap_or(0)
            )
        })
        .unwrap_or_default();
    rsx! {
        h2 { "Native export" }
        p { "Prepare a document from the selected research activity, then choose its destination in a native Save dialog. Preparation uses a private copy and keeps the original unchanged." }
        p { if let Some(file) = &selected { "Selected: {file.path}" } else { "Select a research activity first." } }
        label { "Output format" select { "aria-label": "Export output format", value: format(), disabled: busy(), onchange: move |event| {let value=event.value(); target.set(if value == "docx" {"updates"} else {"fact-sheet"}.into()); format.set(value);},
            for value in ["cff", "docx", "json", "jsonl", "markdown", "pdf", "powerpoint", "yaml", "zon"] { option { value, "{value}" } }
        } }
        if format() == "pdf" {
        button { disabled: busy(), onclick: move |_| {spawn(async move {match script::desktop_renderer_status().await {Ok(found) => renderer.set(Some(found)), Err(why) => error.set(why)}});}, "Check PDF renderer" }
        if let Some(found) = renderer() { p { role: "status", if found { "Installed Chrome or Chromium detected." } else { "No supported renderer found. Install Chrome or Chromium in its standard location, then check again." } } }
        }
        if format() == "powerpoint" {p { "Prepare export opens a native picker for your PowerPoint reference deck. Its layout is used for this export." }}
        label { "Source format" select { "aria-label": "Export source format", value: source_format(), disabled: busy(), onchange: move |event| source_format.set(event.value()),
            for format in ["json", "jsonc", "ron", "yaml", "yml", "zon"] { option { value: format, "{format}" } }
        } }
        label { "Document" select { "aria-label": "Export document", value: target(), disabled: busy(), onchange: move |event| target.set(event.value()),
            if format() != "docx" {option { value: "fact-sheet", "Research activity" }} if ["pdf", "docx", "markdown"].contains(&format().as_str()) {option { value: "updates", "Logbook updates" }}
        } }
        if target() == "updates" {
            label { "Since (RFC3339)" input { "aria-label": "Updates since", value: since(), disabled: busy(), maxlength: "128", oninput: move |event| since.set(event.value()) } }
            if format() == "pdf" {label { input { r#type: "checkbox", checked: full_timestamp(), disabled: busy(), onchange: move |event| full_timestamp.set(event.checked()) } "Full timestamps" }}
        }
        if ["pdf", "powerpoint"].contains(&format().as_str()) && target() == "fact-sheet" {
        label { input { r#type: "checkbox", checked: labels(), disabled: busy(), onchange: move |event| labels.set(event.checked()) } "Show ASPECT labels" }
        label { input { r#type: "checkbox", checked: scores(), disabled: busy(), onchange: move |event| scores.set(event.checked()) } "Show ASPECT scores" }
        }
        button { disabled: busy() || selected.is_none() || (format() == "pdf" && renderer() != Some(true)), onclick: {
            let request = request.clone(); let snapshot = snapshot.clone();
            move |_| {
                let request = request.clone(); let snapshot = snapshot.clone();
                busy.set(true); prepared.set(None); error.set(String::new()); message.set(String::new());
                spawn(async move {
                    match script::prepare_desktop_export(&request).await {
                        Ok(value) => prepared.set(Some((snapshot, value))),
                        Err(why) => error.set(why),
                    }
                    busy.set(false);
                });
            }
        }, "Prepare export" }
        if let Some((_, metadata)) = prepared() {
            p { "{prepared_label}" }
            button { disabled: busy(), onclick: {
                let id = metadata.get("id").and_then(Value::as_u64);
                move |_| {if let Some(id) = id {script::discard_desktop_export(id);} prepared.set(None);}
            }, "Discard prepared export" }
            if !fresh { p { role: "alert", "Selection or options changed. Prepare a new export before saving." } }
            button { disabled: busy() || !fresh, onclick: move |_| {
                if let Some(id) = metadata.get("id").and_then(Value::as_u64) {
                    busy.set(true); error.set(String::new());
                    spawn(async move {
                        match script::save_desktop_export(id).await {
                            Ok(true) => message.set("Prepared snapshot saved.".into()),
                            Ok(false) => message.set("Save cancelled; prepare again when ready.".into()),
                            Err(why) => error.set(why),
                        }
                        prepared.set(None); busy.set(false);
                    });
                }
            }, "Save prepared export" }
        }
        if busy() { p { role: "status", "Preparing or saving export…" } button { onclick: move |_| script::cancel_desktop_ask(), "Cancel export preparation" } }
        if !error().is_empty() { p { role: "alert", "{error}" } }
        if !message().is_empty() { p { role: "status", "{message}" } }
    }
}
