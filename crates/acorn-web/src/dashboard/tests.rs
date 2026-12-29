use super::*;
use crate::ui::Route;
use serde_json::json;

const fn cell(row: u8, column: u8) -> GridCell {
    GridCell { row, column }
}
fn bookmarks(paths: &[&str]) -> ActivityBookmarks {
    let saved = paths.iter().map(|path| json!({ "activity": path })).collect::<Vec<_>>();
    ActivityBookmarks::parse(&json!(saved).to_string())
}
/// Order of the default dashboard's tiles, leaving out those that people can add.
fn order(layout: &TileLayout) -> Vec<&str> {
    layout
        .tiles
        .iter()
        .filter(|tile| tile.id.is_default())
        .map(|tile| tile.id.as_ref())
        .collect()
}
fn place(layout: &TileLayout, id: TileId) -> Option<GridCell> {
    layout.placed().iter().find(|tile| tile.id == id).and_then(|tile| tile.cell)
}
fn saved(schema: u64, page: serde_json::Value) -> TileLayout {
    let text = json!({ "schema": schema, "pages": { "portfolio": page } }).to_string();
    TileLayout::from_saved(&text).unwrap()
}

#[test]
fn test_counted_bookmarks_ignore_filters_duplicates_and_unusable_files() {
    let validated = BTreeSet::from(["a/index.json", "b/index.json", "c/index.json"]);
    let unvalidated = BTreeSet::from(["draft/index.json"]);
    let saved = bookmarks(&["b/index.json", "gone/index.json", "b/index.json", "draft/index.json", "a/index.json"]);
    let counted = Counted::bookmarks(&saved, &validated, &unvalidated);
    assert_eq!(counted.paths, BTreeSet::from(["a/index.json".to_owned(), "b/index.json".to_owned()]));
    assert_eq!((counted.available, counted.missing, counted.unvalidated), (4, 1, 1));
    assert_eq!(counted.summary(), "2 bookmarked activities · 1 not loaded · 1 not validated");
    let one = Counted::bookmarks(&bookmarks(&["a/index.json"]), &validated, &unvalidated);
    assert_eq!(one.summary(), "1 bookmarked activity");
}
#[test]
fn test_counted_explains_an_empty_source() {
    let none = BTreeSet::new();
    let empty = Counted::bookmarks(&ActivityBookmarks::default(), &none, &none);
    assert_eq!(empty.summary(), "0 bookmarked activities");
    assert!(empty.advice().starts_with("No bookmarks yet"));
    let unusable = Counted::bookmarks(&bookmarks(&["gone/index.json"]), &none, &none);
    assert!(unusable.paths.is_empty() && unusable.advice().starts_with("None of your bookmarks"));
    assert!(Counted::portfolio(&[], 0).advice().starts_with("No validated activities yet"));
    assert!(Counted::portfolio(&[], 3).advice().contains("search and filters"));
}
#[test]
fn test_counted_portfolio_follows_the_matching_activities() {
    let paths = ["a/index.json".to_owned(), "b/index.json".to_owned()];
    assert_eq!(Counted::portfolio(&paths, 2).summary(), "2 activities");
    assert_eq!(Counted::portfolio(&paths, 5).summary(), "2 of 5 activities");
    assert_eq!(Counted::portfolio(&paths[..1], 1).summary(), "1 activity");
}
#[test]
fn test_data_source_from_address() {
    let source = |address: &str| match Route::from_str(address) {
        | Ok(Route::Dashboard { source }) => Ok(DataSource::from_address(&source)),
        | route => Err(route),
    };
    assert!(matches!(source("/dashboard"), Ok(None)));
    assert!(matches!(source("/dashboard/"), Ok(None)));
    assert!(matches!(source("/dashboard?source="), Ok(None)));
    assert!(matches!(source("/dashboard?source=bookmarks"), Ok(Some(DataSource::Bookmarks))));
    assert!(matches!(source("/dashboard?source=portfolio"), Ok(Some(DataSource::Portfolio))));
    assert!(matches!(source("/dashboard?source=everything"), Ok(Some(DataSource::Portfolio))));
}
#[test]
fn test_data_source_reads_known_names_only() {
    assert!(DataSource::iter().all(|source| DataSource::from_str(source.as_ref()) == Ok(source)));
    assert!(["", "Bookmarks", "everything"]
        .into_iter()
        .all(|name| DataSource::from_str(name).is_err()));
    assert_eq!(DataSource::default(), DataSource::Portfolio);
}
#[test]
fn test_grid_cell_fits_inside_the_grid_and_clear_of_other_tiles() {
    let number = TileSize::new(3, 2);
    let chart = TileSize::new(6, 3);
    assert!(cell(1, 10).fits(number, &[]), "a tile may end at the last column");
    assert!(!cell(1, 11).fits(number, &[]));
    assert!(cell(GRID_ROWS - 1, 1).fits(number, &[]), "a tile may end at the last row");
    assert!(!cell(GRID_ROWS, 1).fits(number, &[]));
    assert!(!cell(0, 1).fits(number, &[]));
    assert!(!cell(1, 0).fits(number, &[]));
    assert!(!cell(u8::MAX, u8::MAX).fits(number, &[]));
    let occupied = [(cell(3, 4), chart)];
    assert!(cell(3, 1).fits(number, &occupied), "ends where the chart starts");
    assert!(!cell(3, 2).fits(number, &occupied));
    assert!(cell(3, 10).fits(number, &occupied), "starts where the chart ends");
    assert!(!cell(5, 9).fits(number, &occupied));
    assert!(cell(1, 4).fits(number, &occupied));
    assert!(!cell(2, 4).fits(number, &occupied));
    assert!(cell(6, 4).fits(number, &occupied));
}
#[test]
fn test_tile_layout_adds_every_tile_once() {
    let default = TileLayout::default();
    let every = TileId::iter().fold(default.clone(), |layout, id| layout.add(id).add(id));
    assert_eq!(every.shown().count(), TileId::iter().count());
    assert_eq!(every.tiles.len(), TileId::iter().count());
    assert!(!every.positioned(), "adding a tile to a flow layout leaves it in flow");
    let extra = TileId::iter().filter(|id| !id.is_default());
    assert_eq!(extra.fold(every, |layout, id| layout.set_visible(id, false)), default);
}
#[test]
fn test_tile_layout_adds_to_the_first_space_that_fits() {
    let placed = TileLayout::default().place_at(TileId::Activities, cell(12, 1));
    let added = placed.add(TileId::Outputs);
    assert_eq!(place(&added, TileId::Outputs), Some(cell(1, 1)), "the space that the moved tile left");
    let wide = placed.add(TileId::LogbookEntries);
    assert_eq!(
        place(&wide, TileId::LogbookEntries),
        Some(cell(9, 1)),
        "a larger tile goes on to the next space with room"
    );
    let kept = |layout: &TileLayout| {
        let default = TileId::iter().filter(|id| id.is_default());
        default.map(|id| place(layout, id)).collect::<Vec<_>>()
    };
    assert_eq!(kept(&added), kept(&placed), "no other tile moves");
    let later = wide
        .add(TileId::Outputs)
        .set_visible(TileId::Outputs, false)
        .set_visible(TileId::Organizations, false);
    assert_eq!(
        place(&later, TileId::LogbookEntries),
        Some(cell(9, 1)),
        "removing other tiles leaves it there"
    );
}
#[test]
fn test_tile_layout_changes_chart_forms_without_needing_room() {
    let default = TileLayout::default();
    let form = |layout: &TileLayout, id: TileId| layout.tile(id).map(|tile| (tile.form, tile.size));
    let bars = default.reform(TileId::Statuses, ChartForm::Bars);
    assert_eq!(form(&bars, TileId::Statuses), Some((Some(ChartForm::Bars), TileSize::new(6, 3))));
    assert_eq!(TileLayout::from_saved(&bars.to_saved()), Some(bars.clone()));
    assert!(bars.to_saved().contains(r#""form":"bars""#) && !default.to_saved().contains("form"));
    let wide = bars.resize(TileId::Statuses, TileSize::new(12, 4), false);
    let donut = wide.reform(TileId::Statuses, ChartForm::Donut);
    assert_eq!(
        form(&donut, TileId::Statuses),
        Some((Some(ChartForm::Donut), TileSize::new(12, 4))),
        "a new form keeps the size"
    );
    assert_eq!(
        default.reform(TileId::TopTopics, ChartForm::Donut),
        default,
        "topics are not shares of a whole"
    );
    assert_eq!(default.reform(TileId::Activities, ChartForm::Table), default);
    let layout = saved(
        2,
        json!({"tiles": [{"id": "top-topics", "form": "donut"}, {"id": "activities", "form": "bars"}, {"id": "statuses", "form": "pie"}]}),
    );
    assert_eq!(form(&layout, TileId::TopTopics), form(&default, TileId::TopTopics));
    assert_eq!(form(&layout, TileId::Activities), form(&default, TileId::Activities));
    assert_eq!(form(&layout, TileId::Statuses), form(&default, TileId::Statuses));
}
#[test]
fn test_tile_layout_converts_version_1_layouts_without_positions() {
    let upgraded = saved(
        1,
        json!({"order": ["statuses", "statuses", "unknown", "activities"], "hidden": ["contributors", "unknown"]}),
    );
    let expected = ["statuses", "activities", "organizations", "contributors", "top-topics", "identifiers"];
    assert_eq!(order(&upgraded), expected);
    assert!(upgraded.tile(TileId::Contributors).unwrap().hidden && upgraded.shown().count() == 5);
    assert!(!upgraded.positioned());
    assert!(upgraded.tiles.iter().all(|tile| tile.size == Tile::new(tile.id).size));
    assert_eq!(saved(1, json!({})), TileLayout::default());
}
#[test]
fn test_tile_layout_converts_version_1_positions() {
    let position = |row: u8, column: u8| json!({ "row": row, "column": column });
    let upgraded = saved(
        1,
        json!({
            "order": ["organizations", "activities", "contributors", "top-topics", "statuses", "identifiers"],
            "hidden": ["identifiers"],
            "positions": {
                "activities": position(1, 4), "organizations": position(1, 1), "contributors": position(1, 2),
                "top-topics": position(2, 3), "statuses": position(4, 2), "identifiers": position(4, 1),
            },
        }),
    );
    let own = |id| upgraded.tile(id).unwrap().cell;
    assert_eq!(own(TileId::Organizations), Some(cell(1, 1)));
    assert_eq!(own(TileId::Contributors), Some(cell(1, 4)));
    assert_eq!(own(TileId::Activities), Some(cell(1, 10)), "the gap beside it stays");
    assert_eq!(own(TileId::TopTopics), Some(cell(3, 7)));
    assert_eq!(own(TileId::Statuses), Some(cell(11, 4)), "below the tall chart and the empty row");
    assert_eq!(own(TileId::Identifiers), Some(cell(11, 1)), "a hidden tile keeps its place");
    assert_eq!(upgraded.tile(TileId::Activities).unwrap().size, TileSize::new(3, 2));
    assert_eq!(upgraded.tile(TileId::Statuses).unwrap().size, TileSize::new(6, 3));
    assert_eq!(upgraded.placed(), upgraded.shown().copied().collect::<Vec<_>>(), "nothing overlaps");
    assert_eq!(TileLayout::from_saved(&upgraded.to_saved()), Some(upgraded));
}
#[test]
fn test_tile_layout_converts_version_1_positions_it_cannot_keep() {
    let upgraded = saved(
        1,
        json!({"positions": {
            "activities": {"row": 1, "column": 1}, "organizations": {"row": 1, "column": 1}, "contributors": {"row": 9, "column": 1},
            "top-topics": {"row": 2, "column": 4}, "statuses": {"row": 1.5, "column": 1}, "identifiers": "corrupt",
        }}),
    );
    assert_eq!(place(&upgraded, TileId::Activities), Some(cell(1, 1)));
    assert_eq!(
        place(&upgraded, TileId::Organizations),
        Some(cell(1, 4)),
        "an overlapping tile moves to the first free place"
    );
    assert_eq!(upgraded.tile(TileId::Contributors).unwrap().cell, None);
    assert_eq!(
        upgraded.tile(TileId::TopTopics).unwrap().cell,
        None,
        "a chart cannot start in the last column"
    );
    let placed = upgraded.placed();
    assert_eq!(placed.len(), 6);
    assert!(placed.iter().all(|tile| {
        let others = placed.iter().filter(|other| other.id != tile.id);
        let others = others.filter_map(|other| other.cell.map(|cell| (cell, other.size))).collect::<Vec<_>>();
        tile.cell.is_some_and(|cell| cell.fits(tile.size, &others))
    }));
}
#[test]
fn test_tile_layout_hides_tiles_that_the_default_dashboard_lacks() {
    let default = TileLayout::default();
    assert!(default.tiles.iter().all(|tile| tile.hidden != tile.id.is_default()));
    assert_eq!(default.tiles.len(), TileId::iter().count());
    let added = default.set_visible(TileId::Outputs, true);
    assert_eq!(added.shown().count(), 7);
    let every = TileId::iter().fold(default, |layout, id| layout.set_visible(id, true));
    let every = TileId::iter().fold(every, |layout, id| layout.reform(id, ChartForm::Table));
    let placed = every.place_at(TileId::Partners, cell(90, 1));
    assert!(placed.shown().all(|tile| tile.cell.is_some()));
    assert_eq!(TileLayout::from_saved(&placed.to_saved()), Some(placed.clone()));
    assert!(placed.to_saved().len() < 4096, "every tile fits in the space for a saved layout");
}
#[test]
fn test_tile_layout_ignores_text_it_cannot_read() {
    [
        "",
        "{",
        "null",
        "[]",
        r#"{"schema":2}"#,
        r#"{"schema":2,"pages":[]}"#,
        r#"{"schema":3,"pages":{"portfolio":{"tiles":[]}}}"#,
        r#"{"pages":{"portfolio":{"tiles":[]}}}"#,
    ]
    .into_iter()
    .for_each(|text| assert_eq!(TileLayout::from_saved(text), None, "{text}"));
    assert_eq!(saved(2, json!({"tiles": "corrupt"})), TileLayout::default());
}
#[test]
fn test_tile_layout_moves_free_tiles_by_columns_and_rows() {
    let layout = TileLayout::default();
    let toward = |columns: i32, rows: i32| layout.cell_from(TileId::Statuses, None, columns, rows).unwrap();
    assert_eq!(place(&layout, TileId::Statuses), Some(cell(3, 7)));
    assert_eq!(toward(0, 0), cell(3, 7));
    assert_eq!(toward(-1, 6), cell(9, 6));
    assert_eq!(toward(5, -9), cell(1, 7), "a tile stops at the right and top edges");
    assert_eq!(
        toward(i32::MIN, i32::MAX),
        cell(GRID_ROWS - 2, 1),
        "and at the left edge and the last row"
    );
    assert_eq!(layout.place_at(TileId::Statuses, toward(0, 0)), layout, "its own place changes nothing");
    assert_eq!(
        layout.place_at(TileId::Statuses, toward(-1, 0)),
        layout,
        "an occupied place changes nothing"
    );
    let below = layout.place_at(TileId::Statuses, toward(0, 6));
    assert_eq!(place(&below, TileId::Statuses), Some(cell(9, 7)));
    let gap = below.cell_from(TileId::Statuses, None, 0, -6).unwrap();
    assert_eq!(
        place(&below.place_at(TileId::Statuses, gap), TileId::Statuses),
        Some(cell(3, 7)),
        "a gap of the same size fits"
    );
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
fn test_tile_layout_names_the_neighbor_of_a_hidden_tile() {
    let layout = TileLayout::default();
    assert_eq!(layout.neighbor(TileId::Activities), Some(TileId::Organizations));
    assert_eq!(
        layout.neighbor(TileId::Identifiers),
        Some(TileId::Statuses),
        "the last tile hands over to the one before"
    );
    let placed = layout.place_at(TileId::Activities, cell(9, 1));
    assert_eq!(
        placed.neighbor(TileId::Identifiers),
        Some(TileId::Activities),
        "the next tile on the page, not in the saved order"
    );
    let others = TileId::iter().filter(|id| *id != TileId::Statuses);
    let alone = others.fold(layout, |layout, id| layout.set_visible(id, false));
    assert_eq!(alone.neighbor(TileId::Statuses), None);
}
#[test]
fn test_tile_layout_places_tiles_as_automatic_placement_does() {
    let default = TileLayout::default();
    let cells = |layout: &TileLayout| layout.placed().iter().filter_map(|tile| tile.cell).collect::<Vec<_>>();
    assert_eq!(cells(&default), [cell(1, 1), cell(1, 5), cell(1, 9), cell(3, 1), cell(3, 7), cell(6, 7)]);
    let without_number = default.set_visible(TileId::Organizations, false);
    assert_eq!(cells(&without_number), [cell(1, 1), cell(1, 5), cell(3, 1), cell(3, 7), cell(6, 7)]);
    let reordered = default.move_to(TileId::Contributors, TileId::TopTopics);
    assert_eq!(
        cells(&reordered),
        [cell(1, 1), cell(1, 5), cell(3, 1), cell(3, 7), cell(5, 7), cell(8, 7)],
        "a later tile never fills a gap before an earlier one"
    );
}
#[test]
fn test_tile_layout_places_tiles_in_empty_grid_cells() {
    let default = TileLayout::default();
    let target = cell(9, 5);
    assert!(default.empty_cells().contains(&target));
    let placed = default.place_at(TileId::Activities, target);
    assert_eq!(place(&placed, TileId::Activities), Some(target));
    let others = TileId::iter().filter(|id| *id != TileId::Activities);
    assert!(others.into_iter().all(|id| place(&placed, id) == place(&default, id)));
    assert!(placed.empty_cells().contains(&cell(1, 1)), "the gap it leaves stays open");
    assert!(!placed.empty_cells().contains(&cell(10, 8)));
    assert!(placed.can_place(TileId::Activities, cell(9, 6)), "a tile may overlap its own old place");
    assert!(!placed.can_place(TileId::Statuses, target));
    assert_eq!(placed.place_at(TileId::Statuses, target), placed);
    assert_eq!(placed.place_at(TileId::Activities, cell(GRID_ROWS, 1)), placed);
    assert_eq!(placed.place_at(TileId::Activities, cell(1, u8::MAX)), placed);
    assert_eq!(TileLayout::from_saved(&placed.to_saved()).as_ref(), Some(&placed));
    assert!(!placed.sort_by_label(false).positioned());
    assert!(!placed.restore_order().positioned());
}
#[test]
fn test_tile_layout_reads_by_row_and_then_column_once_positioned() {
    let placed = TileLayout::default().place_at(TileId::Activities, cell(9, 5));
    let ids = |layout: &TileLayout| layout.reading_order().iter().map(|tile| tile.id).collect::<Vec<_>>();
    assert_eq!(
        ids(&TileLayout::default()),
        TileId::iter().filter(|id| id.is_default()).collect::<Vec<_>>()
    );
    assert_eq!(ids(&placed).first(), Some(&TileId::Organizations));
    assert_eq!(ids(&placed).last(), Some(&TileId::Activities));
    let cells = placed.reading_order().iter().filter_map(|tile| tile.cell).collect::<Vec<_>>();
    assert!(cells.is_sorted() && cells.len() == 6);
}
#[test]
fn test_tile_layout_reads_saved_layouts() {
    let layout = saved(
        2,
        json!({"tiles": [
            {"id": "statuses", "size": {"columns": 4, "rows": 4}, "hidden": true},
            {"id": "statuses", "size": {"columns": 6, "rows": 4}},
            {"id": "unknown", "size": {"columns": 4, "rows": 2}},
            {"id": "top-topics", "size": {"columns": 5, "rows": 5}, "cell": {"row": 1, "column": 8}},
            {"id": "organizations", "size": {"columns": 1, "rows": 2}},
            {"id": "contributors", "size": {"columns": 6, "rows": 9}, "cell": {"row": 1, "column": 10}},
            {"id": "activities", "size": "corrupt", "cell": {"row": 1, "column": 9}, "hidden": "corrupt"},
            "corrupt",
        ]}),
    );
    let expected = ["statuses", "top-topics", "organizations", "contributors", "activities", "identifiers"];
    assert_eq!(order(&layout), expected);
    let statuses = layout.tile(TileId::Statuses).unwrap();
    assert!(
        statuses.hidden && statuses.size == TileSize::new(4, 4),
        "the first entry of a tile counts"
    );
    let topics = layout.tile(TileId::TopTopics).unwrap();
    assert_eq!((topics.size, topics.cell), (TileSize::new(5, 5), Some(cell(1, 8))));
    let organizations = layout.tile(TileId::Organizations).unwrap();
    assert_eq!(organizations.size, TileSize::new(4, 2), "a size no tile can have becomes the default");
    let contributors = layout.tile(TileId::Contributors).unwrap();
    assert_eq!(contributors.size, TileSize::new(4, 2));
    assert_eq!(contributors.cell, None, "a place outside the grid at that size is dropped");
    let activities = layout.tile(TileId::Activities).unwrap();
    assert_eq!((activities.cell, activities.hidden), (Some(cell(1, 9)), false));
    assert_eq!(TileLayout::from_saved(&layout.to_saved()), Some(layout));
}
#[test]
fn test_tile_layout_resizes_a_freely_placed_tile_where_it_fits() {
    let small = TileSize::new(4, 4);
    let tall = TileSize::new(6, 4);
    let default = TileLayout::default();
    let resized = default.resize(TileId::Statuses, small, true);
    assert_eq!(resized, default, "taller than the space above Identifiers");
    let hidden = default.set_visible(TileId::Identifiers, false);
    let resized = hidden.resize(TileId::Statuses, small, true);
    assert_eq!(resized.tile(TileId::Statuses).unwrap().size, small);
    assert!(
        resized.shown().all(|tile| tile.cell == place(&hidden, tile.id)),
        "every tile stays in place"
    );
    assert!(hidden.can_resize(TileId::Statuses, tall, true));
    assert!(
        !hidden.can_resize(TileId::Activities, TileSize::new(6, 2), true),
        "Organizations is in the way"
    );
    assert!(
        !hidden.can_resize(TileId::Statuses, TileSize::new(12, 4), true),
        "wider than the space beside Top topics"
    );
    assert!(hidden.can_resize(TileId::Statuses, TileSize::new(3, 3), true));
    assert!(!hidden.can_resize(TileId::Identifiers, small, true), "a hidden tile has no place");
}
#[test]
fn test_tile_layout_resizes_a_packed_tile_and_lets_the_others_follow() {
    let wide = TileSize::new(6, 2);
    let default = TileLayout::default();
    let resized = default.resize(TileId::Activities, wide, false);
    assert!(!resized.positioned());
    assert_eq!(resized.tile(TileId::Activities).unwrap().size, wide);
    assert_eq!(place(&resized, TileId::Organizations), Some(cell(1, 7)));
    assert_eq!(place(&resized, TileId::Contributors), Some(cell(3, 1)));
    assert!(TileId::iter().skip(1).all(|id| resized.tile(id) == default.tile(id)));
    assert_eq!(resized.resize(TileId::Activities, TileSize::new(4, 2), false), default);
    let refused = [TileSize::new(1, 2), TileSize::new(4, 1), TileSize::new(13, 2), TileSize::new(4, 9)];
    assert!(refused.into_iter().all(|size| default.resize(TileId::Activities, size, false) == default));
    let hidden = default.set_visible(TileId::Activities, false);
    assert_eq!(hidden.resize(TileId::Activities, wide, false), hidden);
}
#[test]
fn test_tile_layout_resizes_toward_the_pointer() {
    let layout = TileLayout::default();
    let size = |layout: &TileLayout, id: TileId| layout.tile(id).map(|tile| (tile.size.columns, tile.size.rows)).unwrap();
    let toward = |columns: i32, rows: i32| size(&layout.resize_toward(TileId::TopTopics, columns, rows, false), TileId::TopTopics);
    assert_eq!(size(&layout, TileId::TopTopics), (6, 6));
    assert_eq!(toward(0, 0), (6, 6));
    assert_eq!(toward(0, -1), (6, 5));
    assert_eq!(toward(0, -2), (6, 4));
    assert_eq!(toward(-2, -2), (4, 4));
    assert_eq!(toward(5, -2), (11, 4));
    assert_eq!(toward(i32::MIN, i32::MIN), (2, 2));
    assert_eq!(toward(i32::MAX, i32::MAX), (12, 8));
    let placed = layout.place_at(TileId::Activities, cell(12, 1));
    let grown = placed.resize_toward(TileId::Organizations, 2, 0, true);
    assert_eq!(
        size(&grown, TileId::Organizations),
        (4, 2),
        "a freely placed tile takes only a size that fits"
    );
}
#[test]
fn test_tile_layout_restores_a_removed_tile_without_moving_the_tile_in_its_place() {
    let target = cell(9, 1);
    let placed = TileLayout::default().place_at(TileId::Activities, target);
    let covered = placed.set_visible(TileId::Activities, false).place_at(TileId::Organizations, target);
    let restored = covered.add(TileId::Activities);
    assert_eq!(place(&restored, TileId::Organizations), Some(target));
    assert_eq!(
        place(&restored, TileId::Activities),
        Some(cell(1, 1)),
        "it takes the first free place instead"
    );
    let apart = placed.set_visible(TileId::Activities, false).place_at(TileId::Organizations, cell(9, 5));
    assert_eq!(place(&apart.add(TileId::Activities), TileId::Activities), Some(target));
}
#[test]
fn test_tile_layout_restores_order_without_changing_visibility() {
    let hidden = TileLayout::default().set_visible(TileId::TopTopics, false);
    assert_eq!(hidden.sort_by_label(true).restore_order(), hidden);
}
#[test]
fn test_tile_layout_restores_removed_tiles_without_changing_order() {
    let ordered = TileLayout::default().sort_by_label(true);
    let hidden = ordered.set_visible(TileId::Activities, false).set_visible(TileId::Statuses, false);
    assert_eq!(hidden.shown().count(), 4);
    assert_eq!(order(&hidden), order(&ordered));
    assert_eq!(hidden.add(TileId::Activities).add(TileId::Statuses), ordered);
}
#[test]
fn test_tile_layout_saves_only_what_differs_from_a_shown_packed_tile() {
    let layout = TileLayout::default().set_visible(TileId::Organizations, false);
    let text = serde_json::from_str::<serde_json::Value>(&layout.to_saved()).unwrap();
    let tile = |index: usize| text.pointer(&format!("/pages/portfolio/tiles/{index}")).unwrap();
    assert_eq!(text.get("schema"), Some(&json!(2)));
    assert_eq!(*tile(0), json!({"id": "activities", "size": {"columns": 4, "rows": 2}}));
    assert_eq!(
        *tile(1),
        json!({"id": "organizations", "size": {"columns": 4, "rows": 2}, "hidden": true})
    );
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
fn test_tile_layout_steps_through_sizes() {
    let layout = TileLayout::default();
    let step = |layout: &TileLayout, id: TileId, columns: i32, rows: i32, free: bool| {
        let step = layout.resize_step(id, columns, rows, free);
        step.map(|(size, fits)| ((size.columns, size.rows), fits))
    };
    assert_eq!(step(&layout, TileId::Statuses, 0, 1, false), Some(((6, 4), true)));
    assert_eq!(step(&layout, TileId::Statuses, -1, 0, false), Some(((5, 3), true)));
    assert_eq!(step(&layout, TileId::Statuses, 1, 0, false), Some(((7, 3), true)));
    assert_eq!(step(&layout, TileId::TopTopics, 0, -1, false), Some(((6, 5), true)));
    let smallest = layout.resize(TileId::Statuses, SMALLEST, false);
    assert_eq!(
        [(-1, 0), (0, -1)].map(|(columns, rows)| step(&smallest, TileId::Statuses, columns, rows, false)),
        [None, None]
    );
    let largest = layout.resize(TileId::Statuses, LARGEST, false);
    assert_eq!(
        [(1, 0), (0, 1)].map(|(columns, rows)| step(&largest, TileId::Statuses, columns, rows, false)),
        [None, None]
    );
    assert_eq!(
        step(&layout, TileId::Statuses, 0, 1, true),
        Some(((6, 4), false)),
        "a size without room is named but refused"
    );
}
#[test]
fn test_tile_layout_style_names_size_and_place() {
    let style = |layout: &TileLayout, id| layout.style(layout.tile(id).unwrap());
    let default = TileLayout::default();
    assert_eq!(
        style(&default, TileId::TopTopics),
        "--tile-columns:6;--tile-columns-medium:3;--tile-columns-narrow:2;--tile-rows:6;--tile-row:3;--tile-column:1"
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
}
#[test]
fn test_tile_purposes_cover_the_catalog() {
    let tiles = |purpose: Purpose| TileId::iter().filter(|id| id.purpose() == purpose).count();
    let counts = Purpose::iter().map(tiles).collect::<Vec<_>>();
    assert_eq!(counts, [5, 8, 3, 2]);
    let descriptions = TileId::iter().map(TileId::description).collect::<BTreeSet<_>>();
    assert_eq!(descriptions.len(), TileId::iter().count(), "every tile says something of its own");
}
#[test]
fn test_tile_sizes_cover_the_grid_between_the_smallest_and_largest() {
    let offered = TileSize::offered().collect::<Vec<_>>();
    assert_eq!((offered.len(), offered.first(), offered.last()), (77, Some(&SMALLEST), Some(&LARGEST)));
    assert!(offered.iter().all(|size| size.is_offered()));
    assert!(TileId::iter().all(|id| offered.contains(&id.size())));
    let layout = TileLayout::default();
    let every = TileId::iter().fold(layout.clone(), |layout, id| layout.add(id));
    assert!(
        TileId::iter().all(|id| every.fitting_sizes(id, false) == offered),
        "a packed tile can take every size, whatever it shows"
    );
    let free = layout.fitting_sizes(TileId::Contributors, true);
    assert!(
        free.iter().all(|size| size.columns <= 4 && size.rows <= 2),
        "tiles in the way limit a free tile: {free:?}"
    );
    assert!(free.contains(&TileSize::new(4, 2)));
}
