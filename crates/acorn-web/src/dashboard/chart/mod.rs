//! Dashboard charts drawn with HTML and CSS, whose every value is also text.
use super::data::{Category, Figure, Tally, OTHER};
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
pub(super) fn Table(tally: Tally, label: &'static str, category: &'static str) -> Element {
    rsx! {
        if tally.categories.is_empty() { p { class: "muted", "{tally.empty}" } }
        else {
            if let Some(note) = tally.note { p { class: "small muted", "{note}" } }
            div { class: "count-table", role: "region", "aria-label": "{label} table", tabindex: "0",
                table {
                    thead { tr { th { scope: "col", "{category}" } th { scope: "col", "Count" } } }
                    tbody { for Category { label, count } in tally.categories { tr { key: "{label}", th { scope: "row", "{label}" } td { "{count}" } } } }
                }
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
/// Length of a bar as a CSS percentage of the longest one.
fn share(count: usize, largest: usize) -> String {
    format!("{:.1}%", count as f64 * 100.0 / largest.max(1) as f64)
}

#[cfg(test)]
mod tests;
