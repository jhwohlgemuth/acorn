//! Portfolio dashboard: its settings, its tiles and the controls that arrange them.
use super::{donut_gradient, ChartSegment, GridCell, Tile, TileId, TileLayout};
use crate::script;
use crate::ui::{Icon, SegmentedChoice};
use crate::window_sync;
use crate::workspace::top_topics;
use crate::WorkspaceContent;
use acorn_web::session;
use alloc::collections::{BTreeMap, BTreeSet};
use dioxus::core::spawn_forever;
use dioxus::prelude::*;
use strum::IntoEnumIterator;

const IDENTIFIER_COLOR_COUNT: usize = 8;
const ORDER_NOT_SAVED: &str = "Tile order changed, but could not be saved on this device.";
const PLACEMENT_NOT_SAVED: &str = "Tile placement changed, but could not be saved on this device.";
const VISIBILITY_NOT_SAVED: &str = "Tile visibility changed, but could not be saved on this device.";
/// Tile layout with the state of an edit in progress.
#[derive(Clone, Copy, PartialEq)]
struct Arrangement {
    arranging: Signal<bool>,
    dragged: Signal<Option<TileId>>,
    drop_cell: Signal<Option<GridCell>>,
    drop_tile: Signal<Option<TileId>>,
    layout: Signal<TileLayout>,
    ready: Signal<bool>,
}
impl Arrangement {
    /// Show `next`, report `message`, then save; `failure` is reported when the browser refuses to save.
    ///
    /// The save belongs to the app rather than the calling tile, which hiding it removes before the save could run.
    fn apply(mut self, next: TileLayout, message: &str, failure: &'static str) {
        self.layout.set(next.clone());
        script::notify_dashboard(message, "success");
        spawn_forever(async move {
            if !script::save_dashboard_layout(&next).await.unwrap_or(false) {
                script::notify_dashboard(failure, "warning");
            }
        });
    }
    /// End a drag and return the tile that was dragged.
    fn release(mut self) -> Option<TileId> {
        let source = *self.dragged.peek();
        self.dragged.set(None);
        self.drop_tile.set(None);
        self.drop_cell.set(None);
        source
    }
    /// Return to the default layout and forget the saved one.
    fn reset(mut self) {
        self.layout.set(TileLayout::default());
        self.arranging.set(false);
        script::notify_dashboard("Dashboard layout reset.", "success");
        spawn_forever(async move {
            if !script::reset_dashboard_layout().await.unwrap_or(false) {
                script::notify_dashboard(
                    "Dashboard layout reset for this session, but saved settings could not be cleared.",
                    "warning",
                );
            }
        });
    }
}
/// The dashboard section, built from the validated activities at `paths`; `children` follow the tiles.
#[component]
pub(crate) fn Dashboard(paths: Vec<String>, standalone: bool, open: bool, children: Element) -> Element {
    let content = use_context::<WorkspaceContent>().0;
    let mut tile_layout = use_signal(TileLayout::default);
    let mut tile_ready = use_signal(|| false);
    let mut arrange_tiles = use_signal(|| false);
    let dragged = use_signal(|| None::<TileId>);
    let drop_tile = use_signal(|| None::<TileId>);
    let mut drop_cell = use_signal(|| None::<GridCell>);
    let arrangement = Arrangement {
        arranging: arrange_tiles,
        dragged,
        drop_cell,
        drop_tile,
        layout: tile_layout,
        ready: tile_ready,
    };
    use_future(move || async move {
        let restored = script::load_dashboard_layout().await;
        if let Ok(Some(saved)) = restored {
            tile_layout.set(saved);
        }
        tile_ready.set(true);
    });
    use_future(move || async move {
        let mut changes = window_sync::subscribe_storage("acorn.dashboard.layout.v1");
        // The storage event carries the new value; the layout is read back from storage instead.
        while changes.recv::<serde_json::Value>().await.is_ok() {
            let layout = script::reload_dashboard_layout().await;
            match layout {
                | Ok(Some(saved)) => tile_layout.set(saved),
                | Ok(None) => tile_layout.set(TileLayout::default()),
                | Err(_) => break,
            }
        }
    });
    let snapshot = content();
    let shown = paths.iter().map(String::as_str).collect::<BTreeSet<_>>();
    let validated = snapshot
        .activities()
        .into_iter()
        .filter(|(file, _)| shown.contains(file.path.as_str()))
        .collect::<Vec<_>>();
    let layout = tile_layout();
    let customized = layout != TileLayout::default();
    let arranging = arrange_tiles();
    let tiles = layout.reading_order();
    let tile_count = tiles.len();
    let every_tile = TileId::iter().count();
    rsx! {
        details { class: "card section-card portfolio-section portfolio-dashboard-section", "aria-label": "Dashboard", open,
            summary { class: "section-card-summary", title: "Show or hide the dashboard",
                span { class: "section-card-mark", "aria-hidden": "true", Icon { name: "chart" } }
                h2 { class: "section-card-title", "Dashboard" }
                span { class: "section-card-meta", if tile_count == every_tile { "{tile_count} tiles" } else { "{tile_count} of {every_tile} tiles" } }
            }
            div { class: "dashboard-actions",
                details { class: "dashboard-settings",
                    summary { Icon { name: "settings" } "Settings" }
                    div { class: "dashboard-settings-content",
                        div { class: "dashboard-sort",
                            span { class: "small muted", "Sort" }
                            SegmentedChoice { label: "Sort dashboard tiles", class: "vocabulary-choices dashboard-sort-choices", value: layout.sorted_as().to_owned(), disabled: !tile_ready(),
                                choices: vec![("original".into(), "Original".into(), "Original tile order".into()), ("az".into(), "A–Z".into(), "Sort tiles A–Z".into()), ("za".into(), "Z–A".into(), "Sort tiles Z–A".into())],
                                onchange: move |value: String| {
                                    let current = tile_layout();
                                    let (next, message) = match value.as_str() {
                                        | "az" => (current.sort_by_label(false), "Dashboard sorted A–Z."),
                                        | "za" => (current.sort_by_label(true), "Dashboard sorted Z–A."),
                                        | _ => (current.restore_order(), "Original tile order restored."),
                                    };
                                    arrangement.apply(next, message, ORDER_NOT_SAVED);
                                }
                            }
                        }
                        div { class: "dashboard-other-controls",
                            button { class: "dashboard-arrange", r#type: "button", disabled: !tile_ready(), "aria-pressed": arranging, title: "Show empty grid cells for placing tiles", onclick: move |_| { arrange_tiles.toggle(); arrangement.release(); }, "Place freely" }
                            button { class: "dashboard-restore", r#type: "button", disabled: !tile_ready() || tile_count == every_tile, onclick: move |_| arrangement.apply(tile_layout().restore_hidden(), "Hidden dashboard tiles restored.", VISIBILITY_NOT_SAVED), "Restore hidden tiles" }
                            button { class: "dashboard-reset", r#type: "button", disabled: !tile_ready() || !customized, onclick: move |_| arrangement.reset(), "Reset dashboard" }
                            if !standalone { a { class: "dashboard-open", href: "dashboard", target: "_blank", rel: "noopener noreferrer", "Open dashboard in new tab ↗" } }
                        }
                    }
                }
            }
            div { class: "portfolio-dashboard", "data-dashboard-page": "portfolio", "data-layout": if customized || arranging { "custom" } else { "default" }, "data-positioned": arranging || layout.positioned(), "data-arranging": arranging,
                for (position, tile) in tiles.into_iter().enumerate() {
                    TileSlot { key: "{tile.id.as_ref()}", arrangement, first: position == 0, last: position + 1 == tile_count, tile,
                        match tile.id {
                            TileId::Activities => rsx! { MetricTile { tile_id: "activities", label: "Activities", count: validated.len() } },
                            TileId::Organizations => rsx! { MetricTile { tile_id: "organizations", label: "Organizations", count: session::entities(&validated, "organizations").len() } },
                            TileId::Contributors => rsx! { MetricTile { tile_id: "contributors", label: "Contributors", count: session::entities(&validated, "contributors").len() } },
                            TileId::TopTopics => rsx! { TopicBars { counts: top_topics(&validated), total: validated.len() } },
                            TileId::Statuses => rsx! { StatusDonut { counts: session::distribution(validated.iter().map(|(_, value)| session::activity_status(value))) } },
                            TileId::Identifiers => rsx! { IdentifierDonut { counts: session::distribution(session::identifier_labels(&validated)) } },
                        }
                    }
                }
                if arranging && tile_count > 0 {
                    for cell in layout.empty_cells() {
                        div { key: "empty-{cell.row}-{cell.column}", class: if drop_cell() == Some(cell) { "dashboard-empty-cell is-drop-target" } else { "dashboard-empty-cell" }, "data-grid-cell": "{cell.row}-{cell.column}", style: "--tile-row:{cell.row};--tile-column:{cell.column}", "aria-label": "Empty dashboard position, row {cell.row}, column {cell.column}",
                            ondragover: move |event| {
                                if dragged().is_some_and(|source| tile_layout().can_place(source, cell)) {
                                    event.prevent_default();
                                    event.data_transfer().set_drop_effect("move");
                                    drop_cell.set(Some(cell));
                                }
                            },
                            ondragleave: move |_| { if drop_cell() == Some(cell) { drop_cell.set(None); } },
                            ondrop: move |event| {
                                event.prevent_default();
                                let current = tile_layout();
                                let next = arrangement.release().map(|source| current.place_at(source, cell));
                                if let Some(next) = next.filter(|next| *next != current) {
                                    arrangement.apply(next, &format!("Tile placed at row {}, column {}.", cell.row, cell.column), PLACEMENT_NOT_SAVED);
                                }
                            },
                        }
                    }
                }
                if tile_count == 0 { div { class: "card empty", p { "No dashboard tiles shown. Open the dashboard's Settings to restore hidden tiles or reset the layout." } } }
            }
            {children}
        }
    }
}
#[component]
fn DashboardTile(tile_id: &'static str, class: &'static str, children: Element) -> Element {
    rsx! { div { class: "card dashboard-tile {class}", "data-tile-id": tile_id, {children} } }
}
#[component]
fn DonutTile(
    tile_id: &'static str,
    class: &'static str,
    title: &'static str,
    center_label: &'static str,
    empty_message: &'static str,
    segments: Vec<ChartSegment>,
    #[props(default)] description: Option<&'static str>,
) -> Element {
    let total = segments.iter().map(|segment| segment.count).sum::<usize>();
    let gradient = donut_gradient(&segments);
    rsx! { DashboardTile { tile_id, class,
        h2 { "{title}" }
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
    } }
}
#[component]
fn IdentifierDonut(counts: BTreeMap<String, usize>) -> Element {
    let segments = counts
        .into_iter()
        .enumerate()
        .map(|(index, (label, count))| ChartSegment {
            color: format!("var(--identifier-{})", index % IDENTIFIER_COLOR_COUNT),
            label,
            count,
        })
        .collect();
    rsx! { DonutTile { tile_id: "identifiers", class: "identifier-donut", title: "Identifiers", center_label: "unique IDs", empty_message: "No identifiers in matching activities", description: Some("Unique values across matching activities."), segments } }
}
#[component]
fn MetricTile(tile_id: &'static str, label: &'static str, count: usize) -> Element {
    rsx! { DashboardTile { tile_id, class: "metric", strong { "{count}" } small { "{label}" } } }
}
fn status_color(status: &str) -> &'static str {
    match status {
        | "active" => "var(--status-active)",
        | "canceled" => "var(--status-canceled)",
        | "completed" => "var(--status-completed)",
        | "paused" => "var(--status-paused)",
        | _ => "var(--muted)",
    }
}
#[component]
fn StatusDonut(counts: BTreeMap<String, usize>) -> Element {
    let segments = counts
        .into_iter()
        .map(|(label, count)| ChartSegment {
            color: status_color(&label).into(),
            label,
            count,
        })
        .collect();
    rsx! { DonutTile { tile_id: "statuses", class: "status-donut", title: "Statuses", center_label: "activities", empty_message: "No matching activities", segments } }
}
/// One tile with its drag handle and its move and hide buttons.
#[component]
fn TileSlot(arrangement: Arrangement, tile: Tile, first: bool, last: bool, children: Element) -> Element {
    let Arrangement {
        arranging,
        mut dragged,
        mut drop_cell,
        mut drop_tile,
        layout,
        ready,
    } = arrangement;
    let id = tile.id;
    let label = id.label();
    let style = layout.read().style(&tile);
    let class = if dragged() == Some(id) {
        "dashboard-slot is-dragging"
    } else if drop_tile() == Some(id) {
        "dashboard-slot is-drop-target"
    } else {
        "dashboard-slot"
    };
    rsx! {
        div { class, style,
            ondragover: move |event| {
                if !arranging() && dragged().is_some_and(|source| source != id) {
                    event.prevent_default();
                    event.data_transfer().set_drop_effect("move");
                    if drop_tile() != Some(id) {
                        drop_tile.set(Some(id));
                    }
                }
            },
            ondrop: move |event| {
                if !arranging() {
                    event.prevent_default();
                    let current = layout();
                    let next = arrangement.release().map(|source| current.move_to(source, id));
                    if let Some(next) = next.filter(|next| *next != current) {
                        arrangement.apply(next, "Dashboard tiles reordered.", ORDER_NOT_SAVED);
                    }
                }
            },
            div { class: "dashboard-tile-controls", role: "group", "aria-label": "{label} tile controls",
                button { class: "dashboard-drag-handle", r#type: "button", disabled: !ready(), draggable: "true", "aria-label": if arranging() { "Drag {label} to place" } else { "Drag {label} to reorder" }, title: if arranging() { "Drag {label} to an empty grid cell" } else { "Drag {label} to reorder" },
                    ondragstart: move |event| {
                        let transfer = event.data_transfer();
                        let _ = transfer.set_data("text/plain", id.as_ref());
                        transfer.set_effect_allowed("move");
                        dragged.set(Some(id));
                        drop_tile.set(None);
                        drop_cell.set(None);
                    },
                    ondragend: move |_| { arrangement.release(); },
                    "⋮⋮"
                }
                button { r#type: "button", disabled: !ready() || first, "aria-label": "Move {label} up", title: "Move {label} up", onclick: move |_| arrangement.apply(layout().move_by(id, -1), &format!("Moved {label} up."), ORDER_NOT_SAVED), "↑" }
                button { r#type: "button", disabled: !ready() || last, "aria-label": "Move {label} down", title: "Move {label} down", onclick: move |_| arrangement.apply(layout().move_by(id, 1), &format!("Moved {label} down."), ORDER_NOT_SAVED), "↓" }
                button { r#type: "button", disabled: !ready(), "aria-label": "Hide {label}", title: "Hide {label}",
                    onclick: move |_| {
                        arrangement.apply(layout().set_visible(id, false), &format!("{label} hidden."), VISIBILITY_NOT_SAVED);
                        script::focus_dashboard_settings();
                    },
                    "×"
                }
            }
            {children}
        }
    }
}
#[component]
fn TopicBars(counts: Vec<(String, usize)>, total: usize) -> Element {
    rsx! { DashboardTile { tile_id: "top-topics", class: "topic-bars", h2 { "Top topics" }
        if counts.is_empty() { p { class: "muted", "No keywords in matching activities" } }
        else {
            p { class: "small muted", "Activities can appear under more than one topic." }
            for (label, count) in counts { div { class: "proportion", p { span { "{label}" } span { "{count}" } } progress { value: "{count}", max: "{total}", "aria-label": "{label}: {count} of {total} matching activities" } } }
        }
    } }
}
