//! Drawer components: the plan detail tabs and the button that opens them.
use super::markdown::{anchors, markdown};
use super::phase::{phase_facts, phase_links, phases_section, prose, segments, status_icon, PhaseLinks, Segment};
use super::render::{asset_view, view, AssetDownload, PlanLinks};
use super::slideshow::AssetSlide;
use super::{commands, file, kind_name};
use crate::details::{self, Detail, DetailTab};
use crate::label::{Label, TagLabel};
use crate::planning::noun;
use crate::planning::overview::{provenance, source_mode, status, status_label, Diagnostics};
use crate::presentations::PresentationButton;
use crate::script;
use crate::slideshow::{FullScreenButton, Slideshow};
use crate::syntax::CodeEditor;
use crate::ui::Icon;
use crate::workspace::{ActivityStatus, ModeLabel};
use acorn_schema::planning::{Kind, LinkKind, Plan, Portfolio};
use acorn_web::deck::DeckSelection;
use acorn_web::session::{FileSet, Workspace};
use alloc::collections::{BTreeMap, BTreeSet};
use dioxus::prelude::*;

/// A plan linked from the Related tab: its title and, when it declares one, its plan ID.
#[derive(Clone, Debug, PartialEq)]
struct RelatedPlan {
    /// The [plan ID](Plan::code): an Epic's code or a plan's phase prefix.
    code: Option<String>,
    /// Whether the plan is an Epic, so the ID is labelled as an Epic ID.
    epic: bool,
    /// What is left of the plan, in a few words.
    note: String,
    /// Status value and visible name.
    status: Option<(String, &'static str)>,
    /// The plan's title, or its path when the plan is not in the portfolio.
    title: String,
}
impl RelatedPlan {
    /// Icon of the kind of plan.
    const fn icon(&self) -> &'static str {
        match self.epic {
            | true => "portfolio",
            | false => "planning",
        }
    }
}
/// A button that opens plan `id`'s details over the current tab, so selecting a plan never switches tabs.
#[component]
pub(crate) fn OpenPlanDetail(id: String, class: String, title: String, children: Element) -> Element {
    let workspace = use_context::<Signal<Workspace>>();
    let drawer = use_context::<Signal<Option<Detail>>>();
    rsx! {
        button { r#type: "button", class: "plan-markdown-link {class}", "aria-haspopup": "dialog", title,
            onclick: move |_| {
                let snapshot = workspace.peek();
                let projection = snapshot.planning();
                if let Some(found) = projection.portfolio.plans.iter().find(|plan| plan.id.as_str() == id) { details::open(drawer, Detail::plan(found, &snapshot)); }
            },
            {children}
        }
    }
}
/// Drawer content for the plan or Epic `id` in one of three tabs: [`DetailTab::Plan`] (facts and the rendered document),
/// [`DetailTab::Source`] (Markdown source) or [`DetailTab::Related`] (plan relations and research).
#[component]
pub(crate) fn PlanDetail(id: String, tab: DetailTab) -> Element {
    let workspace = use_context::<Signal<Workspace>>();
    let drawer = use_context::<Signal<Option<Detail>>>();
    let files = use_context::<Memo<FileSet>>();
    let planning = use_memo(move || files.read().planning());
    let mut document = use_signal(String::new);
    let mut shown_pdf = use_signal(BTreeSet::<String>::new);
    let mut copied = use_signal(String::new);
    let mut slide = use_signal(|| None::<usize>);
    let key = id.clone();
    use_effect(use_reactive((&key,), move |(_key,)| {
        document.set(String::new());
        shown_pdf.set(BTreeSet::new());
        copied.set(String::new());
        slide.set(None);
    }));
    let snapshot = workspace();
    let projection = planning();
    let portfolio = &projection.portfolio;
    let chosen = portfolio.plans.iter().find(|plan| plan.id.as_str() == id);
    rsx! {
        if let Some(plan) = chosen {
            {
                let open_plan = move |target: String| {
                    let snapshot = workspace.peek();
                    let projection = snapshot.planning();
                    if let Some(next) = projection.portfolio.plans.iter().find(|plan| plan.id.as_str() == target) { details::open(drawer, Detail::plan(next, &snapshot)); }
                };
                let current = if plan.documents.contains(&document()) { document() } else { plan.path.clone() };
                let entry = file(&snapshot, plan, &current);
                let selector = rsx! {
                    if !plan.documents.is_empty() {
                        label { class: "field plan-detail-document-select", span { class: "visually-hidden", "Document" }
                            select { value: current.clone(), onchange: move |event| document.set(event.value()),
                                option { value: plan.path.clone(), "{plan.path}" }
                                for path in plan.documents.iter() { option { value: path.clone(), "{path}" } }
                            }
                        }
                    }
                };
                match tab {
                    | DetailTab::Source => rsx! {
                        div { class: "plan-detail plan-detail-source-view",
                            div { class: "plan-detail-document-heading",
                                h3 { class: "details-section-title", Icon { name: "code" } "Markdown source" }
                                {selector}
                            }
                            match entry {
                                // Keyed so switching plan or document mounts a fresh editor with the new text.
                                Some(entry) => rsx! {
                                    div { key: "{plan.id}/{current}", class: "plan-detail-editor", "data-entry": current == plan.path, onmounted: move |_| script::reveal_plan_phase_source("plan-source"),
                                        CodeEditor { id: "plan-source", hide_popout: true, label: "Markdown source of {current}", value: entry.content.clone(), language: "markdown", rows: 24, readonly: true, oninput: |_| {} }
                                    }
                                },
                                None => rsx! { p { class: "small muted", role: "status", "The text of {current} is not loaded, usually because it is over the 2 MiB planning document limit." } },
                            }
                        }
                    },
                    | DetailTab::Related => {
                        let relations = relations(plan, portfolio).into_iter().filter(|(_, targets)| !targets.is_empty()).collect::<Vec<_>>();
                        let (research, files): (Vec<_>, Vec<_>) = snapshot.related_files(plan).into_iter().partition(|related| related.status.is_some());
                        let linked = [("Research", research), ("Files", files)].into_iter().filter(|(_, items)| !items.is_empty()).collect::<Vec<_>>();
                        rsx! {
                            div { class: "plan-detail plan-related",
                                if relations.is_empty() && linked.is_empty() { p { class: "small muted", "This plan links to no loaded plans, research or files, and no plan links to it." } }
                                for (label, targets) in relations {
                                    RelatedGroup { key: "{label}", label, count: targets.len(),
                                        for (target, related) in targets {
                                            RelatedItem { key: "{target}", icon: related.icon(), title: related.title, note: related.note, path: target.clone(), onclick: move |()| open_plan(target.clone()),
                                                if let Some(code) = &related.code { span { class: "planning-plan-code", title: if related.epic { "Epic ID" } else { "Plan ID (phase prefix)" }, "{code}" } }
                                                if let Some((value, name)) = &related.status { span { class: "catalog-activity-status", "data-status": "{value}", if let Some(icon) = status_icon(value) { Icon { name: icon } } "{name}" } }
                                            }
                                        }
                                    }
                                }
                                for (label, items) in linked {
                                    RelatedGroup { key: "{label}", label, count: items.len(),
                                        for item in items {
                                            RelatedItem { key: "{item.file.path}", icon: relation_icon(if item.status.is_some() { "Research" } else { "File" }), title: item.title.clone(), note: item.file.path.clone(), path: item.file.path.clone(),
                                                onclick: { let next = Detail::file(item.file, &snapshot); move |()| details::open(drawer, next.clone()) },
                                                if let Some(status) = item.status.clone() { ActivityStatus { status } }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                    | _ => {
                        let origin = file(&snapshot, plan, &plan.path).and_then(|entry| snapshot.source_for(&entry.path)).filter(|_| plan.bucket.is_some()).map(|(source, _)| format!("{}/{} at {}", source.host, source.project, source.revision.chars().take(12).collect::<String>())).unwrap_or_default();
                        let nodes = entry.map(|entry| markdown(&entry.content, &current, plan, portfolio)).unwrap_or_default();
                        let headings = anchors(&nodes);
                        let links = PlanLinks { document, headings: &headings, open_plan, plan, workspace: &snapshot };
                        let front = plan.frontmatter.clone();
                        let badges = [
                            status(plan).map(|value| (format!("{value}"), status_label(value).to_owned())),
                            front.impact.map(|value| (String::new(), format!("{value} impact"))),
                            front.difficulty.map(|value| (String::new(), format!("{value} difficulty"))),
                        ];
                        let dates = [front.created.clone().map(|value| format!("Created {value}")), front.updated.clone().map(|value| format!("Updated {value}"))].into_iter().flatten().collect::<Vec<_>>();
                        let remaining = (plan.kind != Kind::Epic && plan.estimate.estimated > 0).then(|| format!("{} h remaining", plan.estimate.hours));
                        let tags = front.tags.clone().unwrap_or_default();
                        let packages = front.package.clone().unwrap_or_default();
                        let mode = source_mode(&portfolio.sources, plan).map(|mode| ModeLabel(mode).to_string()).unwrap_or_default();
                        let warnings = Diagnostics::new(portfolio).for_plan(plan).iter().map(|diagnostic| (diagnostic.line.map_or_else(|| diagnostic.message.clone(), |line| format!("Line {line}: {}", diagnostic.message)), diagnostic.to_string())).collect::<Vec<_>>();
                        let prompts = commands(plan, &origin);
                        let phase_links = phase_links(&nodes, plan);
                        let section = phases_section(&nodes, &phase_links);
                        // The document's phases heading is the jump target; without one, the first phase heading is.
                        let jump = section.as_ref().map(|(_, anchor)| format!("plan-anchor-{anchor}"));
                        let after = section.map(|(index, _)| index);
                        rsx! {
                            div { class: "plan-detail",
                                div { class: "details-tools", PresentationButton { id: "create-plan-presentation", label: plan.title().to_string(), selection: DeckSelection::Plan(plan.id.to_string()) } }
                                if jump.is_some() || !plan.assets.is_empty() {
                                    div { class: "plan-detail-jumps",
                                        if let Some(jump) = jump {
                                            button { r#type: "button", class: "plan-markdown-link plan-detail-jump", onclick: move |_| script::focus_element(&jump), "Jump to phases" Icon { name: "chevron-down" } }
                                        }
                                        if !plan.assets.is_empty() {
                                            button { r#type: "button", class: "plan-markdown-link plan-detail-jump", onclick: move |_| script::focus_element("plan-detail-assets"), "Jump to assets" Icon { name: "chevron-down" } }
                                        }
                                    }
                                }
                                if !front.description.is_empty() {
                                    blockquote { class: "plan-detail-summary", span { class: "plan-detail-summary-label", Icon { name: "info" } "Summary" } "{front.description}" }
                                }
                                div { class: "plan-detail-meta",
                                    div { class: "plan-detail-badges",
                                        span { class: "planning-kind", "data-kind": "{plan.kind}", "{kind_name(plan.kind)}" }
                                        for (state, label) in badges.into_iter().flatten() {
                                            if state.is_empty() { span { class: "plan-detail-badge", "{label}" } }
                                            else { span { class: "catalog-activity-status", "data-status": "{state}", "{label}" } }
                                        }
                                        if let Some(remaining) = remaining { span { class: "plan-detail-meta-note", "{remaining}" } }
                                    }
                                    if !dates.is_empty() { p { class: "plan-detail-dates", for date in dates { span { "{date}" } } } }
                                    if !packages.is_empty() {
                                        div { class: "plan-detail-meta-row", span { class: "plan-detail-meta-label", Icon { name: "database" } "Packages" }
                                            ul { class: "plan-detail-chips", for package in packages { li { key: "{package}", code { "{package}" } } } }
                                        }
                                    }
                                    if !tags.is_empty() {
                                        div { class: "plan-detail-meta-row", span { class: "plan-detail-meta-label", Icon { name: "flag" } "Tags" }
                                            ul { class: "plan-detail-chips plan-detail-tags", for tag in tags { li { key: "{tag}", class: "tag-chip", "data-os": Label::key(&tag), TagLabel { tag: tag.clone(), hash: true } } } }
                                        }
                                    }
                                    div { class: "plan-detail-meta-row", span { class: "plan-detail-meta-label", Icon { name: "folder-open" } "Source" }
                                        p { class: "plan-detail-origin",
                                            span { "{provenance(&snapshot, plan)}" }
                                            if !mode.is_empty() { span { "{mode}" } }
                                        }
                                    }
                                }
                                if !warnings.is_empty() {
                                    details { class: "plan-detail-more",
                                        summary { Icon { name: "alert" } "Parse warnings · {warnings.len()}" }
                                        super::super::Warnings { label: "Parse warnings", items: warnings }
                                    }
                                }
                                if !prompts.is_empty() {
                                    details { class: "plan-detail-agent", open: true,
                                        summary { class: "plan-detail-agent-summary", title: "Show or hide agent commands",
                                            h3 { class: "details-section-title", Icon { name: "bot" } "Agent commands" span { class: "badge", "{prompts.len()}" } Icon { name: "chevron-down" } }
                                        }
                                        p { class: "plan-detail-agent-hint", "Copy a prompt and paste it into your coding agent." }
                                        ol { class: "plan-detail-commands",
                                            for (position, (label, prompt)) in prompts.into_iter().enumerate() {
                                                {
                                                    let done = copied.read().as_str() == label;
                                                    let (icon, state) = if done { ("check", "Copied") } else { ("copy", "Copy") };
                                                    rsx! {
                                                        li { key: "{label}", "data-primary": position == 0,
                                                            div { class: "plan-detail-command-head",
                                                                span { class: "plan-detail-command-label", Icon { name: command_icon(label) } "{label}" }
                                                                button { r#type: "button", class: "plan-detail-command-copy", "data-copied": done, "aria-label": "Copy {label} command", title: if done { "Copied" } else { "Copy command" }, onclick: { let prompt = prompt.clone(); move |_| { script::copy_text(&prompt); copied.set(label.to_owned()); } },
                                                                    Icon { name: icon }
                                                                    span { "{state}" }
                                                                }
                                                            }
                                                            pre { class: "plan-detail-command-prompt", code { "{prompt}" } }
                                                        }
                                                    }
                                                }
                                            }
                                        }
                                    }
                                }
                                div { class: "plan-detail-document-heading",
                                    h3 { class: "details-section-title", Icon { name: "file" } "Document" }
                                    {selector}
                                }
                                match entry {
                                    Some(_) => rsx! { div { class: "plan-markdown",
                                        {segments(&nodes, &phase_links).into_iter().map(|segment| match segment {
                                            | Segment::Node(index) => rsx! {
                                                {nodes.get(index).map(|node| view(node, &links))}
                                                if after == Some(index) { PhaseLinks { links: phase_links.clone(), plan: plan.id.to_string() } }
                                            },
                                            | Segment::Phase { link, start, end } => {
                                                let phase = phase_links.get(link).cloned();
                                                let status = phase.as_ref().map(|phase| phase.status.clone()).unwrap_or_default();
                                                let label = phase.as_ref().map(|phase| phase.status_label).unwrap_or_default();
                                                let facts = phase.as_ref().and_then(|link| plan.phases.iter().find(|phase| phase.id.as_str() == link.id)).map(phase_facts).unwrap_or_default();
                                                rsx! {
                                                    if after == Some(start) && start == 0 { PhaseLinks { links: phase_links.clone(), plan: plan.id.to_string() } }
                                                    section { class: "plan-phase-section", "data-status": "{status}", "data-phase": phase.as_ref().map(|link| link.id.clone()).unwrap_or_default(), "data-line": phase.as_ref().and_then(|link| plan.phases.iter().find(|item| item.id.as_str() == link.id)).map(|item| item.line.to_string()).unwrap_or_default(),
                                                        div { class: "plan-phase-head",
                                                            {nodes.get(start).map(|node| view(node, &links))}
                                                            span { class: "catalog-activity-status plan-phase-status", "data-status": "{status}", "{label}" }
                                                        }
                                                        div { class: "plan-phase-body",
                                                            if !facts.is_empty() {
                                                                dl { class: "plan-phase-facts",
                                                                    for fact in facts {
                                                                        div { key: "{fact.label}",
                                                                            dt { Icon { name: fact.icon } "{fact.label}" }
                                                                            dd {
                                                                                if fact.code { ul { class: "plan-detail-chips", for value in fact.values { li { key: "{value}", code { "{value}" } } } } }
                                                                                else { for value in fact.values { span { "{value}" } } }
                                                                            }
                                                                        }
                                                                    }
                                                                }
                                                            }
                                                            for node in prose(nodes.get(start.saturating_add(1)..end).unwrap_or_default()) { {view(&node, &links)} }
                                                        }
                                                    }
                                                }
                                            }
                                        })}
                                    } },
                                    None => rsx! { p { class: "small muted", role: "status", "The text of {current} is not loaded, usually because it is over the 2 MiB planning document limit." } },
                                }
                                if !plan.assets.is_empty() {
                                    h3 { class: "details-section-title", id: "plan-detail-assets", tabindex: "-1", Icon { name: "folder-open" } "Assets" }
                                    ul { class: "plan-detail-assets",
                                        for (index, asset) in plan.assets.iter().enumerate() {
                                            li { key: "{asset.path}",
                                                div { class: "plan-detail-asset-head",
                                                    strong { id: "plan-asset-{index}", tabindex: "-1", code { "{asset.path}" } }
                                                    div { class: "plan-detail-asset-actions",
                                                        AssetDownload { path: asset.path.clone(), kind: asset.kind.clone(), stored: file(&snapshot, plan, &asset.path).cloned() }
                                                        FullScreenButton { id: "plan-asset-expand-{index}", label: asset.path.clone(), class: "editor-icon-action plan-detail-asset-action", onclick: move |_| slide.set(Some(index)) }
                                                    }
                                                }
                                                {asset_view(&asset.kind, &asset.path, file(&snapshot, plan, &asset.path), file(&snapshot, plan, &asset.path).and_then(|stored| snapshot.image_src(&stored.path)), shown_pdf)}
                                            }
                                        }
                                    }
                                    if let Some(start) = slide() {
                                        Slideshow { id: "asset-slideshow", label: plan.title(), item: "asset", count: plan.assets.len(), start, shown: slide, return_focus: "plan-asset-expand-{start}",
                                            for (position, asset) in plan.assets.iter().enumerate() { {AssetSlide::new(asset, plan, &snapshot).figure(position)} }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        } else {
            p { role: "status", class: "status", "This plan is no longer in the loaded workspace." }
        }
    }
}
/// One relationship on the Related tab: its name, how many items it has, and the items as rows.
#[component]
fn RelatedGroup(label: &'static str, count: usize, children: Element) -> Element {
    rsx! {
        section { class: "plan-related-group", "aria-label": label,
            h3 { Icon { name: relation_icon(label) } "{label}" span { class: "graph-count-badge", "{count}" } }
            ul { {children} }
        }
    }
}
/// A plan or file on the Related tab as a one-line button that opens it; `children` are its ID and status.
#[component]
fn RelatedItem(icon: &'static str, title: String, note: String, path: String, onclick: EventHandler<()>, children: Element) -> Element {
    rsx! {
        li {
            button { r#type: "button", class: "plan-related-item", title: "Open {path}", onclick: move |_| onclick.call(()),
                span { class: "plan-related-icon", Icon { name: icon } }
                strong { "{title}" }
                span { class: "plan-related-note", "{note}" }
                {children}
            }
        }
    }
}
/// Icon for an agent command label from [`commands`].
fn command_icon(label: &str) -> &'static str {
    match label {
        | "Execute next phase" => "play",
        | "Review Epic" => "planning",
        | _ => "eye",
    }
}
/// Icon for a relation group label.
fn relation_icon(label: &str) -> &'static str {
    match label {
        | "Child plans" | "Coordinated by" => "planning",
        | "Depends on" | "Needed by" => "graph",
        | "File" => "file",
        | "Files" => "folder-open",
        | "Research" => "book",
        | _ => "link",
    }
}
/// Plans this plan links to and plans that link to it, grouped by relationship, with titles and plan IDs.
fn relations(plan: &Plan, portfolio: &Portfolio) -> Vec<(&'static str, Vec<(String, RelatedPlan)>)> {
    let title = |id: &str| {
        portfolio
            .plans
            .iter()
            .find(|other| other.id.as_str() == id)
            .map(|other| RelatedPlan {
                code: other.code(),
                epic: other.kind == Kind::Epic,
                note: match (other.kind, other.phases.len()) {
                    | (Kind::Epic, _) => "Epic".to_owned(),
                    | (Kind::Plan, count) => format!("{count} {}", noun(count, "phase", "phases")),
                },
                status: status(other).map(|value| (value.to_string(), status_label(value))),
                title: other.title().to_string(),
            })
            .unwrap_or_else(|| RelatedPlan {
                code: None,
                epic: false,
                note: String::new(),
                status: None,
                title: id.to_owned(),
            })
    };
    let outgoing = |kind: LinkKind| {
        portfolio
            .edges
            .iter()
            .filter(|edge| edge.source == plan.id && edge.kind == kind)
            .map(|edge| (edge.target.to_string(), title(edge.target.as_str())))
            .collect::<Vec<_>>()
    };
    let incoming = |kinds: &[LinkKind]| {
        portfolio
            .edges
            .iter()
            .filter(|edge| edge.target == plan.id && kinds.contains(&edge.kind))
            .map(|edge| (edge.source.to_string(), title(edge.source.as_str())))
            .collect::<BTreeMap<_, _>>()
            .into_iter()
            .collect::<Vec<_>>()
    };
    vec![
        ("Child plans", outgoing(LinkKind::EpicChild)),
        ("Depends on", outgoing(LinkKind::Dependency)),
        (
            "References",
            outgoing(LinkKind::Reference)
                .into_iter()
                .chain(outgoing(LinkKind::PhaseReference))
                .collect::<BTreeMap<_, _>>()
                .into_iter()
                .collect(),
        ),
        ("Coordinated by", incoming(&[LinkKind::EpicChild])),
        ("Needed by", incoming(&[LinkKind::Dependency])),
        ("Referenced by", incoming(&[LinkKind::PhaseReference, LinkKind::Reference])),
    ]
}
