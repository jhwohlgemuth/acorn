//! Portfolio dashboard: its settings, its tiles and the controls that arrange them.
use super::chart::{Bars, CoverageBars, Donut, Empty, Insight, Metric, Popup, Table, TrendLine};
use super::data::{sentence_case, Content, Update};
use super::{
    ChartForm, Counted, DataSource, EditEvent, GridCell, PointerAction, PointerPhase, Purpose, Tile, TileId, TileLayout, TilePointer, TileSize,
    LARGEST, SMALLEST,
};
use crate::details::{self, Detail};
use crate::page_settings::{PageSection, SettingsSection};
use crate::planning::bookmarks::ActivityBookmarks;
use crate::script;
use crate::ui::{Icon, Route, SegmentedChoice};
use crate::view_memory;
use crate::window_sync;
use crate::WorkspaceContent;
use acorn_schema::util::constants::workspace::keys::LAYOUT_DASHBOARD;
use acorn_web::session::Workspace;
use core::str::FromStr;
use dioxus::core::spawn_forever;
use dioxus::html::geometry::ClientPoint;
use dioxus::prelude::*;
use strum::IntoEnumIterator;

const FORM_NOT_SAVED: &str = "Chart form changed, but could not be saved on this device.";
const ORDER_NOT_SAVED: &str = "Tile order changed, but could not be saved on this device.";
const PLACEMENT_NOT_SAVED: &str = "Tile placement changed, but could not be saved on this device.";
const SIZE_NOT_SAVED: &str = "Tile size changed, but could not be saved on this device.";
/// Portfolio setting that remembers the last source chosen.
const SOURCE_SETTING: &str = "dashboardSource";
const VISIBILITY_NOT_SAVED: &str = "Tile visibility changed, but could not be saved on this device.";
/// Tile layout with the state of an edit in progress.
#[derive(Clone, Copy, PartialEq)]
struct Arrangement {
    /// Whether the list of tiles to add is open.
    adding: Signal<bool>,
    arranging: Signal<bool>,
    /// Where the tile being dragged would cover another.
    blocked: Signal<Option<(GridCell, TileSize)>>,
    /// Columns the grid has at its current width.
    columns: Signal<u8>,
    dragged: Signal<Option<TileId>>,
    editing: Signal<bool>,
    /// The tile that a keyboard picked up.
    held: Signal<Option<TileId>>,
    layout: Signal<TileLayout>,
    /// What the layout becomes if the tile being dragged is dropped now.
    preview: Signal<Option<TileLayout>>,
    ready: Signal<bool>,
    /// The last step a keyboard took, for screen readers.
    said: Signal<String>,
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
    /// Preview what a dragging pointer asks for, and keep it once the tile is dropped.
    fn follow(mut self, pointer: &TilePointer) {
        if let Ok(id) = TileId::from_str(&pointer.tile) {
            let layout = self.layout.peek().clone();
            let cell = if pointer.action == PointerAction::Move && self.places() {
                layout.cell_from(id, None, pointer.columns, pointer.rows)
            } else {
                None
            };
            let next = match (pointer.action, cell) {
                | (PointerAction::Move, Some(cell)) => layout.place_at(id, cell),
                | (PointerAction::Move, None) => TileId::from_str(&pointer.over).map_or(layout.clone(), |over| layout.move_to(id, over)),
                | (PointerAction::Resize, _) => layout.resize_toward(id, pointer.columns, pointer.rows, self.free()),
            };
            let blocked = cell
                .filter(|cell| !layout.can_place(id, *cell))
                .zip(layout.tile(id).map(|tile| tile.size));
            let changed = next != layout;
            match pointer.phase {
                | PointerPhase::Preview => {
                    self.dragged.set(Some(id));
                    self.blocked.set(blocked);
                    self.preview.set(changed.then_some(next));
                }
                | PointerPhase::Cancel | PointerPhase::Drop => {
                    if pointer.phase == PointerPhase::Drop && blocked.is_some() {
                        script::notify_dashboard(&format!("No room there. {} stays where it was.", id.label()), "warning");
                    } else if pointer.phase == PointerPhase::Drop && changed {
                        self.keep(id, pointer.action, next);
                    }
                    self.release();
                }
            }
        }
    }
    /// Whether tiles show their controls: people asked for them, or place tiles freely, which needs them.
    fn editable(self) -> bool {
        (self.editing)() || (self.arranging)()
    }
    /// Whether tiles keep the places people gave them, so a change to one leaves the others where they are.
    fn free(self) -> bool {
        (self.arranging)() || self.layout.read().positioned()
    }
    /// Save the result of a drag.
    fn keep(self, id: TileId, action: PointerAction, next: TileLayout) {
        let label = id.label();
        let place = next
            .reading_order()
            .iter()
            .position(|tile| tile.id == id)
            .unwrap_or_default()
            .saturating_add(1);
        let size = next.tile(id).map_or_else(String::new, |tile| tile.size.spoken());
        match (action, next.tile(id).and_then(|tile| tile.cell)) {
            | (PointerAction::Move, Some(GridCell { row, column })) => {
                self.apply(next, &format!("{label} placed at row {row}, column {column}."), PLACEMENT_NOT_SAVED)
            }
            | (PointerAction::Move, None) => self.apply(next, &format!("{label} moved to place {place}."), ORDER_NOT_SAVED),
            | (PointerAction::Resize, _) => self.apply(next, &format!("{label} is {size}."), SIZE_NOT_SAVED),
        }
    }
    /// Act on a key pressed on the handle of the tile that was picked up.
    fn press(self, id: TileId, event: &KeyboardEvent) {
        let step = match event.key() {
            | Key::ArrowDown => Some((0, 1)),
            | Key::ArrowLeft => Some((-1, 0)),
            | Key::ArrowRight => Some((1, 0)),
            | Key::ArrowUp => Some((0, -1)),
            | _ => None,
        };
        if (self.held)() == Some(id) {
            if let Some((columns, rows)) = step {
                event.prevent_default();
                if event.modifiers().shift() {
                    self.step_size(id, columns, rows);
                } else {
                    self.step(id, columns, rows);
                }
            } else if event.key() == Key::Escape {
                event.prevent_default();
                event.stop_propagation();
                self.put_back();
            }
        }
    }
    /// Start moving a tile by keyboard, or drop the one that was picked up.
    fn pick_up_or_drop(mut self, id: TileId) {
        let label = id.label();
        if (self.held)() != Some(id) {
            self.release();
            self.dragged.set(Some(id));
            self.held.set(Some(id));
            script::notify_dashboard(
                &format!("{label} picked up. Arrow keys move it, Shift with an arrow key resizes it, Enter drops it and Escape puts it back."),
                "info",
            );
        } else if (self.blocked)().is_some() {
            self.said.set(format!("No room there. Move {label} on, or press Escape to put it back."));
        } else {
            let layout = (self.layout)();
            let next = (self.preview)().unwrap_or_else(|| layout.clone());
            let resized = next.tile(id).map(|tile| tile.size) != layout.tile(id).map(|tile| tile.size);
            let moved = next.cell(id) != layout.cell(id);
            let action = if resized && !moved { PointerAction::Resize } else { PointerAction::Move };
            self.release();
            if next == layout {
                script::notify_dashboard(&format!("{label} dropped where it was."), "info");
            } else {
                self.keep(id, action, next);
            }
        }
    }
    /// Whether a tile moves by columns and rows rather than by order.
    fn places(self) -> bool {
        (self.columns)() == 12 && self.free()
    }
    /// End a keyboard move without keeping it.
    fn put_back(self) {
        if let Some(id) = (self.held)() {
            self.release();
            script::notify_dashboard(&format!("{} is back where it was.", id.label()), "info");
        }
    }
    /// End a drag, showing the layout as it is saved.
    fn release(mut self) {
        self.blocked.set(None);
        self.dragged.set(None);
        self.held.set(None);
        self.preview.set(None);
        self.said.set(String::new());
    }
    /// Draw a tile's counts in another form.
    fn reform(self, id: TileId, form: ChartForm) {
        let next = (self.layout)().reform(id, form);
        self.apply(
            next,
            &format!("{} is shown as {}.", id.label(), form.label().to_lowercase()),
            FORM_NOT_SAVED,
        );
    }
    /// Remove a tile and move focus to its neighbor.
    fn remove(self, id: TileId) {
        let layout = (self.layout)();
        self.apply(layout.set_visible(id, false), &format!("{} removed.", id.label()), VISIBILITY_NOT_SAVED);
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
            self.apply(next, &format!("{} is {}.", id.label(), size.spoken()), SIZE_NOT_SAVED);
        }
    }
    /// Move the tile that was picked up by one place, or by one column or row once tiles are placed freely.
    fn step(mut self, id: TileId, columns: i32, rows: i32) {
        let layout = (self.preview)().unwrap_or_else(|| (self.layout)());
        let own = layout.tile(id).map(|tile| tile.size);
        if self.places() {
            let from = (self.blocked)().map(|(cell, _)| cell);
            if let Some((GridCell { row, column }, size)) = layout.cell_from(id, from, columns, rows).zip(own) {
                let cell = GridCell { row, column };
                let fits = layout.can_place(id, cell);
                self.blocked.set((!fits).then_some((cell, size)));
                self.show(layout.place_at(id, cell));
                self.said
                    .set(format!("Row {row}, column {column}.{}", if fits { "" } else { " No room." }));
            }
        } else {
            let next = layout.move_by(id, if columns.saturating_add(rows) < 0 { -1 } else { 1 });
            let (place, count) = (next.place(id), next.shown().count());
            self.show(next);
            self.said.set(format!("Place {place} of {count}."));
        }
    }
    /// Give the tile that was picked up its next size in a direction.
    fn step_size(mut self, id: TileId, columns: i32, rows: i32) {
        let layout = (self.preview)().unwrap_or_else(|| (self.layout)());
        self.blocked.set(None);
        let said = match layout.resize_step(id, columns, rows, self.free()) {
            | Some((size, true)) => {
                self.show(layout.resize(id, size, self.free()));
                size.spoken()
            }
            | Some((size, false)) => format!("No room for {}", size.spoken()),
            | None => "No further size that way".to_owned(),
        };
        self.said.set(format!("{said}."));
    }
    /// Preview a layout, which is nothing to preview when it is the saved one.
    fn show(mut self, next: TileLayout) {
        let changed = next != *self.layout.peek();
        self.preview.set(changed.then_some(next));
    }
    /// Show or hide the controls on each tile. Hiding them also ends arranging and any drag.
    fn show_controls(mut self, shown: bool) {
        self.editing.set(shown);
        self.arranging.set(shown && (self.arranging)());
        self.release();
    }
    /// Show or hide the empty cells that tiles can be placed in.
    /// Tiles show their controls meanwhile, and the choice to show or hide those stays as it was for when this ends.
    fn toggle_arranging(mut self) {
        self.arranging.toggle();
        self.release();
    }
}
/// The dashboard section; `children` follow the tiles.
///
/// A tab that shows only the dashboard has nothing that changes it.
///
/// `paths` name the validated activities that match the Portfolio search and filters, which tiles count unless people choose their bookmarks instead.
///
/// `address` is the source named by the address of a tab that shows only the dashboard.
/// That tab keeps its choice in its address, so it survives a reload and other tabs cannot change it.
#[component]
pub(crate) fn Dashboard(paths: Vec<String>, address: Option<String>, children: Element) -> Element {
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
    let arrange_tiles = use_signal(|| false);
    let dragged = use_signal(|| None::<TileId>);
    let preview = use_signal(|| None::<TileLayout>);
    let blocked = use_signal(|| None::<(GridCell, TileSize)>);
    let mut adding = use_signal(|| false);
    let settings = PageSection::Dashboard.use_settings();
    let saved_controls = settings.use_value("tileControls", false);
    let no_controls = use_signal(|| false);
    // A tab that shows only the dashboard never shows tile controls, whatever is saved for Portfolio.
    let edit_tiles = if standalone { no_controls } else { saved_controls };
    let mut columns = use_signal(|| 12_u8);
    let held = use_signal(|| None::<TileId>);
    let said = use_signal(String::new);
    let arrangement = Arrangement {
        adding,
        arranging: arrange_tiles,
        blocked,
        columns,
        dragged,
        editing: edit_tiles,
        held,
        layout: tile_layout,
        preview,
        ready: tile_ready,
        said,
    };
    use_future(move || async move {
        let saved = script::read_dashboard_layout().await.ok().flatten();
        if let Some(saved) = saved.as_deref().and_then(TileLayout::from_saved) {
            tile_layout.set(saved);
        }
        tile_ready.set(true);
    });
    use_future(move || async move {
        let mut changes = window_sync::subscribe_storage(LAYOUT_DASHBOARD);
        // The storage event carries the new value; the layout is read back from storage instead.
        while changes.recv::<serde_json::Value>().await.is_ok() {
            let saved = script::read_dashboard_layout().await.ok().flatten();
            tile_layout.set(saved.as_deref().and_then(TileLayout::from_saved).unwrap_or_default());
        }
    });
    // Kept while people rearrange tiles, which previews a layout at every step without changing what is counted.
    let counted_memo = use_memo(use_reactive!(|(paths, source)| {
        let snapshot = content.read();
        let activities = snapshot.portfolio();
        match source {
            | DataSource::Bookmarks => {
                let unvalidated = snapshot.unvalidated_activities();
                let loaded = activities.iter().map(|(file, _)| file.path.as_str()).collect();
                let unvalidated = unvalidated
                    .iter()
                    .filter(|(file, _)| file.is_project())
                    .map(|(file, _)| file.path.as_str())
                    .collect();
                Counted::bookmarks(&bookmarks.read(), &loaded, &unvalidated)
            }
            | DataSource::Portfolio => Counted::portfolio(&paths, activities.len()),
        }
    }));
    let counted = counted_memo.read();
    let summary = counted.summary();
    let empty = counted.paths.is_empty();
    let customized = tile_layout() != TileLayout::default();
    let layout = preview().unwrap_or(tile_layout());
    let editing = arrangement.editable() && !empty && !standalone;
    let arranging = editing && arrange_tiles();
    let tiles = layout.reading_order();
    let tile_count = tiles.len();
    let tile_noun = if tile_count == 1 { "tile" } else { "tiles" };
    let locked = !tile_ready() || empty;
    let source_choice = rsx! {
        div { class: "result-filters dashboard-source",
            span { class: "muted", "Source" }
            SegmentedChoice { label: "Dashboard source", class: "vocabulary-choices dashboard-source-choices", value: source.as_ref().to_owned(),
                choices: vec![("portfolio".into(), "Portfolio".into(), "Count validated activities that match the search and filters".into()), ("bookmarks".into(), "Bookmarks".into(), "Count every loaded and validated bookmark".into())],
                onchange: move |value: String| {
                    view_memory::remember_portfolio(SOURCE_SETTING, &value);
                    chosen.set(DataSource::from_str(&value).unwrap_or_default());
                    if standalone {
                        nav.replace(Route::Dashboard { source: value });
                    }
                }
            }
        }
    };
    rsx! {
        details { class: "card section-card portfolio-section portfolio-dashboard-section", "aria-label": "Dashboard", open: true,
            summary { class: "section-card-summary", title: "Show or hide the dashboard",
                span { class: "section-card-mark", "aria-hidden": "true", Icon { name: "chart" } }
                h2 { class: "section-card-title", "Dashboard" }
                span { class: "section-card-meta", "{tile_count} {tile_noun}" }
            }
            if standalone {
                div { class: "result-controls dashboard-viewing", {source_choice} span { class: "dashboard-counted dashboard-spoken", role: "status", "{summary}" } }
            } else {
                SettingsSection { settings, class: "result-settings dashboard-settings", resettable: false,
                    badge: rsx! { span { class: "dashboard-counted", role: "status", "{summary}" } },
                    div { class: "result-controls",
                        {source_choice}
                        div { class: "result-filters dashboard-sort",
                            span { class: "muted", "Sort" }
                            SegmentedChoice { label: "Sort dashboard tiles", class: "vocabulary-choices dashboard-sort-choices", value: layout.sorted_as().to_owned(), disabled: locked,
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
                        div { class: "result-filters dashboard-controls",
                            span { class: "muted", "Tile controls" }
                            SegmentedChoice { label: "Tile controls", class: "vocabulary-choices dashboard-controls-choices", value: if editing { "show" } else { "hide" }, disabled: locked,
                                choices: vec![("hide".into(), "Hide".into(), "Show tiles without their controls".into()), ("show".into(), "Show".into(), "Show the controls that move, resize, redraw and remove each tile".into())],
                                onchange: move |value: String| arrangement.show_controls(value == "show")
                            }
                        }
                        div { class: "dashboard-buttons",
                            button { class: "dashboard-reset", r#type: "button", disabled: locked || !customized, "aria-label": "Reset dashboard", title: "Go back to the original tiles and their layout", onclick: move |_| arrangement.reset(), Icon { name: "reset" } "Reset" }
                        }
                    }
                }
                div { class: "catalog-toolbar dashboard-toolbar", role: "group", "aria-label": "Dashboard actions",
                    button { class: "dashboard-arrange", r#type: "button", disabled: locked, "aria-label": "Place freely", "aria-pressed": arranging, title: "Place freely: show empty grid cells for placing tiles", onclick: move |_| arrangement.toggle_arranging(), Icon { name: "move" } }
                    button { id: "dashboard-add", class: "dashboard-add", r#type: "button", disabled: locked, "aria-label": "Add tile", "aria-haspopup": "dialog", title: "Add tile", onclick: move |_| adding.set(true), Icon { name: "plus" } }
                    a { class: "dashboard-open", href: "dashboard?source={source.as_ref()}", target: "_blank", rel: "noopener noreferrer", "aria-label": "Open dashboard in new tab", title: "Open dashboard in new tab", Icon { name: "external" } }
                }
            }
            if empty { div { class: "card empty dashboard-no-tiles dashboard-no-data", span { class: "tile-empty-mark", "aria-hidden": "true", Icon { name: "chart" } } p { "{counted.advice()}" } } } else {
            div { class: "portfolio-dashboard", "data-dashboard-page": "portfolio", "data-positioned": arranging || layout.positioned(), "data-editing": editing, "data-arranging": arranging,
                onmounted: move |_| async move {
                    script::place_tile_popups();
                    if !standalone {
                        let mut events = script::edit_dashboard_tiles();
                        while let Ok(event) = events.recv::<EditEvent>().await {
                            match event {
                                | EditEvent::Columns { count } => columns.set(count),
                                | EditEvent::Leave => arrangement.put_back(),
                                | EditEvent::Pointer(pointer) => arrangement.follow(&pointer),
                            }
                        }
                    }
                },
                for (position, tile) in tiles.into_iter().enumerate() {
                    TileFrame { key: "{tile.id.as_ref()}", arrangement, first: position == 0, last: position + 1 == tile_count, tile, style: layout.style(&tile), counted: counted_memo }
                }
                if arranging && tile_count > 0 {
                    for cell in layout.empty_cells() {
                        div { key: "empty-{cell.row}-{cell.column}", class: "dashboard-empty-cell", "data-grid-cell": "{cell.row}-{cell.column}", style: "--tile-row:{cell.row};--tile-column:{cell.column}", "aria-hidden": "true" }
                    }
                }
                if let Some((cell, size)) = blocked() { div { class: "dashboard-no-room", style: "--tile-row:{cell.row};--tile-column:{cell.column};--tile-rows:{size.rows};--tile-columns:{size.columns}", "aria-hidden": "true", "No room" } }
                if tile_count == 0 && tile_ready() {
                    div { class: "card empty dashboard-no-tiles",
                        span { class: "tile-empty-mark", "aria-hidden": "true", Icon { name: "portfolio" } }
                        h3 { "No tiles on the dashboard" }
                        if standalone { p { "Tiles that you add on the Portfolio page show here at once." } }
                        else {
                            p { "Add the numbers and charts you want to see, or go back to the original six." }
                            div { class: "actions",
                                button { class: "dashboard-empty-add primary", r#type: "button", "aria-haspopup": "dialog", onclick: move |_| adding.set(true), Icon { name: "plus" } "Add tiles" }
                                button { r#type: "button", onclick: move |_| arrangement.reset(), Icon { name: "reset" } "Restore the original tiles" }
                            }
                        }
                    }
                }
            }
            }
            if editing {
                p { id: "dashboard-keys", class: "dashboard-spoken", "Press Enter to pick up the tile and move it with the arrow keys." }
                p { class: "dashboard-spoken dashboard-steps", role: "status", "{said}" }
            }
            if adding() && !standalone { TileCatalog { arrangement, counted: counted_memo } }
            {children}
        }
    }
}
/// Icon button for a tile's size, which its name and tooltip give, that opens a grid to choose another by its bottom right corner.
///
/// The grid keeps the focus and names the size that people point at or reach with the arrow keys.
/// A size without room is marked and cannot be chosen.
#[component]
fn SizePicker(arrangement: Arrangement, tile: Tile) -> Element {
    let Arrangement { layout, ready, .. } = arrangement;
    let id = tile.id;
    let label = id.label();
    let trigger = format!("dashboard-size-{}", id.as_ref());
    let mut open = use_signal(|| false);
    let mut pointed = use_signal(|| tile.size);
    // Where the pointer was last seen, or nothing after the grid was opened from the keyboard.
    let mut resting = use_signal(|| None::<ClientPoint>);
    let fitting = if open() {
        layout.read().fitting_sizes(id, arrangement.free())
    } else {
        Vec::new()
    };
    let size = pointed();
    let fits = |size: TileSize| size == tile.size || fitting.contains(&size);
    let note = match (size == tile.size, fits(size)) {
        | (true, _) => "Current size",
        | (false, true) => "",
        | (false, false) => "No room",
    };
    let covers = |size: TileSize, column: u8, row: u8| column <= size.columns && row <= size.rows;
    let close = use_callback({
        let trigger = trigger.clone();
        move |()| {
            open.set(false);
            script::focus_element(&trigger);
        }
    });
    let choose = use_callback(move |size: TileSize| {
        if size == tile.size || layout.peek().can_resize(id, size, arrangement.free()) {
            close.call(());
            arrangement.resize(id, size);
        }
    });
    // Browsers report that the pointer entered a cell when the grid opens under a mouse that is not moving.
    // Only a pointer that moved may choose, or it would replace a size picked with the keyboard.
    let mut point = move |event: PointerEvent, size: TileSize| {
        let place = event.client_coordinates();
        let moved = resting.peek().is_some_and(|before| before != place);
        resting.set(Some(place));
        if moved {
            pointed.set(size);
        }
    };
    let press = move |event: KeyboardEvent| {
        let step = match event.key() {
            | Key::ArrowDown => Some((0, 1)),
            | Key::ArrowLeft => Some((-1, 0)),
            | Key::ArrowRight => Some((1, 0)),
            | Key::ArrowUp => Some((0, -1)),
            | _ => None,
        };
        let chosen = event.key() == Key::Enter || event.key() == Key::Character(" ".to_owned());
        if let Some((columns, rows)) = step {
            event.prevent_default();
            pointed.set(pointed().changed(columns, rows));
        } else if chosen {
            event.prevent_default();
            choose.call(pointed());
        } else if event.key() == Key::Escape {
            event.prevent_default();
            event.stop_propagation();
            close.call(());
        }
    };
    rsx! {
        div { class: "dashboard-size",
            // Pressing the button keeps the focus in an open grid, so that the click closes it instead of opening it again.
            button { id: "{trigger}", class: "dashboard-tile-size", r#type: "button", disabled: !ready(), "aria-haspopup": "grid", "aria-expanded": open(), "aria-label": "Size of {label}, {tile.size.spoken()}", title: "Size of {label}: {tile.size}",
                onkeydown: move |_| resting.set(None),
                onmousedown: move |event| if open() { event.prevent_default() },
                onpointerdown: move |event| resting.set(Some(event.client_coordinates())),
                onclick: move |_| { pointed.set(tile.size); open.toggle(); },
                Icon { name: "size" }
            }
            if open() {
                div { class: "dashboard-size-picker",
                    div { class: "dashboard-size-grid", role: "grid", tabindex: "0", "aria-label": "Size of {label}, columns by rows", "aria-activedescendant": "{trigger}-{size.columns}-{size.rows}",
                        onmounted: move |event| async move { let _ = event.set_focus(true).await; },
                        onfocusout: move |_| open.set(false),
                        onkeydown: press,
                        onpointerleave: move |event| point(event, tile.size),
                        for row in 1..=LARGEST.rows { div { key: "{row}", role: "row", "aria-hidden": row < SMALLEST.rows,
                            for (column, cell) in (1..=LARGEST.columns).map(|column| (column, TileSize::new(column, row).changed(0, 0))) {
                                span { key: "{column}", id: "{trigger}-{column}-{row}", class: "dashboard-size-cell", role: "gridcell",
                                    "aria-label": cell.spoken(), "aria-selected": cell == tile.size, "aria-disabled": !fits(cell), "aria-hidden": column < SMALLEST.columns,
                                    "data-chosen": covers(size, column, row), "data-current": covers(tile.size, column, row), "data-refused": covers(size, column, row) && !fits(size),
                                    onpointerenter: move |event| point(event, cell),
                                    onclick: move |_| choose.call(cell),
                                }
                            }
                        } }
                    }
                    p { class: "dashboard-size-name", "aria-hidden": "true", strong { "{size}" } span { "{note}" } }
                }
            }
        }
    }
}
/// Every tile by purpose, each with a button that adds it to the dashboard or removes it.
#[component]
fn TileCatalog(arrangement: Arrangement, counted: Memo<Counted>) -> Element {
    let content = use_context::<WorkspaceContent>().0;
    let empty_memo = use_memo(move || {
        let (snapshot, counted) = (content.read(), counted.read());
        let records = counted.records(&snapshot);
        TileId::iter().filter(|id| Content::of(*id, &records).is_empty()).collect::<Vec<_>>()
    });
    let empty = empty_memo.read();
    let Arrangement { mut adding, layout, .. } = arrangement;
    let customized = layout() != TileLayout::default();
    let mut result = use_signal(String::new);
    let close = use_callback(move |()| {
        script::close_dashboard_catalog();
        adding.set(false);
    });
    let toggle = use_callback(move |id: TileId| {
        let current = layout();
        let shown = current.shown().any(|tile| tile.id == id);
        let (next, change) = if shown {
            (current.set_visible(id, false), "removed")
        } else {
            (current.add(id), "added")
        };
        let count = next.shown().count();
        let noun = if count == 1 { "tile" } else { "tiles" };
        arrangement.apply(next, &format!("{} {change}.", id.label()), VISIBILITY_NOT_SAVED);
        result.set(format!("{} {change}. {count} {noun} on the dashboard.", id.label()));
    });
    // The button turns off once it is used, so the focus moves on before it is lost.
    let reset = use_callback(move |()| {
        script::focus_element("dashboard-catalog-done");
        arrangement.reset();
        let count = TileLayout::default().shown().count();
        result.set(format!("Dashboard reset. {count} tiles on the dashboard."));
    });
    rsx! {
        dialog { id: "dashboard-catalog", class: "dashboard-catalog", "aria-labelledby": "dashboard-catalog-title",
            onmounted: move |_| script::open_dashboard_catalog(),
            onkeydown: move |event| { if event.key() == Key::Escape { event.prevent_default(); event.stop_propagation(); close.call(()); } },
            div { class: "dashboard-catalog-heading",
                h2 { id: "dashboard-catalog-title", "Add a tile" }
                button { class: "dashboard-catalog-reset", r#type: "button", disabled: !customized, title: "Go back to the original tiles and their layout", onclick: move |_| reset.call(()), Icon { name: "reset" } "Reset" }
                button { id: "dashboard-catalog-done", class: "dashboard-catalog-close", r#type: "button", autofocus: true, onclick: move |_| close.call(()), "Done" }
            }
            for purpose in Purpose::iter() {
                section { key: "{purpose:?}", class: "dashboard-catalog-group", "aria-labelledby": "dashboard-catalog-{purpose:?}",
                    h3 { id: "dashboard-catalog-{purpose:?}", "{purpose.label()}" }
                    ul {
                        for (id, shown) in TileId::iter().filter(|id| id.purpose() == purpose).map(|id| (id, layout.read().shown().any(|tile| tile.id == id))) {
                            li { key: "{id.as_ref()}", "data-catalog-tile": id.as_ref(), "data-shown": shown,
                                span { class: "dashboard-catalog-mark", "aria-hidden": "true", Icon { name: id.icon() } }
                                div { class: "dashboard-catalog-about",
                                    div { class: "dashboard-catalog-name",
                                        strong { "{id.label()}" }
                                        if empty.contains(&id) { span { class: "small dashboard-catalog-empty", title: "Nothing to show for these activities", Icon { name: "info" } "Nothing to show" } }
                                    }
                                    span { class: "small muted", "{id.description()}" }
                                }
                                button { r#type: "button", class: if shown { "danger" } else { "primary" }, "aria-label": if shown { "Remove {id.label()}" } else { "Add {id.label()}" }, onclick: move |_| toggle.call(id),
                                    if shown { Icon { name: "x" } "Remove" } else { Icon { name: "plus" } "Add" }
                                }
                            }
                        }
                    }
                }
            }
            p { class: "small muted dashboard-catalog-result", role: "status", "{result}" }
        }
    }
}
#[component]
fn TileControls(arrangement: Arrangement, tile: Tile, first: bool, last: bool) -> Element {
    let Arrangement { held, layout, ready, .. } = arrangement;
    let id = tile.id;
    let label = id.label();
    let free = arrangement.free();
    let forms = id.forms();
    let choice = |form: &ChartForm| {
        (
            form.as_ref().to_owned(),
            form.label().to_owned(),
            format!("Show as {}", form.label().to_lowercase()),
        )
    };
    rsx! {
        div { class: "dashboard-tile-controls", role: "group", "aria-label": "{label} tile controls",
            button { class: "dashboard-drag-handle", r#type: "button", disabled: !ready(), "aria-pressed": held() == Some(id), "aria-describedby": "dashboard-keys", "aria-label": if free { "Drag {label} to place" } else { "Drag {label} to reorder" }, title: if free { "Drag {label} to where it fits, or press Enter and use the arrow keys" } else { "Drag {label} to reorder, or press Enter and use the arrow keys" },
                onclick: move |_| arrangement.pick_up_or_drop(id),
                onkeydown: move |event| arrangement.press(id, &event),
                "⋮⋮"
            }
            SizePicker { arrangement, tile }
            if forms.len() > 1 {
                SegmentedChoice { label: "Show {label} as", class: "vocabulary-choices dashboard-tile-form", value: tile.form.map(|form| form.as_ref().to_owned()).unwrap_or_default(), disabled: !ready(),
                    choices: forms.iter().map(choice).collect::<Vec<_>>(),
                    icons: forms.iter().map(|form| form.icon()).collect::<Vec<_>>(),
                    onchange: move |value: String| {
                        if let Ok(form) = ChartForm::from_str(&value) {
                            arrangement.reform(id, form);
                        }
                    }
                }
            }
            div { class: "dashboard-tile-order",
                button { class: "dashboard-tile-up", r#type: "button", disabled: !ready() || first, "aria-label": "Move {label} up", title: "Move {label} up", onclick: move |_| arrangement.apply(layout().move_by(id, -1), &format!("Moved {label} up."), ORDER_NOT_SAVED), "↑" }
                button { r#type: "button", disabled: !ready() || last, "aria-label": "Move {label} down", title: "Move {label} down", onclick: move |_| arrangement.apply(layout().move_by(id, 1), &format!("Moved {label} down."), ORDER_NOT_SAVED), "↓" }
                button { class: "dashboard-tile-remove", r#type: "button", disabled: !ready(), "aria-label": "Remove {label}", title: "Remove {label}", onclick: move |_| arrangement.remove(id), Icon { name: "x" } }
            }
        }
    }
}
/// One tile: its title, its content, and while editing the controls that move, resize and remove it.
#[component]
fn TileFrame(arrangement: Arrangement, tile: Tile, style: String, first: bool, last: bool, counted: Memo<Counted>) -> Element {
    let workspace = use_context::<WorkspaceContent>().0;
    let dragged = arrangement.dragged;
    let editing = arrangement.editable();
    let id = tile.id;
    let content_memo = use_memo(move || {
        let (snapshot, counted) = (workspace.read(), counted.read());
        Content::of(id, &counted.records(&snapshot))
    });
    let content = content_memo();
    let name = id.as_ref();
    let most_updates = match tile.size.rows {
        | 0..=2 => 1,
        | 3 => 2,
        | 4 => 4,
        | 5 => 6,
        | 6 => 8,
        | _ => 10,
    };
    let detail = match &content {
        | Content::Updates(updates) if updates.len() > most_updates => Some(format!("latest {most_updates} of {}", updates.len())),
        | Content::Counts(_) | Content::Updates(_) => None,
        | Content::Coverage(coverage) => {
            let noun = if coverage.total == 1 { "activity" } else { "activities" };
            Some(format!("of {} {noun}", coverage.total))
        }
        | Content::Figure(figure) => figure.detail.clone(),
        | Content::Trend(trend) => (!trend.points.is_empty()).then(|| format!("by {}", trend.period.name().to_lowercase())),
    };
    let bars = match tile.size.rows {
        | 0..=2 => 2,
        | 3 => 4,
        | 4 => 6,
        | 5 | 6 => 8,
        | 7 => 10,
        | _ => 12,
    };
    let kind = match &content {
        | Content::Counts(_) => "count-tile",
        | Content::Coverage(_) => "coverage-tile",
        | Content::Figure(_) => "metric",
        | Content::Trend(_) => "trend-tile",
        | Content::Updates(_) => "updates-tile",
    };
    let class = if dragged() == Some(id) {
        "dashboard-slot is-dragging"
    } else {
        "dashboard-slot"
    };
    rsx! {
        div { class, style,
            article { class: "card dashboard-tile {kind}", "data-tile-id": name, "data-form": tile.form.map(|form| form.as_ref().to_owned()), "aria-labelledby": "dashboard-tile-{name}",
                if editing { TileControls { arrangement, tile, first, last } }
                div { class: "dashboard-tile-heading",
                    h3 { id: "dashboard-tile-{name}", class: "dashboard-tile-title", title: id.label(), "{id.label()}" }
                    if let Some(detail) = detail { span { class: "small muted", "{detail}" } }
                }
                div { class: "dashboard-tile-content",
                    match (content, tile.form) {
                        (Content::Figure(figure), _) => rsx! { Metric { figure, title: id.label(), about: id.description() } },
                        (Content::Coverage(coverage), _) => rsx! { CoverageBars { coverage, limit: bars } },
                        (Content::Counts(tally), Some(ChartForm::Donut)) => rsx! { Donut { id, tally } },
                        (Content::Counts(tally), Some(ChartForm::Table)) => rsx! { Table { rows: tally.categories, note: tally.note.map(str::to_owned), empty: tally.empty, label: id.label(), category: id.category() } },
                        (Content::Counts(tally), _) => rsx! { Bars { tally, limit: bars } },
                        (Content::Trend(trend), Some(ChartForm::Table)) => rsx! { Table { category: trend.period.name(), rows: trend.points, note: trend.note, empty: trend.empty, label: id.label() } },
                        (Content::Trend(trend), _) => rsx! { TrendLine { trend, label: id.label() } },
                        (Content::Updates(updates), _) => rsx! { Updates { updates: updates.into_iter().take(most_updates).collect::<Vec<_>>() } },
                    }
                }
                // Dragging the corner is a shortcut for the size grid, which assistive technology uses.
                if editing { span { class: "dashboard-resize-handle", title: "Drag to resize {id.label()}", "aria-hidden": "true" } }
            }
        }
    }
}
/// The latest logbook entries, each opening its activity.
#[component]
fn Updates(updates: Vec<Update>) -> Element {
    let content = use_context::<WorkspaceContent>().0;
    let drawer = use_context::<Signal<Option<Detail>>>();
    let mut workspace = use_context::<Signal<Workspace>>();
    let mut marked = use_signal(|| None::<usize>);
    let open = use_callback(move |path: String| {
        let snapshot = content();
        let detail = snapshot
            .files
            .iter()
            .find(|file| file.path == path)
            .map(|file| Detail::file(file, &snapshot));
        if let Some(detail) = detail {
            workspace.write().selected = Some(path);
            details::open(drawer, detail);
        }
    });
    let popup = marked().and_then(|index| updates.get(index)).map(|update| Insight {
        title: update.title.clone(),
        value: update.date.clone(),
        share: update.health.as_deref().map(sentence_case),
        about: update.summary.clone(),
        ..Insight::default()
    });
    rsx! {
        if updates.is_empty() { Empty { icon: "history", message: "No logbook entries in these activities" } }
        else {
            ol { class: "updates", onpointerleave: move |event| if event.pointer_type() == "mouse" { marked.set(None) },
                for (index, Update { path, title, date, timestamp, summary, health }) in updates.into_iter().enumerate() { li { key: "{index}-{path}",
                    button { r#type: "button", class: "update", "data-anchor": marked() == Some(index),
                        onpointerenter: move |_| marked.set(Some(index)),
                        onfocusin: move |_| marked.set(Some(index)),
                        onfocusout: move |_| marked.set(None),
                        onclick: move |_| { marked.set(None); open.call(path.clone()); },
                        span { class: "update-title", "{title}" }
                        time { class: "update-date", datetime: "{timestamp}", "{date}" }
                        span { class: "update-summary",
                            if let Some(health) = health { span { class: "update-health", "data-health": "{health}", "{sentence_case(&health)}" } " " }
                            "{summary}"
                        }
                    }
                } }
            }
            for insight in popup { Popup { key: "{insight.title}{insight.value}", insight, onclose: move |()| marked.set(None) } }
        }
    }
}
