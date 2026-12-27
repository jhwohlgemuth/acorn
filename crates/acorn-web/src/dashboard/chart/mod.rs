//! Dashboard charts drawn with HTML and CSS, whose every value is also text.
use super::data::{Category, Coverage, Figure, Tally, Trend, OTHER};
use super::TileId;
use dioxus::prelude::*;

/// Slices before the rest are added up.
const MOST_SLICES: usize = 5;
/// Space between slices, in percent of the ring.
const SLICE_GAP: f64 = 0.6;
/// Ranked bars that start at zero, the largest as long as the tile allows, with at most `limit` categories.
#[component]
pub(super) fn Bars(tally: Tally, limit: usize) -> Element {
    let (shown, more) = tally.leading(limit);
    let largest = shown.first().map_or(0, |category| category.count);
    rsx! {
        if shown.is_empty() { p { class: "muted", "{tally.empty}" } }
        else {
            if let Some(note) = tally.note { p { class: "small muted", "{note}" } }
            ol { class: "count-bars",
                for Category { label, count } in shown { li { key: "{label}",
                    span { class: "count-label", "{label}" }
                    span { class: "count-bar", style: "--share:{share(*count, largest)}", "aria-hidden": "true" }
                    strong { "{count}" }
                } }
            }
            if more > 0 { p { class: "small muted count-more", "+{more} more" } }
        }
    }
}
/// A bar for each field, as long as the share of activities that have it.
#[component]
pub(super) fn CoverageBars(coverage: Coverage) -> Element {
    let rows = coverage.fields.iter().map(|field| (field.clone(), coverage.percent(field.count)));
    let rows = rows.collect::<Vec<_>>();
    rsx! {
        p { class: "small muted", "Shows which fields are filled in, not whether they are valid." }
        ol { class: "count-bars coverage-bars",
            for (Category { label, count }, percent) in rows { li { key: "{label}",
                span { class: "count-label", "{label}" }
                span { class: "coverage-track", "aria-hidden": "true", span { class: "count-bar", style: "--share:{share(count, coverage.total)}" } }
                span { class: "coverage-value", strong { "{count}" } " " span { class: "small muted", "{percent}%" } }
            } }
        }
    }
}
/// Ring of at most five categories and what is left, beside or above its legend.
#[component]
pub(super) fn Donut(id: TileId, tally: Tally) -> Element {
    let categories = tally.grouped(MOST_SLICES);
    let total = categories.iter().map(|category| category.count).sum::<usize>();
    let slices = categories
        .iter()
        .map(|category| (color(id, &category.label), category.count))
        .collect::<Vec<_>>();
    rsx! {
        if total == 0 { p { class: "muted", "{tally.empty}" } }
        else {
            if let Some(note) = tally.note { p { class: "small muted", "{note}" } }
            div { class: "donut-content",
                div { class: "donut-chart", style: "background-image:conic-gradient({gradient(&slices)})", "aria-hidden": "true",
                    div { class: "donut-center", strong { "{total}" } small { "{tally.unit}" } }
                }
                div { class: "donut-legend",
                    for Category { label, count } in categories { div { key: "{label}", class: "donut-legend-row",
                        span { class: "donut-legend-label", span { class: "donut-swatch", style: "background-color:{color(id, &label)}", "aria-hidden": "true" } "{label}" }
                        strong { "{count}" }
                    } }
                }
            }
        }
    }
}
/// One number, as large as its tile allows.
#[component]
pub(super) fn Metric(figure: Figure) -> Element {
    let digits = figure.value.to_string().len();
    rsx! { strong { class: "metric-value", style: "--value-length:{digits}", "{figure.value}" } }
}
/// Every category with its count, scrolling inside a tile too small for them.
#[component]
pub(super) fn Table(rows: Vec<Category>, note: Option<String>, empty: &'static str, label: &'static str, category: &'static str) -> Element {
    rsx! {
        if rows.is_empty() { p { class: "muted", "{empty}" } }
        else {
            if let Some(note) = note { p { class: "small muted", "{note}" } }
            div { class: "count-table", role: "region", "aria-label": "{label} table", tabindex: "0", TableRows { rows, category } }
        }
    }
}
#[component]
fn TableRows(rows: Vec<Category>, category: &'static str) -> Element {
    rsx! {
        table {
            thead { tr { th { scope: "col", "{category}" } th { scope: "col", "Count" } } }
            tbody { for Category { label, count } in rows { tr { key: "{label}", th { scope: "row", "{label}" } td { "{count}" } } } }
        }
    }
}
/// Line through the count of each period, with a table of the same counts for people who do not see it.
#[component]
pub(super) fn TrendLine(trend: Trend, label: &'static str) -> Element {
    let category = trend.period.name();
    let points = trend.points;
    let top = scale_top(points.iter().map(|point| point.count).max().unwrap_or_default());
    let places = places(&points, top);
    let line = path(&places);
    let halved = top.is_multiple_of(2);
    let steps = points.len().saturating_sub(1);
    let middle = (steps >= 4).then_some(steps / 2);
    let ends = [Some(0), middle, Some(steps).filter(|last| *last > 0)];
    let periods = ends.into_iter().flatten().filter_map(|index| {
        let place = places.get(index).map(|(x, _)| *x);
        place.zip(points.get(index)).map(|(x, point)| (x, point.label.clone()))
    });
    let periods = periods.collect::<Vec<_>>();
    let half = 50.0 / steps.max(1) as f64;
    // Each period answers to the pointer half way to its neighbors, without reaching past the plot at either end.
    let targets = places
        .iter()
        .zip(&points)
        .map(|((x, _), point)| {
            let (left, right) = ((x - half).max(0.0), (x + half).min(100.0));
            (left, right - left, point.clone())
        })
        .collect::<Vec<_>>();
    rsx! {
        if points.is_empty() { p { class: "muted", "{trend.empty}" } }
        else {
            if let Some(note) = trend.note { p { class: "small muted", "{note}" } }
            div { class: "trend", role: "group", "aria-label": "{label} by {category.to_lowercase()}",
                div { class: "trend-scale", "aria-hidden": "true", span { "{top}" } if halved { span { "{top / 2}" } } span { "0" } }
                div { class: "trend-plot", "aria-hidden": "true",
                    svg { view_box: "0 0 100 100", preserve_aspect_ratio: "none",
                        path { class: "trend-grid", d: if halved { "M0,0H100M0,50H100M0,100H100" } else { "M0,0H100M0,100H100" } }
                        if places.len() > 1 {
                            path { class: "trend-area", d: "{line}V100H0Z" }
                            path { class: "trend-line", d: "{line}" }
                        }
                        for (index, (x, y)) in places.iter().enumerate() { path { key: "{index}", class: "trend-point", d: "M{x:.2},{y:.2}h0" } }
                        for (index, (left, width, point)) in targets.into_iter().enumerate() {
                            rect { key: "hover-{index}", class: "trend-hover", x: "{left:.2}", y: "0", width: "{width:.2}", height: "100", title { "{point.label}: {point.count}" } }
                        }
                    }
                }
                div { class: "trend-periods", "aria-hidden": "true", for (x, period) in periods { span { key: "{period}", style: "--at:{x:.2}%", "{period}" } } }
                div { class: "trend-table", TableRows { rows: points, category } }
            }
        }
    }
}
/// Color of a category, which is the same wherever and whenever the category appears.
fn color(id: TileId, category: &str) -> &'static str {
    match id {
        | _ if category == OTHER => "var(--muted)",
        | TileId::Health => match category {
            | "Ahead of plan" => "var(--category-5)",
            | "At risk" => "var(--status-paused)",
            | "Complete" => "var(--status-completed)",
            | "Delayed" => "var(--status-canceled)",
            | "On track" => "var(--status-active)",
            | _ => "var(--category-3)",
        },
        | TileId::Identifiers => match category {
            | "ARK" => "var(--category-4)",
            | "DOI" => "var(--category-0)",
            | "Handle" => "var(--category-6)",
            | "ORCID" => "var(--category-1)",
            | "RAiD" => "var(--category-3)",
            | "ROR" => "var(--category-2)",
            | "SWHID" => "var(--category-5)",
            | _ => "var(--category-7)",
        },
        | _ => match category {
            | "Active" => "var(--status-active)",
            | "Canceled" => "var(--status-canceled)",
            | "Completed" => "var(--status-completed)",
            | "Paused" => "var(--status-paused)",
            | _ => "var(--category-7)",
        },
    }
}
/// Color stops of a ring, with a gap in the tile's color between slices so that they differ by more than color.
fn gradient(slices: &[(&str, usize)]) -> String {
    let total = slices.iter().map(|(_, count)| *count).sum::<usize>().max(1) as f64;
    let gap = if slices.len() > 1 { SLICE_GAP } else { 0.0 };
    let stops = slices.iter().scan(0_usize, |offset, (color, count)| {
        let start = *offset as f64 * 100.0 / total;
        *offset = offset.saturating_add(*count);
        let end = *offset as f64 * 100.0 / total;
        let edge = end - gap.min((end - start) / 2.0);
        Some(format!("{color} {start:.2}% {edge:.2}%, var(--card) {edge:.2}% {end:.2}%"))
    });
    stops.collect::<Vec<_>>().join(", ")
}
/// Drawing commands for a line through these places.
fn path(places: &[(f64, f64)]) -> String {
    let places = places.iter().map(|(x, y)| format!("{x:.2},{y:.2}")).collect::<Vec<_>>();
    if places.is_empty() {
        String::new()
    } else {
        format!("M{}", places.join("L"))
    }
}
/// Where each count sits in a square of 100 units, from left to right and down from `top`; a single one is centered.
fn places(points: &[Category], top: usize) -> Vec<(f64, f64)> {
    let steps = points.len().saturating_sub(1);
    let across = |index: usize| if steps == 0 { 50.0 } else { index as f64 * 100.0 / steps as f64 };
    let down = |count: usize| 100.0 - count as f64 * 100.0 / top.max(1) as f64;
    points
        .iter()
        .enumerate()
        .map(|(index, point)| (across(index), down(point.count)))
        .collect()
}
/// Highest number on the scale: the largest count rounded up to 1, 2, 4, 6 or 10 times a power of ten.
fn scale_top(largest: usize) -> usize {
    let power = 10_usize.saturating_pow(largest.max(1).ilog10());
    let steps = [1, 2, 4, 6, 10].into_iter().map(|step| power.saturating_mul(step));
    steps.into_iter().find(|top| *top >= largest).unwrap_or(largest)
}
/// Length of a bar as a CSS percentage of the longest one.
fn share(count: usize, largest: usize) -> String {
    format!("{:.1}%", count as f64 * 100.0 / largest.max(1) as f64)
}

#[cfg(test)]
mod tests;
