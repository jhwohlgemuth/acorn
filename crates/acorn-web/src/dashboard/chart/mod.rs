//! Dashboard charts drawn with HTML, SVG and CSS, whose every value is also text.
//!
//! Pointing at a mark highlights it and opens a [`Popup`], which `place-tile-popups.js` puts beside the mark and closes by clicking it when people press Escape or tap elsewhere.
use super::data::{percent, Category, Coverage, Figure, Tally, Trend, OTHER};
use super::TileId;
use crate::ui::Icon;
use core::cmp::Ordering;
use core::f64::consts::TAU;
use dioxus::prelude::*;

/// Slices before the rest are added up.
const MOST_SLICES: usize = 5;
/// Radius of the middle of the ring, in a square of 100 units.
const RING_RADIUS: f64 = 40.0;
/// Space between slices, in percent of the ring.
const SLICE_GAP: f64 = 0.6;
/// What a popup says about one mark.
#[derive(Clone, Debug, Default, PartialEq)]
pub(super) struct Insight {
    pub(super) title: String,
    /// Color of the mark, when it has one of its own.
    pub(super) color: Option<&'static str>,
    pub(super) value: String,
    pub(super) share: Option<String>,
    pub(super) about: String,
}
impl Insight {
    /// One category as a share of everything its tile counts.
    fn category(tally: &Tally, Category { label, count }: &Category, color: Option<&'static str>) -> Self {
        Self {
            title: label.clone(),
            color,
            value: tally.counted(*count),
            share: Some(format!("{}%", percent(*count, tally.total))),
            about: format!("of {}", tally.counted(tally.total)),
        }
    }
    /// One period, compared with the one before it.
    fn period(points: &[Category], index: usize) -> Option<Self> {
        let before = index.checked_sub(1).and_then(|before| points.get(before));
        let about = |count: usize| {
            before.map_or_else(String::new, |before| {
                let change = count.abs_diff(before.count);
                match count.cmp(&before.count) {
                    | Ordering::Equal => format!("Same as {}", before.label),
                    | Ordering::Greater => format!("{change} more than {}", before.label),
                    | Ordering::Less => format!("{change} fewer than {}", before.label),
                }
            })
        };
        points.get(index).map(|point| Self {
            title: point.label.clone(),
            value: point.count.to_string(),
            about: about(point.count),
            ..Self::default()
        })
    }
}
/// Drawing commands for the slice of each count, clockwise from the top, with a gap after each so that they differ by more than color.
fn arcs(counts: &[usize]) -> Vec<String> {
    let total = counts.iter().sum::<usize>().max(1) as f64;
    let gap = if counts.len() > 1 { SLICE_GAP / 100.0 } else { 0.0 };
    let place = |turn: f64| {
        let (sine, cosine) = (turn * TAU).sin_cos();
        format!("{:.2},{:.2}", 50.0 + RING_RADIUS * sine, 50.0 - RING_RADIUS * cosine)
    };
    let slices = counts.iter().scan(0_usize, |offset, count| {
        let start = *offset as f64 / total;
        *offset = offset.saturating_add(*count);
        let end = *offset as f64 / total;
        let edge = end - gap.min((end - start) / 2.0);
        // Two arcs, because one that ends where it starts draws nothing.
        let half = format!("A{RING_RADIUS},{RING_RADIUS} 0 0 1 ");
        Some(format!("M{}{half}{}{half}{}", place(start), place((start + edge) / 2.0), place(edge)))
    });
    slices.collect()
}
/// Ranked bars that start at zero, the largest as long as the tile allows, with at most `limit` categories.
#[component]
pub(super) fn Bars(tally: Tally, limit: usize) -> Element {
    let mut marked = use_signal(|| None::<usize>);
    let (shown, more) = tally.leading(limit);
    let largest = shown.first().map_or(0, |category| category.count);
    let popup = marked()
        .and_then(|index| shown.get(index))
        .map(|category| Insight::category(&tally, category, None));
    let highlighted = popup.is_some();
    rsx! {
        if shown.is_empty() { Empty { icon: "bars", message: tally.empty } }
        else {
            if let Some(note) = tally.note { p { class: "small muted tile-note", "{note}" } }
            ol { class: "count-bars", "data-marked": highlighted, onpointerleave: move |event| if event.pointer_type() == "mouse" { marked.set(None) },
                for (index, Category { label, count }) in shown.iter().enumerate() { li { key: "{label}", "data-marked": marked() == Some(index), onpointerenter: move |_| marked.set(Some(index)),
                    span { class: "count-label", "{label}" }
                    span { class: "count-bar", style: "--share:{share(*count, largest)}", "data-anchor": marked() == Some(index), "aria-hidden": "true" }
                    strong { "{count}" }
                } }
            }
            if more > 0 { p { class: "small muted count-more", "+{more} more" } }
            for insight in popup { Popup { key: "{insight.title}", insight, onclose: move |()| marked.set(None) } }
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
        | TileId::OpenSource => match category {
            | "Closed source" => "var(--category-3)",
            | "Open and closed source" => "var(--category-5)",
            | "Open source" => "var(--category-0)",
            | "Other terms" => "var(--category-6)",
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
/// A bar for each of the first `limit` fields, as long as the share of activities that have it.
#[component]
pub(super) fn CoverageBars(coverage: Coverage, limit: usize) -> Element {
    let mut marked = use_signal(|| None::<usize>);
    let rows = coverage
        .fields
        .iter()
        .take(limit)
        .map(|field| (field.clone(), coverage.percent(field.count)));
    let rows = rows.collect::<Vec<_>>();
    let more = coverage.fields.len().saturating_sub(rows.len());
    let total = coverage.total;
    let popup = marked().and_then(|index| rows.get(index)).map(|(field, percent)| Insight {
        title: field.label.clone(),
        value: format!("{} of {total}", field.count),
        share: Some(format!("{percent}%")),
        about: match total.saturating_sub(field.count) {
            | 0 => "Filled in by every activity".to_owned(),
            | 1 => "1 activity leaves it out".to_owned(),
            | missing => format!("{missing} activities leave it out"),
        },
        ..Insight::default()
    });
    let highlighted = popup.is_some();
    rsx! {
        p { class: "small muted tile-note", "Shows which fields are filled in, not whether they are valid." }
        ol { class: "count-bars coverage-bars", "data-marked": highlighted, onpointerleave: move |event| if event.pointer_type() == "mouse" { marked.set(None) },
            for (index, (Category { label, count }, percent)) in rows.into_iter().enumerate() { li { key: "{label}", "data-marked": marked() == Some(index), onpointerenter: move |_| marked.set(Some(index)),
                span { class: "count-label", "{label}" }
                span { class: "coverage-track", "data-anchor": marked() == Some(index), "aria-hidden": "true", span { class: "count-bar", style: "--share:{share(count, total)}" } }
                span { class: "coverage-value", strong { "{count}" } " " span { class: "small muted", "{percent}%" } }
            } }
        }
        if more > 0 { p { class: "small muted count-more", "+{more} more" } }
        for insight in popup { Popup { key: "{insight.title}", insight, onclose: move |()| marked.set(None) } }
    }
}
/// Ring of at most five categories and what is left, beside or above its legend, which a small tile leaves out.
///
/// Pointing at a slice, tapping it or moving the focus to it explains it and marks its row in the legend; pointing at a row marks its slice.
#[component]
pub(super) fn Donut(id: TileId, tally: Tally) -> Element {
    let mut marked = use_signal(|| None::<usize>);
    let categories = tally.grouped(MOST_SLICES);
    let total = categories.iter().map(|category| category.count).sum::<usize>();
    let counts = categories.iter().map(|category| category.count).collect::<Vec<_>>();
    let slices = categories.iter().zip(arcs(&counts)).map(|(category, arc)| {
        let insight = Insight::category(&tally, category, Some(color(id, &category.label)));
        (category.label.clone(), category.count, arc, insight)
    });
    let slices = slices.collect::<Vec<_>>();
    let popup = marked().and_then(|index| slices.get(index)).map(|(_, _, _, insight)| insight.clone());
    let highlighted = popup.is_some();
    let rows = slices.len();
    rsx! {
        if total == 0 { Empty { icon: "donut", message: tally.empty } }
        else {
            if let Some(note) = tally.note { p { class: "small muted tile-note", "{note}" } }
            div { class: "donut-content", style: "--legend-rows:{rows}", "data-marked": highlighted, onpointerleave: move |event| if event.pointer_type() == "mouse" { marked.set(None) }, onfocusout: move |_| marked.set(None),
                div { class: "donut-chart",
                    svg { class: "donut-ring", view_box: "0 0 100 100", role: "group", "aria-label": "{id.label()} donut chart", "data-anchor": highlighted,
                        for (index, (label, _, arc, insight)) in slices.iter().enumerate() {
                            path { key: "{label}", class: "donut-slice", role: "img", tabindex: "0", d: "{arc}", style: "stroke:{insight.color.unwrap_or_default()}",
                                "aria-label": "{label}: {insight.value}, {insight.share.as_deref().unwrap_or_default()}",
                                "data-marked": marked() == Some(index),
                                onpointerenter: move |_| marked.set(Some(index)),
                                onfocusin: move |_| marked.set(Some(index)),
                                onclick: move |_| marked.set(Some(index)),
                            }
                        }
                    }
                    div { class: "donut-center", "aria-hidden": "true", strong { "{total}" } small { "{tally.unit}" } }
                }
                div { class: "donut-legend",
                    for (index, (label, count, _, insight)) in slices.iter().enumerate() { div { key: "{label}", class: "donut-legend-row", "data-marked": marked() == Some(index), onpointerenter: move |_| marked.set(Some(index)),
                        span { class: "donut-legend-label", span { class: "donut-swatch", style: "background-color:{insight.color.unwrap_or_default()}", "aria-hidden": "true" } "{label}" }
                        strong { "{count}" }
                    } }
                }
            }
            for insight in popup { Popup { key: "{insight.title}", insight, onclose: move |()| marked.set(None) } }
        }
    }
}
/// What a tile says when the activities record nothing for it.
#[component]
pub(super) fn Empty(icon: &'static str, message: &'static str) -> Element {
    rsx! {
        div { class: "tile-empty",
            span { class: "tile-empty-mark", "aria-hidden": "true", Icon { name: icon } }
            p { "{message}" }
        }
    }
}
/// One number, as large as its tile allows, whose popup says what it counts.
#[component]
pub(super) fn Metric(figure: Figure, title: &'static str, about: &'static str) -> Element {
    let mut marked = use_signal(|| false);
    let digits = figure.value.to_string().len();
    let insight = Insight {
        title: title.to_owned(),
        value: figure.value.to_string(),
        share: figure.detail,
        about: about.to_owned(),
        ..Insight::default()
    };
    rsx! {
        div { class: "metric-room",
            strong { class: "metric-value", style: "--value-length:{digits}", "data-marked": marked(), "data-anchor": marked(),
                onpointerenter: move |_| marked.set(true),
                onpointerleave: move |event| if event.pointer_type() == "mouse" { marked.set(false) },
                "{figure.value}"
            }
        }
        if marked() { Popup { insight, onclose: move |()| marked.set(false) } }
    }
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
/// Details of the mark that people point at. Screen readers skip it, because the chart gives the same values as text.
#[component]
pub(super) fn Popup(insight: Insight, onclose: EventHandler<()>) -> Element {
    let Insight {
        title,
        color,
        value,
        share,
        about,
    } = insight;
    rsx! {
        div { class: "tile-popup", "aria-hidden": "true", onclick: move |event| { event.stop_propagation(); onclose.call(()); },
            p { class: "tile-popup-title", if let Some(color) = color { span { class: "donut-swatch", style: "background-color:{color}" } } strong { "{title}" } }
            p { class: "tile-popup-value", strong { "{value}" } if let Some(share) = share { span { "{share}" } } }
            if !about.is_empty() { p { class: "tile-popup-about", "{about}" } }
        }
    }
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
/// Every category with its count, scrolling inside a tile too small for them.
#[component]
pub(super) fn Table(rows: Vec<Category>, note: Option<String>, empty: &'static str, label: &'static str, category: &'static str) -> Element {
    rsx! {
        if rows.is_empty() { Empty { icon: "table", message: empty } }
        else {
            if let Some(note) = note { p { class: "small muted tile-note", "{note}" } }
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
    let mut marked = use_signal(|| None::<usize>);
    let category = trend.period.name();
    let points = trend.points;
    let top = scale_top(points.iter().map(|point| point.count).max().unwrap_or_default());
    let popup = marked().and_then(|index| Insight::period(&points, index));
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
    let guide = marked().and_then(|index| places.get(index)).map(|(x, _)| format!("M{x:.2},0V100"));
    // Each period answers to the pointer half way to its neighbors, without reaching past the plot at either end.
    let targets = places
        .iter()
        .map(|(x, _)| {
            let (left, right) = ((x - half).max(0.0), (x + half).min(100.0));
            (left, right - left)
        })
        .collect::<Vec<_>>();
    rsx! {
        if points.is_empty() { Empty { icon: "chart", message: trend.empty } }
        else {
            if let Some(note) = trend.note { p { class: "small muted tile-note", "{note}" } }
            div { class: "trend", role: "group", "aria-label": "{label} by {category.to_lowercase()}",
                div { class: "trend-scale", "aria-hidden": "true", span { "{top}" } if halved { span { "{top / 2}" } } span { "0" } }
                div { class: "trend-plot", "aria-hidden": "true", onpointerleave: move |event| if event.pointer_type() == "mouse" { marked.set(None) },
                    svg { view_box: "0 0 100 100", preserve_aspect_ratio: "none",
                        path { class: "trend-grid", d: if halved { "M0,0H100M0,50H100M0,100H100" } else { "M0,0H100M0,100H100" } }
                        if places.len() > 1 {
                            path { class: "trend-area", d: "{line}V100H0Z" }
                            path { class: "trend-line", d: "{line}" }
                        }
                        if let Some(guide) = guide { path { class: "trend-guide", d: "{guide}" } }
                        for (index, (x, y)) in places.iter().enumerate() { path { key: "{index}", class: "trend-point", d: "M{x:.2},{y:.2}h0", "data-marked": marked() == Some(index), "data-anchor": marked() == Some(index) } }
                        for (index, (left, width)) in targets.into_iter().enumerate() {
                            rect { key: "hover-{index}", class: "trend-hover", x: "{left:.2}", y: "0", width: "{width:.2}", height: "100", onpointerenter: move |_| marked.set(Some(index)) }
                        }
                    }
                }
                div { class: "trend-periods", "aria-hidden": "true", for (x, period) in periods { span { key: "{period}", style: "--at:{x:.2}%", "{period}" } } }
                div { class: "trend-table", TableRows { rows: points, category } }
            }
            for insight in popup { Popup { key: "{insight.title}", insight, onclose: move |()| marked.set(None) } }
        }
    }
}

#[cfg(test)]
mod tests;
