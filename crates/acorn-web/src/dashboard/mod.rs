//! Portfolio dashboard: which tiles it shows, how large each one is and where it sits.
use alloc::collections::BTreeMap;
use core::cmp::Reverse;
use core::str::FromStr;
use serde::{Deserialize, Serialize};
use strum::{AsRefStr, EnumIter, EnumString, IntoEnumIterator};

mod view;

pub(crate) use view::Dashboard;

/// Rows of the finer grid given to a free placement row without tiles.
const EMPTY_ROW: u8 = 2;
/// Columns offered for free placement, each [`STEP_COLUMNS`] wide.
const GRID_COLUMNS: u8 = 4;
const GRID_ROWS: u8 = 8;
/// Columns of the 12-column grid that one free placement step covers.
const STEP_COLUMNS: u8 = 3;
/// A dashboard tile, in its original order on the page.
#[derive(AsRefStr, Clone, Copy, Debug, EnumIter, EnumString, Eq, Ord, PartialEq, PartialOrd)]
#[strum(serialize_all = "kebab-case")]
enum TileId {
    Activities,
    Organizations,
    Contributors,
    TopTopics,
    Statuses,
    Identifiers,
}
#[derive(Clone, PartialEq)]
struct ChartSegment {
    label: String,
    count: usize,
    color: String,
}
#[derive(Clone, Copy, Debug, Deserialize, Eq, Ord, PartialEq, PartialOrd, Serialize)]
pub(crate) struct GridCell {
    row: u8,
    column: u8,
}
/// Layout as saved in the browser: tile IDs in order, the hidden ones, and any free positions.
#[derive(Clone, Deserialize, Serialize)]
struct SavedLayout {
    order: Vec<String>,
    hidden: Vec<String>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    positions: BTreeMap<String, GridCell>,
}
/// One tile with its size, its free position when it has one, and whether it is shown.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct Tile {
    id: TileId,
    size: TileSize,
    cell: Option<GridCell>,
    hidden: bool,
}
/// Every dashboard tile in reading order, each listed once.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(from = "SavedLayout", into = "SavedLayout")]
pub(crate) struct TileLayout {
    tiles: Vec<Tile>,
}
/// Size of a tile in columns of a 12-column grid and in rows.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct TileSize {
    columns: u8,
    rows: u8,
}
impl GridCell {
    /// Whether a tile of `size` placed here stays in the grid and clear of `occupied`.
    fn fits(self, size: TileSize, occupied: &[(Self, TileSize)]) -> bool {
        let end = self.column.saturating_add(size.steps());
        let in_grid = (1..=GRID_ROWS).contains(&self.row) && self.column >= 1 && end <= GRID_COLUMNS.saturating_add(1);
        in_grid
            && occupied
                .iter()
                .filter(|(cell, _)| cell.row == self.row)
                .all(|(cell, size)| end <= cell.column || cell.column.saturating_add(size.steps()) <= self.column)
    }
    /// First grid line of this cell's column on the 12-column grid.
    const fn line(self) -> u8 {
        self.column.saturating_sub(1).saturating_mul(STEP_COLUMNS).saturating_add(1)
    }
    /// Every cell of the first `rows` rows, in reading order.
    fn within(rows: u8) -> impl Iterator<Item = Self> {
        (1..=rows).flat_map(|row| (1..=GRID_COLUMNS).map(move |column| Self { row, column }))
    }
}
impl From<TileLayout> for SavedLayout {
    fn from(layout: TileLayout) -> Self {
        let name = |tile: &Tile| tile.id.as_ref().to_owned();
        Self {
            order: layout.tiles.iter().map(name).collect(),
            hidden: layout.tiles.iter().filter(|tile| tile.hidden).map(name).collect(),
            positions: layout.tiles.iter().filter_map(|tile| tile.cell.map(|cell| (name(tile), cell))).collect(),
        }
    }
}
impl Tile {
    /// Whether this tile shows a single number.
    fn is_number(&self) -> bool {
        self.size.rows <= 2
    }
    /// A shown tile at its default size, without a free position.
    fn new(id: TileId) -> Self {
        let [size, ..] = id.sizes();
        Self {
            id,
            size,
            cell: None,
            hidden: false,
        }
    }
}
impl TileId {
    fn label(self) -> &'static str {
        match self {
            | Self::Activities => "Activities",
            | Self::Contributors => "Contributors",
            | Self::Identifiers => "Identifiers",
            | Self::Organizations => "Organizations",
            | Self::Statuses => "Statuses",
            | Self::TopTopics => "Top topics",
        }
    }
    /// Sizes the tile can have, starting with its default.
    const fn sizes(self) -> [TileSize; 3] {
        match self {
            | Self::Activities | Self::Contributors | Self::Organizations => [TileSize::new(4, 2), TileSize::new(3, 2), TileSize::new(6, 2)],
            | Self::Identifiers | Self::Statuses => [TileSize::new(6, 3), TileSize::new(4, 4), TileSize::new(6, 4)],
            | Self::TopTopics => [TileSize::new(6, 6), TileSize::new(4, 4), TileSize::new(12, 4)],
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
impl From<SavedLayout> for TileLayout {
    /// Keeps known tiles once each in their saved order, then adds the ones the saved layout lacks.
    fn from(saved: SavedLayout) -> Self {
        let named = saved.order.iter().filter_map(|id| TileId::from_str(id).ok());
        let tiles = named.chain(TileId::iter()).fold(Vec::<Tile>::new(), |mut tiles, id| {
            if !tiles.iter().any(|tile| tile.id == id) {
                let tile = Tile::new(id);
                let cell = saved.positions.get(id.as_ref()).copied().filter(|cell| cell.fits(tile.size, &[]));
                let hidden = saved.hidden.iter().any(|hidden| hidden == id.as_ref());
                tiles.push(Tile { cell, hidden, ..tile });
            }
            tiles
        });
        Self { tiles }
    }
}
impl TileLayout {
    /// Whether `cell` has room for the tile once it leaves its current place.
    fn can_place(&self, id: TileId, cell: GridCell) -> bool {
        let occupied = self.occupied(Some(id));
        self.tile(id).is_some_and(|tile| cell.fits(tile.size, &occupied))
    }
    /// Cells that no shown tile covers, with one spare row below the last tile.
    fn empty_cells(&self) -> Vec<GridCell> {
        let occupied = self.occupied(None);
        let last = occupied.iter().map(|(cell, _)| cell.row).max().unwrap_or(0);
        let covered = |cell: &GridCell| {
            occupied.iter().any(|(start, size)| {
                let columns = start.column..start.column.saturating_add(size.steps());
                start.row == cell.row && columns.contains(&cell.column)
            })
        };
        GridCell::within(last.saturating_add(1).min(GRID_ROWS))
            .filter(|cell| !covered(cell))
            .collect()
    }
    /// Swap the tile with the shown tile `offset` places away, returning to flow order.
    fn move_by(&self, id: TileId, offset: isize) -> Self {
        let shown = self.shown().map(|tile| tile.id).collect::<Vec<_>>();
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
        let shown = self.shown().copied().collect::<Vec<_>>();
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
    /// Put the tile at `cell` when it fits, fixing the place of every other shown tile.
    fn place_at(&self, id: TileId, cell: GridCell) -> Self {
        if self.shown().any(|tile| tile.id == id) && self.can_place(id, cell) {
            let placed = self.placed();
            let place = |tile: &Tile| {
                if tile.id == id {
                    Some(cell)
                } else {
                    placed.iter().find(|placed| placed.id == tile.id).and_then(|placed| placed.cell)
                }
            };
            let tiles = self
                .tiles
                .iter()
                .map(|tile| Tile {
                    cell: place(tile).or(tile.cell),
                    ..*tile
                })
                .collect();
            Self { tiles }
        } else {
            self.clone()
        }
    }
    /// The shown tiles, each with a place: its own when that is free, otherwise the first one with room.
    fn placed(&self) -> Vec<Tile> {
        let keep = |placed: Vec<Tile>, tile: &Tile, candidates: Vec<GridCell>| {
            let occupied = placed
                .iter()
                .filter_map(|tile| tile.cell.map(|cell| (cell, tile.size)))
                .collect::<Vec<_>>();
            let cell = candidates.into_iter().find(|cell| cell.fits(tile.size, &occupied));
            placed.into_iter().chain(cell.map(|cell| Tile { cell: Some(cell), ..*tile })).collect()
        };
        let fixed = self
            .shown()
            .fold(Vec::new(), |placed, tile| keep(placed, tile, tile.cell.into_iter().collect()));
        self.shown().fold(fixed, |placed, tile| {
            if placed.iter().any(|placed| placed.id == tile.id) {
                placed
            } else {
                keep(placed, tile, GridCell::within(GRID_ROWS).collect())
            }
        })
    }
    /// Whether any tile has a free position.
    fn positioned(&self) -> bool {
        self.tiles.iter().any(|tile| tile.cell.is_some())
    }
    /// The shown tiles as the page lists them: by row and then column once positioned, so narrow screens keep that order.
    fn reading_order(&self) -> Vec<Tile> {
        if self.positioned() {
            let mut placed = self.placed();
            placed.sort_by_key(|tile| tile.cell);
            placed
        } else {
            self.shown().copied().collect()
        }
    }
    fn restore_hidden(&self) -> Self {
        let tiles = self.tiles.iter().map(|tile| Tile { hidden: false, ..*tile }).collect();
        Self { tiles }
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
    /// First line of a free placement row on the finer grid, below the tallest tile of each row above it.
    fn row_line(&self, row: u8) -> u8 {
        let occupied = self.occupied(None);
        let height = |row: u8| {
            let tallest = occupied.iter().filter(|(cell, _)| cell.row == row).map(|(_, size)| size.rows).max();
            tallest.unwrap_or(EMPTY_ROW)
        };
        (1..row).map(height).fold(1, u8::saturating_add)
    }
    /// CSS variables with the tile's size and free place, which the stylesheet turns into grid lines.
    fn style(&self, tile: &Tile) -> String {
        let TileSize { columns, rows } = tile.size;
        let placed = self
            .placed()
            .into_iter()
            .find(|placed| placed.id == tile.id)
            .and_then(|placed| placed.cell);
        let place = placed.map(|cell| {
            let steps = tile.size.steps().saturating_mul(STEP_COLUMNS);
            format!(
                ";--tile-row:{};--tile-column:{};--tile-placed-columns:{steps}",
                self.row_line(cell.row),
                cell.line()
            )
        });
        let medium = columns.div_ceil(2);
        let narrow = if tile.is_number() { 1 } else { 2 };
        format!(
            "--tile-columns:{columns};--tile-columns-medium:{medium};--tile-columns-narrow:{narrow};--tile-rows:{rows}{}",
            place.unwrap_or_default()
        )
    }
    fn tile(&self, id: TileId) -> Option<&Tile> {
        self.tiles.iter().find(|tile| tile.id == id)
    }
}
impl TileSize {
    const fn new(columns: u8, rows: u8) -> Self {
        Self { columns, rows }
    }
    /// Free placement steps the tile covers, at least one.
    const fn steps(self) -> u8 {
        let steps = self.columns / STEP_COLUMNS;
        if steps == 0 {
            1
        } else {
            steps
        }
    }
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

#[cfg(test)]
mod tests;
