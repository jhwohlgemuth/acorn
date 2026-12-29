//! Prepare a selected snapshot, then save the native-held artifact explicitly.
use crate::{
    page_settings::{PageSection, SettingsSection},
    script,
    syntax::CodeBlock,
    ui::{ChoiceField, Icon, ToggleField},
};
use acorn_core::util::MimeType;
use acorn_web::session::Workspace;
use dioxus::prelude::*;
use serde_json::{json, Value};

#[component]
pub(super) fn NativeExport(source_picker: Element) -> Element {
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
    // The output format is saved too, because the settings that apply depend on it.
    let settings = PageSection::Export.use_settings();
    let mut schema_mode = settings.use_value("schema", false);
    let mut standard = settings.use_value("standard", "rads".to_string());
    let mut format = settings.use_value("format", "pdf".to_string());
    let mut scope = settings.use_value("scope", "selected".to_string());
    let mut included_paths = use_signal(|| None::<Vec<String>>);
    let mut source_format = use_signal(|| "json".to_string());
    let selected_path = selected.as_ref().map(|file| file.path.clone());
    use_effect(use_reactive((&selected_path,), move |(path,)| {
        let selected_source_format = path
            .as_deref()
            .and_then(|path| MimeType::from(path).format_name())
            .filter(|format| ["json", "jsonc", "yaml", "zon"].contains(&format.as_str()));
        if let Some(format) = selected_source_format {
            source_format.set(format);
        }
    }));
    let mut target = settings.use_value("target", "fact-sheet".to_string());
    let mut since = settings.use_value("since", String::new());
    let mut through = settings.use_value("through", String::new());
    let mut full_timestamp = settings.use_value("fullTimestamp", false);
    let mut labels = settings.use_value("aspectLabels", false);
    let mut scores = settings.use_value("aspectScores", false);
    let mut prepared = use_signal(|| None::<(String, Value)>);
    let bag = format() == "bag";
    let aspect = ["pdf", "powerpoint"].contains(&format().as_str()) && target() == "fact-sheet";
    let folder = ["pdf", "powerpoint"].contains(&format().as_str()) && scope() == "folder";
    let combined = ["pdf", "powerpoint"].contains(&format().as_str()) && scope() != "selected";
    let combined_pdf = combined && format() == "pdf" && target() == "updates";
    let available_paths = workspace
        .read()
        .activities()
        .into_iter()
        .map(|(file, _)| file.path.clone())
        .collect::<Vec<_>>();
    let activities = workspace
        .read()
        .activities()
        .into_iter()
        .filter(|(file, _)| !combined || included_paths.read().as_ref().is_none_or(|paths| paths.contains(&file.path)))
        .map(|(file, value)| (file.path.clone(), value.clone()))
        .collect::<Vec<_>>();
    let document_sources = if combined && !folder {
        activities
            .iter()
            .map(|(path, value)| {
                (if combined_pdf { Ok(None) } else { workspace.read().document_image(path, value) }).map(|image| {
                json!({"content":value.to_string(),"image":image.map(|(reference, data_url)| json!({"reference":reference,"data_url":data_url}))})
            })
            })
            .collect::<Result<Vec<_>, _>>()
    } else {
        Ok(Vec::new())
    };
    let selected_image = if aspect && !combined && source_format() == "json" {
        activities
            .iter()
            .find(|(path, _)| Some(path) == selected_path.as_ref())
            .map(|(path, value)| workspace.read().document_image(path, value))
            .transpose()
            .map(Option::flatten)
    } else {
        Ok(None)
    };
    let image_error = document_sources.as_ref().err().or_else(|| selected_image.as_ref().err()).cloned();
    let image = selected_image
        .unwrap_or_default()
        .map(|(reference, data_url)| json!({"reference":reference,"data_url":data_url}));
    let sources = document_sources.unwrap_or_default();
    let image_count = usize::from(image.is_some()).saturating_add(sources.iter().filter(|source| !source["image"].is_null()).count());
    let document_request = json!({"folder":folder,"content":if combined {""} else {selected.as_ref().map(|file| &*file.content).unwrap_or("")},"image":image,"source_format":if combined {"json".to_owned()} else {source_format()},"sources":sources,"format":format(),"target":target(),"since":if target() == "updates" {Some(since())} else {None},"through":if combined_pdf {Some(through())} else {None},"full_timestamp":format() == "pdf" && target() == "updates" && full_timestamp(),"show_aspect_labels":aspect && labels(),"show_aspect_scores":aspect && scores()});
    let request = if schema_mode() {
        json!({"schema":standard(),"content":"","source_format":"json","format":format(),"target":"fact-sheet","since":null,"full_timestamp":false,"show_aspect_labels":false,"show_aspect_scores":false})
    } else {
        document_request
    };
    let snapshot = if schema_mode() {
        request.to_string()
    } else if bag {
        "bag".into()
    } else {
        json!({"file":selected.as_ref().map(|file| &file.path),"request":request,"activities":if combined && !folder {activities.iter().map(|(path, _)| path.as_str()).collect::<Vec<_>>()} else {Vec::new()}}).to_string()
    };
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
        div { class: "tool-grid",
        div { class: "tool-input-column",
        if !schema_mode() {{source_picker}}
        section { class: "card editor",
        div { class: "input-heading", h2 { class: "section-heading", Icon { name: "file" } "Input" } }
        div { class: "options",
        if !schema_mode() && !bag && !combined { div { class: "export-format", ChoiceField { label: "Source", value: source_format(), disabled: busy(), choices: ["json", "jsonc", "ron", "yaml", "yml", "zon"].into_iter().map(|value| (value.into(), value.to_uppercase(), "")).collect(), width: 60, widths: Vec::new(), onchange: move |value: String| source_format.set(value) } } }
        div { class: "export-format",
        ChoiceField { label: "Output", value: format(), disabled: busy(), choices: ["pdf", "powerpoint", "docx", "markdown", "bag", "cff", "json", "json-ld", "jsonl", "rdf-xml", "turtle", "yaml", "zon"].into_iter().filter(|value|!schema_mode()||["json","yaml"].contains(value)).map(|value| (value.into(), match value { "bag" => "BagIt ZIP".into(), "markdown" => "MD".into(), "powerpoint" => "PPTX".into(), _ => value.to_uppercase() }, value)).collect(), width: 55, widths: Vec::new(), onchange: move |value: String| {target.set(if value == "docx" || (value == "pdf" && scope() != "selected") {"updates"} else {"fact-sheet"}.into()); format.set(value);} }
        }
        }
        SettingsSection { settings, class: "tool-settings",
        div { class: "options",
        ToggleField {label:"Generate a schema",checked:schema_mode(),disabled:busy(),onchange:move |enabled:bool|{schema_mode.set(enabled);format.set(if enabled {"json"}else{"pdf"}.into());scope.set("selected".into());target.set("fact-sheet".into());}}
        if schema_mode() {div {class:"export-format",ChoiceField {label:"Standard",value:standard(),disabled:busy(),choices:[("acre","ACRE"),("cff","CFF"),("ckan","CKAN"),("czml","CZML"),("datacite","DataCite"),("dcat","DCAT"),("dcmi","Dublin Core"),("huwise","HuWise"),("invenio","Invenio"),("kitfile","Kitfile"),("modelkit","ModelKit"),("rads","RADS"),("raid","RAiD"),("text","Text")].into_iter().map(|(value,label)|(value.into(),label.into(),"")).collect(),width:75,widths:Vec::new(),onchange:move |value:String|standard.set(value)}}}
        if bag { p { "Choose a folder when preparing. Includes binary assets and all regular files: at most 500 files, 2 MiB each, 32 MiB total and 20 path components. Linked, unreadable or excluded entries stop preparation. The ZIP must fit within 16 MiB." } }
        if ["json-ld", "rdf-xml", "turtle"].contains(&format().as_str()) { p { "Exports a Dublin Core projection of the research activity. Some RAD fields have no equivalent; review the conversion report and preview before saving." } }
        if !bag && !schema_mode() {
        if format() == "pdf" {
        button { disabled: busy(), onclick: move |_| {busy.set(true); error.set(String::new()); spawn(async move {match script::desktop_renderer_status().await {Ok(found) => renderer.set(Some(found)), Err(why) => error.set(why)} busy.set(false);});}, "Check PDF renderer" }
        if let Some(found) = renderer() { p { role: "status", if found { "Installed Chrome, Chromium or cached CLI renderer detected." } else { "No supported renderer found. Install Chromium using Native prerequisites, or Chrome in its standard location, then check again." } } }
        }
        if ["pdf", "powerpoint"].contains(&format().as_str()) {
            div { class: "export-format", ChoiceField { label: "Content", value: scope(), disabled: busy(), choices: vec![("selected".into(), "Selected activity".into(), "The currently selected workspace file"), ("workspace".into(), "Workspace activities".into(), "Combine selected validated activities into one document"), ("folder".into(), "Local folder".into(), "Choose a native folder of research activity JSON and raster images")], width: 140, widths: Vec::new(), onchange: move |value: String| { if value != "selected" && format() == "pdf" { target.set("updates".into()); } scope.set(value); } } }
            if combined_pdf { p { "Combines logbook updates within the selected time range into one PDF with general updates, project pages and a legend. Activities without updates are omitted. No publication occurs." } }
            else if combined && !folder { p { "Combined fact sheets include validated activities and their loaded authored raster images. Review the source list below; unvalidated files are excluded." } }
        }
        ChoiceField { label: "Document", value: target(), disabled: busy(), choices: [("fact-sheet", "Research activity"), ("updates", "Logbook updates")].into_iter().filter(|(value, _)| if *value == "fact-sheet" { format() != "docx" } else { ["pdf", "docx", "markdown"].contains(&format().as_str()) }).map(|(value, label)| (value.into(), label.into(), "")).collect(), width: 130, widths: Vec::new(), onchange: move |value: String| target.set(value) }
        if target() == "updates" {
            label { "Since (RFC3339)" input { "aria-label": "Updates since", value: since(), disabled: busy(), maxlength: "128", oninput: move |event| since.set(event.value()) } }
            if combined_pdf {
                label { "Before (RFC3339)" input { "aria-label": "Updates before", value: through(), disabled: busy(), maxlength: "128", oninput: move |event| through.set(event.value()) } }
                p { class: "muted small", "Start is inclusive; end is exclusive. Use timestamps with a UTC offset, such as 2026-11-01T00:00:00Z." }
            }
            if format() == "pdf" {ToggleField { label: "Timestamps", checked: full_timestamp(), disabled: busy(), onchange: move |checked: bool| full_timestamp.set(checked) }}
        }
        if ["pdf", "powerpoint"].contains(&format().as_str()) && target() == "fact-sheet" {
        ToggleField { label: "ASPECT labels", checked: labels(), disabled: busy(), onchange: move |checked: bool| labels.set(checked) }
        ToggleField { label: "ASPECT scores", checked: scores(), disabled: busy(), onchange: move |checked: bool| scores.set(checked) }
        }
        }
        }
        }
        if schema_mode() {p {class:"muted small","Generate a JSON or YAML schema from the verified companion. No selected activity or network access is needed. Review the preview, then Save or Discard."}}
        else if bag { p { class: "muted small", "Prepare export opens a folder picker for the BagIt ZIP." } }
        else if folder {
            p { "Prepare export opens a native folder picker. Every JSON file must be a research activity. PDF and PowerPoint can combine several activities. Fact sheets include authored PNG, JPEG and WebP images referenced by relative paths inside the folder; remote and parent-directory references are unsupported." }
            p { class: "muted small", "Up to 500 readable regular files, 2 MiB each and 32 MiB total. Linked or skipped entries stop preparation. Review the included activities in Results before saving. The selected folder is not modified." }
        }
        else if combined {
            p { "{activities.len()} validated research activities will be combined." }
            details { open: true, summary { "Included activities" }
                button { disabled: busy() || included_paths().is_none(), onclick: move |_| included_paths.set(None), "Select all" }
                for path in &available_paths {
                    label { class: "export-activity",
                        input { r#type: "checkbox", disabled: busy(), checked: included_paths.read().as_ref().is_none_or(|paths| paths.contains(path)),
                            onchange: { let path = path.clone(); move |event: FormEvent| {
                                let paths = included_paths().unwrap_or_else(|| workspace.read().activities().into_iter().map(|(file, _)| file.path.clone()).collect());
                                let next = paths.into_iter().filter(|candidate| candidate != &path)
                                    .chain(event.checked().then(|| path.clone())).collect();
                                included_paths.set(Some(next));
                            } }
                        }
                        span { "{path}" }
                    }
                }
            }
            if activities.is_empty() { p { class: "muted", if available_paths.is_empty() { "Load and validate research activities before preparing a combined report." } else { "Select at least one activity to include." } } }
        }
        else if let Some(file) = &selected {
            p { class: "muted small", "{file.path}" }
            CodeBlock { text: file.content.clone(), language: source_format(), label: "Copy export input" }
            p { class: "muted small", "Validated JSON activities include their authored PNG, JPEG or WebP image when loaded from the same source. Other source formats do not include sibling media." }
        } else { p { class: "muted", "Select content above to get started." } }
        if let Some(why) = &image_error { p { class: "operation-error", role: "alert", "{why}" } }
        if image_count > 0 { p { class: "muted small", "{image_count} loaded image(s) included. Changing image content requires preparing again." } }
        if format() == "powerpoint" {p { "Prepare export opens a native picker for your PowerPoint reference deck. Its layout is used for this export." }}
        div { class: "actions run-actions",
        button { class: "primary", disabled: busy() || image_error.is_some() || (combined_pdf && (since().trim().is_empty() || through().trim().is_empty())) || (!schema_mode() && !bag && !combined && selected.is_none()) || (combined && !folder && activities.is_empty()), onclick: {
            let request = request.clone(); let snapshot = snapshot.clone();
            move |_| {
                let request = request.clone(); let snapshot = snapshot.clone();
                busy.set(true); prepared.set(None); error.set(String::new()); message.set(String::new());
                spawn(async move {
                    let result = if bag { script::prepare_desktop_bag_export().await } else { script::prepare_desktop_export(&request).await };
                    match result {
                        Ok(value) => prepared.set(Some((snapshot, value))),
                        Err(why) => error.set(why),
                    }
                    busy.set(false);
                });
            }
        }, Icon { name: "download" } "Prepare export" }
        }
        p { class: "muted small", "Preparation uses a private copy. Choose a save destination after reviewing the results." }
        }
        }
        section { class: "card results", "aria-live": "polite",
        div { class: "results-header", h2 { class: "section-heading", Icon { name: "download" } "Results" } }
        div { class: "result-content",
        if let Some((_, metadata)) = prepared() {
            p { "{prepared_label}" }
            if let Some(names) = metadata.get("activities").and_then(Value::as_array) {
                details { open: true, summary { "Included activities ({names.len()})" }
                    ul { for name in names { li { {name.as_str().unwrap_or("Activity")} } } }
                }
                p { class: "muted small", "This is the captured folder snapshot. Prepare again to include later file changes." }
            }
            if let Some(files) = metadata.get("files").and_then(Value::as_array) {
                details { summary { "Included files ({files.len()})" }
                    ul { for file in files {
                        li { {format!("{} ({} bytes)", file.get("name").and_then(Value::as_str).unwrap_or("file"), file.get("bytes").and_then(Value::as_u64).unwrap_or(0))} }
                    } }
                }
            }
            if fresh {
                if let Some(report) = metadata.get("report").and_then(Value::as_str).filter(|report| !report.is_empty()) {
                    details { open: true, summary { "Export report" } CodeBlock { text: report.to_owned(), language: "text", label: "Copy conversion report" } }
                }
                if let Some(preview) = metadata.get("preview").and_then(Value::as_str) {
                    h3 { "Preview" }
                    CodeBlock { text: preview.to_owned(), language: format(), label: "Copy export preview" }
                    if metadata.get("preview_truncated").and_then(Value::as_bool) == Some(true) {
                        p { class: "muted small", "Preview shows the first 64 KiB. Saving includes the complete export." }
                    }
                } else if metadata.get("files").is_none() {
                    p { class: "muted", "Inline preview is unavailable for this format. Save the export to open it in a compatible application." }
                }
            }
            div { class: "actions",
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
        } else if !busy() && error().is_empty() && message().is_empty() {
            div { class: "empty", Icon { name: "download" } h3 { "Ready when you are" } p { "Select content, choose export settings, and select Prepare export." } }
        }
        if busy() { p { role: "status", "Preparing or saving export…" } button { onclick: move |_| script::cancel_desktop_ask(), "Cancel export preparation" } }
        if !error().is_empty() { p { role: "alert", "{error}" } }
        if !message().is_empty() { p { role: "status", "{message}" } }
        }
        }
        }
    }
}
