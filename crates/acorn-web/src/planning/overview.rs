//! Planning Overview: dashboard totals and the authoritative plan queue.
use super::sample;
use crate::ui::{Icon, Route, ToggleField};
use crate::workspace::ModeLabel;
use acorn_core::Diagnostic;
use acorn_schema::planning::{Impact, Kind, Phase, Plan, Portfolio, PrioritySource, RankedPlan, Source, SourceMode, Status, StatusCount};
use acorn_web::search::ui::SearchField;
use acorn_web::search::{SearchOptions, SearchPattern};
use acorn_web::session::{self, Planning, Workspace};
use alloc::borrow::Cow;
use alloc::collections::{BTreeMap, BTreeSet};
use core::cmp::Ordering;
use core::str::FromStr;
use dioxus::prelude::*;
use strum::{EnumIter, IntoEnumIterator};

/// Plans per wiki root that keep the authoritative top-priority treatment.
pub(crate) const TOP_PLANS: usize = 3;
/// Plan list order chosen in Overview Settings; [`PlanSort::Priority`] is the authoritative queue.
#[derive(Clone, Copy, Debug, Default, EnumIter, Eq, PartialEq)]
pub(crate) enum PlanSort {
    /// Authoritative `.wiki/index.md` queue, then the documented fallback.
    #[default]
    Priority,
    /// Title, case-insensitive.
    Title,
    /// Effective status, most urgent first.
    Status,
    /// Impact, most impactful first.
    Impact,
    /// Bucket, wiki root and path.
    Path,
}
/// Overview list filters and order; the default shows the whole authoritative queue.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub(crate) struct Arrangement {
    /// Reverse the chosen order.
    pub(crate) descending: bool,
    /// Keep only plans with this impact.
    pub(crate) impact: Option<Impact>,
    /// Keep only plans or only Epics.
    pub(crate) kind: Option<Kind>,
    /// Match case, regular expression and whole word toggles for [`Arrangement::query`].
    pub(crate) options: SearchOptions,
    /// Text matched against titles, descriptions, paths, tags and packages.
    pub(crate) query: String,
    /// List order.
    pub(crate) sort: PlanSort,
    /// Keep only plans with this effective status.
    pub(crate) status: Option<Status>,
}
/// Diagnostics grouped by the parsed plan that owns each entrypoint.
#[derive(Default)]
pub(crate) struct Diagnostics<'a> {
    by_plan: BTreeMap<&'a str, Vec<&'a Diagnostic>>,
    /// Warnings and errors without a matching plan, in reporting order.
    pub(crate) general: Vec<&'a Diagnostic>,
}
/// One plan in the Overview queue with its authoritative position.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Row<'a> {
    /// Parsed plan or Epic.
    pub(crate) plan: &'a Plan,
    /// Zero-based position in the authoritative queue across every wiki root.
    pub(crate) position: usize,
    /// Position within the plan's own wiki root.
    pub(crate) rank: Option<&'a RankedPlan>,
}
impl<'a> Diagnostics<'a> {
    /// Diagnostics reported against a plan's own entrypoint.
    pub(crate) fn for_plan(&self, plan: &Plan) -> &[&'a Diagnostic] {
        self.by_plan.get(plan.id.as_str()).map_or(&[], Vec::as_slice)
    }
    /// Match by both bucket and path so identical wiki paths in different sources stay separate.
    pub(crate) fn new(portfolio: &'a Portfolio) -> Self {
        let entries = portfolio
            .plans
            .iter()
            .map(|plan| {
                let bucket = plan.bucket.as_ref().map(|bucket| bucket.name.as_str());
                let path = Cow::Owned(format!("{}/{}", plan.root, plan.path));
                ((bucket, path), plan.id.as_str())
            })
            .collect::<BTreeMap<_, _>>();
        let mut groups = Self::default();
        for diagnostic in &portfolio.diagnostics {
            let owner = diagnostic
                .path
                .as_deref()
                .and_then(|path| entries.get(&(diagnostic.source.as_deref(), Cow::Borrowed(path))));
            match owner {
                | Some(id) => groups.by_plan.entry(id).or_default().push(diagnostic),
                | None => groups.general.push(diagnostic),
            }
        }
        groups
    }
}
impl PlanSort {
    fn label(self) -> &'static str {
        match self {
            | Self::Impact => "Impact",
            | Self::Path => "Source path",
            | Self::Priority => "Priority queue",
            | Self::Status => "Status",
            | Self::Title => "Title",
        }
    }
    fn name(self) -> &'static str {
        match self {
            | Self::Impact => "impact",
            | Self::Path => "path",
            | Self::Priority => "priority",
            | Self::Status => "status",
            | Self::Title => "title",
        }
    }
}
impl Row<'_> {
    /// Rank from the root's `.wiki/index.md` queue when it is one of the top three; fallback order never earns it.
    pub(crate) fn top(&self) -> Option<usize> {
        self.rank
            .filter(|rank| rank.source == PrioritySource::Index && rank.rank <= TOP_PLANS)
            .map(|rank| rank.rank)
    }
}
/// Filter and order queue rows; an invalid regular expression is an error rather than an empty list.
pub(crate) fn arrange<'a>(rows: &[Row<'a>], arrangement: &Arrangement) -> Result<Vec<Row<'a>>, String> {
    SearchPattern::with_options(&arrangement.query, arrangement.options).map(|pattern| {
        let mut kept = rows
            .iter()
            .filter(|row| arrangement.kind.is_none_or(|kind| row.plan.kind == kind))
            .filter(|row| arrangement.status.is_none_or(|wanted| status(row.plan) == Some(wanted)))
            .filter(|row| arrangement.impact.is_none_or(|wanted| row.plan.frontmatter.impact == Some(wanted)))
            .filter(|row| pattern.matches_terms(&haystack(row.plan)))
            .cloned()
            .collect::<Vec<_>>();
        kept.sort_by(|left, right| compare(arrangement.sort, left, right).then(left.position.cmp(&right.position)));
        if arrangement.descending {
            kept.reverse();
        }
        kept
    })
}
/// Most urgent remaining phase, earliest in source order among equals.
pub(crate) fn next_phase(plan: &Plan) -> Option<&Phase> {
    plan.phases.iter().min_by_key(|phase| u8::from(phase.status))
}
/// Bucket, repository and `.wiki` root that supplied a plan.
pub(crate) fn provenance(plan: &Plan) -> String {
    let bucket = plan.bucket.as_ref().map_or_else(
        || "Local".to_string(),
        |bucket| match &bucket.source {
            | Some(source) => format!("{} · {}", bucket.name, source.locator()),
            | None => bucket.name.clone(),
        },
    );
    format!("{bucket} · {}", plan.root)
}
/// Plans in authoritative order: each root's ranking, then any plan no ranking names.
pub(crate) fn queue(portfolio: &Portfolio) -> Vec<Row<'_>> {
    let plans = portfolio.plans.iter().map(|plan| (plan.id.as_str(), plan)).collect::<BTreeMap<_, _>>();
    let ranked_ids = portfolio.ranking.iter().map(|rank| rank.plan.as_str()).collect::<BTreeSet<_>>();
    let ranked = portfolio
        .ranking
        .iter()
        .filter_map(|rank| plans.get(rank.plan.as_str()).map(|&plan| (plan, Some(rank))));
    let unranked = portfolio
        .plans
        .iter()
        .filter(|plan| !ranked_ids.contains(plan.id.as_str()))
        .map(|plan| (plan, None));
    ranked
        .chain(unranked)
        .enumerate()
        .map(|(position, (plan, rank))| Row { plan, position, rank })
        .collect()
}
/// Loaded research activities under the plan's own `.wiki` parent project; never another project or bucket.
pub(crate) fn related_research(workspace: &Workspace, planning: &Planning, plan: &Plan) -> Vec<String> {
    workspace
        .activities()
        .into_iter()
        .map(|(file, _)| file.path.clone())
        .filter(|path| workspace.related_plans(planning, path).iter().any(|related| related.id == plan.id))
        .collect()
}
/// Source mode of the project that owns a plan's `.wiki` root.
pub(crate) fn source_mode(sources: &[Source], plan: &Plan) -> Option<SourceMode> {
    sources
        .iter()
        .find(|source| source.bucket == plan.bucket && source.wiki.as_deref() == Some(plan.root.as_str()))
        .map(|source| source.mode)
}
/// Effective status, falling back to the declared front matter status.
pub(crate) fn status(plan: &Plan) -> Option<Status> {
    plan.effective_status.or(plan.frontmatter.status)
}
/// Visible status name.
pub(crate) fn status_label(status: Status) -> &'static str {
    match status {
        | Status::Blocked => "Blocked",
        | Status::InProgress => "In progress",
        | Status::Planned => "Planned",
        | Status::Ready => "Ready",
        | Status::WaitingOnValidation => "Waiting on validation",
    }
}
fn compare(sort: PlanSort, left: &Row<'_>, right: &Row<'_>) -> Ordering {
    let urgency = |row: &Row<'_>| status(row.plan).map_or(u8::MAX, u8::from);
    let impact = |row: &Row<'_>| u8::from(row.plan.frontmatter.impact.unwrap_or(Impact::NotAssessed));
    let path = |row: &Row<'_>| {
        (
            row.plan.bucket.as_ref().map(|bucket| bucket.name.clone()),
            row.plan.root.clone(),
            row.plan.path.clone(),
        )
    };
    match sort {
        | PlanSort::Impact => impact(left).cmp(&impact(right)),
        | PlanSort::Path => path(left).cmp(&path(right)),
        | PlanSort::Priority => Ordering::Equal,
        | PlanSort::Status => urgency(left).cmp(&urgency(right)),
        | PlanSort::Title => left.plan.title().to_lowercase().cmp(&right.plan.title().to_lowercase()),
    }
}
fn count_of(counts: &[StatusCount], wanted: Status) -> usize {
    counts.iter().find(|count| count.status == wanted).map_or(0, |count| count.count)
}
fn haystack(plan: &Plan) -> String {
    let front = &plan.frontmatter;
    [plan.title(), front.description.as_str(), plan.root.as_str(), plan.path.as_str()]
        .into_iter()
        .map(str::to_owned)
        .chain(front.tags.iter().flatten().cloned())
        .chain(front.package.iter().flatten().cloned())
        .collect::<Vec<_>>()
        .join("\n")
}
fn parse_choice<T: FromStr>(value: &str) -> Option<T> {
    value.parse().ok()
}
#[component]
fn Bars(title: &'static str, noun: &'static str, counts: Vec<(String, usize)>) -> Element {
    let total = counts.iter().map(|(_, count)| *count).sum::<usize>();
    rsx! {
        div { class: "card planning-bars",
            h3 { "{title}" }
            if counts.is_empty() { p { class: "muted", "None recorded" } }
            for (label, count) in counts {
                div { class: "proportion", p { span { "{label}" } span { "{count}" } } progress { value: "{count}", max: "{total}", "aria-label": "{label}: {count} of {total} {noun}" } }
            }
        }
    }
}
#[component]
fn Metric(label: &'static str, value: String, #[props(default)] detail: String) -> Element {
    rsx! { div { class: "card planning-metric", strong { "{value}" } span { "{label}" } if !detail.is_empty() { small { "{detail}" } } } }
}
/// Overview tab: dashboard, Settings and the plan queue; `selected` is the deep-linked plan identifier.
#[component]
pub(crate) fn Overview(selected: String) -> Element {
    let mut workspace = use_context::<Signal<Workspace>>();
    let nav = use_navigator();
    let planning = use_memo(move || workspace.read().planning());
    let mut query = use_signal(String::new);
    let mut search_options = use_signal(SearchOptions::default);
    let mut sort = use_signal(PlanSort::default);
    let mut descending = use_signal(|| false);
    let mut kind = use_signal(|| None::<Kind>);
    let mut status_filter = use_signal(|| None::<Status>);
    let mut impact = use_signal(|| None::<Impact>);
    let mut confirm = use_signal(|| false);
    let mut message = use_signal(String::new);
    let snapshot = workspace();
    let projection = planning();
    let portfolio = &projection.portfolio;
    let summary = &projection.summary;
    let sample_loaded = sample::is_loaded(&snapshot);
    let mode_counts = session::distribution(portfolio.sources.iter().map(|source| ModeLabel(source.mode).to_string()));
    let mut add_sample = move || {
        let loaded = sample::load(&workspace.peek());
        match loaded {
            | Ok(next) => {
                workspace.set(next);
                confirm.set(false);
                message.set(String::new());
            }
            | Err(error) => message.set(error),
        }
    };
    let arrangement = Arrangement {
        descending: descending(),
        impact: impact(),
        kind: kind(),
        options: search_options(),
        query: query(),
        sort: sort(),
        status: status_filter(),
    };
    let rows = queue(portfolio);
    let arranged = arrange(&rows, &arrangement);
    let shown = arranged.clone().unwrap_or_default();
    let chosen = portfolio.plans.iter().find(|plan| plan.id.as_str() == selected);
    let phases = summary
        .phases
        .iter()
        .map(|count| (status_label(count.status).to_string(), count.count))
        .collect::<Vec<_>>();
    let plan_statuses = summary
        .plan_statuses
        .iter()
        .map(|count| (status_label(count.status).to_string(), count.count))
        .collect::<Vec<_>>();
    let remaining = summary.phases.iter().map(|count| count.count).sum::<usize>();
    let impacts = session::distribution(portfolio.plans.iter().map(|plan| {
        plan.frontmatter
            .impact
            .map_or_else(|| "not-assessed".to_string(), |impact| impact.to_string())
    }));
    let difficulties = session::distribution(portfolio.plans.iter().map(|plan| {
        plan.frontmatter
            .difficulty
            .map_or_else(|| "not-assessed".to_string(), |difficulty| difficulty.to_string())
    }));
    let packages = session::distribution(
        portfolio
            .plans
            .iter()
            .flat_map(|plan| plan.frontmatter.package.clone().unwrap_or_default()),
    );
    let repositories = session::distribution(portfolio.plans.iter().map(|plan| {
        plan.bucket.as_ref().map_or_else(
            || "Local".to_string(),
            |bucket| {
                bucket
                    .source
                    .as_ref()
                    .map_or_else(|| bucket.name.clone(), |source| source.locator().to_string())
            },
        )
    }));
    let diagnostics = Diagnostics::new(portfolio);
    rsx! {
        if !mode_counts.is_empty() {
            ul { class: "planning-modes", "aria-label": "Loaded source modes",
                for (label, count) in mode_counts { li { class: "source-mode-badge", "{count} · {label}" } }
            }
        }
        if portfolio.plans.is_empty() {
            super::EmptyPlanning { icon: "planning",
                if confirm() {
                    div { class: "planning-confirm", role: "group", "aria-label": "Confirm sample planning data",
                        p { "Add the synthetic sample planning wiki as the folder {sample::FOLDER} beside your {snapshot.files.len()} loaded files? Nothing is replaced. It is saved with this workspace until you remove it here." }
                        div { class: "actions",
                            button { r#type: "button", class: "primary", onclick: move |_| add_sample(), "Add sample data" }
                            button { r#type: "button", onclick: move |_| confirm.set(false), "Cancel" }
                        }
                    }
                } else {
                    button { r#type: "button", class: "sample-action planning-sample-action", onclick: move |_| if workspace.read().files.is_empty() { add_sample() } else { confirm.set(true) }, Icon { name: "database" } "Load sample OKF planning wiki data" }
                }
                if !message().is_empty() { p { role: "alert", class: "source-feedback", "data-tone": "error", Icon { name: "alert" } "{message}" } }
            }
        } else {
            if sample_loaded {
                div { class: "planning-sample-notice", role: "status",
                    span { class: "wiki-badge", "Sample data" }
                    span { "Synthetic OKF planning wiki in {sample::FOLDER}; it is not your project data." }
                    button { r#type: "button", onclick: move |_| { let next = sample::remove(&workspace.peek()); workspace.set(next); }, Icon { name: "x" } "Remove sample planning data" }
                }
            }
            if !diagnostics.general.is_empty() {
                ul { class: "planning-warnings", "aria-label": "Portfolio warnings",
                    for diagnostic in &diagnostics.general { li { Icon { name: "alert" } "{diagnostic}" } }
                }
            }
            section { class: "planning-dashboard", "aria-label": "Planning dashboard",
                div { class: "planning-metrics",
                    Metric { label: "Plans", value: summary.plans.to_string() }
                    Metric { label: "Epics", value: summary.epics.to_string() }
                    Metric { label: "Remaining phases", value: remaining.to_string() }
                    Metric { label: "Ready phases", value: count_of(&summary.phases, Status::Ready).to_string() }
                    Metric { label: "Blocked phases", value: count_of(&summary.phases, Status::Blocked).to_string() }
                    Metric { label: "Estimated active hours", value: summary.estimate.hours.to_string(), detail: format!("{} phases estimated · {} without an estimate", summary.estimate.estimated, summary.estimate.unknown) }
                    Metric { label: "Warnings", value: summary.warnings.to_string(), detail: format!("{} errors", summary.errors) }
                }
                div { class: "planning-distributions",
                    Bars { title: "Phases by status", noun: "remaining phases", counts: phases }
                    Bars { title: "Plans by status", noun: "plans and Epics", counts: plan_statuses }
                    Bars { title: "Impact", noun: "plans and Epics", counts: impacts.into_iter().collect::<Vec<_>>() }
                    Bars { title: "Difficulty", noun: "plans and Epics", counts: difficulties.into_iter().collect::<Vec<_>>() }
                    Bars { title: "Repositories", noun: "plans and Epics", counts: repositories.into_iter().collect::<Vec<_>>() }
                    Bars { title: "Packages", noun: "package mentions", counts: packages.into_iter().collect::<Vec<_>>() }
                }
            }
            details { class: "tool-settings planning-settings",
                summary { Icon { name: "settings" } "Settings" }
                div { class: "options",
                    SearchField { label: "Filter plans", placeholder: "Titles, descriptions, paths, tags or packages…", query, options: search_options, error: arranged.as_ref().err().cloned() }
                    label { class: "field", span { "Status" }
                        select { value: status_filter().map(|value| value.to_string()).unwrap_or_default(), onchange: move |event| status_filter.set(parse_choice(&event.value())),
                            option { value: "", "All statuses" }
                            for value in Status::iter() { option { value: "{value}", "{status_label(value)}" } }
                        }
                    }
                    label { class: "field", span { "Kind" }
                        select { value: kind().map(|value| value.to_string()).unwrap_or_default(), onchange: move |event| kind.set(parse_choice(&event.value())),
                            option { value: "", "Plans and Epics" }
                            option { value: "plan", "Plans" }
                            option { value: "epic", "Epics" }
                        }
                    }
                    label { class: "field", span { "Impact" }
                        select { value: impact().map(|value| value.to_string()).unwrap_or_default(), onchange: move |event| impact.set(parse_choice(&event.value())),
                            option { value: "", "Any impact" }
                            for value in Impact::values() { option { value: "{value}", "{value}" } }
                        }
                    }
                    label { class: "field", span { "Sort by" }
                        select { value: sort().name(), onchange: move |event| sort.set(PlanSort::iter().find(|choice| choice.name() == event.value()).unwrap_or_default()),
                            for choice in PlanSort::iter() { option { value: choice.name(), "{choice.label()}" } }
                        }
                    }
                    ToggleField { label: "Reverse order", checked: descending(), disabled: false, onchange: move |reversed: bool| descending.set(reversed) }
                    div { class: "actions",
                        button { r#type: "button", onclick: move |_| { query.set(String::new()); search_options.set(SearchOptions::default()); sort.set(PlanSort::default()); descending.set(false); kind.set(None); status_filter.set(None); impact.set(None); }, "Reset" }
                    }
                }
            }
            p { class: "planning-count", role: "status", "{shown.len()} of {rows.len()} plans and Epics" }
            if shown.is_empty() { p { class: "muted", "No plans match the current Settings." } }
            ol { class: "planning-plans", "aria-label": "Plans",
                for row in shown {
                    {
                        let plan = row.plan;
                        let id = plan.id.to_string();
                        let target = id.clone();
                        let next = next_phase(plan);
                        let ready = plan.phases.iter().filter(|phase| phase.status == Status::Ready).count();
                        let blocked = plan.phases.iter().filter(|phase| phase.status == Status::Blocked).count();
                        let phase_noun = if plan.phases.len() == 1 { "phase" } else { "phases" };
                        let warnings = diagnostics.for_plan(plan).len();
                        let mode = source_mode(&portfolio.sources, plan).map(|mode| ModeLabel(mode).to_string()).unwrap_or_default();
                        let top = row.top();
                        rsx! {
                            li { key: "{id}", class: if top.is_some() { "planning-plan planning-top" } else { "planning-plan" }, "data-kind": "{plan.kind}", "data-top": top.map(|rank| rank.to_string()),
                                button { r#type: "button", "aria-pressed": selected == id, onclick: move |_| { nav.push(Route::Planning { ptab: super::TabType::Overview.name().into(), pplan: target.clone(), pphase: String::new() }); },
                                    span { class: "planning-plan-head",
                                        if let Some(rank) = top { span { class: "planning-top-badge", title: "Top priority {rank}", span { class: "planning-top-rank", "#{rank}" } span { class: "planning-top-label", "Priority" } } }
                                        span { class: "planning-kind", if plan.kind == Kind::Epic { "Epic" } else { "Plan" } }
                                        strong { "{plan.title()}" }
                                        if let Some(value) = status(plan) { span { class: "catalog-activity-status", "data-status": "{value}", "{status_label(value)}" } }
                                    }
                                    span { class: "planning-plan-meta",
                                        if let Some(phase) = next { span { "Next: {phase.id} — {phase.title} ({status_label(phase.status)})" } }
                                        if plan.kind == Kind::Plan { span { "{plan.phases.len()} {phase_noun} · {ready} ready · {blocked} blocked" } }
                                        if plan.estimate.estimated > 0 { span { "{plan.estimate.hours} h estimated" } }
                                        if warnings > 0 { span { class: "planning-plan-warnings", Icon { name: "alert" } "{warnings} warnings" } }
                                    }
                                    span { class: "planning-plan-source small muted", "{provenance(plan)}" if !mode.is_empty() { " · {mode}" } }
                                }
                            }
                        }
                    }
                }
            }
            if let Some(plan) = chosen { PlanSummary { plan: plan.clone(), related: related_research(&snapshot, &projection, plan), warnings: diagnostics.for_plan(plan).iter().map(ToString::to_string).collect::<Vec<_>>(), mode: source_mode(&portfolio.sources, plan) } }
            else if !selected.is_empty() { p { role: "status", class: "status", "The linked plan is not in the loaded workspace." } }
        }
    }
}
#[component]
fn PlanSummary(plan: Plan, related: Vec<String>, warnings: Vec<String>, mode: Option<SourceMode>) -> Element {
    let front = plan.frontmatter.clone();
    let tags = front.tags.clone().unwrap_or_default().join(", ");
    let packages = front.package.clone().unwrap_or_default().join(", ");
    let facts = BTreeMap::from([
        (
            "Difficulty",
            front.difficulty.map(|value| value.to_string()).unwrap_or_else(|| "not-assessed".into()),
        ),
        (
            "Impact",
            front.impact.map(|value| value.to_string()).unwrap_or_else(|| "not-assessed".into()),
        ),
        ("Packages", packages),
        ("Source", provenance(&plan)),
        ("Source mode", mode.map(|mode| ModeLabel(mode).to_string()).unwrap_or_default()),
        ("Tags", tags),
    ]);
    rsx! {
        section { class: "card planning-summary", "aria-label": "Selected plan",
            h2 { "{plan.title()}" }
            if !front.description.is_empty() { p { "{front.description}" } }
            dl { class: "planning-facts",
                for (label, value) in facts.into_iter().filter(|(_, value)| !value.is_empty()) { dt { "{label}" } dd { "{value}" } }
                dt { "Path" } dd { code { "{plan.root}/{plan.path}" } }
            }
            if !plan.phases.is_empty() {
                h3 { "Phases" }
                ul { class: "planning-phase-list",
                    for phase in plan.phases.iter() { li { key: "{phase.id}", strong { "{phase.id}" } " — {phase.title} · {status_label(phase.status)}" if let Some(budget) = phase.budget { " · {budget} h budget" } } }
                }
            }
            h3 { "Related research" }
            if related.is_empty() { p { class: "muted", "No research activities under this plan's own project." } }
            else { ul { for path in related { li { code { "{path}" } } } } }
            if !warnings.is_empty() {
                h3 { "Warnings" }
                ul { class: "planning-warnings", for warning in warnings { li { Icon { name: "alert" } "{warning}" } } }
            }
        }
    }
}
