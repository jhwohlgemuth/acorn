//! Phase Tracker: remaining executable phases by status, read-only, below a collapsible list of Epic coordination
//! records.
use super::bookmarks::{Bookmark, BookmarkToggle};
use super::detail::OpenPlanDetail;
use super::overview::{haystack, impact_choices, parse_choice, queue, status, status_label, Recency};
use super::{noun, use_shown_planning, TabType, WikiScope};
use crate::details::{self, Detail};
use crate::page_settings::{PageSection, SettingsSection};
use crate::script;
use crate::syntax::CopyButton;
use crate::ui::{ChoiceField, Icon, Route, ToggleField};
use crate::workspace::{matches_tags, tag_palette, TagFilter, TagSettings};
use acorn_core::time::Hours;
use acorn_schema::planning::{Impact, Kind, Level, Phase, Plan, Portfolio, Status};
use acorn_web::search::ui::SearchField;
use acorn_web::search::{SearchOptions, SearchPattern};
use acorn_web::session;
use acorn_web::util::constants::planning::{HIGHLIGHTED_PLANS, WIKI_COLORS};
use alloc::collections::BTreeSet;
use core::cmp::Ordering;
use dioxus::prelude::*;
use strum::{EnumIter, IntoEnumIterator};

/// Field a phase is expected to declare but does not.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum Gap {
    /// No `Remaining:`, `Budget:` or plan `phase_budget_hours` estimate.
    Estimate,
    /// No `Primary integration lock:` field.
    Lock,
    /// No `Exact write set:` field.
    WriteSet,
}
/// How each phase is drawn inside the board or list.
#[derive(Clone, Copy, Debug, Default, EnumIter, Eq, PartialEq)]
pub(crate) enum ItemStyle {
    /// Full card with plan, estimate and warnings.
    #[default]
    Card,
    /// One line with impact, phase identifier and truncated title.
    List,
}
/// Phase Tracker presentation.
#[derive(Clone, Copy, Debug, Default, EnumIter, Eq, PartialEq)]
pub(crate) enum Layout {
    /// One column per phase status.
    #[default]
    Board,
    /// One ordered list.
    List,
}
/// Phase order within each column or the list.
#[derive(Clone, Copy, Debug, Default, EnumIter, Eq, PartialEq)]
pub(crate) enum PhaseSort {
    /// Authoritative plan queue, then phase source order.
    #[default]
    Priority,
    /// Bucket, wiki root, plan path and phase line.
    Source,
    /// Plan impact, most impactful first.
    Impact,
    /// Remaining hours, shortest first; phases without an estimate follow.
    Hours,
    /// Phase identifier.
    Phase,
    /// Plan title, case-insensitive.
    Plan,
}
/// One remaining phase with its plan and queue position.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Card<'a> {
    /// Summaries read from the phase's own fields.
    pub(crate) details: Details,
    /// The phase.
    pub(crate) phase: &'a Phase,
    /// Owning executable plan.
    pub(crate) plan: &'a Plan,
    /// Zero-based position of the plan in the authoritative queue.
    pub(crate) position: usize,
    /// Plan's top-priority rank from the wiki index queue, when it earns one.
    pub(crate) top: Option<usize>,
}
/// Execution fields written in a phase body, outside fenced code.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub(crate) struct Details {
    /// `Handoff:` summary.
    pub(crate) handoff: Option<String>,
    /// `Primary integration lock:` value.
    pub(crate) lock: Option<String>,
    /// `Prerequisites:` value.
    pub(crate) prerequisites: Option<String>,
    /// `Focused validation:` value.
    pub(crate) validation: Option<String>,
    /// `Exact write set:` value.
    pub(crate) write_set: Option<String>,
}
/// Phase Tracker filters; the default keeps every remaining phase.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub(crate) struct Filter {
    /// Keep only phases that show a caution: no estimate, integration lock or write set.
    pub(crate) attention: bool,
    /// Keep only phases whose plan has this impact.
    pub(crate) impact: Option<Impact>,
    /// Require every selected tag instead of any of them.
    pub(crate) match_all: bool,
    /// Match case, regular expression and whole word toggles for [`Filter::query`].
    pub(crate) options: SearchOptions,
    /// Text matched against the phase identifier and title and its plan's title, description, path, tags and packages.
    pub(crate) query: String,
    /// Keep only phases with this status.
    pub(crate) status: Option<Status>,
    /// Keep only phases whose plan carries the selected front matter tags; empty keeps every phase.
    pub(crate) tags: BTreeSet<String>,
}
impl Details {
    /// Read the first value of each recognized field; later duplicates and fenced examples are ignored.
    pub(crate) fn new(body: &str) -> Self {
        let fields = unfenced(body).into_iter().filter_map(field).collect::<Vec<_>>();
        let find = |keys: &[&str]| {
            fields
                .iter()
                .find(|(key, _)| keys.contains(&key.as_str()))
                .map(|(_, value)| value.clone())
        };
        Self {
            handoff: find(&["handoff"]),
            lock: find(&["primary integration lock", "integration lock", "lock"]),
            prerequisites: find(&["prerequisites", "prerequisite", "depends on"]),
            validation: find(&["focused validation", "validation"]),
            write_set: find(&["exact write set", "write set"]),
        }
    }
}
impl Filter {
    /// Matching cards in their given order.
    ///
    /// # Errors
    /// Returns the reason when the query is an invalid regular expression.
    pub(crate) fn apply<'a>(&self, cards: &[Card<'a>]) -> Result<Vec<Card<'a>>, String> {
        SearchPattern::with_options(&self.query, self.options).map(|pattern| {
            cards
                .iter()
                .filter(|card| self.status.is_none_or(|wanted| card.phase.status == wanted))
                .filter(|card| self.impact.is_none_or(|wanted| card.plan.frontmatter.impact == Some(wanted)))
                .filter(|card| !self.attention || !gaps(card).is_empty())
                .filter(|card| matches_tags(&card.plan.tags(), &self.tags, self.match_all))
                .filter(|card| pattern.matches_terms(&format!("{}\n{}\n{}", card.phase.id, card.phase.title, haystack(card.plan))))
                .cloned()
                .collect()
        })
    }
}
impl Gap {
    /// Visible warning text.
    pub(crate) fn label(self) -> &'static str {
        match self {
            | Self::Estimate => "No estimate",
            | Self::Lock => "No integration lock",
            | Self::WriteSet => "No write set",
        }
    }
}
impl ItemStyle {
    fn icon(self) -> &'static str {
        match self {
            | Self::Card => "portfolio",
            | Self::List => "list",
        }
    }
    fn label(self) -> &'static str {
        match self {
            | Self::Card => "Cards",
            | Self::List => "List",
        }
    }
    fn title(self) -> &'static str {
        match self {
            | Self::Card => "Cards view",
            | Self::List => "List view: one line per phase",
        }
    }
}
impl Layout {
    fn icon(self) -> &'static str {
        match self {
            | Self::Board => "columns",
            | Self::List => "rows",
        }
    }
    fn label(self) -> &'static str {
        match self {
            | Self::Board => "Board",
            | Self::List => "Single list",
        }
    }
    fn title(self) -> &'static str {
        match self {
            | Self::Board => "Board: one column per status",
            | Self::List => "Single list: every status in one order",
        }
    }
}
impl PhaseSort {
    /// Toolbar icon, matching the Overview sort buttons where the meaning is shared.
    fn icon(self) -> &'static str {
        match self {
            | Self::Hours => "history",
            | Self::Impact => "chart",
            | Self::Phase => "sort-id",
            | Self::Plan => "sort-title",
            | Self::Priority => "flag",
            | Self::Source => "file",
        }
    }
    fn label(self) -> &'static str {
        match self {
            | Self::Hours => "Estimated hours",
            | Self::Impact => "Impact",
            | Self::Phase => "Phase",
            | Self::Plan => "Plan title",
            | Self::Priority => "Priority",
            | Self::Source => "Source",
        }
    }
}
/// Order cards; ties keep queue position and phase source order, and `descending` reverses the result.
pub(crate) fn arrange<'a>(cards: &[Card<'a>], sort: PhaseSort, descending: bool) -> Vec<Card<'a>> {
    let mut sorted = cards.to_vec();
    sorted.sort_by(|left, right| {
        compare(sort, left, right)
            .then(left.position.cmp(&right.position))
            .then(left.phase.line.cmp(&right.phase.line))
    });
    if descending {
        sorted.reverse();
    }
    sorted
}
/// Remaining phases of executable plans in queue order; Epics have no phases and proposed plans are not yet executable,
/// so neither appears.
pub(crate) fn cards(portfolio: &Portfolio) -> Vec<Card<'_>> {
    queue(portfolio)
        .into_iter()
        .filter(|row| row.plan.is_executable())
        .flat_map(|row| {
            row.plan.phases.iter().map(move |phase| Card {
                details: Details::new(&phase.body),
                phase,
                plan: row.plan,
                position: row.position,
                top: row.top(),
            })
        })
        .collect()
}
/// Natural width of a sliding choice label, sized for the 16px narrow-screen font so long labels switch the control to chevron mode before they truncate.
pub(crate) fn choice_width(label: &str) -> usize {
    label.chars().count().saturating_mul(9).saturating_add(28)
}
/// Every phase status column in workflow order, including empty ones, each preserving the given card order.
pub(crate) fn columns<'a>(cards: &[Card<'a>]) -> Vec<(Status, Vec<Card<'a>>)> {
    Status::iter()
        .filter(|status| status.is_phase())
        .map(|wanted| (wanted, cards.iter().filter(|card| card.phase.status == wanted).cloned().collect()))
        .collect()
}
fn compare(sort: PhaseSort, left: &Card<'_>, right: &Card<'_>) -> Ordering {
    let impact = |card: &Card<'_>| u8::from(card.plan.frontmatter.impact.unwrap_or(Impact::NotAssessed));
    let source = |card: &Card<'_>| {
        (
            card.plan.bucket.as_ref().map(|bucket| bucket.name.clone()),
            card.plan.root.clone(),
            card.plan.path.clone(),
            card.phase.line,
        )
    };
    let hours = |card: &Card<'_>| {
        let hours = estimate(card.plan, card.phase);
        (hours.is_none(), hours)
    };
    match sort {
        | PhaseSort::Hours => hours(left).partial_cmp(&hours(right)).unwrap_or(Ordering::Equal),
        | PhaseSort::Impact => impact(left).cmp(&impact(right)),
        | PhaseSort::Phase => left.phase.id.cmp(&right.phase.id),
        | PhaseSort::Plan => left.plan.title().to_lowercase().cmp(&right.plan.title().to_lowercase()),
        | PhaseSort::Priority => Ordering::Equal,
        | PhaseSort::Source => source(left).cmp(&source(right)),
    }
}
/// Coordination Epics in queue order with the executable plans they link to.
pub(crate) fn epics(portfolio: &Portfolio) -> Vec<(&Plan, Vec<&Plan>)> {
    queue(portfolio)
        .into_iter()
        .filter(|row| row.plan.kind == Kind::Epic)
        .map(|row| (row.plan, portfolio.epic_children(row.plan)))
        .collect()
}
/// Remaining hours: the phase's own remaining or budget, else the plan's default phase budget.
pub(crate) fn estimate(plan: &Plan, phase: &Phase) -> Option<Hours> {
    phase.remaining.or(phase.budget).or(plan.frontmatter.phase_budget)
}
/// A `Key: value` line as a lowercase key and its value, ignoring list markers, emphasis and code ticks.
pub(crate) fn field(line: &str) -> Option<(String, String)> {
    let cleaned = line
        .chars()
        .filter(|character| *character != '*' && *character != '`')
        .collect::<String>();
    let stripped = cleaned.trim_start_matches([' ', '\t', '-', '+', '>']).trim();
    stripped
        .split_once(':')
        .map(|(key, value)| (key.trim().to_ascii_lowercase(), value.trim().to_string()))
        .filter(|(key, value)| !key.is_empty() && !value.is_empty())
}
/// Expected fields the phase does not declare.
pub(crate) fn gaps(card: &Card<'_>) -> Vec<Gap> {
    [
        (estimate(card.plan, card.phase).is_none(), Gap::Estimate),
        (card.details.lock.is_none(), Gap::Lock),
        (card.details.write_set.is_none(), Gap::WriteSet),
    ]
    .into_iter()
    .filter_map(|(missing, gap)| missing.then_some(gap))
    .collect()
}
/// Readable impact name; unset impact reads as not assessed.
fn impact_label(impact: Option<Impact>) -> &'static str {
    match impact.unwrap_or(Impact::NotAssessed) {
        | Impact::Critical => "Critical",
        | Impact::Level(Level::High) => "High",
        | Impact::Level(Level::Medium) => "Medium",
        | Impact::Level(Level::Low) => "Low",
        | Impact::NotAssessed => "Not assessed",
    }
}
/// Four-bar impact meter; `labeled` adds the visible impact name.
#[component]
pub(crate) fn ImpactMeter(impact: Option<Impact>, labeled: bool) -> Element {
    let label = impact_label(impact);
    let level = 4_u8.saturating_sub(u8::from(impact.unwrap_or(Impact::NotAssessed)));
    rsx! {
        span { class: "planning-impact", "data-level": "{level}", title: "Impact: {label}",
            span { class: "planning-impact-bars", "aria-hidden": "true", i {} i {} i {} i {} }
            if labeled { span { class: "planning-impact-label", "{label}" } } else { span { class: "planning-caution-detail", "Impact: {label}" } }
        }
    }
}
/// Declared and effective plan status when the phases contradict the declaration.
pub(crate) fn mismatch(plan: &Plan) -> Option<(Status, Status)> {
    plan.frontmatter
        .status
        .zip(plan.effective_status)
        .filter(|(declared, effective)| declared != effective)
}
/// One phase as a Phase Tracker card or list row. Overview reuses it for bookmarked phases with `bookmarked` set: the
/// card then opens the phase in the Phase Tracker instead of expanding, and keeps only its bookmark button.
#[component]
pub(crate) fn PhaseCard(
    plan: Plan,
    bookmarked: bool,
    phase: Phase,
    details: Details,
    gaps: Vec<Gap>,
    /// Opacity in percent from the plan's latest update; nothing while older phases do not fade.
    opacity: Option<i64>,
    selected: bool,
    board: bool,
    compact: bool,
    top: Option<usize>,
    wiki: Option<usize>,
) -> Element {
    let impact = plan.frontmatter.impact;
    let priority = top.map(|rank| format!(" · Top priority #{rank}")).unwrap_or_default();
    let summary = format!(
        "{} {} · {} · Impact: {}{}",
        phase.id,
        phase.title,
        status_label(phase.status),
        impact_label(impact),
        priority
    );
    let medal = top.filter(|rank| bookmarked && *rank <= HIGHLIGHTED_PLANS).map(|rank| rank.to_string());
    let detail_plan = plan.clone();
    let detail_phase = phase.id.to_string();
    let detail_line = phase.line;
    let workspace = use_context::<Signal<acorn_web::session::Workspace>>();
    let drawer = use_context::<Signal<Option<Detail>>>();
    let reference = format!("{}/{}:{} {} {}", plan.root, plan.path, phase.line, phase.id, phase.title);
    let caution = gaps.iter().map(|gap| gap.label()).collect::<Vec<_>>().join(" · ");
    let nav = use_navigator();
    let plan_id = plan.id.to_string();
    let phase_id = phase.id.to_string();
    let target = (plan_id.clone(), phase_id.clone());
    let hours = estimate(&plan, &phase);
    let plan_status = status(&plan);
    let conflict = mismatch(&plan);
    let facts = [
        ("Write set", details.write_set.clone()),
        ("Lock", details.lock.clone()),
        ("Prerequisites", details.prerequisites.clone()),
        ("Validation", details.validation.clone()),
        ("Handoff", details.handoff.clone()),
    ];
    rsx! {
        li { class: if selected { "planning-phase-card selected" } else { "planning-phase-card" }, "data-items": if compact { "list" } else { "card" }, "data-bookmark": bookmarked, "data-top": medal, id: "planning-phase-{plan_id}-{phase_id}", "data-status": "{phase.status}", "data-wiki": wiki.map(|index| index.to_string()), style: opacity.map(|opacity| format!("--plan-opacity:{opacity}%")),
            button { r#type: "button", class: "planning-phase-open", "aria-expanded": (!bookmarked).then_some(selected), title: bookmarked.then_some("Show this phase in the Phase Tracker"), onclick: move |_| {
                    let (pplan, pphase) = if selected { (String::new(), String::new()) } else { target.clone() };
                    // The router scrolls to the top on every push; expanding a card keeps the reader's place.
                    let (x, y) = script::page_scroll();
                    nav.push(Route::from(super::PlanningQuery { ptab: TabType::Phases.name().into(), pplan, pphase }));
                    // A bookmark leaves Overview for the Phase Tracker, so it starts at the top like any other page change.
                    if !bookmarked { script::restore_scroll(x, y); }
                },
                if compact {
                    span { class: "planning-phase-head planning-phase-row", title: "{summary}",
                        PriorityMark { top }
                        ImpactMeter { impact, labeled: false }
                        strong { "{phase.id}" }
                        span { class: "planning-phase-title", "{phase.title}" }
                        if !gaps.is_empty() { span { class: "planning-caution-mark", title: "{caution}", Icon { name: "alert" } span { class: "planning-caution-detail", "Caution: {caution}" } } }
                    }
                } else {
                    span { class: "planning-phase-head",
                        PriorityMark { top }
                        ImpactMeter { impact, labeled: false }
                        strong { "{phase.id}" }
                        span { class: "planning-phase-name", "{phase.title}" }
                        if !board { span { class: "catalog-activity-status", "data-status": "{phase.status}", "{status_label(phase.status)}" } }
                    }
                    span { class: "planning-phase-meta",
                        span { "{plan.title()}" }
                        if let Some(value) = plan_status { span { "Plan {status_label(value)}" } }
                        match hours { Some(value) => rsx! { span { "{value} h" } }, None => rsx! {} }
                        if !phase.status_declared { span { "Status from plan" } }
                    }
                    if let Some((declared, effective)) = conflict { span { class: "planning-plan-warnings", Icon { name: "alert" } "Plan declared {status_label(declared)}; phases show {status_label(effective)}" } }
                    if !gaps.is_empty() {
                        span { class: "planning-caution", title: "{caution}", Icon { name: "alert" } "Caution" span { class: "planning-caution-detail", ": {caution}" } }
                    }
                }
            }
            if selected {
                div { class: "planning-phase-details",
                    if compact {
                        span { class: "planning-phase-name", "{phase.title}" }
                        span { class: "planning-phase-meta",
                            span { "{plan.title()}" }
                            if let Some(value) = plan_status { span { "Plan {status_label(value)}" } }
                            match hours { Some(value) => rsx! { span { "{value} h" } }, None => rsx! {} }
                            span { "Impact: {impact_label(impact)}" }
                        }
                        if let Some((declared, effective)) = conflict { span { class: "planning-plan-warnings", Icon { name: "alert" } "Plan declared {status_label(declared)}; phases show {status_label(effective)}" } }
                    }
                    dl { class: "planning-facts",
                        for (label, value) in facts.into_iter().filter_map(|(label, value)| value.map(|value| (label, value))) { dt { "{label}" } dd { "{value}" } }
                        dt { "Source" } dd { code { "{plan.root}/{plan.path}:{phase.line}" } }
                    }
                }
            }
            // Card items keep their actions while collapsed; compact list rows show them only when expanded.
            if bookmarked {
                div { class: "planning-phase-actions",
                    BookmarkToggle { bookmark: Bookmark::phase(&plan_id, &phase_id), label: format!("{} {}", phase.id, phase.title) }
                }
            } else if selected || !compact {
                div { class: "planning-phase-actions",
                    button { r#type: "button", class: "copy-code editor-icon-action", title: "Open this phase in plan details", "aria-label": "Open this phase in plan details", "aria-haspopup": "dialog",
                        onclick: move |event: MouseEvent| { event.stop_propagation(); details::open(drawer, Detail::plan(&detail_plan, &workspace.peek())); script::focus_plan_phase(&detail_phase, detail_line); },
                        Icon { name: "planning" }
                    }
                    BookmarkToggle { bookmark: Bookmark::phase(&plan_id, &phase_id), label: format!("{} {}", phase.id, phase.title) }
                    CopyButton { text: reference.clone(), label: "Copy phase reference", icon_only: true }
                }
            }
        }
    }
}
/// Phase Tracker tab; `plan` and `phase` are the deep-linked selection.
#[component]
pub(crate) fn Phases(plan: String, phase: String) -> Element {
    let planning = use_shown_planning();
    let scope = use_context::<WikiScope>();
    let mut items = use_signal(ItemStyle::default);
    let mut layout = use_signal(Layout::default);
    let settings = PageSection::PlanningPhases.use_settings();
    let mut attention = settings.use_value("attention", false);
    let mut faded = settings.use_value("faded", false);
    let mut impact = settings.use_value("impact", None::<Impact>);
    let (mut query, mut search_options) = settings.use_search();
    let mut status_filter = settings.use_value("status", None::<Status>);
    let mut tags = use_signal(BTreeSet::<String>::new);
    let tag_settings = TagSettings::use_saved(PageSection::PhaseTags);
    let mut sort = use_signal(PhaseSort::default);
    let mut descending = use_signal(|| false);
    let projection = planning();
    let portfolio = &projection.portfolio;
    let all = cards(portfolio);
    let filter = Filter {
        attention: attention(),
        impact: impact(),
        match_all: (tag_settings.match_all)(),
        options: search_options(),
        query: query(),
        status: status_filter(),
        tags: tags(),
    };
    let matched = filter.apply(&all);
    let ordered = matched.as_ref().map(|cards| arrange(cards, sort(), descending())).unwrap_or_default();
    let tag_counts = session::distribution(all.iter().flat_map(|card| card.plan.tags()).map(str::to_owned));
    let tag_colors = tag_palette(tag_counts.keys().map(String::as_str));
    let status_choices = core::iter::once((String::new(), "All".to_owned(), ""))
        .chain(
            Status::iter()
                .filter(|value| value.is_phase())
                .map(|value| (value.to_string(), status_label(value).to_owned(), "")),
        )
        .collect::<Vec<_>>();
    let status_widths = status_choices.iter().map(|(_, label, _)| choice_width(label)).collect::<Vec<_>>();
    let impact_choices = impact_choices();
    let impact_widths = impact_choices.iter().map(|(_, label, _)| choice_width(label)).collect::<Vec<_>>();
    let coordination = epics(portfolio);
    let plan_count = portfolio.plans.iter().filter(|plan| plan.is_executable()).count();
    let is_selected = |card: &Card<'_>| card.plan.id.as_str() == plan && card.phase.id.as_str() == phase;
    let known = phase.is_empty() || all.iter().any(is_selected);
    let hidden = known && !phase.is_empty() && !ordered.iter().any(is_selected);
    // A phase has no date of its own, so it takes its plan's. Ages span every remaining phase, so filtering does not change them.
    let recency = Recency::new(all.iter().map(|card| card.plan)).filter(|_| faded());
    let roots = scope.palette();
    let card_view = |card: &Card<'_>, board: bool| {
        rsx! { PhaseCard { key: "{card.plan.id}-{card.phase.id}-{card.phase.line}", bookmarked: false, plan: card.plan.clone(), phase: card.phase.clone(), details: card.details.clone(), gaps: gaps(card), opacity: recency.map(|recency| recency.opacity(card.plan)), selected: is_selected(card), board, compact: items() == ItemStyle::List, top: card.top, wiki: card.plan.wiki_color(&roots, WIKI_COLORS) } }
    };
    rsx! {
        if portfolio.plans.is_empty() {
            super::EmptyPlanning { icon: "list" }
        } else {
            SettingsSection { settings, class: "tool-settings planning-settings", resettable: false,
                div { class: "options",
                    SearchField { label: "Filter phases", placeholder: "Phase IDs, titles, plans, paths, tags or packages…", query, options: search_options, error: matched.as_ref().err().cloned() }
                    ChoiceField { label: "Status", value: status_filter().map(|value| value.to_string()).unwrap_or_default(), choices: status_choices, width: 96, widths: status_widths, page: 4, onchange: move |value: String| status_filter.set(parse_choice(&value)) }
                    div { class: "planning-filter-pair",
                        ChoiceField { label: "Impact", value: impact().map(|value| value.to_string()).unwrap_or_default(), choices: impact_choices, width: 80, widths: impact_widths, onchange: move |value: String| impact.set(parse_choice(&value)) }
                        div { class: "planning-toggles planning-attention", title: "Phases with no estimate, integration lock or write set",
                            ToggleField { label: "Needs attention", checked: attention(), disabled: false, onchange: move |value: bool| attention.set(value) }
                        }
                        div { class: "planning-toggles planning-attention", title: "Fade phases by how long ago their plan was updated",
                            ToggleField { label: "Fade older phases", checked: faded(), disabled: false, onchange: move |value: bool| faded.set(value) }
                        }
                    }
                    div { class: "actions",
                        button { r#type: "button", onclick: move |_| { query.set(String::new()); search_options.set(SearchOptions::default()); status_filter.set(None); impact.set(None); tags.set(BTreeSet::new()); attention.set(false); faded.set(false); layout.set(Layout::default()); items.set(ItemStyle::default()); sort.set(PhaseSort::default()); descending.set(false); }, Icon { name: "reset" } "Reset" }
                    }
                }
            }
            TagFilter { settings: tag_settings, counts: tag_counts, colors: tag_colors, tags, noun: "phases", unit: "tags", placeholder: "Filter tags", empty: "No tags in loaded plans" }
            div { class: "catalog-toolbar planning-toolbar",
                p { role: "status", class: "planning-count", if ordered.len() != all.len() { "{ordered.len()} of " } "{all.len()} remaining {noun(all.len(), \"phase\", \"phases\")} in {plan_count} {noun(plan_count, \"plan\", \"plans\")}" }
                div { class: "actions catalog-view-controls",
                    div { class: "catalog-layout", role: "group", "aria-label": "Phase layout",
                        for choice in Layout::iter() {
                            button { r#type: "button", "aria-label": choice.label(), title: choice.title(), "aria-pressed": layout() == choice, onclick: move |_| layout.set(choice), Icon { name: choice.icon() } }
                        }
                    }
                    div { class: "catalog-layout", role: "group", "aria-label": "Phase display",
                        for choice in ItemStyle::iter().rev() {
                            button { r#type: "button", "aria-label": choice.label(), title: choice.title(), "aria-pressed": items() == choice, onclick: move |_| items.set(choice), Icon { name: choice.icon() } }
                        }
                    }
                    div { class: "catalog-sort", role: "group", "aria-label": "Sort phases",
                        for choice in PhaseSort::iter() {
                            button { r#type: "button", "aria-label": "Sort by {choice.label()}", title: "Sort by {choice.label()}", "aria-pressed": sort() == choice, onclick: move |_| { sort.set(choice); descending.set(false); }, Icon { name: choice.icon() } }
                        }
                        button { r#type: "button", "aria-label": "Descending order", title: "Descending order", "aria-pressed": descending(), onclick: move |_| descending.toggle(),
                            if descending() { Icon { name: "sort-desc" } } else { Icon { name: "sort-asc" } }
                        }
                    }
                }
            }
            if !known { p { role: "status", class: "status", "The linked phase is not among the remaining phases." } }
            if hidden { p { role: "status", class: "status", "The current filters hide the linked phase {phase}. Reset them in Settings to show it." } }
            details { class: "planning-group planning-epic-group planning-epics", "aria-label": "Epic coordination: {coordination.len()} {noun(coordination.len(), \"Epic\", \"Epics\")}",
                summary { title: "Show or hide Epic coordination",
                    h3 { span { class: "planning-group-name", "Epic coordination" } span { class: "planning-column-count", "{coordination.len()}" } }
                }
                if coordination.is_empty() { p { class: "small muted", "No coordination Epics." } }
                ul {
                    for (epic, children) in coordination.iter() {
                        li { key: "{epic.id}", class: "planning-epic",
                            ImpactMeter { impact: epic.frontmatter.impact, labeled: true }
                            " "
                            OpenPlanDetail { id: epic.id.to_string(), class: "", title: "Open Epic details", strong { "{epic.title()}" } }
                            if let Some(value) = status(epic) { " · {status_label(value)}" }
                            " · {children.len()} child {noun(children.len(), \"plan\", \"plans\")}"
                            if !children.is_empty() { ul { for child in children { li { key: "{child.id}", "{child.title()}" if let Some(value) = status(child) { " · {status_label(value)}" } } } } }
                        }
                    }
                }
            }
            if all.is_empty() { p { class: "muted", "No remaining executable phases." } }
            else if ordered.is_empty() { p { class: "muted", "No phases match the current Settings." } }
            else if layout() == Layout::Board {
                div { class: "planning-board",
                    for (column, members) in columns(&ordered) {
                        details { key: "{column}", class: "planning-column", open: true, "data-status": "{column}", "aria-label": "{status_label(column)}: {members.len()} {noun(members.len(), \"phase\", \"phases\")}",
                            summary { title: "Show or hide {status_label(column)}",
                                h3 { span { class: "planning-column-name", "{status_label(column)}" } span { class: "planning-column-count", "{members.len()}" } }
                            }
                            if members.is_empty() { p { class: "small muted", "None" } }
                            ol { class: "planning-phase-cards", for card in members.iter() { {card_view(card, true)} } }
                        }
                    }
                }
            } else {
                ol { class: "planning-phase-cards planning-phase-list-view", "aria-label": "Remaining phases", for card in ordered.iter() { {card_view(card, false)} } }
            }
        }
    }
}
/// Medal-coloured flag for a phase whose plan holds a top-priority rank; nothing otherwise.
#[component]
fn PriorityMark(top: Option<usize>) -> Element {
    match top {
        | Some(rank) => rsx! {
            span { class: "planning-priority", "data-top": "{rank}", title: "Top priority #{rank}",
                Icon { name: "flag" }
                span { class: "planning-caution-detail", "Top priority #{rank}" }
            }
        },
        | None => rsx! {},
    }
}
fn unfenced(body: &str) -> Vec<&str> {
    body.lines()
        .scan(false, |fenced, line| {
            let marker = line.trim_start().starts_with("```") || line.trim_start().starts_with("~~~");
            let inside = *fenced || marker;
            if marker {
                *fenced = !*fenced;
            }
            Some((inside, line))
        })
        .filter_map(|(inside, line)| (!inside).then_some(line))
        .collect()
}
