use super::*;
use serde_json::json;

fn order(layout: &TileLayout) -> Vec<&str> {
    layout.tiles.iter().map(|tile| tile.id.as_ref()).collect()
}
fn place(layout: &TileLayout, id: TileId) -> Option<GridCell> {
    layout.placed().iter().find(|tile| tile.id == id).and_then(|tile| tile.cell)
}
fn saved(value: serde_json::Value) -> TileLayout {
    serde_json::from_value(value).unwrap()
}

#[test]
fn test_donut_gradient_handles_counts_and_empty_data() {
    let segments = vec![
        ChartSegment {
            label: "first".into(),
            count: 1,
            color: "red".into(),
        },
        ChartSegment {
            label: "second".into(),
            count: 3,
            color: "blue".into(),
        },
    ];
    assert_eq!(donut_gradient(&segments), "red 0.00% 25.00%, blue 25.00% 100.00%");
    assert!(donut_gradient(&[]).is_empty());
}
#[test]
fn test_grid_cell_fits_inside_the_grid_and_beside_other_tiles() {
    let number = TileSize::new(4, 2);
    let chart = TileSize::new(6, 3);
    let cell = |row, column| GridCell { row, column };
    assert!(cell(1, 4).fits(number, &[]));
    assert!(cell(1, 3).fits(chart, &[]));
    assert!(!cell(1, 4).fits(chart, &[]), "a chart needs two free steps");
    assert!(!cell(0, 1).fits(number, &[]));
    assert!(!cell(1, 0).fits(number, &[]));
    assert!(!cell(GRID_ROWS + 1, 1).fits(number, &[]));
    assert!(!cell(1, u8::MAX).fits(number, &[]));
    let occupied = [(cell(1, 2), chart)];
    assert!(cell(1, 1).fits(number, &occupied));
    assert!(cell(1, 4).fits(number, &occupied));
    assert!(!cell(1, 1).fits(chart, &occupied));
    assert!(!cell(1, 3).fits(number, &occupied));
    assert!(cell(2, 2).fits(chart, &occupied));
}
#[test]
fn test_tile_layout_moves_to_shown_target_without_moving_hidden_tiles() {
    let hidden = TileLayout::default().set_visible(TileId::Organizations, false);
    let moved = hidden.move_to(TileId::Activities, TileId::Statuses);
    assert_eq!(
        order(&moved),
        ["contributors", "organizations", "top-topics", "statuses", "activities", "identifiers"]
    );
    assert!(moved.tile(TileId::Organizations).unwrap().hidden);
    assert_eq!(moved.move_to(TileId::Organizations, TileId::Activities), moved);
    assert_eq!(moved.move_to(TileId::Activities, TileId::Activities), moved);
}
#[test]
fn test_tile_layout_places_tiles_in_empty_grid_cells() {
    let default = TileLayout::default();
    let target = GridCell { row: 1, column: 4 };
    assert_eq!(place(&default, TileId::Activities), Some(GridCell { row: 1, column: 1 }));
    assert!(default.empty_cells().contains(&target));
    let placed = default.place_at(TileId::Activities, target);
    assert_eq!(place(&placed, TileId::Activities), Some(target));
    assert_eq!(place(&placed, TileId::Organizations), place(&default, TileId::Organizations));
    assert!(!placed.empty_cells().contains(&target));
    assert!(!placed.can_place(TileId::Statuses, target));
    assert_eq!(placed.place_at(TileId::Statuses, target), placed);
    assert_eq!(placed.place_at(TileId::Activities, GridCell { row: 9, column: 1 }), placed);
    assert_eq!(placed.place_at(TileId::Activities, GridCell { row: 1, column: u8::MAX }), placed);
    assert!(!placed.sort_by_label(false).positioned());
    assert!(!placed.restore_order().positioned());
}
#[test]
fn test_tile_layout_reads_by_row_and_then_column_once_positioned() {
    let placed = TileLayout::default().place_at(TileId::Activities, GridCell { row: 1, column: 4 });
    let ids = |layout: &TileLayout| layout.reading_order().iter().map(|tile| tile.id).collect::<Vec<_>>();
    assert_eq!(ids(&TileLayout::default()), TileId::iter().collect::<Vec<_>>());
    assert_eq!(ids(&placed).first(), Some(&TileId::Organizations));
    assert_eq!(ids(&placed).get(2), Some(&TileId::Activities));
    let cells = placed.reading_order().iter().filter_map(|tile| tile.cell).collect::<Vec<_>>();
    assert!(cells.is_sorted() && cells.len() == 6);
}
#[test]
fn test_tile_layout_reads_saved_layouts() {
    let default = TileLayout::default();
    let malformed = saved(json!({
        "order": ["statuses", "statuses", "unknown"],
        "hidden": ["contributors", "contributors", "unknown"],
        "positions": {"activities": {"row": 1, "column": 4}, "statuses": {"row": 1, "column": 4}, "unknown": {"row": 1, "column": 1}},
    }));
    assert_eq!(
        order(&malformed),
        ["statuses", "activities", "organizations", "contributors", "top-topics", "identifiers"]
    );
    assert!(malformed.tile(TileId::Contributors).unwrap().hidden);
    assert_eq!(malformed.tile(TileId::Activities).unwrap().cell, Some(GridCell { row: 1, column: 4 }));
    assert_eq!(
        malformed.tile(TileId::Statuses).unwrap().cell,
        None,
        "a position outside the grid is dropped"
    );
    assert_eq!(saved(serde_json::to_value(&malformed).unwrap()), malformed);
    assert_eq!(
        serde_json::to_value(&default).unwrap(),
        json!({"order": ["activities", "organizations", "contributors", "top-topics", "statuses", "identifiers"], "hidden": []})
    );
}
#[test]
fn test_tile_layout_restores_hidden_tiles_without_changing_order() {
    let ordered = TileLayout::default().sort_by_label(true);
    let hidden = ordered.set_visible(TileId::Activities, false).set_visible(TileId::Statuses, false);
    assert_eq!(hidden.shown().count(), 4);
    assert_eq!(order(&hidden), order(&ordered));
    assert_eq!(hidden.restore_hidden(), ordered);
}
#[test]
fn test_tile_layout_restores_order_without_changing_visibility() {
    let hidden = TileLayout::default().set_visible(TileId::TopTopics, false);
    assert_eq!(hidden.sort_by_label(true).restore_order(), hidden);
}
#[test]
fn test_tile_layout_sorts_labels_without_changing_visibility() {
    let hidden = TileLayout::default().set_visible(TileId::TopTopics, false);
    let ascending = hidden.sort_by_label(false);
    let sorted = ["activities", "contributors", "identifiers", "organizations", "statuses", "top-topics"];
    assert_eq!(order(&ascending), sorted);
    assert!(ascending.tile(TileId::TopTopics).unwrap().hidden);
    assert_eq!(order(&hidden.sort_by_label(true)), sorted.into_iter().rev().collect::<Vec<_>>());
    assert_eq!(ascending.sorted_as(), "az");
    assert_eq!(hidden.sorted_as(), "original");
}
#[test]
fn test_tile_layout_steps_past_hidden_tiles() {
    let default = TileLayout::default();
    assert_eq!(default.move_by(TileId::Activities, -1), default);
    assert_eq!(order(&default.move_by(TileId::Statuses, -1)).get(3), Some(&"statuses"));
    let hidden = default.set_visible(TileId::TopTopics, false);
    assert_eq!(
        order(&hidden.move_by(TileId::Statuses, -1)).get(2..5),
        Some(&["statuses", "top-topics", "contributors"][..])
    );
    assert_eq!(hidden.move_by(TileId::TopTopics, -1), hidden);
    assert_eq!(hidden.set_visible(TileId::TopTopics, true), default);
}
#[test]
fn test_tile_layout_style_names_size_and_place() {
    let style = |layout: &TileLayout, id| layout.style(layout.tile(id).unwrap());
    let default = TileLayout::default();
    assert_eq!(
        style(&default, TileId::TopTopics),
        "--tile-columns:6;--tile-columns-medium:3;--tile-columns-narrow:2;--tile-rows:6;--tile-row:3;--tile-column:1;--tile-placed-columns:6"
    );
    let number = style(&default, TileId::Contributors);
    assert!(number.starts_with("--tile-columns:4;--tile-columns-medium:2;--tile-columns-narrow:1;--tile-rows:2;"));
    let alone = default.set_visible(TileId::Organizations, false).set_visible(TileId::Activities, false);
    let size = |style: &str| style.split(";--tile-row:").next().map(str::to_owned);
    assert_eq!(
        size(&style(&alone, TileId::Contributors)),
        size(&number),
        "hiding a tile never resizes another"
    );
    let gap = default.place_at(TileId::Identifiers, GridCell { row: 4, column: 3 });
    assert_eq!(gap.row_line(3), 9, "Top topics is the tallest tile of the second row");
    assert_eq!(gap.row_line(4), 11, "an empty row keeps its place");
}
#[test]
fn test_tile_sizes_stay_within_the_grid_and_start_with_the_default() {
    TileId::iter().for_each(|id| {
        let sizes = id.sizes();
        assert_eq!(sizes.first(), Some(&Tile::new(id).size));
        assert!(sizes.iter().all(|size| (1..=12).contains(&size.columns) && size.rows >= 2));
        assert!(sizes
            .iter()
            .enumerate()
            .all(|(index, size)| !sizes.iter().skip(index + 1).any(|other| other == size)));
        assert!(sizes.iter().all(|size| (1..=GRID_COLUMNS).contains(&size.steps())));
    });
}
