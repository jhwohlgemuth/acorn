use crate::details::DiagnosticButton;
use crate::geospatial_page::RorMapButton;
use crate::identifier_lookup::{IdentifierLinks, IdentifierLookup, Lookup};
use crate::page_settings::{PageSection, SectionSettings, SettingsSection};
use crate::script;
use crate::syntax::{Code, CodeBlock, CopyButton};
use crate::ui::{Icon, ResultTree, Route, ToolSessions};
use acorn_analysis::{CheckCategory, CheckSeverity};
use acorn_core::big_o::{Exponent, Expression, LatexExpression, Term};
use acorn_schema::pid::{Identifier, PID};
use acorn_schema::structured_data::ANY_STANDARD;
use acorn_web::search::ui::SearchField;
use acorn_web::{
    operations::Tool,
    presentation::{self, items, text, DiagnosticList, DiagnosticSort},
    search::{SearchOptions, SearchPattern},
};
use alloc::collections::{BTreeMap, BTreeSet};
use alloc::rc::Rc;
use case::CaseExt;
use dioxus::prelude::*;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use strum::IntoEnumIterator;

#[derive(Clone, Copy, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "kebab-case")]
enum IdentifierSort {
    Original,
    Type,
    Value,
}
#[derive(Clone, Copy, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "kebab-case")]
enum PatchSort {
    Original,
    Operation,
    Path,
}
#[derive(Clone, Copy, Debug, PartialEq)]
struct ComplexitySample {
    n: u32,
    left: f64,
    right: f64,
}
/// How people filter and order the findings of one result, saved with that result.
#[derive(Clone, Copy, PartialEq)]
struct ResultFilter {
    descending: Signal<bool>,
    /// Severities left out of the list.
    hidden: Signal<BTreeSet<String>>,
    query: Signal<String>,
    search_options: Signal<SearchOptions>,
    settings: SectionSettings,
    sort: Signal<DiagnosticSort>,
}
impl ResultFilter {
    /// What the query looks for, or why it is not a valid regular expression.
    fn pattern(self) -> Result<SearchPattern, String> {
        SearchPattern::with_options(&self.query.read(), (self.search_options)())
    }
    /// The saved filter of `tool`, sorted by `sort` until people choose otherwise.
    fn use_saved(tool: Tool, sort: DiagnosticSort) -> Self {
        let settings = PageSection::Results(tool).use_settings();
        let (query, search_options) = settings.use_search();
        Self {
            descending: settings.use_value("descending", false),
            hidden: settings.use_value("hidden", default_hidden_severities()),
            query,
            search_options,
            settings,
            sort: settings.use_value("sort", sort),
        }
    }
    /// The `findings` to list. Nothing matches without a `pattern`.
    fn visible<'a>(self, findings: &'a [Value], pattern: Option<&SearchPattern>, severity: impl Fn(&Value) -> CheckSeverity) -> Vec<&'a Value> {
        let hidden = self.hidden.read();
        let shows = |finding: &Value| {
            let selected = !hidden.contains(&severity(finding).to_string());
            selected && pattern.is_some_and(|pattern| matches_query(finding, pattern))
        };
        visible_items(findings, shows).into_iter().map(|(_, finding)| finding).collect()
    }
}
fn chart_x(index: usize, count: usize) -> f64 {
    46.0 + 454.0 * index as f64 / count.saturating_sub(1).max(1) as f64
}
#[component]
fn Complexity(value: Value) -> Element {
    let dominance = text(&value, "dominance");
    let explanation = match dominance {
        | "left" => "The left expression grows faster asymptotically.",
        | "right" => "The right expression grows faster asymptotically.",
        | "equivalent" => "Both expressions have equivalent asymptotic growth.",
        | "incomparable" => "Independent growth directions prevent a single ordering.",
        | _ => "The available assumptions do not prove an ordering.",
    };
    let left = text(&value, "left").to_owned();
    let right = text(&value, "right").to_owned();
    let left_latex = latex_notation(&left).unwrap_or_else(|| left.clone());
    let right_latex = latex_notation(&right).unwrap_or_else(|| right.clone());
    let assumptions = value.get("assumptions").unwrap_or(&Value::Null);
    let samples = complexity_samples(&left, &right, assumptions);
    rsx! {
        section { class: "complexity-verdict", "data-dominance": dominance,
            span { class: "complexity-verdict-label", "{presentation::label(dominance)}" }
            h3 { "{explanation}" }
            p { class: "small muted", "A symbolic comparison under the applied assumptions." }
        }
        div { class: "complexity-expressions",
            article { class: "complexity-expression", "data-side": "left", span { class: "complexity-expression-label", "Left" } CopyButton { text: left_latex, label: "Copy left expression as LaTeX", icon_only: true } MathExpression { notation: left.clone() } }
            span { class: "complexity-versus", "aria-hidden": "true", "vs" }
            article { class: "complexity-expression", "data-side": "right", span { class: "complexity-expression-label", "Right" } CopyButton { text: right_latex, label: "Copy right expression as LaTeX", icon_only: true } MathExpression { notation: right.clone() } }
        }
        if let Some(samples) = samples {
            {let maximum = samples.iter().flat_map(|sample| [sample.left, sample.right]).map(f64::ln_1p).fold(0.0_f64, f64::max);
            let maximum_n = samples.last().map_or(1, |sample| sample.n);
            let left_path = complexity_path(&samples, maximum, |sample| sample.left);
            let right_path = complexity_path(&samples, maximum, |sample| sample.right); rsx! {
                section { class: "complexity-graph",
                    div { class: "complexity-graph-heading", h3 { "Projected growth curves" } div { class: "complexity-legend", span { "data-side": "left", "Left" } span { "data-side": "right", "Right" } } }
                    svg { class: "growth-chart", view_box: "0 0 520 220", role: "img", "aria-label": "Projected growth curves for the submitted left and right expressions. Sample values are listed below.",
                        for y in [30, 70, 110, 150, 190] { line { x1: "46", y1: "{y}", x2: "500", y2: "{y}", class: "chart-grid" } }
                        line { x1: "46", y1: "20", x2: "46", y2: "190", class: "chart-axis" }
                        line { x1: "46", y1: "190", x2: "500", y2: "190", class: "chart-axis" }
                        path { d: left_path, class: "complexity-line", "data-side": "left" }
                        path { d: right_path, class: "complexity-line", "data-side": "right" }
                        text { x: "12", y: "24", class: "chart-label", "value" }
                        text { x: "490", y: "212", class: "chart-label", "n" }
                        for (index, sample) in samples.iter().enumerate() { if index % 2 == 0 || index + 1 == samples.len() { text { x: "{chart_x(index, samples.len())}", y: "208", class: "chart-tick", "{sample.n}" } } }
                    }
                    p { class: "small muted", "Zoomed-out view from n = 1 to {maximum_n} with logarithmic x and y axes · growing symbols use n · fixed symbols use 2 · shrinking symbols use 1/n. Curves illustrate finite samples; the symbolic result above remains authoritative." }
                    details { summary { "View sampled values" }
                        table { caption { "Projected values for submitted expressions" } thead { tr { th { scope: "col", "n" } th { scope: "col", "data-side": "left", "Left" } th { scope: "col", "data-side": "right", "Right" } } } tbody { for sample in samples { tr { td { "{sample.n}" } td { "{format_sample(sample.left)}" } td { "{format_sample(sample.right)}" } } } } }
                    }
                }
            }}
        } else {
            p { class: "complexity-graph-unavailable small muted", "A numeric curve is unavailable for one or more symbolic terms. The asymptotic comparison above is still valid." }
        }
        details { summary { "Applied assumptions" } ResultTree { value: assumptions.clone(), depth: 0 } }
    }
}
fn complexity_path(samples: &[ComplexitySample], maximum: f64, value: impl Fn(&ComplexitySample) -> f64) -> String {
    samples
        .iter()
        .enumerate()
        .map(|(index, sample)| {
            let x = chart_x(index, samples.len());
            let y = 190.0 - 160.0 * value(sample).ln_1p() / maximum.max(f64::EPSILON);
            format!("{}{x:.1},{y:.1}", if index == 0 { "M" } else { "L" })
        })
        .collect()
}
fn complexity_samples(left: &str, right: &str, assumptions: &Value) -> Option<Vec<ComplexitySample>> {
    Expression::parse(left).ok().zip(Expression::parse(right).ok()).and_then(|(left, right)| {
        let samples = [1_u32, 2, 4, 8, 16, 32, 64, 128, 256, 512, 1024, 2048, 4096]
            .into_iter()
            .map_while(|n| {
                evaluate_complexity(left.root(), f64::from(n), assumptions)
                    .zip(evaluate_complexity(right.root(), f64::from(n), assumptions))
                    .and_then(|(left, right)| (left.is_finite() && right.is_finite()).then_some(ComplexitySample { n, left, right }))
            })
            .collect::<Vec<_>>();
        (samples.len() >= 2).then_some(samples)
    })
}
#[component]
fn ComplexityPair(index: usize, value: Value) -> Element {
    let number = index.saturating_add(1);
    let left = text(&value, "left").to_owned();
    let right = text(&value, "right").to_owned();
    rsx! {
        details { class: "complexity-pair", open: index == 0,
            summary { span { class: "complexity-pair-summary", strong { "Pair {number}" } span { "aria-hidden": "true", "·" } MathExpression { notation: left } span { class: "complexity-pair-versus", "vs" } MathExpression { notation: right } } }
            div { class: "complexity-pair-content", Complexity { value } }
        }
    }
}
#[component]
fn ComplexityResults(value: Value) -> Element {
    let comparisons = items(&value, "comparisons");
    rsx! {
        if value.get("comparisons").and_then(Value::as_array).is_some() {
            p { class: "small muted", "Compared {comparisons.len()} pairs in reading order." }
            div { class: "complexity-batch",
                for (index, comparison) in comparisons.iter().enumerate() {
                    ComplexityPair { index, value: comparison.clone() }
                }
            }
        } else { Complexity { value: value.clone() } }
    }
}
/// Severities hidden until the user opts in: only errors and warnings show by default.
fn default_hidden_severities() -> BTreeSet<String> {
    [CheckSeverity::Info, CheckSeverity::Suggestion].iter().map(ToString::to_string).collect()
}
#[component]
fn DiagnosticSortControls(mut sort: Signal<DiagnosticSort>, mut descending: Signal<bool>, list: DiagnosticList) -> Element {
    let field_label = if list == DiagnosticList::Fair { "Indicator" } else { "Field" };
    let rule_label = match list {
        | DiagnosticList::Crosswalk => "Loss type",
        | DiagnosticList::Fair => "State",
        | DiagnosticList::Validation => "Rule",
    };
    let direction = match (sort(), descending()) {
        | (DiagnosticSort::Severity, false) => "Highest first",
        | (DiagnosticSort::Severity, true) => "Lowest first",
        | (_, false) => "A–Z",
        | (_, true) => "Z–A",
    };
    rsx! {
        div { class: "diagnostic-sort", role: "group", "aria-label": "Sort diagnostics",
            span { class: "muted", "Sort" }
            for (order, label, icon) in [(DiagnosticSort::Original, "Original", "filecheck"), (DiagnosticSort::Severity, "Severity", "alert"), (DiagnosticSort::Field, field_label, "code"), (DiagnosticSort::Rule, rule_label, "book")] {
                if order != DiagnosticSort::Severity || list != DiagnosticList::Crosswalk {
                    button { r#type: "button", "aria-pressed": sort() == order,
                        onclick: move |_| { sort.set(order); descending.set(false); },
                        Icon { name: icon } "{label}"
                    }
                }
            }
            button { r#type: "button", class: "sort-direction", disabled: sort() == DiagnosticSort::Original,
                "aria-label": "Sort direction: {direction}", title: "Reverse sort direction",
                onclick: move |_| { let next = !descending(); descending.set(next); },
                span { "aria-hidden": "true", if descending() { "↓" } else { "↑" } } "{direction}"
            }
        }
    }
}
#[component]
fn Difference(value: Value) -> Element {
    let settings = PageSection::Results(Tool::Diff).use_settings();
    let mut hidden = settings.use_value("hidden", BTreeSet::<String>::new());
    let mut sort = settings.use_value("sort", PatchSort::Original);
    let mut descending = settings.use_value("descending", false);
    let operations = items(&value, "operations");
    let diff = text(&value, "diff");
    let (added, removed) = presentation::diff_counts(diff);
    let kinds = operations
        .iter()
        .map(|operation| text(operation, "op").to_owned())
        .collect::<BTreeSet<_>>();
    let mut visible = visible_items(operations, |operation| !hidden.read().contains(text(operation, "op")));
    visible.sort_by(|(left_index, left), (right_index, right)| {
        let order = match sort() {
            | PatchSort::Original => left_index.cmp(right_index),
            | PatchSort::Operation => text(left, "op").cmp(text(right, "op")),
            | PatchSort::Path => text(left, "path").cmp(text(right, "path")),
        };
        order.then_with(|| left_index.cmp(right_index))
    });
    if descending() && sort() != PatchSort::Original {
        visible.reverse();
    }
    let all_selected = visible.len() == operations.len();
    let all_kinds = kinds.clone();
    rsx! {
        p { class: "status", if value.get("changed").unwrap_or(&Value::Null) == true { "Changes found" } else { "Documents are equal" } }
        div { class: "comparison-flow", span { "Before" } span { "→" } span { "After" } }
        if text(&value, "mode") == "unified" {
            p { "{added} added lines · {removed} removed lines" }
            CodeBlock { text: diff.to_owned(), language: "diff", label: "Copy diff" }
        } else {
            p { "{operations.len()} JSON Patch operations" }
            if has_settings(operations) {
                SettingsSection { settings, class: "result-settings",
                div { class: "result-controls",
                    div { class: "result-filters", role: "group", "aria-label": "Filter JSON Patch operations",
                        button { r#type: "button", "aria-pressed": all_selected,
                            title: if all_selected { "Hide all operation types" } else { "Show all operation types" },
                            onclick: move |_| hidden.set(if all_selected { all_kinds.clone() } else { BTreeSet::new() }),
                            "All" span { class: "filter-count", "{operations.len()}" }
                        }
                        for kind in kinds {
                            {let count = operations.iter().filter(|operation| text(operation, "op") == kind).count(); rsx! {
                                button { r#type: "button", class: "patch-filter", "data-operation": kind.clone(), "aria-pressed": !hidden.read().contains(&kind),
                                    onclick: move |_| {
                                        let next = hidden().symmetric_difference(&BTreeSet::from([kind.clone()])).cloned().collect();
                                        hidden.set(next);
                                    },
                                    "{kind}" span { class: "filter-count", "{count}" }
                                }
                            }}
                        }
                    }
                    div { class: "result-sort", role: "group", "aria-label": "Sort JSON Patch operations",
                        span { class: "muted", "Sort" }
                        for (order, label) in [(PatchSort::Original, "Original"), (PatchSort::Operation, "Operation"), (PatchSort::Path, "Path")] {
                            button { r#type: "button", "aria-pressed": sort() == order, onclick: move |_| { sort.set(order); descending.set(false); }, "{label}" }
                        }
                        button { r#type: "button", class: "sort-direction", disabled: sort() == PatchSort::Original,
                            "aria-label": if descending() { "Sort ascending" } else { "Sort descending" }, title: "Reverse sort direction",
                            onclick: move |_| descending.toggle(), span { "aria-hidden": "true", if descending() { "↓" } else { "↑" } }
                        }
                    }
                }
                }
                p { class: "small muted result-summary", role: "status", "Showing {visible.len()} of {operations.len()} operations" }
            }
            if visible.is_empty() { p { class: "muted small", "No operation types selected. Choose a type or All to show results." } }
            ol { class: "patch-operations",
                for (index, operation) in visible { PatchOperation { index, operation: (*operation).clone() } }
            }
        }
    }
}
/// Identifiers that the Portfolio's Discover action found, under the activity or file that each came from.
#[component]
pub(crate) fn DiscoveredFiles(files: Vec<(String, Value)>, titles: BTreeMap<String, String>) -> Element {
    let count = files.iter().map(|(_, value)| items(value, "identifiers").len()).sum::<usize>();
    rsx! {
        details { class: "batch-discovered", open: true,
            summary { "Discovered identifiers" span { class: "section-card-meta", "{count}" } }
            div { class: "batch-files",
                for (path, value) in files {
                    {let title = titles.get(&path).filter(|title| !title.is_empty()).cloned();
                    let mut identifiers = items(&value, "identifiers").to_vec();
                    identifiers.sort_by(|left, right| text(left, "kind").cmp(text(right, "kind")));
                    let noun = if identifiers.len() == 1 { "identifier" } else { "identifiers" };
                    rsx! {
                        section { key: "{path}", class: "batch-file", "aria-label": title.clone().unwrap_or_else(|| path.clone()),
                            header {
                                h3 { if let Some(title) = &title { "{title}" } else { code { "{path}" } } }
                                span { class: "small muted", "{identifiers.len()} {noun}" }
                                if title.is_some() { code { class: "batch-file-path", "{path}" } }
                            }
                            ul { class: "batch-identifiers",
                                for identifier in identifiers {
                                    {let normalized = text(&identifier, "normalized").to_owned();
                                    rsx! {
                                        li { class: "identifier-row",
                                            PidBadge { kind: text(&identifier, "kind").to_owned() }
                                            code { class: "syntax language-identifier", "{normalized}" }
                                            CopyButton { text: normalized.clone(), label: "Copy identifier", icon_only: true }
                                            InspectButton { identifier: normalized }
                                        }
                                    }}
                                }
                            }
                        }
                    }}
                }
            }
        }
    }
}
#[component]
fn Discovery(value: Value, source: Option<Rc<String>>) -> Element {
    let settings = PageSection::Results(Tool::Discover).use_settings();
    let mut hidden = settings.use_value("hidden", BTreeSet::<String>::new());
    let mut sort = settings.use_value("sort", IdentifierSort::Original);
    let mut descending = settings.use_value("descending", false);
    let identifiers = items(&value, "identifiers").iter().take(100).collect::<Vec<_>>();
    let ambiguous = items(&value, "ambiguous")
        .iter()
        .take(100)
        .map(|identifier| text(identifier, "value").to_owned())
        .collect::<Vec<_>>();
    let (ambiguous_heading, ambiguous_detail) = match ambiguous.len() {
        | 1 => ("1 ambiguous ISNI or ORCiD value".to_owned(), " · it passes both checksums"),
        | count => (format!("{count} ambiguous ISNI or ORCiD values"), " · these pass both checksums"),
    };
    let ambiguous_detail = format!("{ambiguous_detail}, so the type can't be determined. Add an ISNI or ORCID label, or inspect with a chosen type.");
    let kinds = identifiers
        .iter()
        .map(|identifier| text(identifier, "kind").to_owned())
        .collect::<BTreeSet<_>>();
    let mut visible = identifiers
        .iter()
        .enumerate()
        .filter(|(_, identifier)| !hidden.read().contains(text(identifier, "kind")))
        .map(|(index, identifier)| (index, *identifier))
        .collect::<Vec<_>>();
    visible.sort_by(|(left_index, left), (right_index, right)| {
        let order = match sort() {
            | IdentifierSort::Original => left_index.cmp(right_index),
            | IdentifierSort::Type => text(left, "kind").cmp(text(right, "kind")),
            | IdentifierSort::Value => text(left, "normalized").cmp(text(right, "normalized")),
        };
        order.then_with(|| left_index.cmp(right_index))
    });
    if descending() && sort() != IdentifierSort::Original {
        visible.reverse();
    }
    let all_selected = visible.len() == identifiers.len();
    let all_state = if all_selected {
        "true"
    } else if visible.is_empty() {
        "false"
    } else {
        "mixed"
    };
    let all_kinds = kinds.clone();
    rsx! {
        p { class: "status", "{value[\"count\"]} unique identifiers · normalized and deduplicated" }
        if items(&value, "identifiers").is_empty() && ambiguous.is_empty() { p { "No supported persistent identifiers found." } }
        if !identifiers.is_empty() {
            SettingsSection { settings, class: "result-settings",
            div { class: "result-controls",
                div { class: "pid-filters result-filters", role: "group", "aria-label": "Filter identifiers by type",
                    button { r#type: "button", class: "pid-filter-all", "aria-pressed": all_state,
                        title: if all_selected { "Hide all PID types" } else { "Show all PID types" },
                        onclick: move |_| hidden.set(if all_selected { all_kinds.clone() } else { BTreeSet::new() }),
                        "All" span { class: "pid-filter-count", "{identifiers.len()}" }
                    }
                    for kind in kinds {
                        {let count = identifiers.iter().filter(|identifier| text(identifier, "kind") == kind).count(); rsx! {
                            button { r#type: "button", class: "pid-badge", "data-pid": kind.clone(), "aria-pressed": !hidden.read().contains(&kind),
                                onclick: move |_| {
                                    let next = hidden().symmetric_difference(&BTreeSet::from([kind.clone()])).cloned().collect();
                                    hidden.set(next);
                                },
                                "{kind}" span { class: "pid-filter-count", "{count}" }
                            }
                        }}
                    }
                }
                if identifiers.len() > 1 {
                    div { class: "result-sort", role: "group", "aria-label": "Sort identifiers",
                        span { class: "muted", "Sort" }
                        for (order, label) in [(IdentifierSort::Original, "Original"), (IdentifierSort::Type, "Type"), (IdentifierSort::Value, "Value")] {
                            button { r#type: "button", "aria-pressed": sort() == order, onclick: move |_| { sort.set(order); descending.set(false); }, "{label}" }
                        }
                        button { r#type: "button", class: "sort-direction", disabled: sort() == IdentifierSort::Original,
                            "aria-label": if descending() { "Sort ascending" } else { "Sort descending" }, title: "Reverse sort direction",
                            onclick: move |_| descending.toggle(), span { "aria-hidden": "true", if descending() { "↓" } else { "↑" } }
                        }
                    }
                }
            }
            }
            p { class: "small muted pid-filter-summary", role: "status", "Showing {visible.len()} of {identifiers.len()} identifiers" }
            if visible.is_empty() { p { class: "muted small", "No PID types selected. Choose a type or All to show results." } }
        }
        for (_, identifier) in visible {
            {let normalized = text(identifier, "normalized").to_owned();
            let location = source.as_ref().and_then(|source| crate::location::identifier_location(source, text(identifier, "kind"), &normalized));
            rsx! {
                div { class: "identifier-row", PidBadge { kind: text(identifier, "kind").to_owned() } span { class: "inline-code", code { class: "syntax language-identifier", "{normalized}" } CopyButton { text: normalized.clone(), label: "Copy identifier", icon_only: true } }
                    if let Some((line, character, end_line, end_character)) = location { button { class: "identifier-source", r#type: "button", "aria-label": "Show identifier in input at line {line}, character {character}", title: "Show identifier in input at line {line}, character {character}", onclick: move |_| script::reveal_diagnostic(line, character, end_line, end_character), Icon { name: "code" } } }
                    if text(identifier, "kind").eq_ignore_ascii_case("ror") { RorMapButton { identifier: normalized.clone() } }
                    InspectButton { identifier: normalized.clone() }
                }
            }}
        }
        if !ambiguous.is_empty() {
            div { class: "identifier-ambiguous", role: "group", "aria-label": "Ambiguous ISNI or ORCID values",
                p { class: "status ambiguous", role: "note", Icon { name: "help" } span { strong { "{ambiguous_heading}" } "{ambiguous_detail}" } }
                for candidate in ambiguous {
                    {let candidate = candidate.clone();
                    let location = source.as_ref().and_then(|source| crate::location::ambiguous_identifier_location(source, &candidate));
                    rsx! {
                        div { class: "identifier-row", span { class: "badge pid-badge pid-badge-ambiguous", "data-pid": "ambiguous", title: "Valid as both an ISNI and an ORCiD. Add an ISNI or ORCID label, or inspect with a chosen type.", Icon { name: "help" } "ISNI or ORCiD" } span { class: "inline-code", code { class: "syntax language-identifier", "{candidate}" } CopyButton { text: candidate.clone(), label: "Copy identifier", icon_only: true } }
                            if let Some((line, character, end_line, end_character)) = location { button { class: "identifier-source", r#type: "button", "aria-label": "Show identifier in input at line {line}, character {character}", title: "Show identifier in input at line {line}, character {character}", onclick: move |_| script::reveal_diagnostic(line, character, end_line, end_character), Icon { name: "code" } } }
                            InspectButton { identifier: candidate.clone() }
                        }
                    }}
                }
            }
        }
        if value.get("truncated").unwrap_or(&Value::Null) == true { p { class: "status invalid", "Results were truncated at the 100-identifier limit. Narrow your input to discover additional identifiers." } }
    }
}
fn evaluate_complexity(term: &Term, n: f64, assumptions: &Value) -> Option<f64> {
    match term {
        | Term::Add(terms) => terms
            .iter()
            .try_fold(0.0, |sum, term| evaluate_complexity(term, n, assumptions).map(|value| sum + value)),
        | Term::Constant(value) => Some(*value as f64),
        | Term::Divide(numerator, denominator) => evaluate_complexity(numerator, n, assumptions)
            .zip(evaluate_complexity(denominator, n, assumptions))
            .and_then(|(numerator, denominator)| (denominator > 0.0).then_some(numerator / denominator)),
        | Term::Log(argument) => evaluate_complexity(argument, n, assumptions).map(|value| value.max(1.0).ln()),
        | Term::LogBase { argument, .. } => evaluate_complexity(argument, n, assumptions).map(|value| value.max(1.0).log2()),
        | Term::Multiply(terms) => terms.iter().try_fold(1.0, |product, term| {
            evaluate_complexity(term, n, assumptions).map(|value| product * value)
        }),
        | Term::OutputWork(argument) => evaluate_complexity(argument, n, assumptions),
        | Term::Polylog(_) => None,
        | Term::Power { base, exponent } => evaluate_complexity(base, n, assumptions)
            .zip(evaluate_exponent(exponent, n, assumptions))
            .map(|(base, exponent)| base.powf(exponent)),
        | Term::Variable(name) => Some(symbol_value(name, n, assumptions)),
    }
}
fn evaluate_exponent(exponent: &Exponent, n: f64, assumptions: &Value) -> Option<f64> {
    match exponent {
        | Exponent::Integer(value) => Some(*value as f64),
        | Exponent::Rational(numerator, denominator) => Some(*numerator as f64 / *denominator as f64),
        | Exponent::Variable(name) => Some(symbol_value(name, n, assumptions)),
        | Exponent::Difference(left, right) => Some(symbol_value(left, n, assumptions) - symbol_value(right, n, assumptions)),
    }
}
#[component]
fn Fair(value: Rc<Value>, source: Option<Rc<String>>) -> Element {
    let filter = ResultFilter::use_saved(Tool::Fair, DiagnosticSort::default());
    let pattern = filter.pattern();
    let findings = items(&value, "findings");
    let counts = severity_counts(findings, presentation::finding_severity);
    let skipped_label = value
        .get("skippedChecks")
        .and_then(Value::as_array)
        .map(|items| items.iter().filter_map(Value::as_str).collect::<Vec<_>>().join(", "));
    let filtered = has_settings(findings);
    let visible = filter.visible(findings, pattern.as_ref().ok(), presentation::finding_severity);
    let (_, category_icon) = presentation::category_style(&CheckCategory::Fair);
    rsx! {
        h3 { class: "diagnostic-group-title", Icon { name: category_icon } "Local FAIR evidence" }
        for (principle, label) in [("findable", "Findable"), ("accessible", "Accessible"), ("interoperable", "Interoperable"), ("reusable", "Reusable")] {
            {let (supported, total) = presentation::fair_counts(&value, principle);
             let tone = if supported * 4 < total { "red" } else if supported * 4 < total * 3 { "yellow" } else { "green" };
             rsx! {
                div { class: "proportion", p { strong { "{label}" } span { "{supported} / {total} supported" } }
                    if total > 0 { progress { value: "{supported}", max: "{total}", "data-tone": tone, "aria-label": "{label}: {supported} of {total} applicable findings supported" } }
                    else { small { "No applicable findings" } }
                }
            }}
        }
        p { class: "small muted", "Based on supplied metadata only. Unknown evidence remains in the denominator; not-applicable findings are excluded. No identifiers are resolved." }
        if let Some(skipped) = skipped_label.filter(|label| !label.is_empty()) {
            p { class: "small muted", "Skipped: {skipped}" }
        }
        details { class: "diagnostic-group", "data-category": "fair", open: true,
            summary { class: "diagnostic-group-summary", h3 { class: "diagnostic-group-title", Icon { name: category_icon } "FAIR findings" span { class: "badge", "{findings.len()}" } } }
            if filtered { ResultSettings { filter, counts, list: DiagnosticList::Fair, error: pattern.as_ref().err().cloned() } }
            if filtered { p { class: if visible.len() == findings.len() { "small muted result-summary idle" } else { "small muted result-summary" }, role: "status", "Showing {visible.len()} of {findings.len()} findings" } }
            if visible.is_empty() { p { class: "muted small", if findings.is_empty() { "No FAIR checks were run." } else { "No findings match this filter." } } }
            ol { class: "diagnostics", role: "list", for finding in presentation::sort_diagnostics(visible, DiagnosticList::Fair, (filter.sort)(), (filter.descending)()) {
                {let (severity, tone) = presentation::severity_style(&presentation::finding_severity(finding)); rsx! {
                li { class: if source.is_some() { "diagnostic inspectable" } else { "diagnostic" }, "data-tone": tone,
                    div { class: "diagnostic-heading", Icon { name: category_icon } strong { "{text(&finding[\"indicator\"], \"id\")}" } span { class: "badge diagnostic-badge", "{severity}" } }
                    p { class: "finding-state", {text(finding, "state").replace('-', " ").to_capitalized()} }
                    p { "{text(&finding[\"indicator\"], \"description\")}" }
                    if finding["evidence"].is_string() { p { "{text(finding, \"evidence\")}" } }
                    if text(finding, "state") != "supported" { p { class: "muted", "{text(finding, \"remediation\")}" } }
                    if let Some(source) = &source { DiagnosticButton { finding: finding.clone(), source: source.clone(), checks: value.clone(), tool: Tool::Fair } }
                }}}
            } }
        }
    }
}
fn format_sample(value: f64) -> String {
    if value >= 1_000_000.0 {
        format!("{value:.2e}")
    } else if value.fract().abs() < 0.001 {
        format!("{value:.0}")
    } else {
        format!("{value:.2}")
    }
}
#[component]
fn FormatResult(
    value: Value,
    source: Option<Rc<String>>,
    undo_available: bool,
    onundo: Option<EventHandler<()>>,
    ondiff: Option<EventHandler<(String, String)>>,
) -> Element {
    let formatted = text(&value, "content").to_owned();
    let diff = source
        .as_ref()
        .map(|source| presentation::diff_text(source, &formatted, "before", "after"));
    let comparison = source.as_ref().map(|source| ((**source).clone(), formatted.clone()));
    rsx! {
        p { class: "status diagnostic-status", Icon { name: "check" } if value.get("changed").and_then(Value::as_bool) == Some(true) { "Formatted" } else { "Already formatted" } }
        details { class: "diagnostic-group format-section", open: true,
            summary { class: "diagnostic-group-summary", h3 { class: "diagnostic-group-title format-result-title", Icon { name: "code" } "Formatted " {text(&value, "format").to_uppercase()} } }
            CodeBlock { text: formatted, language: text(&value, "format").to_owned() }
        }
        details { class: "diagnostic-group format-section format-changes", open: true,
            summary { class: "diagnostic-group-summary", h3 { class: "diagnostic-group-title format-result-title", Icon { name: "diff" } "Changes" } }
            div { class: "actions", role: "group", "aria-label": "Diff actions",
                button { r#type: "button", disabled: !undo_available || onundo.is_none() || value.get("changed").and_then(Value::as_bool) != Some(true), onclick: move |_| {
                    if let Some(onundo) = onundo { onundo.call(()); }
                }, Icon { name: "reset" } "Undo" }
                button { r#type: "button", disabled: comparison.is_none() || ondiff.is_none(), onclick: move |_| {
                    if let (Some(comparison), Some(ondiff)) = (comparison.clone(), ondiff) { ondiff.call(comparison); }
                }, Icon { name: "diff" } "Open in Compare" }
            }
            match diff {
                Some(Ok(diff)) if diff.is_empty() => rsx! { p { class: "muted", "No changes from the input." } },
                Some(Ok(diff)) => rsx! { CodeBlock { text: diff, language: "diff", label: "Copy diff" } },
                Some(Err(why)) => rsx! { p { class: "muted", "Changes are not shown: {why}." } },
                None => rsx! {},
            }
        }
    }
}
/// Whether a result shows settings for `items`: only several of them have anything to filter or sort.
fn has_settings(items: &[Value]) -> bool {
    items.len() > 1
}
fn has_source_location(diagnostic: &Value) -> bool {
    diagnostic["line"]
        .as_u64()
        .zip(diagnostic["character"].as_u64())
        .is_some_and(|(line, character)| line > 0 && character > 0)
}
/// Button that opens the Inspect page with an identifier in its input.
///
/// The page detects what kind of identifier it is, since the kind chosen there last was for another one. The saved choice stays.
#[component]
fn InspectButton(identifier: String) -> Element {
    let mut session = use_context::<Signal<String>>();
    let sessions = use_context::<ToolSessions>();
    let nav = use_navigator();
    rsx! {
        button { class: "identifier-inspect", r#type: "button", "aria-label": "Inspect identifier", title: "Inspect identifier",
            onclick: move |_| { sessions.reset_settings(Tool::Inspect); session.set(identifier.clone()); nav.push(Route::Page { page: "inspect".into() }); }, Icon { name: "search" }
        }
    }
}
#[component]
fn Inspection(value: Value) -> Element {
    let lookup = use_signal(|| None::<(Identifier, Lookup)>);
    let identifier = (text(&value, "status") == "valid").then(|| Identifier {
        kind: PID::from(text(&value, "kind")),
        value: text(&value, "normalized").to_owned(),
    });
    // An answer that arrives after another identifier was inspected is not shown for it.
    let found = lookup().filter(|(asked, _)| Some(asked) == identifier.as_ref()).map(|(_, found)| found);
    let note = if found.as_ref().is_some_and(Lookup::resolves) {
        "Syntax was checked locally. The resolver confirms that this identifier is registered."
    } else {
        "Local syntax inspection only. This does not establish that the identifier exists or resolves."
    };
    rsx! {
        if let Some(identifier) = identifier {
            section { class: "identifier-card", "aria-label": "Identifier",
                header {
                    p { class: "status", "{text(&value, \"status\")} · " PidBadge { kind: text(&value, "kind").to_owned() } }
                    div { class: "identifier-value",
                        Code { text: identifier.value.clone(), language: "identifier" }
                        CopyButton { text: identifier.value.clone(), label: "Copy identifier", icon_only: true }
                        if identifier.kind == PID::ROR { RorMapButton { identifier: identifier.value.clone() } }
                    }
                }
                IdentifierLinks { identifier: identifier.clone(), found: found.clone() }
                p { class: "small muted", "{note}" }
            }
            IdentifierLookup { identifier, found, lookup }
        } else {
            p { class: "status invalid", "{text(&value, \"status\")}" if value.get("kind").is_some_and(Value::is_string) { " · " PidBadge { kind: text(&value, "kind").to_owned() } } }
            if text(&value, "status") == "ambiguous" { p { "Select an explicit identifier kind and run again." } ul { for candidate in items(&value, "candidates") { li { PidBadge { kind: candidate.as_str().unwrap_or("Unknown kind").to_owned() } } } } }
            if text(&value, "status") == "invalid" { p { "This value does not match the selected or recognized identifier syntax. Check the input and try again." } }
            p { class: "small muted", "{note}" }
        }
    }
}
/// Converts Big-O notation to LaTeX, or `None` when the notation does not parse.
fn latex_notation(notation: &str) -> Option<String> {
    Expression::parse(notation).ok().map(LatexExpression::from).map(|value| value.to_string())
}
fn matches_query(value: &Value, pattern: &SearchPattern) -> bool {
    pattern.matches(&value.to_string())
}
#[component]
fn MathExpression(notation: String) -> Element {
    let latex = latex_notation(&notation);
    rsx! {
        if let Some(latex) = latex {
            span { class: "complexity-math", "data-latex": latex, "data-notation": notation.clone(), "{notation}" }
        } else {
            code { "{notation}" }
        }
    }
}
#[component]
fn PatchOperation(index: usize, operation: Value) -> Element {
    let position = index.saturating_add(1);
    let kind = text(&operation, "op").to_owned();
    let path = text(&operation, "path").to_owned();
    let from = operation.get("from").and_then(Value::as_str).map(str::to_owned);
    let value = operation.get("value").cloned();
    rsx! {
        li { class: "patch-operation", "data-operation": kind.clone(),
            div { class: "patch-operation-heading",
                span { class: "patch-operation-index", title: "Operation {position}", "{position}" }
                strong { class: "patch-operation-kind", "{kind}" }
                code { class: "patch-operation-path", "{path}" }
            }
            if let Some(from) = from {
                div { class: "patch-operation-detail",
                    span { class: "patch-operation-label", "From" }
                    code { class: "patch-operation-path", "{from}" }
                }
            }
            if let Some(value) = value {
                div { class: "patch-operation-detail",
                    span { class: "patch-operation-label", "Value" }
                    div { class: "patch-operation-value", ResultTree { value, depth: 0 } }
                }
            }
        }
    }
}
#[component]
pub(crate) fn PidBadge(kind: String) -> Element {
    rsx! { span { class: "badge pid-badge", "data-pid": kind.to_ascii_lowercase(), "{kind}" } }
}
#[component]
fn Readability(value: Value) -> Element {
    rsx! {
        for check in items(&value, "checks") {
            {let score = check["score"].as_f64().filter(|score| score.is_finite());
            let threshold = check["threshold"].as_f64().filter(|score| score.is_finite());
            let maximum = if text(check, "metric") == "fres" || text(check, "metric") == "lix" { 100.0 } else { 30.0 };
            rsx! { section { class: "readability-result", "data-status": if score.is_none() || threshold.is_none() { "unavailable" } else if check["success"] == true { "pass" } else { "review" },
                h3 { "{presentation::label(text(check, \"metric\"))}" }
                if let (Some(score), Some(threshold)) = (score, threshold) {
                    p { class: "score", "{score:.1}" }
                    p { class: if check["success"] == true { "status" } else { "status invalid" }, if check["success"] == true { "Within the configured threshold" } else { "Review the readability of this text" } }
                    p { class: "small muted", if text(check, "metric") == "fres" { "Target: at least {threshold} · higher is easier." } else { "Target: at most {threshold} · lower is easier." } " Actual score: {score:.2}." }
                    div { class: "score-gauge", "aria-hidden": "true",
                        span { class: "score-marker", style: "left:{presentation::gauge(Some(score), maximum).unwrap_or_default()}%" }
                        span { class: "threshold-marker", style: "left:{presentation::gauge(Some(threshold), maximum).unwrap_or_default()}%" }
                    }
                    p { class: "gauge-labels small muted", span { "0" } span { "Solid: score · dashed: threshold" } span { "{maximum}" } }
                    if !(0.0..=maximum).contains(&score) { p { class: "small", "Score is outside the illustrated scale; the exact value above is retained." } }
                } else { p { class: "status invalid", "A finite score and threshold are unavailable for this text." } }
            }}}
        }
    }
}
/// Settings of a result that lists findings, with one severity button for each of `counts`.
#[component]
fn ResultSettings(
    filter: ResultFilter,
    list: DiagnosticList,
    #[props(default)] counts: Vec<(CheckSeverity, usize)>,
    #[props(default)] error: Option<String>,
) -> Element {
    let (search_label, severity_label) = match list {
        | DiagnosticList::Crosswalk => ("Filter crosswalk warnings", "Show crosswalk warnings by severity"),
        | DiagnosticList::Fair => ("Filter FAIR findings", "Show FAIR findings by severity"),
        | DiagnosticList::Validation => ("Filter diagnostics", "Show diagnostics by severity"),
    };
    rsx! {
        SettingsSection { settings: filter.settings, class: "result-settings",
            div { class: "result-controls",
                SearchField { label: search_label, visible_label: Some("Filter"), placeholder: "Search results", query: filter.query, options: filter.search_options, error, compact: true }
                if !counts.is_empty() { SeverityFilters { hidden: filter.hidden, counts, label: severity_label } }
            }
            DiagnosticSortControls { sort: filter.sort, descending: filter.descending, list }
        }
    }
}
#[component]
pub(crate) fn ResultView(
    tool: Tool,
    value: Value,
    #[props(default)] source: Option<String>,
    #[props(default)] undo_available: bool,
    #[props(default)] onundo: Option<EventHandler<()>>,
    #[props(default)] ondiff: Option<EventHandler<(String, String)>>,
) -> Element {
    let filter = ResultFilter::use_saved(Tool::Crosswalk, DiagnosticSort::Original);
    let pattern = filter.pattern();
    let mut raw = use_signal(|| false);
    // Shared once per result so diagnostic rows hold pointers instead of copies of the source and result.
    let shared = use_memo(use_reactive((&value, &source), |(value, source)| (Rc::new(value), source.map(Rc::new))));
    let artifact = use_memo(use_reactive((&tool, &value), |(tool, value)| presentation::export(tool, &value)));
    let (checks, source) = shared();
    let warnings = items(&value, "warnings");
    let filtered = has_settings(warnings);
    let first_warnings = warnings.get(..100).unwrap_or(warnings);
    let visible_warnings = filter.visible(first_warnings, pattern.as_ref().ok(), |_| CheckSeverity::Warning);
    let conversion_icon = if warnings.is_empty() { "check" } else { "alert" };
    let (crosswalk_label, crosswalk_icon) = presentation::category_style(&CheckCategory::Crosswalk);
    let (warning_label, warning_tone) = presentation::severity_style(&CheckSeverity::Warning);
    let unchanged = tool == Tool::Format && value.get("changed").and_then(Value::as_bool) != Some(true);
    rsx! {
        match tool {
            Tool::Activity | Tool::Standard => rsx! {
                // Each tool saves its own result settings, so another tool's result starts over.
                Validation { key: "{tool.slug()}", value: checks.clone(), source: source.clone(), tool }
            },
            Tool::Crosswalk => rsx! {
                p { class: if warnings.is_empty() { "status diagnostic-status" } else { "status invalid diagnostic-status" },
                    Icon { name: conversion_icon }
                    "Converted · {warnings.len()} loss warnings"
                }
                if text(&value, "source") == ANY_STANDARD { p { class: "muted small", "No metadata standard was applied or checked." } }
                if !warnings.is_empty() {
                details { class: "diagnostic-group", "data-category": "crosswalk", open: true,
                summary { class: "diagnostic-group-summary", h3 { class: "diagnostic-group-title", Icon { name: crosswalk_icon } "{crosswalk_label}" span { class: "badge", "{warnings.len()}" } } }
                if filtered { ResultSettings { filter, list: DiagnosticList::Crosswalk, error: pattern.as_ref().err().cloned() } }
                if filtered { p { class: if filter.query.read().trim().is_empty() { "small muted result-summary idle" } else { "small muted result-summary" }, role: "status", "Showing {visible_warnings.len()} of {warnings.len()} warnings" } }
                if visible_warnings.is_empty() { p { class: "muted small", "No warnings match this filter." } }
                ol { class: "diagnostics", role: "list", for warning in presentation::sort_diagnostics(visible_warnings, DiagnosticList::Crosswalk, (filter.sort)(), (filter.descending)()) {
                    li { class: if source.is_some() { "diagnostic inspectable" } else { "diagnostic" }, "data-tone": warning_tone,
                        div { class: "diagnostic-heading", Icon { name: crosswalk_icon } strong { "{text(warning, \"field\")}" } span { class: "badge diagnostic-badge", "{warning_label}" } }
                        p { "{text(warning, \"lossType\")}" }
                        if warning["details"].is_string() { p { "{text(warning, \"details\")}" } }
                        if let Some(source) = &source { DiagnosticButton { finding: warning.clone(), source: source.clone(), checks: checks.clone(), tool } }
                    }
                } }
                } }
                h3 { "Converted output" } CodeBlock { text: text(&value, "content").to_owned(), language: text(&value, "format").to_owned() }
            },
            Tool::Fair => rsx! { Fair { value: checks.clone(), source: source.clone() } },
            Tool::Readability => rsx! { Readability { value: value.clone() } },
            Tool::Diff => rsx! { Difference { value: value.clone() } },
            Tool::Discover => rsx! { Discovery { value: value.clone(), source: source.clone() } },
            Tool::Format => rsx! { FormatResult { value: value.clone(), source: source.clone(), undo_available, onundo, ondiff } },
            Tool::Inspect => rsx! { Inspection { value: value.clone() } },
            Tool::BigO => rsx! { ComplexityResults { value: value.clone() } },
        }
        div { class: "actions result-actions",
            button { disabled: unchanged, title: if unchanged { "No changes from the input" } else { "Download result" }, onclick: move |_| {
                let artifact = artifact.read();
                script::download_result(&artifact.content, &artifact.filename, artifact.mime);
            }, Icon { name: "download" } "Download result" }
        }
        p { id: "output-status", role: "status", class: "muted small" }
        details { summary { onclick: move |_| raw.toggle(), "Raw result JSON" }
            if raw() { CodeBlock { text: serde_json::to_string_pretty(&value).unwrap_or_default(), language: "json", label: "Copy JSON" } }
        }
    }
}
/// How many `findings` there are of each severity, most severe first.
fn severity_counts(findings: &[Value], severity: impl Fn(&Value) -> CheckSeverity) -> Vec<(CheckSeverity, usize)> {
    let mut counts = CheckSeverity::iter()
        .map(|level| {
            let count = findings.iter().filter(|finding| severity(finding) == level).count();
            (level, count)
        })
        .collect::<Vec<_>>();
    counts.sort_by_key(|(level, _)| u8::from(level));
    counts
}
#[component]
fn SeverityFilters(mut hidden: Signal<BTreeSet<String>>, counts: Vec<(CheckSeverity, usize)>, label: &'static str) -> Element {
    let all_hidden = counts
        .iter()
        .filter(|(_, count)| *count > 0)
        .map(|(severity, _)| severity.to_string())
        .collect::<BTreeSet<_>>();
    let all_selected = all_hidden.iter().all(|key| !hidden.read().contains(key));
    let total = counts.iter().map(|(_, count)| count).sum::<usize>();
    rsx! {
        div { class: "result-filters severity-filters", role: "group", "aria-label": label,
            span { class: "muted", "Show" }
            button { r#type: "button", "aria-pressed": all_selected,
                title: if all_selected { "Hide all severities" } else { "Show all severities" },
                onclick: move |_| hidden.set(if all_selected { all_hidden.clone() } else { BTreeSet::new() }),
                "All" span { class: "filter-count", "{total}" }
            }
            for (severity, count) in counts {
                {let key = severity.to_string();
                let name = key.to_capitalized();
                rsx! { if count > 0 { button { r#type: "button", "aria-pressed": !hidden.read().contains(&key),
                    onclick: move |_| {
                        let mut next = hidden();
                        if !next.insert(key.clone()) { next.remove(&key); }
                        hidden.set(next);
                    },
                    "{name}" span { class: "filter-count", "{count}" }
                } }} }
            }
        }
    }
}
fn symbol_value(name: &str, n: f64, assumptions: &Value) -> f64 {
    match assumptions.get(name).and_then(Value::as_str) {
        | Some("fixed-positive" | "fixed-log-base") => 2.0,
        | Some("shrinking-positive") => n.recip(),
        | _ => n,
    }
}
#[component]
fn Validation(value: Rc<Value>, source: Option<Rc<String>>, tool: Tool) -> Element {
    let filter = ResultFilter::use_saved(tool, DiagnosticSort::default());
    let pattern = filter.pattern();
    let diagnostics = items(&value, "diagnostics");
    let counts = severity_counts(diagnostics, presentation::diagnostic_severity);
    let filtered = has_settings(diagnostics);
    let visible = filter.visible(diagnostics, pattern.as_ref().ok(), presentation::diagnostic_severity);
    let displayed = visible.iter().copied().take(100).collect::<Vec<_>>();
    let groups = core::iter::once((
        String::from("document"),
        "Document checks",
        "filecheck",
        displayed
            .iter()
            .copied()
            .filter(|diagnostic| !has_source_location(diagnostic))
            .collect::<Vec<_>>(),
    ))
    .chain(presentation::diagnostic_groups(&displayed).into_iter().map(|(category, group)| {
        let (label, icon) = presentation::category_style(&category);
        (
            category.to_string(),
            label,
            icon,
            group.into_iter().filter(|diagnostic| has_source_location(diagnostic)).collect::<Vec<_>>(),
        )
    }))
    .collect::<Vec<_>>();
    let skipped_label = value
        .get("skippedChecks")
        .and_then(Value::as_array)
        .map(|items| items.iter().filter_map(Value::as_str).collect::<Vec<_>>().join(", "));
    let visible_count = visible.len();
    let valid = value.get("valid").unwrap_or(&Value::Null) == true;
    let schema_skipped = value
        .get("skippedChecks")
        .and_then(Value::as_array)
        .is_some_and(|items| items.iter().any(|item| item == "schema"));
    let status_icon = if valid { "check" } else { "alert" };
    rsx! {
        p { class: if valid { "status diagnostic-status" } else { "status invalid diagnostic-status" },
            Icon { name: status_icon }
            span { if schema_skipped { "Schema not checked" } else if valid { "Valid" } else { "Review needed" } " · {diagnostics.len()} diagnostics" }
        }
        if diagnostics.iter().any(|diagnostic| text(diagnostic, "category") == "fair") {
            p { class: "small muted", "Includes local FAIR evidence checks. Suggestions and information do not affect schema validity; identifiers are not resolved." }
        }
        if let Some(skipped) = skipped_label.filter(|label| !label.is_empty()) {
            p { class: "small muted", "Skipped: {skipped}" }
        }
        if filtered { ResultSettings { filter, counts, list: DiagnosticList::Validation, error: pattern.as_ref().err().cloned() } }
        if filtered { p { class: if visible_count == diagnostics.len() { "small muted result-summary idle" } else { "small muted result-summary" }, role: "status", "Showing {displayed.len()} of {diagnostics.len()} diagnostics" } }
        if visible_count == 0 { p { class: "muted small", if diagnostics.is_empty() { "No diagnostics from the selected checks." } else { "No diagnostics match this filter." } } }
        for (category, label, icon, group) in groups {
            {rsx! {
            if !group.is_empty() { details { key: "{category}", class: "diagnostic-group", "data-category": category.to_string(), open: true,
                summary { class: "diagnostic-group-summary",
                    h3 { class: "diagnostic-group-title", Icon { name: icon } "{label}" span { class: "badge", "{group.len()}" } }
                }
                ol { class: "diagnostics", role: "list", for diagnostic in presentation::sort_diagnostics(group, DiagnosticList::Validation, (filter.sort)(), (filter.descending)()) {
                    {let (severity, tone) = presentation::severity_style(&presentation::diagnostic_severity(diagnostic));
                    let location = diagnostic["line"].as_u64().zip(diagnostic["character"].as_u64());
                    let end_line = diagnostic["endLine"].as_u64().unwrap_or(0);
                    let end_character = diagnostic["endCharacter"].as_u64().unwrap_or(0);
                    let path = diagnostic["path"]
                        .as_str()
                        .filter(|path| !path.is_empty() && !(category == "document" && matches!(*path, "." | "$")))
                        .unwrap_or(if category == "document" { "Document" } else { "root" });
                    rsx! {
                    li { class: if source.is_some() { "diagnostic inspectable" } else { "diagnostic" }, "data-tone": tone,
                        div { class: "diagnostic-heading", Icon { name: icon }
                            strong { "{path}" }
                            span { class: "badge diagnostic-badge", "{severity}" }
                        }
                        p { "{text(diagnostic, \"message\")}" }
                        small { class: "diagnostic-meta", "{text(diagnostic, \"kind\")}" if diagnostic["code"].is_string() { " · Code: {text(diagnostic, \"code\")}" }
                            if let Some((line, character)) = location { " · " button { class: "diagnostic-location", r#type: "button", title: "Highlight this value in the source", onclick: move |_| {
                                    script::reveal_diagnostic(line, character, end_line, end_character);
                            }, "Line {line}, character {character}" } }
                        }
                        if let Some(source) = &source { DiagnosticButton { finding: diagnostic.clone(), source: source.clone(), checks: value.clone(), tool } }
                    }}}
                } }
            } }}}
        }
        if visible_count > 100 { p { "Showing the first 100 matching diagnostics, grouped by category. Download the result for all diagnostics." } }
    }
}
/// The `items` that `shows` accepts, with their positions. A result without settings lists them all, so a saved filter never hides a lone item.
fn visible_items(items: &[Value], shows: impl Fn(&Value) -> bool) -> Vec<(usize, &Value)> {
    let every = !has_settings(items);
    items.iter().enumerate().filter(|(_, item)| every || shows(item)).collect()
}

#[cfg(test)]
mod tests;
