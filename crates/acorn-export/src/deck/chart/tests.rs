#![allow(clippy::expect_used, clippy::indexing_slicing, clippy::unwrap_used)]
use super::*;

#[test]
fn test_chart_needs_two_amounts_to_compare() {
    let chart = |counts: &[usize]| {
        Chart::new(
            ChartKind::Column,
            "Projects",
            counts.iter().map(|count| Amount::count(count.to_string(), *count)),
        )
    };
    assert_eq!(chart(&[]), None);
    assert_eq!(chart(&[3, 0]), None, "an amount of nothing is not shown");
    assert_eq!(chart(&[3, 1]).unwrap().amounts.len(), 2);
    assert_eq!(chart(&[1; 40]).unwrap().amounts.len(), MAX_CHART_ROWS);
}
#[test]
fn test_chart_reads_hours_to_a_tenth() {
    let text = |hours: f64| Amount::hours("Plan", Hours::new(hours).unwrap()).text();
    assert_eq!([text(12.5), text(3.0), text(0.04)], ["12.5", "3", "0"]);
}
#[test]
fn test_chart_rose_keeps_the_lowest_level_and_measures_from_the_highest() {
    let levels = [("Autonomy", 0), ("Motivity", 5), ("Maturity", 2)];
    let chart = Chart::rose("Profile", levels.map(|(attribute, level)| Amount::average(attribute, &[level]))).unwrap();
    let shares: Vec<u64> = chart.amounts.iter().map(|amount| chart.share(amount)).collect();
    assert_eq!(chart.text(), "Autonomy: 0\nMotivity: 5\nMaturity: 2");
    assert_eq!(shares, [0, 100, 40], "a share is of the highest level, not of the largest amount");
    assert_eq!(Chart::rose("Profile", []), None);
    assert_eq!([Amount::average("a", &[]).text(), Amount::average("a", &[0, 1, 1]).text()], ["0", "0.7"]);
}
#[test]
fn test_chart_tallies_the_most_frequent_first() {
    let chart = Chart::tally("Keywords", ["a", "b", "c", "b", "c", "b"].map(String::from)).unwrap();
    assert_eq!(chart.text(), "b: 3\nc: 2\na: 1");
    let shares: Vec<u64> = chart.amounts.iter().map(|amount| chart.share(amount)).collect();
    assert_eq!(shares, [100, 66, 33]);
}
