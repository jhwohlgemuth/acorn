//! Portfolio dashboard: its settings, its tiles and the controls that arrange them.
use super::{donut_gradient, ChartSegment, Counted, DataSource, GridCell, Tile, TileId, TileLayout, TileSize};
use crate::planning::bookmarks::ActivityBookmarks;
use crate::script;
use crate::ui::{Icon, Route, SegmentedChoice};
use crate::view_memory;
use crate::window_sync;
use crate::workspace::top_topics;
use crate::WorkspaceContent;
use acorn_web::session;
use alloc::collections::BTreeMap;
use core::str::FromStr;
use dioxus::core::spawn_forever;
use dioxus::prelude::*;
use strum::IntoEnumIterator;

const IDENTIFIER_COLOR_COUNT: usize = 8;
const ORDER_NOT_SAVED: &str = "Tile order changed, but could not be saved on this device.";
const PLACEMENT_NOT_SAVED: &str = "Tile placement changed, but could not be saved on this device.";
const SIZE_NOT_SAVED: &str = "Tile size changed, but could not be saved on this device.";
/// Portfolio setting that remembers the last source chosen.
const SOURCE_SETTING: &str = "dashboardSource";
const VISIBILITY_NOT_SAVED: &str = "Tile visibility changed, but could not be saved on this device.";
/// Tile layout with the state of an edit in progress.
#[derive(Clone, Copy, PartialEq)]
struct Arrangement {
    arranging: Signal<bool>,
    dragged: Signal<Option<TileId>>,
    drop_cell: Signal<Option<GridCell>>,
    drop_tile: Signal<Option<TileId>>,
    editing: Signal<bool>,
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
            if !script::write_dashboard_layout(&next.to_saved()).await.unwrap_or(false) {
                script::notify_dashboard(failure, "warning");
            }
        });
    }
    /// Whether tiles keep the places people gave them, so a change to one leaves the others where they are.
    fn free(self) -> bool {
        (self.arranging)() || self.layout.read().positioned()
    }
    /// End a drag and return the tile that was dragged.
    fn release(mut self) -> Option<TileId> {
        let source = *self.dragged.peek();
        self.dragged.set(None);
        self.drop_tile.set(None);
        self.drop_cell.set(None);
        source
    }
    /// Hide a tile and move focus to its neighbor.
    fn remove(self, id: TileId) {
        let layout = (self.layout)();
        self.apply(layout.set_visible(id, false), &format!("{} hidden.", id.label()), VISIBILITY_NOT_SAVED);
        script::focus_dashboard_tile(layout.neighbor(id).as_ref().map(TileId::as_ref));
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
    /// Give a tile another of its sizes.
    fn resize(self, id: TileId, size: TileSize) {
        let layout = (self.layout)();
        let next = layout.resize(id, size, self.free());
        if next != layout {
            let TileSize { columns, rows } = size;
            self.apply(next, &format!("{} is {columns} columns by {rows} rows.", id.label()), SIZE_NOT_SAVED);
        }
    }
    /// Show or put away the editing controls, which also ends arranging and any drag.
    fn toggle_editing(mut self) {
        self.editing.toggle();
        self.arranging.set(false);
        self.release();
    }
}
/// The dashboard section; `children` follow the tiles.
///
/// `paths` name the validated activities that match the Portfolio search and filters, which tiles count unless people
/// choose their bookmarks instead.
///
/// `address` is the source named by the address of a tab that shows only the dashboard. That tab keeps its choice in
/// its address, so it survives a reload and other tabs cannot change it.
#[component]
pub(crate) fn Dashboard(paths: Vec<String>, address: Option<String>, open: bool, children: Element) -> Element {
    let content = use_context::<WorkspaceContent>().0;
    let bookmarks = use_context::<Signal<ActivityBookmarks>>();
    let nav = use_navigator();
    let mut chosen = use_signal(|| {
        let saved = view_memory::remembered_portfolio(SOURCE_SETTING, &["portfolio", "bookmarks"], "portfolio");
        DataSource::from_str(saved).unwrap_or_default()
    });
    let standalone = address.is_some();
    let source = address.as_deref().and_then(DataSource::from_address).unwrap_or(chosen());
    use_effect(use_reactive!(|address| {
        let source = chosen.peek().as_ref().to_owned();
        if address.is_some_and(|name| name.is_empty()) {
            nav.replace(Route::Dashboard { source });
        }
    }));
    let mut tile_layout = use_signal(TileLayout::default);
    let mut tile_ready = use_signal(|| false);
    let mut arrange_tiles = use_signal(|| false);
    let dragged = use_signal(|| None::<TileId>);
    let drop_tile = use_signal(|| None::<TileId>);
    let mut drop_cell = use_signal(|| None::<GridCell>);
    let edit_tiles = use_signal(|| false);
    let arrangement = Arrangement {
        arranging: arrange_tiles,
        dragged,
        drop_cell,
        drop_tile,
        editing: edit_tiles,
        layout: tile_layout,
        ready: tile_ready,
    };
    use_future(move || async move {
        let saved = script::read_dashboard_layout().await.ok().flatten();
        if let Some(saved) = saved.as_deref().and_then(TileLayout::from_saved) {
            tile_layout.set(saved);
        }
        tile_ready.set(true);
    });
    use_future(move || async move {
        let mut changes = window_sync::subscribe_storage("acorn.dashboard.layout.v1");
        // The storage event carries the new value; the layout is read back from storage instead.
        while changes.recv::<serde_json::Value>().await.is_ok() {
            let saved = script::read_dashboard_layout().await.ok().flatten();
            tile_layout.set(saved.as_deref().and_then(TileLayout::from_saved).unwrap_or_default());
        }
    });
    let snapshot = content();
    let activities = snapshot.activities();
    let counted = match source {
        | DataSource::Bookmarks => {
            let unvalidated = snapshot.unvalidated_activities();
            let loaded = activities.iter().map(|(file, _)| file.path.as_str()).collect();
            let unvalidated = unvalidated.iter().map(|(file, _)| file.path.as_str()).collect();
            Counted::bookmarks(&bookmarks.read(), &loaded, &unvalidated)
        }
        | DataSource::Portfolio => Counted::portfolio(&paths, activities.len()),
    };
    let validated = activities
        .into_iter()
        .filter(|(file, _)| counted.paths.contains(&file.path))
        .collect::<Vec<_>>();
    let summary = counted.summary();
    let empty = validated.is_empty();
    let layout = tile_layout();
    let customized = layout != TileLayout::default();
    let editing = edit_tiles() && !empty;
    let arranging = editing && arrange_tiles();
    let (edit_icon, edit_label) = if editing {
        ("check", "Done editing")
    } else {
        ("settings", "Edit dashboard")
    };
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
                div { class: "dashboard-source",
                    SegmentedChoice { label: "Dashboard data", class: "vocabulary-choices dashboard-source-choices", value: source.as_ref().to_owned(),
                        choices: vec![("portfolio".into(), "Portfolio".into(), "Count validated activities that match the search and filters".into()), ("bookmarks".into(), "Bookmarks".into(), "Count every loaded and validated bookmark".into())],
                        onchange: move |value: String| {
                            view_memory::remember_portfolio(SOURCE_SETTING, &value);
                            chosen.set(DataSource::from_str(&value).unwrap_or_default());
                            if standalone {
                                nav.replace(Route::Dashboard { source: value });
                            }
                        }
                    }
                    span { class: "small muted dashboard-counted", role: "status", "{summary}" }
                }
                div { class: "dashboard-view-controls",
                    button { class: "dashboard-edit", r#type: "button", disabled: !tile_ready() || empty, "aria-expanded": editing, "aria-controls": "dashboard-toolbar", onclick: move |_| arrangement.toggle_editing(),
                        Icon { name: edit_icon }
                        "{edit_label}"
                    }
                    if !standalone { a { class: "dashboard-open", href: "dashboard?source={source.as_ref()}", target: "_blank", rel: "noopener noreferrer", "Open dashboard in new tab ↗" } }
                }
                div { id: "dashboard-toolbar", class: "dashboard-toolbar", role: "group", "aria-label": "Edit dashboard", hidden: !editing,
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
                    }
                }
            }
            if empty { div { class: "card empty dashboard-no-data", p { "{counted.advice()}" } } } else {
            div { class: "portfolio-dashboard", "data-dashboard-page": "portfolio", "data-positioned": arranging || layout.positioned(), "data-editing": editing, "data-arranging": arranging,
                for (position, tile) in tiles.into_iter().enumerate() {
                    TileFrame { key: "{tile.id.as_ref()}", arrangement, first: position == 0, last: position + 1 == tile_count, tile,
                        match tile.id {
                            TileId::Activities => rsx! { Metric { count: validated.len() } },
                            TileId::Organizations => rsx! { Metric { count: session::entities(&validated, "organizations").len() } },
                            TileId::Contributors => rsx! { Metric { count: session::entities(&validated, "contributors").len() } },
                            TileId::TopTopics => rsx! { TopicBars { counts: top_topics(&validated), total: validated.len() } },
                            TileId::Statuses => rsx! { StatusDonut { counts: session::distribution(validated.iter().map(|(_, value)| session::activity_status(value))) } },
                            TileId::Identifiers => rsx! { IdentifierDonut { counts: session::distribution(session::identifier_labels(&validated)) } },
                        }
                    }
                }
                if arranging && tile_count > 0 {
                    for cell in layout.empty_cells() {
                        div { key: "empty-{cell.row}-{cell.column}", class: if drop_cell() == Some(cell) { "dashboard-empty-cell is-drop-target" } else { "dashboard-empty-cell" }, "data-grid-cell": "{cell.row}-{cell.column}", style: "--tile-row:{cell.row};--tile-column:{cell.column}", "aria-hidden": "true",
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
                if tile_count == 0 { div { class: "card empty", p { "No dashboard tiles shown. Choose Edit dashboard, then Restore hidden tiles or Reset dashboard." } } }
            }
            }
            {children}
        }
    }
}
#[component]
fn Donut(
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
    rsx! { Donut { center_label: "unique IDs", empty_message: "No identifiers in these activities", description: Some("Unique values across these activities."), segments } }
}
#[component]
fn Metric(count: usize) -> Element {
    let digits = count.to_string().len();
    rsx! { strong { class: "metric-value", style: "--value-length:{digits}", "{count}" } }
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
    rsx! { Donut { center_label: "activities", empty_message: "No activities", segments } }
}
#[component]
fn TileControls(arrangement: Arrangement, tile: Tile, first: bool, last: bool) -> Element {
    let Arrangement {
        arranging,
        mut dragged,
        mut drop_cell,
        mut drop_tile,
        layout,
        ready,
        ..
    } = arrangement;
    let id = tile.id;
    let label = id.label();
    let free = arrangement.free();
    let mut sizes = id.sizes();
    sizes.sort_by_key(|size| (size.columns, size.rows));
    let choices = sizes.map(|size| {
        let fits = size == tile.size || layout.read().can_resize(id, size, free);
        let text = if fits { size.to_string() } else { format!("{size} (no room)") };
        (size, fits, text)
    });
    rsx! {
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
            select { class: "dashboard-tile-size", disabled: !ready(), "aria-label": "Size of {label}, columns by rows", title: "Size of {label}, columns by rows",
                onchange: move |event| {
                    let size = event.value().parse::<usize>().ok().and_then(|index| sizes.get(index).copied());
                    if let Some(size) = size {
                        arrangement.resize(id, size);
                    }
                },
                for (index, (size, fits, text)) in choices.into_iter().enumerate() {
                    option { key: "{index}", value: "{index}", selected: size == tile.size, disabled: !fits, "{text}" }
                }
            }
            button { r#type: "button", disabled: !ready() || first, "aria-label": "Move {label} up", title: "Move {label} up", onclick: move |_| arrangement.apply(layout().move_by(id, -1), &format!("Moved {label} up."), ORDER_NOT_SAVED), "↑" }
            button { r#type: "button", disabled: !ready() || last, "aria-label": "Move {label} down", title: "Move {label} down", onclick: move |_| arrangement.apply(layout().move_by(id, 1), &format!("Moved {label} down."), ORDER_NOT_SAVED), "↓" }
            button { class: "dashboard-tile-hide", r#type: "button", disabled: !ready(), "aria-label": "Hide {label}", title: "Hide {label}", onclick: move |_| arrangement.remove(id), "×" }
        }
    }
}
/// One tile: its title, its content, and while editing the controls that move, resize and hide it.
#[component]
fn TileFrame(arrangement: Arrangement, tile: Tile, first: bool, last: bool, children: Element) -> Element {
    let Arrangement {
        arranging,
        dragged,
        mut drop_tile,
        editing,
        layout,
        ..
    } = arrangement;
    let id = tile.id;
    let name = id.as_ref();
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
            article { class: "card dashboard-tile {id.class()}", "data-tile-id": name, "aria-labelledby": "dashboard-tile-{name}",
                if editing() { TileControls { arrangement, tile, first, last } }
                h3 { id: "dashboard-tile-{name}", class: "dashboard-tile-title", "{id.label()}" }
                div { class: "dashboard-tile-content", {children} }
            }
        }
    }
}
#[component]
fn TopicBars(counts: Vec<(String, usize)>, total: usize) -> Element {
    rsx! {
        if counts.is_empty() { p { class: "muted", "No keywords in these activities" } }
        else {
            p { class: "small muted", "Activities can appear under more than one topic." }
            for (label, count) in counts { div { class: "proportion", p { span { "{label}" } span { "{count}" } } progress { value: "{count}", max: "{total}", "aria-label": "{label}: {count} of {total} activities" } } }
        }
    }
}
