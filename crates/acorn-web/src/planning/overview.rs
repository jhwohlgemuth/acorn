//! Planning Overview: the authoritative plan queue.
use super::bookmarks::{Bookmark, BookmarkGroup, BookmarkToggle, Bookmarks, Target};
use super::phases::{cards, choice_width, gaps, ImpactMeter, PhaseCard};
use super::{noun, use_shown_planning, WikiScope};
use crate::details::{self, Detail};
use crate::page_settings::{PageSection, SettingsSection};
use crate::script;
use crate::ui::{ChoiceField, Icon, Route, ToggleField};
use crate::workspace::{matches_tags, tag_palette, ModeLabel, TagFilter, TagSettings};
use acorn_core::Diagnostic;
use acorn_schema::agent::FrontMatter;
use acorn_schema::planning::{Impact, Kind, Plan, Portfolio, PrioritySource, RankedPlan, Source, SourceMode, Status, WikiKey};
use acorn_web::search::ui::SearchField;
use acorn_web::search::{SearchOptions, SearchPattern};
use acorn_web::session::{self, FileSet, Workspace};
use acorn_web::util::constants::planning::WIKI_COLORS;
use alloc::borrow::Cow;
use alloc::collections::{BTreeMap, BTreeSet};
use core::cmp::{Ordering, Reverse};
use core::str::FromStr;
use dioxus::prelude::*;
use strum::{EnumIter, IntoEnumIterator};

/// Opacity, in percent, that the least recently updated plan or its phases lose while older items fade.
const AGE_FADE: i64 = 50;
/// Highlighted priorities per wiki root: medal colour and impact emphasis.
pub(crate) const HIGHLIGHTED_PLANS: usize = 3;
/// Ranked priorities per wiki root that show their priority number.
pub(crate) const TOP_PLANS: usize = 10;
/// Plan list order chosen in Overview Settings; [`PlanSort::Priority`] is the authoritative queue.
#[derive(Clone, Copy, Debug, Default, EnumIter, Eq, PartialEq)]
pub(crate) enum PlanSort {
    /// Authoritative `.wiki/index.md` queue, then the documented fallback.
    #[default]
    Priority,
    /// Title, case-insensitive.
    Title,
    /// Plan ID (phase prefix) or Epic ID (`E-` code); plans and Epics without one follow.
    Id,
    /// Effective status, most urgent first.
    Status,
    /// Impact, most impactful first.
    Impact,
    /// Front matter `created` date, newest first; plans without one follow.
    Created,
    /// Front matter `updated` date, newest first; plans without one follow.
    Updated,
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
    /// Require every selected tag instead of any of them.
    pub(crate) match_all: bool,
    /// Match case, regular expression and whole word toggles for [`Arrangement::query`].
    pub(crate) options: SearchOptions,
    /// Text matched against titles, descriptions, paths, tags and packages.
    pub(crate) query: String,
    /// List order.
    pub(crate) sort: PlanSort,
    /// Keep only plans with this effective status.
    pub(crate) status: Option<Status>,
    /// Keep only plans carrying the selected front matter tags; empty keeps every plan.
    pub(crate) tags: BTreeSet<String>,
}
/// Diagnostics grouped by the parsed plan that owns each entrypoint.
#[derive(Default)]
pub(crate) struct Diagnostics<'a> {
    by_plan: BTreeMap<&'a str, Vec<&'a Diagnostic>>,
    /// Warnings and errors without a matching plan, in reporting order.
    pub(crate) general: Vec<&'a Diagnostic>,
}
/// Span of the plans' latest updates, from which each plan and its phases get their opacity while older items fade.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) struct Recency {
    newest: i64,
    oldest: i64,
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
/// A section of the plan list.
pub(crate) struct Section<'a> {
    /// Icon beside the heading.
    pub(crate) icon: &'static str,
    /// Heading.
    pub(crate) label: &'static str,
    /// Plans in the section, in list order.
    pub(crate) rows: Vec<Row<'a>>,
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
    /// Toolbar icon, matching the Portfolio sort buttons where the meaning is shared.
    fn icon(self) -> &'static str {
        match self {
            | Self::Created => "calendar",
            | Self::Id => "sort-id",
            | Self::Impact => "chart",
            | Self::Path => "file",
            | Self::Priority => "flag",
            | Self::Status => "check",
            | Self::Title => "sort-title",
            | Self::Updated => "history",
        }
    }
    fn label(self) -> &'static str {
        match self {
            | Self::Created => "Created",
            | Self::Id => "ID",
            | Self::Impact => "Impact",
            | Self::Path => "Source path",
            | Self::Priority => "Priority",
            | Self::Status => "Status",
            | Self::Title => "Title",
            | Self::Updated => "Updated",
        }
    }
}
impl Recency {
    /// Span over every dated plan in `plans`; nothing when none has a date.
    pub(crate) fn new<'a>(plans: impl IntoIterator<Item = &'a Plan>) -> Option<Self> {
        let updates = plans.into_iter().filter_map(Self::updated).collect::<Vec<_>>();
        let newest = updates.iter().copied().max();
        newest.zip(updates.iter().copied().min()).map(|(newest, oldest)| Self { newest, oldest })
    }
    /// Opacity in percent: 100 for the most recent update down to 50 for the oldest, in proportion to age. Undated plans count as the oldest.
    pub(crate) fn opacity(self, plan: &Plan) -> i64 {
        let age = self.newest.saturating_sub(Self::updated(plan).unwrap_or(self.oldest));
        let span = self.newest.saturating_sub(self.oldest);
        100_i64.saturating_sub(AGE_FADE.saturating_mul(age).checked_div(span).unwrap_or_default())
    }
    /// Seconds of the front matter `updated` date, or of `created` for a plan never updated since.
    fn updated(plan: &Plan) -> Option<i64> {
        let front = &plan.frontmatter;
        [&front.updated, &front.created]
            .into_iter()
            .find_map(|date| date.as_deref().and_then(FrontMatter::instant))
            .map(|instant| instant.as_second())
    }
}
impl Row<'_> {
    /// Rank from the root's `.wiki/index.md` queue when it is one of the highlighted top three; nothing otherwise.
    pub(crate) fn highlighted(&self) -> Option<usize> {
        self.top().filter(|rank| *rank <= HIGHLIGHTED_PLANS)
    }
    /// Rank from the root's `.wiki/index.md` queue when it is one of the top ten; fallback order never earns it.
    pub(crate) fn top(&self) -> Option<usize> {
        self.rank
            .filter(|rank| rank.source == PrioritySource::Index && rank.rank <= TOP_PLANS)
            .map(|rank| rank.rank)
    }
}
impl<'a> Section<'a> {
    /// Committed plans, then proposed ones, which are ideas that are not yet executable; each keeps the order of `rows`.
    pub(crate) fn of(rows: Vec<Row<'a>>) -> [Self; 2] {
        let (proposed, committed) = rows.into_iter().partition(|row| row.plan.is_proposed());
        [
            Self {
                icon: "planning",
                label: "Plans",
                rows: committed,
            },
            Self {
                icon: "compass",
                label: "Proposed plans",
                rows: proposed,
            },
        ]
    }
}
/// Filter and order queue rows, proposed plans last whatever the sort; an invalid regular expression is an error rather
/// than an empty list.
pub(crate) fn arrange<'a>(rows: &[Row<'a>], arrangement: &Arrangement) -> Result<Vec<Row<'a>>, String> {
    SearchPattern::with_options(&arrangement.query, arrangement.options).map(|pattern| {
        let mut kept = rows
            .iter()
            .filter(|row| arrangement.kind.is_none_or(|kind| row.plan.kind == kind))
            .filter(|row| arrangement.status.is_none_or(|wanted| status(row.plan) == Some(wanted)))
            .filter(|row| arrangement.impact.is_none_or(|wanted| row.plan.frontmatter.impact == Some(wanted)))
            .filter(|row| matches_tags(&row.plan.tags(), &arrangement.tags, arrangement.match_all))
            .filter(|row| pattern.matches_terms(&haystack(row.plan)))
            .cloned()
            .collect::<Vec<_>>();
        kept.sort_by(|left, right| compare(arrangement.sort, left, right).then(left.position.cmp(&right.position)));
        if arrangement.descending {
            kept.reverse();
        }
        let (proposed, committed): (Vec<_>, Vec<_>) = kept.into_iter().partition(|row| row.plan.is_proposed());
        committed.into_iter().chain(proposed).collect()
    })
}
fn compare(sort: PlanSort, left: &Row<'_>, right: &Row<'_>) -> Ordering {
    let urgency = |row: &Row<'_>| status(row.plan).map_or(u8::MAX, u8::from);
    let code = |row: &Row<'_>| {
        let code = row.plan.code();
        (code.is_none(), code)
    };
    let newest = |date: &Option<String>| {
        let instant = date.as_deref().and_then(FrontMatter::instant);
        (instant.is_none(), Reverse(instant))
    };
    let impact = |row: &Row<'_>| u8::from(row.plan.frontmatter.impact.unwrap_or(Impact::NotAssessed));
    let path = |row: &Row<'_>| {
        (
            row.plan.bucket.as_ref().map(|bucket| bucket.name.clone()),
            row.plan.root.clone(),
            row.plan.path.clone(),
        )
    };
    match sort {
        | PlanSort::Created => newest(&left.plan.frontmatter.created).cmp(&newest(&right.plan.frontmatter.created)),
        | PlanSort::Id => code(left).cmp(&code(right)),
        | PlanSort::Impact => impact(left).cmp(&impact(right)),
        | PlanSort::Path => path(left).cmp(&path(right)),
        | PlanSort::Priority => Ordering::Equal,
        | PlanSort::Status => urgency(left).cmp(&urgency(right)),
        | PlanSort::Title => left.plan.title().to_lowercase().cmp(&right.plan.title().to_lowercase()),
        | PlanSort::Updated => newest(&left.plan.frontmatter.updated).cmp(&newest(&right.plan.frontmatter.updated)),
    }
}
/// Rows grouped by wiki root in order of first appearance, each keeping the arranged row order.
pub(crate) fn groups<'a>(rows: &[Row<'a>]) -> Vec<(WikiKey, Vec<Row<'a>>)> {
    rows.iter().fold(Vec::new(), |mut groups: Vec<(WikiKey, Vec<Row<'a>>)>, row| {
        let key = row.plan.wiki_key();
        match groups.iter_mut().find(|(existing, _)| *existing == key) {
            | Some((_, members)) => members.push(row.clone()),
            | None => groups.push((key, vec![row.clone()])),
        }
        groups
    })
}
/// Text a plan filter searches: title, description, path, tags and packages.
pub(crate) fn haystack(plan: &Plan) -> String {
    let front = &plan.frontmatter;
    [plan.title(), front.description.as_str(), plan.root.as_str(), plan.path.as_str()]
        .into_iter()
        .map(str::to_owned)
        .chain(front.tags.iter().flatten().cloned())
        .chain(front.package.iter().flatten().cloned())
        .collect::<Vec<_>>()
        .join("\n")
}
/// Impact filter choices, starting with one that keeps every impact.
pub(crate) fn impact_choices() -> Vec<(String, String, &'static str)> {
    core::iter::once((String::new(), "Any".to_owned(), "Any impact"))
        .chain(Impact::values().into_iter().map(|value| (value.to_string(), value.to_string(), "")))
        .collect()
}
/// Overview tab: Settings and the plan queue; `selected` is the deep-linked plan identifier.
#[component]
pub(crate) fn Overview(selected: String) -> Element {
    let workspace = use_context::<Signal<Workspace>>();
    let files = use_context::<Memo<FileSet>>();
    let nav = use_navigator();
    let planning = use_shown_planning();
    let scope = use_context::<WikiScope>();
    let drawer = use_context::<Signal<Option<Detail>>>();
    let linked = selected.clone();
    // A deep-linked plan opens its details once per link, unless the drawer already shows it.
    use_effect(use_reactive((&linked,), move |(linked,)| {
        let showing = drawer.peek().as_ref().and_then(Detail::plan_id).is_some_and(|plan| plan == linked);
        let snapshot = workspace.peek();
        let projection = snapshot.planning();
        let found = projection.portfolio.plans.iter().find(|plan| plan.id.as_str() == linked);
        if let (false, Some(found)) = (showing, found) {
            details::open(drawer, Detail::plan(found, &snapshot));
        }
    }));
    let settings = PageSection::PlanningOverview.use_settings();
    let (mut query, mut search_options) = settings.use_search();
    let mut sort = use_signal(PlanSort::default);
    let mut descending = use_signal(|| false);
    let mut kind = settings.use_value("kind", None::<Kind>);
    let mut status_filter = settings.use_value("status", None::<Status>);
    let mut impact = settings.use_value("impact", None::<Impact>);
    let mut faded = settings.use_value("faded", false);
    let mut grouped = settings.use_value("grouped", false);
    // `list` shows each plan as its head line only; `cards` adds the next phase, stats and source.
    let mut layout = use_signal(|| "cards");
    let mut tags = use_signal(BTreeSet::<String>::new);
    let tag_settings = TagSettings::use_saved(PageSection::PlanTags);
    let projection = planning();
    let portfolio = &projection.portfolio;
    let mode_counts = session::distribution(
        portfolio
            .sources
            .iter()
            .filter(|source| source.wiki.is_some())
            .map(|source| ModeLabel(source.mode).to_string()),
    );
    let arrangement = Arrangement {
        descending: descending(),
        impact: impact(),
        kind: kind(),
        match_all: (tag_settings.match_all)(),
        options: search_options(),
        query: query(),
        sort: sort(),
        status: status_filter(),
        tags: tags(),
    };
    let rows = queue(portfolio);
    let tag_counts = session::distribution(rows.iter().flat_map(|row| row.plan.tags()).map(str::to_owned));
    let tag_colors = tag_palette(tag_counts.keys().map(String::as_str));
    let status_choices = core::iter::once((String::new(), "All".to_owned(), ""))
        .chain(Status::iter().map(|value| (value.to_string(), status_label(value).to_owned(), "")))
        .collect::<Vec<_>>();
    let kind_choices = vec![
        (String::new(), "All".to_owned(), "Plans and Epics"),
        ("plan".to_owned(), "Plans".to_owned(), ""),
        ("epic".to_owned(), "Epics".to_owned(), ""),
    ];
    let impact_choices = impact_choices();
    let status_widths = status_choices.iter().map(|(_, label, _)| choice_width(label)).collect::<Vec<_>>();
    let impact_widths = impact_choices.iter().map(|(_, label, _)| choice_width(label)).collect::<Vec<_>>();
    let arranged = arrange(&rows, &arrangement);
    let shown = arranged.clone().unwrap_or_default();
    let (epic_rows, plan_rows): (Vec<Row<'_>>, Vec<Row<'_>>) = shown.iter().cloned().partition(|row| row.plan.kind == Kind::Epic);
    let sections = Section::of(plan_rows);
    let chosen = portfolio.plans.iter().find(|plan| plan.id.as_str() == selected);
    let diagnostics = Diagnostics::new(portfolio);
    // Ages span every loaded plan, so filtering the list does not change a plan's opacity.
    let recency = Recency::new(rows.iter().map(|row| row.plan)).filter(|_| faded());
    let roots = scope.palette();
    let row_view = |row: &Row<'_>| {
        let plan = row.plan;
        let id = plan.id.to_string();
        let target = id.clone();
        let next = plan.next_phase();
        let ready = plan.phases.iter().filter(|phase| phase.status == Status::Ready).count();
        let blocked = plan.phases.iter().filter(|phase| phase.status == Status::Blocked).count();
        let phase_noun = if plan.phases.len() == 1 { "phase" } else { "phases" };
        let last_phase = plan.is_quick_win();
        let children = portfolio.epic_children(plan).len();
        let warnings = diagnostics.for_plan(plan).len();
        let mode = source_mode(&portfolio.sources, plan)
            .map(|mode| ModeLabel(mode).to_string())
            .unwrap_or_default();
        let top = row.top();
        let highlighted = row.highlighted();
        let wiki = plan.wiki_color(&roots, WIKI_COLORS);
        let code = plan.code();
        let opacity = recency.map(|recency| format!("--plan-opacity:{}%", recency.opacity(plan)));
        rsx! {
            li { key: "{id}", style: opacity, class: if highlighted.is_some() { "planning-plan planning-top" } else { "planning-plan" }, "data-kind": "{plan.kind}", "data-top": top.map(|rank| rank.to_string()), "data-wiki": wiki.map(|index| index.to_string()), "data-last-phase": last_phase.then_some("true"),
                button { r#type: "button", "aria-pressed": selected == id, "aria-haspopup": "dialog", title: "Open plan details", onclick: move |_| {
                    let snapshot = workspace.peek();
                    if let Some(found) = snapshot.planning().portfolio.plans.iter().find(|plan| plan.id.as_str() == target) { details::open(drawer, Detail::plan(found, &snapshot)); }
                    // The router scrolls to the top on every push; opening a plan keeps the reader's place in the list.
                    let (x, y) = script::page_scroll();
                    nav.push(Route::from(super::PlanningQuery { ptab: super::TabType::Overview.name().into(), pplan: target.clone(), pphase: String::new() }));
                    script::restore_scroll(x, y);
                },
                    span { class: "planning-plan-head",
                        if let Some(rank) = top { span { class: "planning-top-badge", title: "Top priority {rank}", span { class: "planning-top-rank", "#{rank}" } span { class: "planning-top-label", "Priority" } } }
                        span { class: "planning-kind", if plan.kind == Kind::Epic { "Epic" } else { "Plan" } }
                        if let Some(code) = code { span { class: "planning-plan-code", title: if plan.kind == Kind::Epic { "Epic ID" } else { "Plan ID (phase prefix)" }, "{code}" } }
                        if plan.kind == Kind::Epic { ImpactMeter { impact: plan.frontmatter.impact, labeled: true } }
                        if last_phase { span { class: "planning-last-phase", title: "One phase left and not blocked: a likely quick win", "Last phase" } }
                        strong { title: "{plan.title()}", "{plan.title()}" }
                        if let Some(value) = status(plan) { span { class: "catalog-activity-status", "data-status": "{value}", "{status_label(value)}" } }
                    }
                    span { class: "planning-plan-meta",
                        if let Some(phase) = next {
                            span { class: "planning-plan-next", "data-status": "{phase.status}",
                                span { class: "planning-plan-next-label", "Next" }
                                span { class: "planning-plan-next-id", "{phase.id}" }
                                span { class: "planning-plan-next-title", "{phase.title}" }
                                span { class: "planning-plan-next-status", "{status_label(phase.status)}" }
                            }
                        }
                        span { class: "planning-plan-stats",
                            if plan.kind == Kind::Plan {
                                span { "{plan.phases.len()} {phase_noun}" }
                                span { "{ready} ready" }
                                span { class: if blocked > 0 { "planning-plan-blocked" } else { "" }, "{blocked} blocked" }
                            }
                            if plan.kind == Kind::Epic { span { class: "planning-epic-plans", "{children} {noun(children, \"plan\", \"plans\")}" } }
                            if plan.estimate.estimated > 0 { span { "{plan.estimate.hours} h estimated" } }
                            if warnings > 0 { span { class: "planning-plan-warnings", Icon { name: "alert" } "{warnings} warnings" } }
                        }
                    }
                    span { class: "planning-plan-source small muted", if wiki.is_some() { span { class: "planning-wiki-swatch", "aria-hidden": "true" } } "{provenance(&files.read(), plan)}" if !mode.is_empty() { " · {mode}" } }
                }
                span { class: "planning-plan-bookmark", BookmarkToggle { bookmark: Bookmark::plan(&id), label: plan.title().to_string() } }
            }
        }
    };
    let saved = use_context::<Signal<Bookmarks>>().read().clone();
    let listed = saved.arranged(&portfolio.plans, &shown);
    let phase_cards = cards(portfolio);
    let bookmark_view = |bookmark: &Bookmark| match bookmark.target(&portfolio.plans) {
        | Some(Target::Plan(plan)) => {
            let row = rows.iter().find(|row| row.plan.id == plan.id);
            row.map_or_else(|| rsx! {}, row_view)
        }
        | Some(Target::Phase(plan, phase)) => {
            let card = phase_cards.iter().find(|card| card.plan.id == plan.id && card.phase.id == phase.id);
            match card {
                | Some(card) => {
                    rsx! { PhaseCard { key: "{card.plan.id}-{card.phase.id}", bookmarked: true, plan: card.plan.clone(), phase: card.phase.clone(), details: card.details.clone(), gaps: gaps(card), opacity: recency.map(|recency| recency.opacity(card.plan)), selected: false, board: false, compact: false, top: card.top, wiki: card.plan.wiki_color(&roots, WIKI_COLORS) } }
                }
                | None => rsx! {},
            }
        }
        | None => rsx! {},
    };
    rsx! {
        if !mode_counts.is_empty() {
            ul { class: "planning-modes", "aria-label": "Loaded wiki modes",
                for (label, count) in mode_counts { li { class: "source-mode-badge", "{count} · {label}" } }
            }
        }
        if portfolio.plans.is_empty() {
            super::EmptyPlanning { icon: "planning" }
        } else {
            if !diagnostics.general.is_empty() {
                super::Warnings { label: "Portfolio warnings", items: diagnostics.general.iter().map(|diagnostic| (diagnostic.to_string(), diagnostic.to_string())).collect::<Vec<_>>() }
            }
            SettingsSection { settings, class: "tool-settings planning-settings", resettable: false,
                div { class: "options",
                    SearchField { label: "Filter plans", placeholder: "Titles, descriptions, paths, tags or packages…", query, options: search_options, error: arranged.as_ref().err().cloned() }
                    ChoiceField { label: "Status", value: status_filter().map(|value| value.to_string()).unwrap_or_default(), choices: status_choices, width: 96, widths: status_widths, page: 4, onchange: move |value: String| status_filter.set(parse_choice(&value)) }
                    ChoiceField { label: "Kind", value: kind().map(|value| value.to_string()).unwrap_or_default(), choices: kind_choices, width: 72, widths: Vec::new(), onchange: move |value: String| kind.set(parse_choice(&value)) }
                    ChoiceField { label: "Impact", value: impact().map(|value| value.to_string()).unwrap_or_default(), choices: impact_choices, width: 80, widths: impact_widths, onchange: move |value: String| impact.set(parse_choice(&value)) }
                    div { class: "planning-toggles",
                        ToggleField { label: "Fade older plans", checked: faded(), disabled: false, onchange: move |value: bool| faded.set(value) }
                        ToggleField { label: "Group by wiki", checked: grouped(), disabled: false, onchange: move |value: bool| grouped.set(value) }
                    }
                    div { class: "actions",
                        button { r#type: "button", onclick: move |_| { query.set(String::new()); search_options.set(SearchOptions::default()); sort.set(PlanSort::default()); descending.set(false); kind.set(None); status_filter.set(None); impact.set(None); faded.set(false); grouped.set(false); layout.set("cards"); tags.set(BTreeSet::new()); }, Icon { name: "reset" } "Reset" }
                    }
                }
            }
            TagFilter { settings: tag_settings, counts: tag_counts, colors: tag_colors, tags, noun: "plans", unit: "tags", placeholder: "Filter tags", empty: "No tags in loaded plans" }
            div { class: "catalog-toolbar planning-toolbar",
                p { class: "planning-count", role: "status", "{shown.len()} of {rows.len()} plans and Epics" }
                div { class: "actions catalog-view-controls",
                    div { class: "catalog-layout", role: "group", "aria-label": "Plan layout",
                        button { r#type: "button", "aria-label": "List", title: "List view: one line per plan", "aria-pressed": layout() == "list", onclick: move |_| layout.set("list"), Icon { name: "list" } }
                        button { r#type: "button", "aria-label": "Cards", title: "Cards view", "aria-pressed": layout() == "cards", onclick: move |_| layout.set("cards"), Icon { name: "portfolio" } }
                    }
                    div { class: "catalog-sort", role: "group", "aria-label": "Sort plans",
                        for choice in PlanSort::iter() {
                            button { r#type: "button", "aria-label": "Sort by {choice.label()}", title: "Sort by {choice.label()}", "aria-pressed": sort() == choice, onclick: move |_| { sort.set(choice); descending.set(false); }, Icon { name: choice.icon() } }
                        }
                        button { r#type: "button", "aria-label": "Descending order", title: "Descending order", "aria-pressed": descending(), onclick: move |_| descending.toggle(),
                            if descending() { Icon { name: "sort-desc" } } else { Icon { name: "sort-asc" } }
                        }
                    }
                }
            }
            if shown.is_empty() { p { class: "muted", "No plans match the current Settings." } }
            if !listed.is_empty() { BookmarkGroup { count: listed.len(), layout: layout().to_string(), for bookmark in listed.iter() { {bookmark_view(bookmark)} } } }
            if !epic_rows.is_empty() {
                details { class: "planning-group planning-epic-group",
                    summary { title: "Show or hide Epics",
                        h3 { span { class: "planning-group-name", Icon { name: "portfolio" } "Epics" } span { class: "planning-column-count", "{epic_rows.len()}" } }
                    }
                    ol { class: "planning-plans", "data-layout": layout(), "aria-label": "Epics", for row in epic_rows.iter() { {row_view(row)} } }
                }
            }
            for section in sections.iter().filter(|section| !section.rows.is_empty()) {
                details { key: "{section.label}", class: "planning-group planning-plan-group", open: true,
                    summary { title: "Show or hide {section.label.to_lowercase()}",
                        h3 { span { class: "planning-group-name", Icon { name: section.icon } "{section.label}" } span { class: "planning-column-count", "{section.rows.len()}" } }
                    }
                    if grouped() {
                        for (key, members) in groups(&section.rows) {
                            details { key: "{key.label()}", class: "planning-group", open: true, "data-wiki": members.first().and_then(|row| row.plan.wiki_color(&roots, WIKI_COLORS)).map(|index| index.to_string()),
                                summary { title: "Show or hide {section.label.to_lowercase()} in {files.read().wiki_name(&key)}",
                                    h3 { span { class: "planning-group-name", span { class: "planning-wiki-swatch", "aria-hidden": "true" } "{files.read().wiki_name(&key)}" } span { class: "planning-column-count", "{members.len()}" } }
                                }
                                ol { class: "planning-plans", "data-layout": layout(), "aria-label": "{section.label} in {files.read().wiki_name(&key)}", for row in members.iter() { {row_view(row)} } }
                            }
                        }
                    } else {
                        ol { class: "planning-plans", "data-layout": layout(), "aria-label": section.label, for row in section.rows.iter() { {row_view(row)} } }
                    }
                }
            }
            if chosen.is_none() && !selected.is_empty() { p { role: "status", class: "status", "The linked plan is not in the loaded workspace." } }
        }
    }
}
pub(crate) fn parse_choice<T: FromStr>(value: &str) -> Option<T> {
    value.parse().ok()
}
/// Source name, repository and `.wiki` root that supplied a plan; a local folder without a chosen name reads `Local`.
pub(crate) fn provenance(workspace: &Workspace, plan: &Plan) -> String {
    let local = || {
        workspace
            .names
            .get(plan.root.split('/').next().unwrap_or_default())
            .cloned()
            .unwrap_or_else(|| "Local".to_string())
    };
    let source = plan.bucket.as_ref().map_or_else(local, |bucket| {
        let name = workspace.source_name(&bucket.name);
        match &bucket.source {
            | Some(source) => format!("{name} · {}", source.locator()),
            | None => name,
        }
    });
    format!("{source} · {}", plan.root)
}
/// Plans in authoritative order: each root's ranking, then any plan no ranking names.
pub(crate) fn queue(portfolio: &Portfolio) -> Vec<Row<'_>> {
    portfolio
        .queue()
        .into_iter()
        .enumerate()
        .map(|(position, (plan, rank))| Row { plan, position, rank })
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
        | Status::Proposed => "Proposed",
        | Status::Ready => "Ready",
        | Status::WaitingOnValidation => "Waiting on validation",
    }
}
