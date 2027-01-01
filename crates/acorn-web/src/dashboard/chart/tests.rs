use super::*;

#[test]
fn test_arcs_go_clockwise_with_gaps_and_close_a_whole_ring() {
    let ends = |arc: &str| {
        let numbers = arc
            .split(['M', 'A', ' ', ','])
            .filter_map(|part| part.parse::<f64>().ok())
            .collect::<Vec<_>>();
        let start = numbers.first().copied().zip(numbers.get(1).copied());
        let end = numbers.iter().rev().nth(1).copied().zip(numbers.last().copied());
        (start.unwrap(), end.unwrap())
    };
    let [quarter, rest] = arcs(&[1, 3]).try_into().unwrap();
    assert_eq!(
        quarter, "M50.00,10.00A40,40 0 0 1 77.75,21.19A40,40 0 0 1 89.97,48.49",
        "a quarter runs from the top to just before the right edge"
    );
    assert_eq!(ends(&rest).0, (90.0, 50.0), "the next slice starts at the right edge");
    assert_eq!(
        arcs(&[4]),
        ["M50.00,10.00A40,40 0 0 1 50.00,90.00A40,40 0 0 1 50.00,10.00"],
        "a single category closes the ring without a gap"
    );
    let [small, _] = arcs(&[1, 9999]).try_into().unwrap();
    let (start, end) = ends(&small);
    assert!(end.0 > start.0, "a slice smaller than the gap keeps half of its size: {small}");
    assert!(arcs(&[]).is_empty());
}
#[test]
fn test_color_follows_the_category() {
    let identifiers = ["ARK", "DOI", "Handle", "ORCID", "RAiD", "ROR", "SWHID"].map(|label| color(TileId::Identifiers, label));
    let health = ["On track", "Ahead of plan", "At risk", "Delayed", "Paused", "Complete"].map(|label| color(TileId::Health, label));
    let sources =
        ["Open source", "Closed source", "Open and closed source", "Other terms", "Not stated"].map(|label| color(TileId::OpenSource, label));
    let statuses = ["Active", "Canceled", "Completed", "Paused", "Not provided"].map(|label| color(TileId::Statuses, label));
    for colors in [&identifiers[..], &health[..], &sources[..], &statuses[..]] {
        let different = colors.iter().collect::<alloc::collections::BTreeSet<_>>();
        assert_eq!(different.len(), colors.len(), "{colors:?}");
        assert!(!colors.contains(&color(TileId::Statuses, OTHER_CATEGORIES)));
    }
}
#[test]
fn test_insight_compares_a_period_with_the_one_before() {
    let points = [("2023", 2), ("2024", 5), ("2025", 5), ("2026", 1)].map(|(label, count)| Category {
        label: label.to_owned(),
        count,
    });
    let about = |index: usize| Insight::period(&points, index).map(|insight| insight.about);
    let expected = ["", "3 more than 2023", "Same as 2024", "4 fewer than 2025"];
    assert_eq!([0, 1, 2, 3].map(about), expected.map(|about| Some(about.to_owned())));
    assert_eq!(Insight::period(&points, 4), None);
}
#[test]
fn test_insight_gives_a_category_as_a_share_of_what_its_tile_counts() {
    let one = Category {
        label: "biology".to_owned(),
        count: 1,
    };
    let tally = Tally {
        categories: vec![one.clone()],
        total: 3,
        unit: "activities",
        ..Tally::default()
    };
    let expected = Insight {
        title: "biology".to_owned(),
        color: Some("red"),
        value: "1 activity".to_owned(),
        share: Some("33%".to_owned()),
        about: "of 3 activities".to_owned(),
    };
    assert_eq!(Insight::category(&tally, &one, Some("red")), expected);
}
#[test]
fn test_places_center_one_point_and_start_the_scale_at_zero() {
    let points = |counts: &[usize]| {
        let points = counts.iter().enumerate().map(|(index, count)| Category {
            label: index.to_string(),
            count: *count,
        });
        points.collect::<Vec<_>>()
    };
    assert_eq!(places(&points(&[3]), 4), [(50.0, 25.0)]);
    let three = places(&points(&[0, 2, 4]), 4);
    assert_eq!(three, [(0.0, 100.0), (50.0, 50.0), (100.0, 0.0)]);
    assert_eq!(path(&three), "M0.00,100.00L50.00,50.00L100.00,0.00");
    assert_eq!(places(&points(&[0]), 0), [(50.0, 100.0)]);
    assert!(path(&[]).is_empty());
}
#[test]
fn test_scale_top_is_a_round_number_no_smaller_than_the_largest_count() {
    let tops = [0, 1, 2, 3, 4, 5, 7, 10, 11, 35, 61, 100].map(scale_top);
    assert_eq!(tops, [1, 1, 2, 4, 4, 6, 10, 10, 20, 40, 100, 100]);
}
#[test]
fn test_share_is_a_percentage_of_the_largest_count() {
    assert_eq!(share(8, 8), "100.0%");
    assert_eq!(share(1, 3), "33.3%");
    assert_eq!(share(0, 0), "0.0%");
}
