//! Portfolio dashboard: which tiles it shows, how large each one is and where it sits.
use crate::planning::bookmarks::ActivityBookmarks;
use acorn_web::session::{SuppliedFile, Workspace};
use alloc::collections::BTreeSet;
use core::cmp::Reverse;
use core::fmt;
use core::str::FromStr;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use strum::{AsRefStr, EnumIter, EnumString, IntoEnumIterator};

mod chart;
mod data;
mod view;

pub(crate) use view::Dashboard;

const GRID_COLUMNS: u8 = 12;
/// Rows that free positions can use, enough for every tile at its largest size.
const GRID_ROWS: u8 = 136;
/// Largest size of a tile, which is also the grid that people choose a size from.
const LARGEST: TileSize = TileSize::new(GRID_COLUMNS, 8);
/// Version of the saved layout this app writes.
const SCHEMA: u64 = 2;
/// Smallest size of a tile, with room for a title and a number.
const SMALLEST: TileSize = TileSize::new(2, 2);
/// Empty rows offered below the last tile while arranging.
const SPARE_ROWS: u8 = 2;
/// How a tile draws its category counts.
#[derive(AsRefStr, Clone, Copy, Debug, EnumIter, EnumString, Eq, PartialEq)]
#[strum(serialize_all = "kebab-case")]
enum ChartForm {
    Bars,
    Donut,
    Line,
    Table,
}
/// Activities that every tile counts.
#[derive(AsRefStr, Clone, Copy, Debug, Default, EnumIter, EnumString, Eq, PartialEq)]
#[strum(serialize_all = "kebab-case")]
enum DataSource {
    /// Validated activities that match the Portfolio search and filters.
    #[default]
    Portfolio,
    /// Every loaded and validated bookmark, whatever the search and filters.
    Bookmarks,
}
/// What people add a tile for, which groups the tiles they can choose from.
#[derive(Clone, Copy, Debug, EnumIter, Eq, PartialEq)]
enum Purpose {
    Totals,
    Breakdowns,
    Trends,
    Review,
}
/// A dashboard tile, in its original order on the page. Those after `Identifiers` are hidden until people add them.
#[derive(AsRefStr, Clone, Copy, Debug, EnumIter, EnumString, Eq, Ord, PartialEq, PartialOrd)]
#[strum(serialize_all = "kebab-case")]
enum TileId {
    Activities,
    Organizations,
    Contributors,
    TopTopics,
    Statuses,
    Identifiers,
    UniqueIdentifiers,
    Outputs,
    Technology,
    Partners,
    OrganizationActivities,
    Health,
    OpenSource,
    LogbookEntries,
    ActivityStarts,
    OutputYears,
    Coverage,
    RecentUpdates,
}
/// What `edit-dashboard-tiles.js` reports while people edit.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq)]
#[serde(rename_all = "kebab-case", tag = "kind")]
pub(crate) enum EditEvent {
    /// The grid now has this many columns.
    Columns {
        count: u8,
    },
    /// People turned to something other than the tile they picked up.
    Leave,
    Pointer(TilePointer),
}
/// What a pointer does with a tile.
#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq)]
#[serde(rename_all = "kebab-case")]
enum PointerAction {
    Move,
    Resize,
}
/// How far a drag has come.
#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq)]
#[serde(rename_all = "kebab-case")]
enum PointerPhase {
    Cancel,
    Drop,
    Preview,
}
/// The activities a source provides, with the number it leaves out and why.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
struct Counted {
    source: DataSource,
    /// Workspace paths of the validated activities to count.
    paths: BTreeSet<String>,
    /// Activities the source could offer: every validated one, or every bookmark.
    available: usize,
    /// Bookmarks whose file is not loaded.
    missing: usize,
    /// Bookmarks whose file is loaded but not validated.
    unvalidated: usize,
}
/// Row and column where a tile starts, both counted from one.
#[derive(Clone, Copy, Debug, Deserialize, Eq, Ord, PartialEq, PartialOrd, Serialize)]
pub(crate) struct GridCell {
    row: u8,
    column: u8,
}
/// One tile with its chart form when it can have several, its size, its free position when it has one, and whether it is shown.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct Tile {
    id: TileId,
    form: Option<ChartForm>,
    size: TileSize,
    cell: Option<GridCell>,
    hidden: bool,
}
/// Every dashboard tile in reading order, each listed once.
#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) struct TileLayout {
    tiles: Vec<Tile>,
}
/// A pointer that drags a tile.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq)]
pub(crate) struct TilePointer {
    phase: PointerPhase,
    action: PointerAction,
    tile: String,
    /// The tile whose place the pointer is over.
    over: String,
    /// Columns of a 12-column grid, and rows, between the start of the drag and the pointer.
    columns: i32,
    rows: i32,
}
/// Size of a tile in columns of a 12-column grid and in rows.
#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
struct TileSize {
    columns: u8,
    rows: u8,
}
impl ChartForm {
    /// Name of the icon that stands for the form.
    const fn icon(self) -> &'static str {
        match self {
            | Self::Bars => "bars",
            | Self::Donut => "donut",
            | Self::Line => "chart",
            | Self::Table => "table",
        }
    }
    fn label(self) -> &'static str {
        match self {
            | Self::Bars => "Bars",
            | Self::Donut => "Donut",
            | Self::Line => "Line",
            | Self::Table => "Table",
        }
    }
}
impl Counted {
    /// What to do when there is nothing to count.
    fn advice(&self) -> &'static str {
        match (self.source, self.available) {
            | (DataSource::Bookmarks, 0) => "No bookmarks yet. Choose the bookmark button on an activity to count it here.",
            | (DataSource::Bookmarks, _) => "None of your bookmarks can be counted. Load and validate their index files. Bookmarks on other files can be removed in the file's details.",
            | (DataSource::Portfolio, 0) => "No validated activities yet. Load files and validate them to fill the dashboard.",
            | (DataSource::Portfolio, _) => "No validated activities match the search and filters.",
        }
    }
    /// Bookmarks in `saved` that name one of the `validated` paths; `unvalidated` holds the other loaded activities.
    fn bookmarks(saved: &ActivityBookmarks, validated: &BTreeSet<&str>, unvalidated: &BTreeSet<&str>) -> Self {
        let named = saved.iter().map(|bookmark| bookmark.activity.as_str()).collect::<BTreeSet<_>>();
        let paths = named.intersection(validated).map(|path| (*path).to_owned()).collect::<BTreeSet<_>>();
        let unvalidated = named.difference(validated).filter(|path| unvalidated.contains(*path)).count();
        Self {
            source: DataSource::Bookmarks,
            available: named.len(),
            missing: named.len().saturating_sub(paths.len()).saturating_sub(unvalidated),
            unvalidated,
            paths,
        }
    }
    /// Validated activities matching the search and filters, out of `available` validated ones.
    fn portfolio(paths: &[String], available: usize) -> Self {
        Self {
            paths: paths.iter().cloned().collect(),
            available,
            ..Self::default()
        }
    }
    /// The counted activities in `workspace`, with the files that hold them.
    fn records<'a>(&self, workspace: &'a Workspace) -> Vec<(&'a SuppliedFile, &'a Value)> {
        let activities = workspace.activities().into_iter();
        activities.filter(|(file, _)| self.paths.contains(&file.path)).collect()
    }
    /// How many activities the tiles count, and how many bookmarks are left out.
    fn summary(&self) -> String {
        let used = self.paths.len();
        let noun = |count: usize| if count == 1 { "activity" } else { "activities" };
        let part = |count: usize, reason: &str| (count > 0).then(|| format!("{count} {reason}"));
        let counted = match self.source {
            | DataSource::Bookmarks => format!("{used} bookmarked {}", noun(used)),
            | DataSource::Portfolio if used < self.available => format!("{used} of {} {}", self.available, noun(self.available)),
            | DataSource::Portfolio => format!("{used} {}", noun(used)),
        };
        let left_out = [part(self.missing, "not loaded"), part(self.unvalidated, "not validated")];
        core::iter::once(counted)
            .chain(left_out.into_iter().flatten())
            .collect::<Vec<_>>()
            .join(" · ")
    }
}
impl DataSource {
    /// Source named in an address: nothing when it names none, and Portfolio when the name is unknown.
    fn from_address(name: &str) -> Option<Self> {
        (!name.is_empty()).then(|| Self::from_str(name).unwrap_or_default())
    }
}
impl GridCell {
    /// Whether a tile of `size` that starts here covers `cell`.
    fn covers(self, size: TileSize, cell: Self) -> bool {
        let rows = self.row..self.row.saturating_add(size.rows);
        let columns = self.column..self.column.saturating_add(size.columns);
        rows.contains(&cell.row) && columns.contains(&cell.column)
    }
    /// Whether a tile of `size` placed here stays in the grid and clear of `occupied`.
    fn fits(self, size: TileSize, occupied: &[(Self, TileSize)]) -> bool {
        let (bottom, right) = (self.row.saturating_add(size.rows), self.column.saturating_add(size.columns));
        let in_grid = self.row >= 1 && self.column >= 1 && bottom <= GRID_ROWS + 1 && right <= GRID_COLUMNS + 1;
        let clear = |(cell, size): &(Self, TileSize)| {
            let below = self.row >= cell.row.saturating_add(size.rows) || cell.row >= bottom;
            let beside = self.column >= cell.column.saturating_add(size.columns) || cell.column >= right;
            below || beside
        };
        in_grid && occupied.iter().all(clear)
    }
    /// Every cell of the first `rows` rows, in reading order.
    fn within(rows: u8) -> impl Iterator<Item = Self> {
        (1..=rows).flat_map(|row| (1..=GRID_COLUMNS).map(move |column| Self { row, column }))
    }
}
impl Purpose {
    fn label(self) -> &'static str {
        match self {
            | Self::Breakdowns => "Breakdowns",
            | Self::Review => "Portfolio review",
            | Self::Totals => "Totals",
            | Self::Trends => "Over time",
        }
    }
}
impl Tile {
    /// The tile in one entry of a version 2 layout, or nothing when its ID is unknown. Sizes and places the tile cannot have are left out.
    fn from_saved(saved: &Value) -> Option<Self> {
        let id = saved.get("id").and_then(Value::as_str).and_then(|id| TileId::from_str(id).ok());
        id.map(|id| {
            let default = Self::new(id);
            let form = saved.get("form").and_then(Value::as_str).and_then(|form| ChartForm::from_str(form).ok());
            let form = form.filter(|form| id.forms().contains(form)).or(default.form);
            let size = saved.get("size").and_then(|size| TileSize::deserialize(size).ok());
            let size = size.filter(|size| size.is_offered()).unwrap_or(default.size);
            let cell = saved.get("cell").and_then(|cell| GridCell::deserialize(cell).ok());
            Self {
                id,
                form,
                size,
                cell: cell.filter(|cell| cell.fits(size, &[])),
                hidden: saved.get("hidden").and_then(Value::as_bool).unwrap_or(false),
            }
        })
    }
    /// Whether this tile shows a single number.
    fn is_number(&self) -> bool {
        self.id.purpose() == Purpose::Totals
    }
    /// A tile at its default size, without a free position, shown when the default dashboard has it.
    fn new(id: TileId) -> Self {
        Self {
            id,
            form: id.forms().first().copied(),
            size: id.size(),
            cell: None,
            hidden: !id.is_default(),
        }
    }
    /// The tile as an entry of a version 2 layout.
    fn saved(&self) -> Value {
        let known = [("id", json!(self.id.as_ref())), ("size", json!(self.size))].into_iter();
        let form = self.form.filter(|form| self.id.forms().first() != Some(form));
        let form = form.map(|form| ("form", json!(form.as_ref())));
        let cell = self.cell.map(|cell| ("cell", json!(cell)));
        let hidden = self.hidden.then_some(("hidden", json!(true)));
        let entries = known.chain(form).chain(cell).chain(hidden).map(|(name, value)| (name.to_owned(), value));
        Value::Object(entries.collect())
    }
}
impl TileId {
    /// What one category of the tile's counts is, as a table heading.
    const fn category(self) -> &'static str {
        match self {
            | Self::Activities
            | Self::Contributors
            | Self::Coverage
            | Self::Organizations
            | Self::Outputs
            | Self::RecentUpdates
            | Self::UniqueIdentifiers => "",
            | Self::ActivityStarts | Self::LogbookEntries | Self::OutputYears => "Period",
            | Self::Health => "Health",
            | Self::Identifiers => "Type",
            | Self::OpenSource => "Source",
            | Self::OrganizationActivities => "Organization",
            | Self::Partners => "Partner",
            | Self::Statuses => "Status",
            | Self::Technology => "Technology",
            | Self::TopTopics => "Topic",
        }
    }
    /// What the tile shows, for people choosing one.
    fn description(self) -> &'static str {
        match self {
            | Self::Activities => "Number of activities, and how many are active",
            | Self::ActivityStarts => "Activities by the date they started",
            | Self::Contributors => "Number of different people",
            | Self::Coverage => "Activities that fill in each important field",
            | Self::Health => "Latest recorded health of each project",
            | Self::Identifiers => "Persistent identifiers by type",
            | Self::LogbookEntries => "Logbook entries by date",
            | Self::OpenSource => "Activities with open-source, closed-source and other licenses",
            | Self::OrganizationActivities => "Organizations with the most activities",
            | Self::Organizations => "Number of different organizations",
            | Self::OutputYears => "Outputs by the year they were published",
            | Self::Outputs => "Number of recorded outputs",
            | Self::Partners => "Partners named in the most activities",
            | Self::RecentUpdates => "Newest logbook entries, which open their activity",
            | Self::Statuses => "Activities by status",
            | Self::Technology => "Technologies used in the most activities",
            | Self::TopTopics => "Keywords used in the most activities",
            | Self::UniqueIdentifiers => "Number of different persistent identifiers",
        }
    }
    /// Chart forms the tile can take, starting with its default; none for a tile that has only one look.
    ///
    /// A donut shows shares of a whole, so counts that list an activity more than once cannot use one.
    const fn forms(self) -> &'static [ChartForm] {
        match self {
            | Self::Activities
            | Self::Contributors
            | Self::Coverage
            | Self::Organizations
            | Self::Outputs
            | Self::RecentUpdates
            | Self::UniqueIdentifiers => &[],
            | Self::ActivityStarts | Self::LogbookEntries | Self::OutputYears => &[ChartForm::Line, ChartForm::Table],
            | Self::Health | Self::Identifiers | Self::OpenSource | Self::Statuses => &[ChartForm::Donut, ChartForm::Bars, ChartForm::Table],
            | Self::OrganizationActivities | Self::Partners | Self::Technology | Self::TopTopics => &[ChartForm::Bars, ChartForm::Table],
        }
    }
    /// Name of the icon that shows what the tile looks like at first.
    fn icon(self) -> &'static str {
        match self {
            | Self::Coverage => "check",
            | Self::RecentUpdates => "history",
            | id => id.forms().first().map_or("sort-id", |form| form.icon()),
        }
    }
    /// Whether the default dashboard shows the tile.
    const fn is_default(self) -> bool {
        match self {
            | Self::Activities | Self::Contributors | Self::Identifiers | Self::Organizations | Self::Statuses | Self::TopTopics => true,
            | Self::ActivityStarts
            | Self::Coverage
            | Self::Health
            | Self::LogbookEntries
            | Self::OpenSource
            | Self::OrganizationActivities
            | Self::OutputYears
            | Self::Outputs
            | Self::Partners
            | Self::RecentUpdates
            | Self::Technology
            | Self::UniqueIdentifiers => false,
        }
    }
    fn label(self) -> &'static str {
        match self {
            | Self::Activities => "Activities",
            | Self::ActivityStarts => "Activities started",
            | Self::Contributors => "Contributors",
            | Self::Coverage => "Metadata coverage",
            | Self::Health => "Project health",
            | Self::Identifiers => "Identifiers",
            | Self::LogbookEntries => "Logbook entries",
            | Self::OpenSource => "Open vs closed source",
            | Self::OrganizationActivities => "Activities by organization",
            | Self::Organizations => "Organizations",
            | Self::OutputYears => "Outputs by year",
            | Self::Outputs => "Outputs",
            | Self::Partners => "Partners",
            | Self::RecentUpdates => "Recent updates",
            | Self::Statuses => "Statuses",
            | Self::Technology => "Technology",
            | Self::TopTopics => "Top topics",
            | Self::UniqueIdentifiers => "Unique identifiers",
        }
    }
    const fn purpose(self) -> Purpose {
        match self {
            | Self::Activities | Self::Contributors | Self::Organizations | Self::Outputs | Self::UniqueIdentifiers => Purpose::Totals,
            | Self::ActivityStarts | Self::LogbookEntries | Self::OutputYears => Purpose::Trends,
            | Self::Coverage | Self::RecentUpdates => Purpose::Review,
            | Self::Health
            | Self::Identifiers
            | Self::OpenSource
            | Self::OrganizationActivities
            | Self::Partners
            | Self::Statuses
            | Self::Technology
            | Self::TopTopics => Purpose::Breakdowns,
        }
    }
    /// Size a tile starts with.
    const fn size(self) -> TileSize {
        match self {
            | Self::Activities | Self::Contributors | Self::Organizations | Self::Outputs | Self::UniqueIdentifiers => TileSize::new(4, 2),
            | Self::ActivityStarts
            | Self::Health
            | Self::Identifiers
            | Self::LogbookEntries
            | Self::OpenSource
            | Self::OutputYears
            | Self::Statuses => TileSize::new(6, 3),
            | Self::Coverage | Self::RecentUpdates => TileSize::new(4, 4),
            | Self::OrganizationActivities | Self::Partners | Self::Technology | Self::TopTopics => TileSize::new(6, 6),
        }
    }
}
impl Default for TileLayout {
    fn default() -> Self {
        Self {
            tiles: TileId::iter().map(Tile::new).collect(),
        }
    }
}
impl TileLayout {
    /// Show a tile. In a freely placed layout it returns to its own place when that is free, or else keeps the first
    /// space with room for it, so removing another tile later cannot move it.
    fn add(&self, id: TileId) -> Self {
        let added = self.set_visible(id, true);
        let cell = added.cell(id).filter(|_| added.positioned());
        let tiles = added.tiles.iter().map(|tile| Tile {
            cell: if tile.id == id { cell } else { tile.cell },
            ..*tile
        });
        Self { tiles: tiles.collect() }
    }
    /// Whether `cell` has room for the tile once it leaves its current place.
    fn can_place(&self, id: TileId, cell: GridCell) -> bool {
        let occupied = self.occupied(Some(id));
        self.tile(id).is_some_and(|tile| cell.fits(tile.size, &occupied))
    }
    /// Whether the tile can take `size`. With `free` places, that size also has to fit where the tile is.
    fn can_resize(&self, id: TileId, size: TileSize, free: bool) -> bool {
        self.fitting_sizes(id, free).contains(&size)
    }
    /// Where the page shows the tile on a 12-column grid.
    fn cell(&self, id: TileId) -> Option<GridCell> {
        self.placed().into_iter().find(|placed| placed.id == id).and_then(|placed| placed.cell)
    }
    /// The place `columns` and `rows` away from `from` or else from the tile's own, held inside the grid.
    fn cell_from(&self, id: TileId, from: Option<GridCell>, columns: i32, rows: i32) -> Option<GridCell> {
        let moved = |from: u8, by: i32, last: u8| {
            let to = i32::from(from).saturating_add(by).clamp(1, i32::from(last));
            u8::try_from(to).unwrap_or(from)
        };
        from.or_else(|| self.cell(id)).zip(self.tile(id)).map(|(cell, tile)| GridCell {
            row: moved(cell.row, rows, GRID_ROWS.saturating_sub(tile.size.rows).saturating_add(1)),
            column: moved(cell.column, columns, GRID_COLUMNS.saturating_sub(tile.size.columns).saturating_add(1)),
        })
    }
    /// Cells that no shown tile covers, with [`SPARE_ROWS`] below the last tile.
    fn empty_cells(&self) -> Vec<GridCell> {
        let occupied = self.occupied(None);
        let last = occupied.iter().map(|(cell, size)| cell.row.saturating_add(size.rows)).max().unwrap_or(1);
        let rows = last.saturating_sub(1).saturating_add(SPARE_ROWS).min(GRID_ROWS);
        GridCell::within(rows)
            .filter(|cell| !occupied.iter().any(|(start, size)| start.covers(*size, *cell)))
            .collect()
    }
    /// Sizes the tile can take. With `free` places, they also have to fit where the tile is.
    fn fitting_sizes(&self, id: TileId, free: bool) -> Vec<TileSize> {
        let occupied = self.occupied(Some(id));
        let cell = self.cell(id);
        let fits = |size: &TileSize| !free || cell.is_some_and(|cell| cell.fits(*size, &occupied));
        TileSize::offered().filter(fits).collect()
    }
    /// The layout saved as `text`, or nothing when that is corrupt or from a version this app does not know.
    pub(crate) fn from_saved(text: &str) -> Option<Self> {
        let saved = serde_json::from_str::<Value>(text).unwrap_or_default();
        let schema = saved.get("schema").and_then(Value::as_u64);
        saved.pointer("/pages/portfolio").and_then(|page| match schema {
            | Some(1) => Some(Self::from_version_1(page)),
            | Some(SCHEMA) => {
                let tiles = page.get("tiles").and_then(Value::as_array).into_iter().flatten();
                Some(Self::with_every_tile(tiles.filter_map(Tile::from_saved)))
            }
            | _ => None,
        })
    }
    /// Convert a version 1 layout, whose free positions are four wide columns and rows as tall as their tallest tile.
    ///
    /// Tiles keep their order, columns and rows; an empty row stays as tall as a number tile.
    fn from_version_1(page: &Value) -> Self {
        let ids = |name: &str| {
            let names = page.get(name).and_then(Value::as_array).into_iter().flatten();
            names
                .filter_map(Value::as_str)
                .filter_map(|id| TileId::from_str(id).ok())
                .collect::<Vec<_>>()
        };
        let hidden = ids("hidden");
        let position = |id: TileId| {
            let cell = page.get("positions").and_then(|positions| positions.get(id.as_ref()));
            cell.and_then(|cell| GridCell::deserialize(cell).ok()).filter(|cell| {
                let last = if Tile::new(id).is_number() { 4 } else { 3 };
                (1..=8).contains(&cell.row) && (1..=last).contains(&cell.column)
            })
        };
        let positioned = TileId::iter().any(|id| position(id).is_some());
        let number = TileSize::new(3, 2);
        let tiles = ids("order").into_iter().chain(TileId::iter()).map(|id| {
            let tile = Tile::new(id);
            Tile {
                size: if positioned && tile.is_number() { number } else { tile.size },
                hidden: tile.hidden || hidden.contains(&id),
                ..tile
            }
        });
        let layout = Self::with_every_tile(tiles);
        let height = |row: u8| {
            let beside = layout.shown().filter(|tile| position(tile.id).is_some_and(|cell| cell.row == row));
            beside.map(|tile| tile.size.rows).max().unwrap_or(number.rows)
        };
        let convert = |cell: GridCell| GridCell {
            row: (1..cell.row).map(height).fold(1, u8::saturating_add),
            column: cell.column.saturating_sub(1).saturating_mul(number.columns).saturating_add(1),
        };
        let tiles = layout.tiles.iter().map(|tile| Tile {
            cell: position(tile.id).map(convert),
            ..*tile
        });
        Self { tiles: tiles.collect() }
    }
    /// Swap the tile with the shown tile `offset` places away, returning to flow order.
    fn move_by(&self, id: TileId, offset: isize) -> Self {
        let shown = self.reading_order().into_iter().map(|tile| tile.id).collect::<Vec<_>>();
        let target = shown
            .iter()
            .position(|shown| *shown == id)
            .and_then(|position| position.checked_add_signed(offset))
            .and_then(|position| shown.get(position))
            .copied();
        target.map_or_else(|| self.clone(), |target| self.move_to(id, target))
    }
    /// Move the tile to the place of `target`, shifting the shown tiles between them and leaving hidden ones where they are.
    fn move_to(&self, id: TileId, target: TileId) -> Self {
        let shown = self
            .reading_order()
            .into_iter()
            .map(|tile| Tile { cell: None, ..tile })
            .collect::<Vec<_>>();
        let place = |id: TileId| shown.iter().position(|tile| tile.id == id);
        match (place(id), place(target)) {
            | (Some(from), Some(to)) if from != to => {
                let mut moved = shown;
                let tile = moved.remove(from);
                moved.insert(to, tile);
                let mut moved = moved.into_iter();
                let tiles = self
                    .tiles
                    .iter()
                    .map(|tile| if tile.hidden { *tile } else { moved.next().unwrap_or(*tile) })
                    .collect();
                Self { tiles }.packed()
            }
            | _ => self.clone(),
        }
    }
    /// Places and sizes of the shown tiles other than `except`.
    fn occupied(&self, except: Option<TileId>) -> Vec<(GridCell, TileSize)> {
        self.placed()
            .into_iter()
            .filter(|tile| Some(tile.id) != except)
            .filter_map(|tile| tile.cell.map(|cell| (cell, tile.size)))
            .collect()
    }
    /// The layout without free positions.
    fn packed(self) -> Self {
        let tiles = self.tiles.into_iter().map(|tile| Tile { cell: None, ..tile }).collect();
        Self { tiles }
    }
    /// Fix the place of every shown tile, with this one at `cell` and `size`.
    ///
    /// A hidden tile gives up a place that the tile now covers, so showing it again cannot push the tile away.
    fn fixed(&self, id: TileId, cell: GridCell, size: TileSize) -> Self {
        let placed = self.placed();
        let place = |tile: &Tile| placed.iter().find(|placed| placed.id == tile.id).and_then(|placed| placed.cell);
        let tiles = self.tiles.iter().map(|tile| {
            if tile.id == id {
                Tile {
                    cell: Some(cell),
                    size,
                    ..*tile
                }
            } else if tile.hidden {
                let cell = tile.cell.filter(|own| own.fits(tile.size, &[(cell, size)]));
                Tile { cell, ..*tile }
            } else {
                Tile { cell: place(tile), ..*tile }
            }
        });
        Self { tiles: tiles.collect() }
    }
    /// The tile that takes the attention once this one is hidden: the next shown one, or else the one before it.
    fn neighbor(&self, id: TileId) -> Option<TileId> {
        let shown = self.reading_order();
        let position = shown.iter().position(|tile| tile.id == id);
        position.and_then(|position| {
            let before = position.checked_sub(1).and_then(|before| shown.get(before));
            shown.get(position.saturating_add(1)).or(before).map(|tile| tile.id)
        })
    }
    /// Number of the tile in the order the page lists the shown ones, from 1.
    fn place(&self, id: TileId) -> usize {
        let place = self.reading_order().iter().position(|tile| tile.id == id);
        place.map_or(0, |place| place.saturating_add(1))
    }
    /// Put the tile at `cell` when it fits, fixing the place of every other shown tile. Its own place changes nothing.
    fn place_at(&self, id: TileId, cell: GridCell) -> Self {
        let tile = self
            .shown()
            .find(|tile| tile.id == id)
            .filter(|_| self.cell(id) != Some(cell) && self.can_place(id, cell));
        tile.map_or_else(|| self.clone(), |tile| self.fixed(id, cell, tile.size))
    }
    /// The shown tiles with the places they have on the page.
    ///
    /// Without free positions these are the ones automatic placement gives them, found as `grid-auto-flow: row` does:
    /// each tile takes the first free place at or after the one before it. With them, a tile keeps its own place when
    /// that is free and otherwise takes the first one with room.
    fn placed(&self) -> Vec<Tile> {
        let first_free = |placed: &[Tile], size: TileSize, start: Option<GridCell>| {
            let occupied = placed
                .iter()
                .filter_map(|tile| tile.cell.map(|cell| (cell, tile.size)))
                .collect::<Vec<_>>();
            GridCell::within(GRID_ROWS)
                .filter(|cell| start.is_none_or(|start| *cell >= start))
                .find(|cell| cell.fits(size, &occupied))
        };
        if self.positioned() {
            let fixed = self.shown().fold(Vec::<Tile>::new(), |mut placed, tile| {
                let own = tile.cell.filter(|cell| first_free(&placed, tile.size, Some(*cell)) == Some(*cell));
                placed.extend(own.map(|_| *tile));
                placed
            });
            self.shown().fold(fixed, |mut placed, tile| {
                if !placed.iter().any(|placed| placed.id == tile.id) {
                    let cell = first_free(&placed, tile.size, None);
                    placed.push(Tile { cell, ..*tile });
                }
                placed
            })
        } else {
            self.shown().fold(Vec::new(), |mut placed, tile| {
                let start = placed.last().and_then(|before| before.cell);
                let cell = first_free(&placed, tile.size, start);
                placed.push(Tile { cell, ..*tile });
                placed
            })
        }
    }
    /// Whether any tile has a free position.
    fn positioned(&self) -> bool {
        self.tiles.iter().any(|tile| tile.cell.is_some())
    }
    /// The shown tiles as the page lists them: by row and then column once positioned, so narrow screens keep that order.
    fn reading_order(&self) -> Vec<Tile> {
        if self.positioned() {
            let mut placed = self.placed();
            placed.sort_by_key(|tile| (tile.cell.is_none(), tile.cell));
            placed
        } else {
            self.shown().copied().collect()
        }
    }
    /// Draw the tile's counts in another form at the same size.
    fn reform(&self, id: TileId, form: ChartForm) -> Self {
        let tiles = self.tiles.iter().map(|tile| {
            if tile.id == id && id.forms().contains(&form) {
                Tile { form: Some(form), ..*tile }
            } else {
                *tile
            }
        });
        Self { tiles: tiles.collect() }
    }
    /// Give the tile another of its sizes. With `free` places, no tile moves and a size that does not fit changes nothing.
    fn resize(&self, id: TileId, size: TileSize, free: bool) -> Self {
        match self.cell(id).filter(|_| self.can_resize(id, size, free)) {
            | Some(cell) if free => self.fixed(id, cell, size),
            | Some(_) => {
                let tiles = self.tiles.iter().map(|tile| Tile {
                    size: if tile.id == id { size } else { tile.size },
                    ..*tile
                });
                Self { tiles: tiles.collect() }
            }
            | None => self.clone(),
        }
    }
    /// The size one step away in a direction, and whether the tile can take it; nothing beyond the smallest and largest.
    fn resize_step(&self, id: TileId, columns: i32, rows: i32, free: bool) -> Option<(TileSize, bool)> {
        let next = self.tile(id).map(|tile| (tile.size, tile.size.changed(columns, rows)));
        let next = next.filter(|(size, next)| size != next);
        next.map(|(_, next)| (next, self.can_resize(id, next, free)))
    }
    /// Give the tile the size nearest to its own with `columns` and `rows` added, among those it can take.
    fn resize_toward(&self, id: TileId, columns: i32, rows: i32, free: bool) -> Self {
        let nearest = self.tile(id).and_then(|tile| {
            let wanted = tile.size.changed(columns, rows);
            let away = |size: &TileSize| {
                let across = size.columns.abs_diff(wanted.columns);
                let down = size.rows.abs_diff(wanted.rows);
                u16::from(across).pow(2).saturating_add(u16::from(down).pow(2))
            };
            let sizes = self.fitting_sizes(id, free).into_iter();
            sizes.min_by_key(|size| (away(size), *size != tile.size))
        });
        nearest.map_or_else(|| self.clone(), |size| self.resize(id, size, free))
    }
    fn restore_order(&self) -> Self {
        let mut tiles = self.tiles.clone();
        tiles.sort_by_key(|tile| tile.id);
        Self { tiles }.packed()
    }
    fn set_visible(&self, id: TileId, visible: bool) -> Self {
        let hidden = |tile: &Tile| if tile.id == id { !visible } else { tile.hidden };
        let tiles = self
            .tiles
            .iter()
            .map(|tile| Tile {
                hidden: hidden(tile),
                ..*tile
            })
            .collect();
        Self { tiles }
    }
    /// The shown tiles in flow order.
    fn shown(&self) -> impl Iterator<Item = &Tile> {
        self.tiles.iter().filter(|tile| !tile.hidden)
    }
    fn sort_by_label(&self, descending: bool) -> Self {
        let mut tiles = self.tiles.clone();
        if descending {
            tiles.sort_by_key(|tile| Reverse(tile.id.label()));
        } else {
            tiles.sort_by_key(|tile| tile.id.label());
        }
        Self { tiles }.packed()
    }
    /// Sort choice the tile order matches; empty for a custom or freely placed layout, so no choice is highlighted.
    fn sorted_as(&self) -> &'static str {
        let order = |layout: &Self| layout.tiles.iter().map(|tile| tile.id).collect::<Vec<_>>();
        let current = order(self);
        if self.positioned() {
            ""
        } else if current == order(&Self::default()) {
            "original"
        } else if current == order(&self.sort_by_label(false)) {
            "az"
        } else if current == order(&self.sort_by_label(true)) {
            "za"
        } else {
            ""
        }
    }
    /// CSS variables with the tile's size and place, which the stylesheet turns into grid lines.
    fn style(&self, tile: &Tile) -> String {
        let TileSize { columns, rows } = tile.size;
        let place = self
            .cell(tile.id)
            .map(|GridCell { row, column }| format!(";--tile-row:{row};--tile-column:{column}"));
        let medium = columns.div_ceil(2).max(SMALLEST.columns);
        let narrow = if tile.is_number() { 1 } else { 2 };
        format!(
            "--tile-columns:{columns};--tile-columns-medium:{medium};--tile-columns-narrow:{narrow};--tile-rows:{rows}{}",
            place.unwrap_or_default()
        )
    }
    fn tile(&self, id: TileId) -> Option<&Tile> {
        self.tiles.iter().find(|tile| tile.id == id)
    }
    /// The text to save in the browser.
    pub(crate) fn to_saved(&self) -> String {
        let tiles = self.tiles.iter().map(Tile::saved).collect::<Vec<_>>();
        json!({ "schema": SCHEMA, "pages": { "portfolio": { "tiles": tiles } } }).to_string()
    }
    /// The first of each tile in `tiles`, then the ones it lacks at their defaults.
    fn with_every_tile(tiles: impl Iterator<Item = Tile>) -> Self {
        let tiles = tiles.chain(TileId::iter().map(Tile::new)).fold(Vec::<Tile>::new(), |mut tiles, tile| {
            if !tiles.iter().any(|known| known.id == tile.id) {
                tiles.push(tile);
            }
            tiles
        });
        Self { tiles }
    }
}
impl fmt::Display for TileSize {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "{} × {}", self.columns, self.rows)
    }
}
impl TileSize {
    /// The size with `columns` and `rows` added, held between the smallest and the largest.
    fn changed(self, columns: i32, rows: i32) -> Self {
        let changed = |from: u8, by: i32, least: u8, most: u8| {
            let to = i32::from(from).saturating_add(by).clamp(i32::from(least), i32::from(most));
            u8::try_from(to).unwrap_or(from)
        };
        Self {
            columns: changed(self.columns, columns, SMALLEST.columns, LARGEST.columns),
            rows: changed(self.rows, rows, SMALLEST.rows, LARGEST.rows),
        }
    }
    /// Whether a tile can have this size.
    fn is_offered(self) -> bool {
        self == self.changed(0, 0)
    }
    const fn new(columns: u8, rows: u8) -> Self {
        Self { columns, rows }
    }
    /// Every size a tile can have, by rows and then columns.
    fn offered() -> impl Iterator<Item = Self> {
        let rows = SMALLEST.rows..=LARGEST.rows;
        rows.flat_map(|rows| (SMALLEST.columns..=LARGEST.columns).map(move |columns| Self { columns, rows }))
    }
    /// The size as a message names it.
    fn spoken(self) -> String {
        format!("{} columns by {} rows", self.columns, self.rows)
    }
}

#[cfg(test)]
mod tests;
