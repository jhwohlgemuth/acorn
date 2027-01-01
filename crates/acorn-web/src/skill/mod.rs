use crate::abbreviation::Abbreviated;
use crate::planning::detail::render::PikchrDiagram;
use crate::script;
use crate::slideshow::{FullScreenButton, Slideshow};
use crate::syntax::{CodeBlock, CopyButton};
use crate::tabs::{active_name, tab_id, TabItem, TabPanels, Tabs};
use crate::ui::{ChoiceField, Icon, Route};
use acorn_schema::agent::Harness;
use acorn_web::util::constants::skills::{Guide, CARD_SIZE, ELAN_URL, SKILLS, SKILL_AGENTS, SOURCE_TREE_URL};
use acorn_web::util::constants::ui::VERSION;
use alloc::collections::BTreeSet;
use dioxus::prelude::*;
use guide::{SkillAgent, SkillRelease};
use serde_json::Value;

mod guide;

/// The one agent choice for the Skills page. Every tab's install prompt, topic commands and workflow prompts are written
/// for the agent picked here.
#[component]
fn AgentPicker() -> Element {
    let local = use_signal(Harness::fallback);
    let mut agent = try_use_context::<Signal<Harness>>().unwrap_or(local);
    let choices = SKILL_AGENTS
        .iter()
        .map(|choice| (choice.id(), choice.to_string(), ""))
        .collect::<Vec<_>>();
    let marks = SKILL_AGENTS.iter().map(|choice| choice.mark()).map(|mark| match mark {
        | Some(mark) => rsx! { img { class: "choice-mark", src: format!("{}#{mark}", asset!("/assets/agent-marks.svg")), alt: "", width: "14", height: "14", "data-mark": mark } },
        | None => rsx! { Icon { name: "code" } },
    }).collect::<Vec<_>>();
    rsx! {
        div { class: "skills-agent",
            div { class: "result-filters workflow-agent", span { class: "muted", "aria-hidden": "true", "Agent" } ChoiceField { label: "Agent", value: agent().id(), choices, leading: marks, page: 1, width: 132, widths: Vec::new(), onchange: move |value: String| agent.set(Harness::parse(&value)) } }
            p { class: "small muted", "Install prompts, topic commands and workflow prompts on every tab are written for {agent()}." }
        }
    }
}
/// How many of the cards with these `sizes` go into the first of two columns, in order, so that both end at about the same height.
fn balanced_split(sizes: &[usize]) -> usize {
    let total = sizes.iter().sum::<usize>();
    let difference = |count: &usize| {
        let first = sizes.iter().take(*count).sum::<usize>();
        first.abs_diff(total.saturating_sub(first))
    };
    (0..=sizes.len()).rev().min_by_key(difference).unwrap_or_default()
}
#[component]
fn FormalProofs(id: String) -> Element {
    rsx! {
        if let Some(proofs) = Guide::find(&id).proofs.as_ref() {
            section { class: "card skill-proofs", id: "{id}-proofs", "aria-labelledby": "proofs-heading-{id}",
                h2 { id: "proofs-heading-{id}",
                    img { class: "lean-mark", src: asset!("/assets/generated/logos/lean.svg"), alt: "Lean", width: "64", height: "24" }
                    "Formal proofs"
                    SectionLink { target: "{id}-proofs", label: "Formal proofs" }
                }
                p { "The skill's plan status rules are proved with the Lean programming language and proof assistant, for plans of any size rather than only the small cases its model check explores. " code { "{proofs.file}" } " uses only the core Lean library, leaves no proof unfinished, and ships inside the skill folder. Nothing runs until you check it." }
                table { class: "skill-topic-table",
                    thead { tr { th { scope: "col", "Result" } th { scope: "col", "What is proved" } } }
                    tbody {
                        for claim in proofs.claims.iter() {
                            tr { key: "{claim.name}", th { scope: "row", "{claim.name}" } td { "{claim.detail}" } }
                        }
                    }
                }
                h3 { "Check the proofs" }
                p { class: "small muted", "Install " a { href: ELAN_URL, target: "_blank", rel: "noopener noreferrer", "elan ↗" } Abbreviated { text: ", the Lean toolchain manager, then run this from the extracted skill folder. It uses {proofs.toolchain}. In the ACORN repository, " } code { "make formal" } " runs the same check. A passing check prints nothing. The file pins the axioms each main result uses, so an unfinished proof or a new axiom fails the check with a diff." }
                CodeBlock { text: proofs.command, language: "bash", label: "Copy proof check command" }
                h3 { "Where the model is narrower" }
                ul { for limit in proofs.limits.iter() { li { key: "{limit}", "{limit}" } } }
            }
        }
    }
}
#[component]
pub(crate) fn Install() -> Element {
    let catalog = acorn_web::release::bundled();
    let available = catalog
        .as_ref()
        .is_ok_and(|catalog| catalog.channels.iter().any(|row| row.state == acorn_web::release::State::Available));
    rsx! {
        p { class: "lede", "Choose the desktop app, the skill, or both." }
        div { class: "workflow-grid",
            div { class: "card", h2 { Abbreviated { text: "🖥️ ACORN Research Intelligence desktop" } } p { "The local research application for macOS and Linux. Windows release work is deferred." }
                if available { p { "Published downloads for this release are listed below." } }
                else { p { class: "status invalid", "Desktop packages are not published yet." } }
            }
            div { class: "card", h2 { "📖 Agent skills" } p { Abbreviated { text: "ACORN, Planning and Praxis skills for a compatible coding agent, matched to this app release." } } Link { to: Route::Page { page: "skills".into() }, "Open the skills and download →" } }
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
                            p { Abbreviated { text: row.reason } }
                            for artifact in row.artifacts {
                                div { class: "install-artifact",
                                    p { "Version {artifact.version} · {artifact.architecture}" }
                                    a { href: artifact.url.clone(), rel: "noreferrer", "Download for {artifact.architecture}" }
                                    CodeBlock { text: artifact.sha256.clone(), language: "text", label: "Copy SHA-256 checksum" }
                                    details { summary { "Bundled component verification" }
                                        p { "Source commit: " code { "{artifact.revision}" } }
                                        p { Abbreviated { text: "ACORN skill SHA-256" } } CodeBlock { text: artifact.skill_sha256, language: "text", label: "Copy Skill checksum" }
                                        if let Some(catalog) = artifact.skills_sha256 { p { "Skill catalog SHA-256" } CodeBlock { text: catalog, language: "text", label: "Copy skill catalog checksum" } }
                                        p { "Companion SHA-256" } CodeBlock { text: artifact.companion_sha256, language: "text", label: "Copy companion checksum" }
                                        p { "Daemon SHA-256" } CodeBlock { text: artifact.daemon_sha256, language: "text", label: "Copy daemon checksum" }
                                        p { "Frontend SHA-256" } CodeBlock { text: artifact.frontend_sha256, language: "text", label: "Copy frontend checksum" }
                                    }
                                }
                            }
                            if row.state == acorn_web::release::State::Available && row.channel == acorn_web::release::Channel::Homebrew {
                                CodeBlock { text: "brew tap metascience/acorn https://code.ornl.gov/metascience/homebrew-acorn.git\nbrew install --cask metascience/acorn/acorn-desktop", language: "bash", label: "Copy Homebrew install commands" }
                            }
                        } }
                    }
                }
            },
            Err(why) => rsx! { p { role: "alert", "Desktop download metadata is unavailable: {why}" } },
        }
        p { class: "muted small", Abbreviated { text: "This catalog is bundled with the app and works offline. Versions, architectures, checksums and installation commands appear only for published channels. These GUI channels are separate from the ACORN CLI." } }
        div { class: "card", h2 { "🔒 Your files remain yours" } p { "App updates replace the bundled skill. Exported skills and research files remain user-managed. Installing or removing the app will not silently change agent directories or the separately installed CLI." } }
    }
}
#[component]
fn OperatingContract(id: String) -> Element {
    let contract = Guide::find(&id).contract;
    rsx! {
        section { class: "card skill-contract", id: "{id}-contract", "aria-labelledby": "contract-heading-{id}",
            h2 { id: "contract-heading-{id}", "📜 Operating contract" SectionLink { target: "{id}-contract", label: "Operating contract" } }
            p { class: "small muted", "The rules this skill follows whenever an agent runs it." }
            div { class: "contract-grid",
                for commitment in contract.iter() {
                    article { key: "{commitment.title}", class: "contract-item", h3 { span { class: "contract-icon", Icon { name: commitment.icon } } Abbreviated { text: commitment.title } } p {
                        if let Some((before, label, url, after)) = commitment.linked_detail() {
                            Abbreviated { text: before }
                            a { href: url, target: "_blank", rel: "noopener noreferrer", Abbreviated { text: label } }
                            Abbreviated { text: after }
                        } else { Abbreviated { text: commitment.detail } }
                    } }
                }
            }
        }
    }
}
#[component]
fn RubricRules(id: String, rubric: Value) -> Element {
    let text = |value: &Value, key: &str| value.get(key).and_then(Value::as_str).unwrap_or_default().to_owned();
    let mut rules = rubric.get("rules").and_then(Value::as_array).cloned().unwrap_or_default();
    rules.sort_by_key(|rule| text(rule, "rule"));
    let counts = ["error", "warning", "hint"].map(|severity| (severity, rules.iter().filter(|rule| text(rule, "severity") == severity).count()));
    let checked_by = |rule: &Value| match text(rule, "enforcer").as_str() {
        | "ast-grep" => format!("ast-grep:{}", text(rule, "id")),
        | enforcer => enforcer.to_owned(),
    };
    let checkers = [("ast-grep", text(&rubric, "tool")), ("python", "Python".to_owned())]
        .into_iter()
        .map(|(enforcer, name)| (name, rules.iter().filter(|rule| text(rule, "enforcer") == enforcer).count()))
        .filter(|(_, count)| *count > 0)
        .map(|(name, count)| format!("{count} with {name}"))
        .collect::<Vec<_>>()
        .join(", ");
    rsx! {
        section { class: "card skill-rubric-card", id: "{id}-rubric", "aria-labelledby": "rubric-heading-{id}",
            h2 { id: "rubric-heading-{id}", "📏 Rubric rules" SectionLink { target: "{id}-rubric", label: "Rubric rules" } }
            if let Some(guide) = Guide::find(&id).rubric.as_ref() {
                p { Abbreviated { text: guide.detail } }
                CodeBlock { text: guide.command, language: "bash", label: "Copy rubric check command" }
            }
            div { class: "rubric-summary",
                span { class: "small muted", "{rules.len()} rules · version {text(&rubric, \"version\")} · {checkers} · catalog " code { {text(&rubric, "catalog")} } }
                for (severity, count) in counts.into_iter().filter(|(_, count)| *count > 0) {
                    span { key: "{severity}", class: "severity-badge", "data-severity": severity, "{count} {severity}" }
                }
            }
            div { class: "table-scroll",
                table { class: "skill-rubric",
                    thead { tr { th { scope: "col", "Rule" } th { scope: "col", "Severity" } th { scope: "col", "What it checks" } th { scope: "col", "Checked by" } } }
                    tbody {
                        for rule in rules {
                            {
                                let severity = text(&rule, "severity");
                                rsx! {
                                    tr { key: "{text(&rule, \"id\")}", "data-severity": "{severity}",
                                        th { scope: "row", code { {text(&rule, "rule")} } }
                                        td { span { class: "severity-badge", "data-severity": "{severity}", "{severity}" } }
                                        td {
                                            for (index, part) in text(&rule, "message").split('`').map(str::to_owned).enumerate() {
                                                if index % 2 == 1 { code { "{part}" } } else { "{part}" }
                                            }
                                        }
                                        td { code { {checked_by(&rule)} } }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}
/// `#` link beside a section heading, so the section can be shared and opened from its URL.
#[component]
fn SectionLink(target: String, label: &'static str) -> Element {
    rsx! { a { class: "section-link", href: "#{target}", "aria-label": "Link to {label}", title: "Link to this section", "#" } }
}
#[component]
pub(crate) fn SkillPanel(id: String, compact: bool) -> Element {
    let base = asset!("/assets/generated/skills").to_string();
    let (label, purpose, source) = SKILLS
        .iter()
        .find(|(skill, _, _, _)| *skill == id)
        .map(|(_, label, purpose, source)| (*label, *purpose, *source))
        .unwrap_or(("Unknown", "", ""));
    let local = use_signal(Harness::fallback);
    let agent = try_use_context::<Signal<Harness>>().unwrap_or(local);
    let mut bundle = use_signal(|| None::<Result<Value, String>>);
    let load_base = base.clone();
    let load_id = id.clone();
    use_future(move || {
        let base = load_base.clone();
        let id = load_id.clone();
        async move {
            let result = script::load_skill(&base, VERSION, &id)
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
        if !compact { p { Abbreviated { text: purpose } } }
        match bundle() {
            None => rsx! { p { role: "status", "Checking the bundled skill…" } },
            Some(Err(message)) => rsx! { div { class: "error", role: "alert", h2 { "Skill unavailable" } p { "{message}" } p { "Downloads are disabled until the app and its bundle match. Your exported copies are unchanged." } } },
            Some(Ok(value)) => {
                let definition = value.get("definition").unwrap_or(&Value::Null).as_str().unwrap_or_default().to_owned();
                let raw = definition.clone();
                let copied = definition.clone();
                let download_base = base.clone();
                let download_id = id.clone();
                let manifest = value.get("manifest").unwrap_or(&Value::Null).clone();
                let catalog = value.get("catalog").unwrap_or(&Value::Null).clone();
                let files = manifest.get("files").and_then(Value::as_object).map(|files| files.iter().map(|(name, hash)| (name.clone(), hash.as_str().unwrap_or_default().to_owned())).collect::<Vec<_>>()).unwrap_or_default();
                let rubric = manifest.get("rubric").cloned();
                let compatibility = manifest.get("compatibility").and_then(Value::as_object).map(|fields| fields.iter().map(|(name, value)| format!("{name}: {}", value.as_str().unwrap_or_default())).collect::<Vec<_>>().join(" · ")).unwrap_or_default();
                let dirty = if catalog.get("sourceDirty").and_then(Value::as_bool).unwrap_or(false) { " (uncommitted changes)" } else { "" };
                let release = SkillRelease {
                    archive: manifest.pointer("/archive/sha256").and_then(Value::as_str).unwrap_or_default(),
                    definition: manifest.pointer("/definition/sha256").and_then(Value::as_str).unwrap_or_default(),
                    revision: manifest.get("skillRevision").and_then(Value::as_str).unwrap_or_default(),
                    skill: &id,
                    version: VERSION,
                };
                let install = release.install_prompt(&agent());
                let desktop = if crate::oakley::available() { "Desktop Save verifies the archive against the bundled catalog before opening a save dialog." } else { "The browser downloads the verified archive; the desktop app saves it through a native dialog instead." };
                rsx! {
                    p { class: "status skill-match-status", Abbreviated { text: "App and bundled {label} skill match · v{VERSION}" } }
                    if !compact {
                        details { class: "card section-card skill-install", id: "{id}-install", summary { class: "section-card-summary", title: "Show or hide install and start", span { class: "section-card-mark", "aria-hidden": "true", "🚀" } h2 { class: "section-card-title", "Install and start" SectionLink { target: "{id}-install", label: "Install and start" } } }
                            ol { li { "Read the bundled definition and review its workflows." } li { "Download and extract the complete skill folder into your repository’s agent skill directory, such as " code { ".agents/skills/" } " or " code { ".claude/skills/" } "." } li { "Start a new {agent()} session and invoke the skill with " code { {agent().invocation(&id)} } "." } }
                            h3 { "Install or update with {agent()}" }
                            p { class: "small muted", "After downloading the skill folder, paste this into {agent()} in your repository. It verifies the archive and asks before overwriting local edits." }
                            CodeBlock { text: install, language: "prompt", label: "Copy install instructions" }
                            details { summary { "Read bundled SKILL.md" } CodeBlock { text: definition, language: "markdown" } }
                            p { class: "small muted", "{desktop} " a { href: "{SOURCE_TREE_URL}{source}", target: "_blank", rel: "noopener noreferrer", "Canonical source ↗" } }
                            div { class: "actions skill-downloads",
                                button { class: "primary", onclick: move |_| { script::download_skill_folder(&download_base, VERSION, &download_id); }, Icon { name: "download" } "Download skill folder" }
                                button { onclick: move |_| { script::download_skill_definition(&raw); }, Icon { name: "download" } "Download SKILL.md" }
                                CopyButton { text: copied, label: "Copy definition" }
                            }
                        }
                        WorkflowExamples { id: id.clone() }
                        SkillTopics { id: id.clone() }
                        OperatingContract { id: id.clone() }
                        StatusDiagram { id: id.clone() }
                        FormalProofs { id: id.clone() }
                        if let Some(rubric) = rubric { RubricRules { id: id.clone(), rubric } }
                        div { class: "card", id: "{id}-versions", h2 { "🔄 Keep versions together" SectionLink { target: "{id}-versions", label: "Keep versions together" } } p { "Updating the app replaces its bundled skill. Exported and installed copies remain under your control: compare their version and digest, then explicitly replace them when upgrading." } p { "To roll back, use a retained matching app and skill release. To remove an exported skill, remove that copy from your agent’s skill directory. Clearing this browser session does not remove exported files or your CLI installation." } }
                        details { class: "card", id: "{id}-files", summary { "Included files ({files.len()})" SectionLink { target: "{id}-files", label: "Included files" } }
                            table { class: "skill-files", thead { tr { th { "File" } th { "SHA-256" } } }
                                tbody { for (name, hash) in files { tr { key: "{name}", td { code { "{name}" } } td { code { class: "digest", "{hash}" } } } } }
                            }
                        }
                    }
                    details { id: "{id}-identity", summary { "Bundled skill identity" SectionLink { target: "{id}-identity", label: "Bundled skill identity" } } dl { class: "result-fields",
                        dt { "App version" } dd { "{VERSION}" }
                        dt { "Skill revision (SHA-256)" } dd { "{manifest[\"skillRevision\"].as_str().unwrap_or_default()}" }
                        dt { "Definition SHA-256" } dd { "{manifest[\"definition\"][\"sha256\"].as_str().unwrap_or_default()}" }
                        dt { "Archive SHA-256" } dd { "{manifest[\"archive\"][\"sha256\"].as_str().unwrap_or_default()}" }
                        dt { "Source" } dd { code { "{manifest[\"sourcePath\"].as_str().unwrap_or_default()}" } " at " code { "{catalog[\"sourceRevision\"].as_str().unwrap_or_default()}" } "{dirty}" }
                        dt { "Compatibility" } dd { "{compatibility}" }
                    } }
                }
            }
        }
    }
}
#[component]
pub(crate) fn Skills(initial: String) -> Element {
    let mut selected = use_signal(|| Guide::fragment_skill(&script::skills_fragment()).map(str::to_owned).unwrap_or(initial));
    use_context_provider(|| Signal::new(Harness::fallback()));
    use_effect(script::reveal_skills_fragment);
    let items = SKILLS
        .iter()
        .map(|(id, label, _, _)| TabItem::new(*id, *label, Some(Guide::find(id).icon)))
        .collect::<Vec<_>>();
    let active = active_name(&items, &selected());
    rsx! {
        p { class: "lede", "Agent skills bundled with app v{VERSION}. Each tab checks its skill against the bundled catalog before export." }
        Tabs { label: "Skills", prefix: "skills", class: "review-modes", items, selected: active.clone(), panels: TabPanels::PerTab("skills-panel".into()), onselect: move |name: String| { script::set_skills_fragment(&name); selected.set(name) } }
        AgentPicker {}
        p { id: "output-status", role: "status", class: "small muted" }
        for (id, _, _, _) in SKILLS {
            div { key: "{id}", id: "skills-panel-{id}", class: "skills-panel", role: "tabpanel", "aria-labelledby": tab_id("skills", id), hidden: id != active,
                SkillPanel { id, compact: false }
            }
        }
        div { class: "card", id: "downloaded-skills", h2 { "🔒 Downloaded skills are yours" SectionLink { target: "downloaded-skills", label: "Downloaded skills are yours" } } p { "Exported skills are user-managed copies: they do not update when the app updates. Compare their revision and digest with this page, then replace them yourself when upgrading. Installing a skill never installs or runs ast-grep or any other tool." } }
    }
}
#[component]
fn SkillTopics(id: String) -> Element {
    let topics = Guide::find(&id).topics;
    let local = use_signal(Harness::fallback);
    let agent = try_use_context::<Signal<Harness>>().unwrap_or(local);
    let invocation = agent().invocation(&id);
    rsx! {
        if !topics.is_empty() {
            section { class: "card skill-topics", id: "{id}-topics", "aria-labelledby": "topics-heading-{id}",
                h2 { id: "topics-heading-{id}", "🧭 Topics" SectionLink { target: "{id}-topics", label: "Topics" } }
                p { class: "small muted", "Add a topic after the skill's name to choose what it does, written for {agent()}. With no topic, the skill runs its default mode." }
                table { class: "skill-topic-table",
                    thead { tr { th { "Command" } th { "What it does" } } }
                    tbody {
                        for topic in topics.iter() {
                            tr { key: "{topic.name}",
                                td { code { class: "skill-command", if topic.name.is_empty() { "{invocation}" } else { "{invocation} {topic.name}" } } }
                                td { Abbreviated { text: topic.detail } }
                            }
                        }
                    }
                }
            }
        }
    }
}
/// A skill's diagram, with a button that opens it full screen at the largest size the window allows.
#[component]
fn StatusDiagram(id: String) -> Element {
    let mut zoomed = use_signal(|| None::<usize>);
    rsx! {
        if let Some(diagram) = Guide::find(&id).diagram.as_ref() {
            section { class: "card skill-diagram", id: "{id}-statuses", "aria-labelledby": "statuses-heading-{id}",
                h2 { id: "statuses-heading-{id}", "🚦 {diagram.title}" SectionLink { target: "{id}-statuses", label: diagram.title } }
                p { class: "small muted", "{diagram.caption}" }
                div { class: "skill-diagram-frame",
                    FullScreenButton { id: "{id}-statuses-expand", label: diagram.title.to_lowercase(), class: "details-images-expand", onclick: move |_| zoomed.set(Some(0)) }
                    div { class: "skill-diagram-landscape", PikchrDiagram { source: diagram.landscape, label: diagram.title.to_lowercase() } }
                    div { class: "skill-diagram-portrait", PikchrDiagram { source: diagram.portrait, label: diagram.title.to_lowercase() } }
                }
                if let Some(start) = zoomed() {
                    Slideshow { id: "skill-diagram-slideshow", label: diagram.title, item: "diagram", count: 1, start, shown: zoomed, return_focus: "{id}-statuses-expand",
                        figure { class: "carousel-slide", "data-slide-index": 0,
                            div { class: "slideshow-stage", div { class: "slideshow-diagram skill-diagram-zoom",
                                div { class: "skill-diagram-landscape", PikchrDiagram { source: diagram.landscape, label: diagram.title.to_lowercase() } }
                                div { class: "skill-diagram-portrait", PikchrDiagram { source: diagram.portrait, label: diagram.title.to_lowercase() } }
                            } }
                            figcaption { "{diagram.title}" }
                        }
                    }
                }
            }
        }
    }
}
#[component]
fn WorkflowExamples(id: String) -> Element {
    let guide = Guide::find(&id);
    let local = use_signal(Harness::fallback);
    let agent = try_use_context::<Signal<Harness>>().unwrap_or(local);
    let mut hidden = use_signal(BTreeSet::<&'static str>::new);
    let all_selected = hidden.read().is_empty();
    let visible = guide
        .workflows
        .iter()
        .filter(|workflow| !hidden.read().contains(workflow.category))
        .collect::<Vec<_>>();
    let sizes = visible
        .iter()
        .map(|workflow| CARD_SIZE.saturating_add(workflow.prompt.len()))
        .collect::<Vec<_>>();
    // Each column holds its own cards, so that a card is only as tall as its prompt. One column reads in the same order.
    let (first, second) = visible.split_at(balanced_split(&sizes));
    rsx! {
        section { class: "workflow-examples", id: "{id}-workflows", "aria-labelledby": "workflow-heading-{id}",
            h2 { id: "workflow-heading-{id}", "Workflow examples" SectionLink { target: "{id}-workflows", label: "Workflow examples" } }
            p { class: "small muted", "Choose a workflow, then copy its prompt into {agent()}. Prompts invoke the skill as " code { {agent().invocation(&id)} } "." }
            div { class: "workflow-toolbar",
            div { class: "result-filters workflow-filters", role: "group", "aria-label": "Filter workflow examples",
                span { class: "muted", "Show" }
                button { r#type: "button", "aria-pressed": all_selected,
                    title: if all_selected { "Hide all workflows" } else { "Show all workflows" },
                    onclick: move |_| hidden.set(if all_selected { guide.categories.iter().copied().collect() } else { BTreeSet::new() }),
                    "All" span { class: "filter-count", "{guide.workflows.len()}" }
                }
                for category in guide.categories.iter().copied() {
                    button { r#type: "button", "aria-pressed": !hidden.read().contains(category),
                        onclick: move |_| {
                            let mut next = hidden();
                            if !next.insert(category) { next.remove(category); }
                            hidden.set(next);
                        },
                        "{category}" span { class: "filter-count", {guide.workflows.iter().filter(|workflow| workflow.category == category).count().to_string()} }
                    }
                }
            }
            }
            if visible.is_empty() { p { class: "small muted workflow-empty", "No workflows shown. Choose a category to show its workflows." } }
            div { class: "workflow-grid",
                for (column, workflows) in [first, second].into_iter().enumerate() {
                    div { key: "{column}", class: "card-column",
                        for workflow in workflows.iter().copied() {
                            {
                                let filename = format!("{id}-{}-{}-prompt.txt", workflow.slug, agent().id());
                                let prompt = agent().prompt(workflow.prompt, &id);
                                let download = prompt.clone();
                                rsx! {
                                    article { key: "{workflow.slug}", class: "card workflow-example", "data-category": workflow.category, "data-tone": guide.tone(workflow.category), "aria-label": workflow.title,
                                        div { class: "workflow-header",
                                            span { class: "workflow-icon", Icon { name: workflow.icon } }
                                            div { class: "workflow-intro", span { class: "workflow-category", "{workflow.category}" } h3 { Abbreviated { text: workflow.title } } }
                                            details { class: "workflow-menu", "name": "workflow-actions",
                                                summary { "aria-label": "Actions for {workflow.title}", title: "Workflow actions", "⋯" }
                                                div { class: "workflow-menu-items",
                                                    if let Some(tool) = workflow.tool { Link { to: Route::Page { page: tool.into() }, Icon { name: "play" } "Open related tool" } }
                                                    button { r#type: "button", onclick: move |_| {
                                                        script::download_workflow_prompt(&download, &filename);
                                                    }, Icon { name: "download" } "Download prompt" }
                                                }
                                            }
                                        }
                                        p { class: "workflow-description muted", Abbreviated { text: workflow.description } }
                                        CodeBlock { text: prompt, language: "prompt", label: "Copy workflow" }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}

#[cfg(test)]
mod tests;
