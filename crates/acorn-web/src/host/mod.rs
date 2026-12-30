//! Native capabilities within the shared application; browser tools remain independent.
use crate::{
    abbreviation::Abbreviated,
    desktop_chat, script,
    snapshot::SnapshotSave,
    source_naming::added_folder,
    syntax::CodeBlock,
    tabs::{TabItem, TabPanels, Tabs},
    ui::{create_project, Icon, Route, TemplatePrompt},
    view_memory,
    workspace::LoadedFiles,
};
use acorn_core::util::MimeType;
use acorn_web::{
    operations::Tool,
    session::{SuppliedFile, Workspace},
};
use dioxus::core::spawn_forever;
use dioxus::prelude::*;

mod credentials;
mod daemon;
mod export;
mod extension;
mod intake;
mod local;
mod mcp;
mod model;
mod prerequisite;
mod provision;
mod report;
mod server;
mod transfer;

pub(crate) use local::LocalFormats;

const BOT_TABS: [(&str, &str, &str); 3] = [
    ("status", "Status", "bot"),
    ("setup", "Setup", "settings"),
    ("services", "Services", "database"),
];
const DESKTOP_TABS: [(&str, &str, &str); 4] = [
    ("files", "Files", "folder-open"),
    ("models", "Models", "download"),
    ("integrations", "Integrations", "link"),
    ("automation", "Automation", "code"),
];
#[component]
pub(crate) fn Bots() -> Element {
    let mut tab = use_signal(|| saved_tab("bots", &BOT_TABS));
    rsx! {
        if desktop_chat::available() {
            Tabs { label: "Bot section", prefix: "bot", class: "review-modes", panels: TabPanels::PerTab("bot-panel".into()), selected: tab().to_owned(),
                items: BOT_TABS.iter().map(|(name, label, icon)| TabItem::new(*name, *label, Some(*icon))).collect::<Vec<_>>(),
                onselect: move |name: String| { if let Some((next, _, _)) = BOT_TABS.iter().find(|(value, _, _)| *value == name) { view_memory::remember("bots", next); tab.set(*next); } } }
            div { class: "card desktop-settings",
                div { id: "bot-panel-status", role: "tabpanel", "aria-labelledby": "bot-tab-status", hidden: tab() != "status",
                    crate::bot::Bot {}
                }
                div { id: "bot-panel-setup", role: "tabpanel", "aria-labelledby": "bot-tab-setup", hidden: tab() != "setup",
                    provision::bot::Bot {}
                }
                div { id: "bot-panel-services", role: "tabpanel", "aria-labelledby": "bot-tab-services", hidden: tab() != "services",
                    daemon::Daemon {}
                    server::Servers {}
                }
            }
        } else {
            p { Abbreviated { text: "Bot controls require the ACORN desktop application." } }
            Link { to: Route::Page { page: "install".into() }, "View install options →" }
        }
    }
}
#[component]
pub(crate) fn Exports() -> Element {
    let mut workspace = use_context::<Signal<Workspace>>();
    let mut input = use_context::<Signal<String>>();
    let mut busy = use_signal(|| false);
    let mut error = use_signal(String::new);
    let mut selected_template = use_signal(|| None::<(String, MimeType)>);
    rsx! {
        div {
            if desktop_chat::available() {
                p { class: "lede", "Select a research activity in JSON or YAML, choose PDF or PPTX, then prepare and save your document." }
                if let Some((id, format)) = selected_template() {
                    TemplatePrompt { id, initial_format: format, busy: busy(), oncancel: move |_| selected_template.set(None), oncreate: move |(id, format): (String, MimeType)| async move {
                        busy.set(true); error.set(String::new());
                        match create_project(&id, &format, workspace, input).await {
                            Ok(()) => selected_template.set(None),
                            Err(why) => error.set(why),
                        }
                        busy.set(false);
                    } }
                }
                if !error().is_empty() { p { role: "alert", class: "source-feedback", "{error}" } }
                div { class: "export-sections",
                export::NativeExport { source_picker: rsx! {
                    LoadedFiles { summary: "Select content", selected_tool: Some(Tool::Format),
                        onload: move |file: SuppliedFile| {
                            error.set(String::new());
                            spawn_forever(async move {
                                let folder = added_folder().await;
                                let next = workspace.peek().with_local_file(file, &folder);
                                match next {
                                    | Ok(next) => {
                                        input.set(next.content());
                                        workspace.set(next);
                                    }
                                    | Err(why) if error.try_peek().is_ok() => error.set(why),
                                    | Err(_) => {}
                                }
                            });
                        },
                        ontemplate: move |template: (String, MimeType)| {error.set(String::new()); selected_template.set(Some(template));},
                    }
                } }
                section { class: "card",
                    h2 { class: "section-heading", Icon { name: "folder-open" } "Workspace folder" }
                    SnapshotSave { source: None, disabled: false }
                }
                report::Reports {}
                }
                p { "Need a PDF renderer? " Link { to: Route::Page { page: "host".into() }, "Manage native prerequisites →" } }
            } else {
                p { Abbreviated { text: "Document and archive exports require the ACORN desktop application." } }
                Link { to: Route::Page { page: "install".into() }, "View install options →" }
            }
        }
    }
}
#[component]
pub(crate) fn Host() -> Element {
    let mut tab = use_signal(|| saved_tab("desktop", &DESKTOP_TABS));
    let mut busy = use_signal(|| false);
    let mut status = use_signal(String::new);
    let mut error = use_signal(String::new);
    rsx! {
        div {
            if desktop_chat::available() {
                Tabs { label: "Desktop section", prefix: "desktop", class: "review-modes", panels: TabPanels::PerTab("desktop-panel".into()), selected: tab().to_owned(),
                    items: DESKTOP_TABS.iter().map(|(name, label, icon)| TabItem::new(*name, *label, Some(*icon))).collect::<Vec<_>>(),
                    onselect: move |name: String| { if let Some((next, _, _)) = DESKTOP_TABS.iter().find(|(value, _, _)| *value == name) { view_memory::remember("desktop", next); tab.set(*next); } } }
            }
        div { class: "card desktop-settings",
            if desktop_chat::available() {
                div { id: "desktop-panel-files", role: "tabpanel", "aria-labelledby": "desktop-tab-files", hidden: tab() != "files",
                    p { Link { to: Route::Page { page: Tool::Format.slug().into() }, "Format configuration or enrich metadata" } }
                    local::LocalArtifacts {}
                    local::LocalChecks {}
                    intake::FolderIntake {}
                }
                div { id: "desktop-panel-models", role: "tabpanel", "aria-labelledby": "desktop-tab-models", hidden: tab() != "models",
                    prerequisite::Prerequisites {}
                    model::Models {}
                    transfer::Transfers {}
                }
                div { id: "desktop-panel-automation", role: "tabpanel", "aria-labelledby": "desktop-tab-automation", hidden: tab() != "automation",
                    extension::Extensions {}
                }
                div { id: "desktop-panel-integrations", role: "tabpanel", "aria-labelledby": "desktop-tab-integrations", hidden: tab() != "integrations",
                details { class: "desktop-section settings-section",
                summary { class: "settings-section-summary", h2 { Icon { name: "code" } "CLI Companion" } }
                p { Abbreviated { text: "ACORN uses its bundled command-line companion for native operations. Verify it before troubleshooting an agent connection." } }
                p { Abbreviated { text: "To check the ACORN CLI installed on your PATH, run this command in a terminal:" } }
                CodeBlock { text: "acorn --version", language: "bash", label: "Copy version command" }
                button { disabled: busy(), onclick: move |_| {
                    busy.set(true); status.set(String::new()); error.set(String::new());
                    spawn(async move {
                        match script::desktop_companion_status().await {
                            Ok(version) => status.set(format!("ACORN {version}: version and integrity verified.")),
                            Err(message) => error.set(message),
                        }
                        busy.set(false);
                    });
                }, if busy() { "Verifying…" } else { "Verify companion" } }
                if !status().is_empty() { p { role: "status", Abbreviated { text: status() } } }
                if !error().is_empty() { p { role: "alert", "{error}" } }
                }
                    provision::Provision {}
                    credentials::Credentials {}
                    mcp::McpTools {}
                }
            } else {
                h2 { class: "section-heading", Icon { name: "info" } "Desktop features unavailable in this browser" }
                p { Abbreviated { text: "Native file dialogs and installed agents require the ACORN desktop application. The browser’s local tools remain available." } }
            }
        }
        }
    }
}
/// Last saved tab of `page` when it names one of `tabs`, else the first tab.
fn saved_tab(page: &str, tabs: &[(&'static str, &'static str, &'static str)]) -> &'static str {
    let saved = view_memory::remembered(page);
    let first = tabs.first().map(|(name, _, _)| *name).unwrap_or_default();
    tabs.iter()
        .map(|(name, _, _)| *name)
        .find(|name| saved.as_deref() == Some(*name))
        .unwrap_or(first)
}
