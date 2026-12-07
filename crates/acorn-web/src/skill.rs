use crate::script;
use crate::syntax::{CodeBlock, CopyButton};
use crate::ui::{Icon, Route};
use alloc::collections::BTreeSet;
use dioxus::prelude::*;
use serde_json::Value;

const SOURCE: &str = "https://code.ornl.gov/research-enablement/acorn/-/tree/main/crates/acorn-cli/assets/skills/acorn";
const VERSION: &str = env!("CARGO_PKG_VERSION");
#[component]
pub(crate) fn Install() -> Element {
    let catalog = acorn_web::release::bundled();
    let available = catalog
        .as_ref()
        .is_ok_and(|catalog| catalog.channels.iter().any(|row| row.state == acorn_web::release::State::Available));
    rsx! {
        p { class: "lede", "Choose the desktop app, the skill, or both." }
        div { class: "workflow-grid",
            div { class: "card", h2 { "🖥️ ACORN Research Intelligence desktop" } p { "The local research application for macOS and Linux. Windows release work is deferred." }
                if available { p { "Published downloads for this release are listed below." } }
                else { p { class: "status invalid", "Desktop packages are not published yet." } }
            }
            div { class: "card", h2 { "📖 ACORN Skill" } p { "Local research workflows for a compatible coding agent, matched to this app release." } Link { to: Route::Page { page: "skill".into() }, "Open the skill guide and download →" } }
        }
        h2 { "Desktop channels" }
        match catalog {
            Ok(catalog) => rsx! {
                for row in catalog.channels {
                    {
                        let (description, icon, brand) = match row.channel {
                            acorn_web::release::Channel::Appimage => ("Linux · portable application", asset!("/assets/install/appimage.svg"), "appimage"),
                            acorn_web::release::Channel::Debian => ("Debian Linux · .deb", asset!("/assets/install/debian.svg"), "debian"),
                            acorn_web::release::Channel::Homebrew => ("macOS · notarized application", asset!("/assets/install/homebrew.svg"), "homebrew"),
                            acorn_web::release::Channel::Scoop | acorn_web::release::Channel::Winget => ("Windows", asset!("/assets/install/windows.svg"), "windows"),
                        };
                        rsx! { div { class: "card",
                            div { class: "channel-row",
                                div { class: "channel-main",
                                    span { class: "channel-mark", "data-brand": brand, img { src: icon, alt: "", width: "26", height: "26" } }
                                    div { h3 { {row.channel.to_string()} } p { class: "small muted", "{description}" } }
                                }
                                span { class: "badge", {row.state.to_string()} }
                            }
                            p { "{row.reason}" }
                            for artifact in row.artifacts {
                                div { class: "install-artifact",
                                    p { "Version {artifact.version} · {artifact.architecture}" }
                                    a { href: artifact.url.clone(), rel: "noreferrer", "Download for {artifact.architecture}" }
                                    CodeBlock { text: artifact.sha256.clone(), language: "text", label: "Copy SHA-256 checksum" }
                                    details { summary { "Bundled component verification" }
                                        p { "Source commit: " code { "{artifact.revision}" } }
                                        p { "Skill SHA-256" } CodeBlock { text: artifact.skill_sha256, language: "text", label: "Copy Skill checksum" }
                                        p { "Companion SHA-256" } CodeBlock { text: artifact.companion_sha256, language: "text", label: "Copy companion checksum" }
                                        p { "Daemon SHA-256" } CodeBlock { text: artifact.daemon_sha256, language: "text", label: "Copy daemon checksum" }
                                        p { "Frontend SHA-256" } CodeBlock { text: artifact.frontend_sha256, language: "text", label: "Copy frontend checksum" }
                                    }
                                }
                            }
                            if row.state == acorn_web::release::State::Available && row.channel == acorn_web::release::Channel::Homebrew {
                                CodeBlock { text: "brew tap research-enablement/acorn https://code.ornl.gov/research-enablement/homebrew-acorn.git\nbrew install --cask research-enablement/acorn/acorn-desktop", language: "bash", label: "Copy Homebrew install commands" }
                            }
                        } }
                    }
                }
            },
            Err(why) => rsx! { p { role: "alert", "Desktop download metadata is unavailable: {why}" } },
        }
        p { class: "muted small", "This catalog is bundled with the app and works offline. Versions, architectures, checksums and installation commands appear only for published channels. These GUI channels are separate from the ACORN CLI." }
        div { class: "card", h2 { "🔒 Your files remain yours" } p { "App updates replace the bundled skill. Exported skills and research files remain user-managed. Installing or removing the app will not silently change agent directories or the separately installed CLI." } }
    }
}
#[component]
pub(crate) fn Skill(compact: bool) -> Element {
    let base = asset!("/assets/generated/skill").to_string();
    let mut bundle = use_signal(|| None::<Result<Value, String>>);
    let load_base = base.clone();
    use_future(move || {
        let base = load_base.clone();
        async move {
            let result = script::load_skill(&base, VERSION)
                .await
                .map_err(|_| "Could not read the bundled skill. Reload the app and try again.".into())
                .and_then(|value| {
                    if let Some(message) = value.get("error").unwrap_or(&Value::Null).as_str() {
                        Err(message.into())
                    } else {
                        Ok(value.get("ok").unwrap_or(&Value::Null).clone())
                    }
                });
            bundle.set(Some(result));
        }
    });
    rsx! {
        if !compact { p { class: "lede", "Research metadata workflows for your agent. Bundled with app v{VERSION}." } }
        match bundle() {
            None => rsx! { p { role: "status", "Checking the bundled skill…" } },
            Some(Err(message)) => rsx! { div { class: "error", role: "alert", h2 { "Skill unavailable" } p { "{message}" } p { "Downloads are disabled until the app and its bundle match. Your exported copies are unchanged." } } },
            Some(Ok(value)) => {
                let definition = value.get("definition").unwrap_or(&Value::Null).as_str().unwrap_or_default().to_owned();
                let raw = definition.clone();
                let copied = definition.clone();
                let download_base = base.clone();
                rsx! {
                    p { class: "status skill-match-status", "App and bundled skill match · v{VERSION}" }
                    if !compact {
                        div { class: "card", h2 { "🚀 Install and start" }
                            ol { li { "Read the bundled definition and review its workflows." } li { "Download and extract the complete skill folder into your repository’s agent skill directory." } li { "Start a new compatible agent session and invoke the ACORN skill." } }
                            button { class: "primary", onclick: move |_| { script::download_skill_folder(&download_base, VERSION); }, "Download skill folder" }
                            div { class: "actions", button { onclick: move |_| { script::download_skill_definition(&raw); }, "Download SKILL.md" }
                                CopyButton { text: copied, label: "Copy definition" }
                            }
                            p { id: "output-status", role: "status", class: "small muted" }
                            details { summary { "Read bundled SKILL.md" } CodeBlock { text: definition, language: "markdown" } }
                            a { href: SOURCE, target: "_blank", rel: "noopener noreferrer", "Canonical source ↗" }
                        }
                        WorkflowExamples {}
                        div { class: "card", h2 { "🔄 Keep versions together" } p { "Updating the app replaces its bundled skill. Exported and installed copies remain under your control: compare their version and digest, then explicitly replace them when upgrading." } p { "To roll back, use a retained matching app and skill release. To remove an exported skill, remove that copy from your agent’s skill directory. Clearing this browser session does not remove exported files or your CLI installation." } }
                    }
                    details { summary { "Bundled skill identity" } dl { class: "result-fields",
                        dt { "App version" } dd { "{VERSION}" }
                        dt { "Skill revision (SHA-256)" } dd { "{value[\"manifest\"][\"skillRevision\"].as_str().unwrap_or_default()}" }
                        dt { "Definition SHA-256" } dd { "{value[\"manifest\"][\"definition\"][\"sha256\"].as_str().unwrap_or_default()}" }
                        dt { "Archive SHA-256" } dd { "{value[\"manifest\"][\"archive\"][\"sha256\"].as_str().unwrap_or_default()}" }
                    } }
                }
            }
        }
    }
}
#[component]
fn WorkflowExamples() -> Element {
    let mut hidden = use_signal(BTreeSet::<&'static str>::new);
    let examples = [
        (
            "Validate",
            "filecheck",
            "Validate metadata",
            "Check a research activity and understand what needs attention.",
            "Use $acorn to validate this research activity and explain each diagnostic before suggesting changes.",
            "research-activity",
        ),
        (
            "Validate",
            "filecheck",
            "Validate a metadata standard",
            "Check a CITATION.cff, DataCite, or other standard file against its own rules.",
            "Use $acorn to validate this CITATION.cff against its metadata standard and explain each finding before suggesting changes.",
            "metadata-standard",
        ),
        (
            "Convert",
            "shuffle",
            "Convert metadata",
            "Map metadata to DataCite and review any information lost in conversion.",
            "Use $acorn to convert this metadata to DataCite and explain any conversion losses.",
            "crosswalk",
        ),
        (
            "Convert",
            "code",
            "Format metadata",
            "Normalize metadata syntax and vocabulary, then review what changed.",
            "Use $acorn to format this metadata with strict RAD vocabulary matching and summarize every change it makes.",
            "format",
        ),
        (
            "Inspect",
            "eye",
            "Inspect identifiers",
            "Check identifier syntax locally, without resolving identifiers online.",
            "Use $acorn to inspect the identifiers in this document without resolving them on the network.",
            "inspect",
        ),
        (
            "Inspect",
            "search",
            "Discover identifiers",
            "Find and normalize DOIs, ORCID iDs, and other identifiers in text.",
            "Use $acorn to find and normalize the persistent identifiers in this text without resolving them on the network.",
            "discover",
        ),
        (
            "Review",
            "book",
            "Review research text",
            "Assess readability and find ways to make research text clearer.",
            "Use $acorn to assess this research summary’s readability and suggest clearer wording.",
            "readability",
        ),
        (
            "Review",
            "shield",
            "Assess FAIR alignment",
            "Check how findable, accessible, interoperable, and reusable metadata is.",
            "Use $acorn to assess how well this research activity follows the FAIR principles and suggest the improvements with the most impact.",
            "fair",
        ),
        (
            "Review",
            "diff",
            "Review changes",
            "Compare two versions of a document and summarize what meaningfully changed.",
            "Use $acorn to compare these two versions of this research activity and summarize the meaningful content changes.",
            "diff",
        ),
    ];
    let categories = ["Validate", "Convert", "Inspect", "Review"];
    let all_selected = hidden.read().is_empty();
    let visible = examples
        .into_iter()
        .filter(|example| !hidden.read().contains(example.0))
        .collect::<Vec<_>>();
    rsx! {
        section { class: "workflow-examples", "aria-labelledby": "workflow-heading",
            h2 { id: "workflow-heading", "Workflow examples" }
            p { class: "small muted", "Choose a workflow and copy its prompt into your agent session." }
            div { class: "result-filters workflow-filters", role: "group", "aria-label": "Filter workflow examples",
                span { class: "muted", "Show" }
                button { r#type: "button", "aria-pressed": all_selected,
                    title: if all_selected { "Hide all workflows" } else { "Show all workflows" },
                    onclick: move |_| hidden.set(if all_selected { categories.into_iter().collect() } else { BTreeSet::new() }),
                    "All" span { class: "filter-count", "{examples.len()}" }
                }
                for category in categories {
                    button { r#type: "button", "aria-pressed": !hidden.read().contains(category),
                        onclick: move |_| {
                            let mut next = hidden();
                            if !next.insert(category) { next.remove(category); }
                            hidden.set(next);
                        },
                        "{category}" span { class: "filter-count", {examples.iter().filter(|example| example.0 == category).count().to_string()} }
                    }
                }
            }
            if visible.is_empty() { p { class: "small muted workflow-empty", "No workflows shown. Choose a category to show its workflows." } }
            div { class: "workflow-grid",
                for (kind, icon, title, description, prompt, tool) in visible {
                    article { key: "{title}", class: "card workflow-example", "data-category": kind, "aria-label": title,
                        div { class: "workflow-header",
                            span { class: "workflow-icon", Icon { name: icon } }
                            div { class: "workflow-intro", span { class: "workflow-category", "{kind}" } h3 { "{title}" } }
                            details { class: "workflow-menu", "name": "workflow-actions",
                                summary { "aria-label": "Actions for {title}", title: "Workflow actions", "⋯" }
                                div { class: "workflow-menu-items",
                                    Link { to: Route::Page { page: tool.into() }, Icon { name: "play" } "Open related tool" }
                                    button { r#type: "button", onclick: move |_| {
                                        script::download_workflow_prompt(prompt, &format!("acorn-{tool}-prompt.txt"));
                                    }, Icon { name: "download" } "Download prompt" }
                                }
                            }
                        }
                        p { class: "workflow-description muted", "{description}" }
                        CodeBlock { text: prompt, language: "prompt", label: "Copy workflow" }
                    }
                }
            }
        }
    }
}
