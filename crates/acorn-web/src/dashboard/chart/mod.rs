//! Dashboard charts drawn with HTML and CSS, whose every value is also text.
use super::data::{Category, Figure, Tally};
use dioxus::prelude::*;

/// One slice of a ring with the color of its category.
#[derive(Clone, PartialEq)]
pub(super) struct ChartSegment {
    pub(super) label: String,
    pub(super) count: usize,
    pub(super) color: String,
}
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
#[component]
pub(super) fn Donut(
    center_label: &'static str,
    empty_message: &'static str,
    segments: Vec<ChartSegment>,
    #[props(default)] description: Option<&'static str>,
) -> Element {
    let total = segments.iter().map(|segment| segment.count).sum::<usize>();
    let gradient = donut_gradient(&segments);
    rsx! {
        if let Some(description) = description { p { class: "small muted", "{description}" } }
        if total == 0 { p { class: "muted", "{empty_message}" } }
        else { div { class: "donut-content",
            div { class: "donut-chart", style: format!("background:conic-gradient({gradient})"), "aria-hidden": "true",
                div { class: "donut-center", strong { "{total}" } small { "{center_label}" } }
            }
            div { class: "donut-legend", for segment in segments {
                div { class: "donut-legend-row",
                    span { class: "donut-legend-label", span { class: "donut-swatch", style: format!("background:{}", segment.color), "aria-hidden": "true" } "{segment.label}" }
                    strong { "{segment.count}" }
                }
            } }
        } }
    }
}
/// One number, as large as its tile allows.
#[component]
pub(super) fn Metric(figure: Figure) -> Element {
    let digits = figure.value.to_string().len();
    rsx! { strong { class: "metric-value", style: "--value-length:{digits}", "{figure.value}" } }
}
fn donut_gradient(segments: &[ChartSegment]) -> String {
    let denominator = segments.iter().map(|segment| segment.count).sum::<usize>().max(1) as f64;
    segments
        .iter()
        .scan(0_usize, |offset, segment| {
            let start = *offset as f64 * 100.0 / denominator;
            *offset = offset.saturating_add(segment.count);
            let end = *offset as f64 * 100.0 / denominator;
            Some(format!("{} {start:.2}% {end:.2}%", segment.color))
        })
        .collect::<Vec<_>>()
        .join(", ")
}
/// Length of a bar as a CSS percentage of the longest one.
fn share(count: usize, largest: usize) -> String {
    format!("{:.1}%", count as f64 * 100.0 / largest.max(1) as f64)
}

#[cfg(test)]
mod tests;
