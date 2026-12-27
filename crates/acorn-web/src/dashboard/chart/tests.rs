use super::*;

#[test]
fn test_color_follows_the_category() {
    let identifiers = ["ARK", "DOI", "Handle", "ORCID", "RAiD", "ROR", "SWHID"].map(|label| color(TileId::Identifiers, label));
    let health = ["On track", "Ahead of plan", "At risk", "Delayed", "Paused", "Complete"].map(|label| color(TileId::Health, label));
    let statuses = ["Active", "Canceled", "Completed", "Paused", "Not provided"].map(|label| color(TileId::Statuses, label));
    for colors in [&identifiers[..], &health[..], &statuses[..]] {
        let different = colors.iter().collect::<alloc::collections::BTreeSet<_>>();
        assert_eq!(different.len(), colors.len(), "{colors:?}");
        assert!(!colors.contains(&color(TileId::Statuses, OTHER)));
    }
}
#[test]
fn test_gradient_separates_slices_and_handles_no_counts() {
    assert_eq!(
        gradient(&[("red", 1), ("blue", 3)]),
        "red 0.00% 24.40%, var(--card) 24.40% 25.00%, blue 25.00% 99.40%, var(--card) 99.40% 100.00%"
    );
    assert_eq!(gradient(&[("red", 4)]), "red 0.00% 100.00%, var(--card) 100.00% 100.00%");
    let small = gradient(&[("red", 1), ("blue", 999)]);
    assert!(
        small.starts_with("red 0.00% 0.05%, var(--card) 0.05% 0.10%"),
        "a small slice keeps half its size: {small}"
    );
    assert!(gradient(&[]).is_empty());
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
