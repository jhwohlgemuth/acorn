use super::*;
use serde_json::json;
use strum::IntoEnumIterator;

fn categories(tally: &Tally) -> Vec<(&str, usize)> {
    tally
        .categories
        .iter()
        .map(|category| (category.label.as_str(), category.count))
        .collect()
}
fn points(trend: &Trend) -> Vec<(&str, usize)> {
    trend.points.iter().map(|point| (point.label.as_str(), point.count)).collect()
}
fn with_records<T>(activities: &[Value], read: impl FnOnce(&Records<'_>) -> T) -> T {
    let files = (0..activities.len()).map(|index| SuppliedFile {
        path: format!("{index}/index.json"),
        content: "".into(),
    });
    let files = files.collect::<Vec<_>>();
    read(&files.iter().zip(activities).collect::<Vec<_>>())
}

#[test]
fn test_content_says_when_nothing_is_recorded() {
    let empty = |activities: &[Value]| {
        let empty = |records: &Records<'_>| TileId::iter().filter(|id| Content::of(*id, records).is_empty()).collect::<Vec<_>>();
        with_records(activities, empty)
    };
    assert_eq!(empty(&[]), TileId::iter().collect::<Vec<_>>());
    let bare = empty(&[json!({"meta": {"status": "active"}})]);
    assert!(!bare.contains(&TileId::Activities) && !bare.contains(&TileId::Statuses));
    assert!(bare.contains(&TileId::Coverage) && bare.contains(&TileId::Outputs) && bare.contains(&TileId::RecentUpdates));
}
#[test]
fn test_coverage_counts_filled_fields_under_every_accepted_name() {
    let activities = [
        json!({"meta": {
            "pid": "10.5072/a", "sponsors": ["Example Funder"], "dates": {"dateType": "StartDate", "date": "2025-01-01T00:00:00Z"},
            "contributors": [{"name": "Ada"}, {"name": "Lin", "identifiers": [{"value": "https://orcid.org/0000-0002-1825-0097", "scheme": "ORCID"}]}],
            "outputs": {"title": "Dataset"}, "graphics": [{"caption": "Map", "href": "map.svg"}],
        }}),
        json!({"meta": {
            "pid": ["10.5072/b"], "funders": [{"name": "Example Funder"}], "typedDates": [{"dateType": "EndDate", "date": "2025-01-01T00:00:00Z"}],
            "contributors": "Ada", "outputs": [], "media": [{"caption": "No file"}],
        }}),
        json!({"meta": {"pid": " ", "funders": [""], "typedDates": [], "contributors": [], "outputs": null, "media": [{"description": "Talk", "contentUrl": "talk.mp4"}]}}),
        json!({"title": "No metadata"}),
    ];
    with_records(&activities, |records| {
        let coverage = Coverage::of(records);
        let fields = coverage
            .fields
            .iter()
            .map(|field| (field.label.as_str(), field.count))
            .collect::<Vec<_>>();
        let expected = [
            ("DOI", 2),
            ("Contributor ORCID", 1),
            ("Funder", 2),
            ("Dates", 2),
            ("Outputs", 1),
            ("Image", 1),
        ];
        assert_eq!((fields, coverage.total), (expected.to_vec(), 4));
    });
}
#[test]
fn test_coverage_percent_is_whole_only_when_every_activity_counts() {
    let coverage = |total| Coverage { fields: Vec::new(), total };
    assert_eq!([0, 1, 199, 200].map(|count| coverage(200).percent(count)), [0, 1, 99, 100]);
    assert_eq!(coverage(3).percent(1), 33);
    assert_eq!(coverage(0).percent(0), 0);
    with_records(&[], |records| assert!(Coverage::of(records).fields.iter().all(|field| field.count == 0)));
}
#[test]
fn test_figures_count_once_and_explain_themselves() {
    let activities = [
        json!({"meta": {"status": "active", "outputs": [{"title": "Data"}, {"title": "Paper"}], "organizations": [{"name": "ORNL"}], "pid": "10.5072/one"}}),
        json!({"meta": {"status": "paused", "outputs": {"title": "Code"}, "organizations": [{"name": "ornl"}], "contributors": [{"name": "Sample Person"}]}}),
        json!({"meta": {}}),
    ];
    with_records(&activities, |records| {
        let figure = |figure: Figure| (figure.value, figure.detail.unwrap_or_default());
        assert_eq!(figure(Figure::activities(records)), (3, "1 active".into()));
        assert_eq!(figure(Figure::outputs(records)), (3, "2 activities".into()));
        assert_eq!(figure(Figure::identifiers(records)), (1, "1 type".into()));
        assert_eq!(figure(Figure::organizations(records)), (1, String::new()));
        assert_eq!(figure(Figure::contributors(records)), (1, String::new()));
    });
    with_records(&[], |records| {
        assert_eq!(Figure::activities(records), Figure::default());
        assert_eq!(Figure::outputs(records), Figure::default());
        assert_eq!(Figure::identifiers(records), Figure::default());
    });
}
#[test]
fn test_grouped_adds_up_what_is_left() {
    let counts = [("a", 9), ("b", 5), ("c", 4), ("d", 3), ("e", 2), ("f", 1), ("g", 1)];
    let tally = Tally {
        categories: ranked(counts.map(|(label, count)| (label.to_owned(), count))),
        ..Tally::default()
    };
    let grouped = tally.grouped(5);
    assert_eq!(grouped.len(), 6);
    assert_eq!(
        grouped.last().map(|category| (category.label.as_str(), category.count)),
        Some((OTHER_CATEGORIES, 2))
    );
    assert_eq!(tally.grouped(7), tally.categories);
    assert!(Tally::default().grouped(5).is_empty());
}
#[test]
fn test_health_uses_the_latest_status_update() {
    let update = |time: &str, status: &str| json!({"timestamp": time, "health": {"status": status}});
    let activities = [
        json!({"logbook": {"entries": [update("2026-03-01T01:00:00+09:00", "at-risk"), update("2026-02-28T20:00:00Z", "on-track"), {"timestamp": "2026-12-01T00:00:00Z", "state": "completed"}]}}),
        json!({"logbook": {"entries": [update("2026-01-01T00:00:00Z", "ahead-of-plan"), update("not a date", "delayed")]}}),
        json!({"logbook": {"entries": [{"timestamp": "2026-01-01T00:00:00Z", "state": "completed"}]}}),
        json!({}),
    ];
    with_records(&activities, |records| {
        assert_eq!(categories(&Tally::health(records)), [("Ahead of plan", 1), ("On track", 1)]);
    });
    with_records(&activities[2..], |records| assert!(Tally::health(records).categories.is_empty()));
}
#[test]
fn test_leading_counts_what_it_leaves_out() {
    let categories = ranked((0..9).map(|index| (format!("topic {index}"), 1)));
    let tally = Tally {
        categories,
        ..Tally::default()
    };
    let (shown, more) = tally.leading(6);
    assert_eq!((shown.len(), more), (6, 3));
    let (shown, more) = tally.leading(9);
    assert_eq!((shown.len(), more), (9, 0));
    let (shown, more) = tally.leading(20);
    assert_eq!((shown.len(), more), (9, 0));
    let empty = Tally::default();
    let (shown, more) = empty.leading(6);
    assert_eq!((shown.len(), more), (0, 0));
}
#[test]
fn test_open_source_counts_each_activity_once() {
    let activities = [
        json!({"meta": {"rights": ["MIT", "Apache-2.0", "open"]}}),
        json!({"meta": {"rights": {"rightsIdentifier": "MIT OR Apache-2.0"}}}),
        json!({"meta": {"rights": "LicenseRef-Internal"}}),
        json!({"meta": {"rights": ["CC-BY-4.0"]}}),
        json!({"meta": {"rights": "open"}}),
        json!({"meta": {}}),
    ];
    with_records(&activities, |records| {
        let tally = Tally::open_source(records);
        let expected = [("Not stated", 2), ("Open source", 2), ("Closed source", 1), ("Other terms", 1)];
        assert_eq!((categories(&tally), tally.total), (expected.to_vec(), 6));
    });
    with_records(&activities[4..], |records| assert!(Tally::open_source(records).categories.is_empty()));
}
#[test]
fn test_organizations_and_partners_accept_one_or_many() {
    let activities = [
        json!({"meta": {"organizations": [{"name": "Kyoto University"}, {"name": "ORNL"}], "partners": "IBM"}}),
        json!({"meta": {"organizations": {"name": "ORNL"}, "partners": ["IBM", " ", "NASA"]}}),
        json!({"meta": {"organizations": "ORNL", "partners": null}}),
    ];
    with_records(&activities, |records| {
        assert_eq!(categories(&Tally::organizations(records)), [("ORNL", 3), ("Kyoto University", 1)]);
        assert_eq!(categories(&Tally::partners(records)), [("IBM", 2), ("NASA", 1)]);
        assert!(Tally::technology(records).categories.is_empty());
    });
}
#[test]
fn test_statuses_and_identifiers_rank_by_count() {
    let activities = [
        json!({"meta": {"status": "active", "pid": "10.5072/one"}}),
        json!({"meta": {"status": "completed", "pid": ["10.5072/one", "10.5072/two"], "organizations": "https://ror.org/01qz5mb56"}}),
        json!({"meta": {"status": "completed"}}),
        json!({"meta": {}}),
    ];
    with_records(&activities, |records| {
        assert_eq!(
            categories(&Tally::statuses(records)),
            [("Completed", 2), ("Active", 1), ("Not provided", 1)]
        );
        assert_eq!(categories(&Tally::identifiers(records)), [("DOI", 2), ("ROR", 1)]);
    });
}
#[test]
fn test_tallies_share_a_total_that_fits_what_they_count() {
    let topics = |names: &[&str]| json!({"meta": {"keywords": names, "status": "active", "pid": ["10.1000/a", "10.1000/b"]}});
    with_records(&[topics(&["biology", "energy"]), topics(&["biology"])], |records| {
        assert_eq!(Tally::statuses(records).total, 2);
        let identifiers = Tally::identifiers(records);
        assert_eq!(
            identifiers.total,
            identifiers.categories.iter().map(|category| category.count).sum::<usize>()
        );
        let topics = Tally::topics(records);
        assert_eq!(topics.total, 2, "activities, although they name three topics");
        assert_eq!(
            (topics.counted(1), topics.counted(2)),
            ("1 activity".to_owned(), "2 activities".to_owned())
        );
    });
}
#[test]
fn test_topics_count_activities_once_and_break_ties_by_name() {
    let activities = [
        json!({"meta": {"keywords": ["mapping", "Mapping", "visualization"]}}),
        json!({"meta": {"keywords": [{"subject": "mapping", "subjectScheme": "ACORN"}, "geospatial"]}}),
        json!({"meta": {"keywords": ["geospatial", "visualization"]}}),
        json!({"meta": {"keywords": "mapping"}}),
    ];
    with_records(&activities, |records| {
        assert_eq!(
            categories(&Tally::topics(records)),
            [("mapping", 3), ("geospatial", 2), ("visualization", 2)]
        );
    });
    with_records(&activities[3..], |records| {
        assert_eq!(categories(&Tally::topics(records)), [("mapping", 1)])
    });
    with_records(&[], |records| assert!(Tally::topics(records).categories.is_empty()));
}
#[test]
fn test_trend_counts_entries_that_happened_in_their_own_time_zone() {
    let entry = |time: &str, state: &str| json!({"timestamp": time, "state": state});
    let activities = [
        json!({"logbook": {"entries": [entry("2026-01-31T23:30:00-04:00", "completed"), entry("2026-04-01T00:30:00+09:00", "in-progress"), entry("2026-09-01T00:00:00Z", "upcoming")]}}),
        json!({"logbook": {"entries": [{"timestamp": "2026-04-30T12:00:00Z", "health": {"status": "on-track"}}, entry("not a date", "completed")]}}),
        json!({"logbook": {"entries": [entry("2026-09-01T00:00:00Z", "upcoming")]}}),
    ];
    with_records(&activities, |records| {
        let trend = Trend::entries(records);
        assert_eq!(points(&trend), [("Jan 2026", 1), ("Feb 2026", 0), ("Mar 2026", 0), ("Apr 2026", 2)]);
        assert_eq!(trend.note.as_deref(), Some("1 of 3 activities has no logbook entry."));
    });
    with_records(&activities[2..], |records| {
        let trend = Trend::entries(records);
        assert!(trend.points.is_empty() && !trend.empty.is_empty());
    });
}
#[test]
fn test_trend_counts_outputs_by_year() {
    let activities = [
        json!({"meta": {"outputs": [{"publicationYear": 2022}, {"publicationYear": 2024}, {"publicationYear": 2024}, {"title": "Undated"}]}}),
        json!({"meta": {"outputs": {"publicationYear": 2022}}}),
    ];
    with_records(&activities, |records| {
        let trend = Trend::outputs(records);
        assert_eq!(points(&trend), [("2022", 2), ("2023", 0), ("2024", 2)]);
        assert_eq!((trend.period, trend.note), (Period::Year, None));
    });
}
#[test]
fn test_trend_groups_long_spans_by_quarter_and_year() {
    let period = |first: u32, last: u32| {
        let trend = Trend::new(vec![vec![first, last]], None, "", "");
        (
            trend.period,
            trend.points.len(),
            trend.points.last().map(|point| point.label.clone()).unwrap_or_default(),
        )
    };
    let january = 2020 * 12;
    assert_eq!(period(january, january), (Period::Month, 1, "Jan 2020".into()));
    assert_eq!(period(january, january + 35), (Period::Month, 36, "Dec 2022".into()));
    assert_eq!(period(january, january + 36), (Period::Quarter, 13, "Q1 2023".into()));
    assert_eq!(period(january + 5, january + 124), (Period::Quarter, 41, "Q2 2030".into()));
    assert_eq!(period(january, january + 120), (Period::Year, 11, "2030".into()));
}
#[test]
fn test_trend_reads_start_dates_under_both_names() {
    let start = |date: &str| json!({"dateType": "StartDate", "date": date});
    let activities = [
        json!({"meta": {"typedDates": [start("2025-03-01T00:00:00Z"), start("2025-02-01T00:00:00Z"), {"dateType": "EndDate", "date": "2024-01-01T00:00:00Z"}]}}),
        json!({"meta": {"dates": start("2025-04-15T10:00:00Z")}}),
        json!({"meta": {"dates": {"dateType": "EndDate", "date": "2024-01-01T00:00:00Z"}}}),
        json!({"meta": {}}),
    ];
    with_records(&activities, |records| {
        let trend = Trend::starts(records);
        assert_eq!(points(&trend), [("Feb 2025", 1), ("Mar 2025", 0), ("Apr 2025", 1)]);
        assert_eq!(trend.note.as_deref(), Some("2 of 4 activities have no start date."));
    });
}
#[test]
fn test_updates_are_newest_first_without_upcoming_or_unreadable_entries() {
    let activities = [
        json!({"title": "Bridge", "logbook": {"entries": [
            {"timestamp": "2026-03-01T00:30:00+09:00", "state": "completed", "summary": "Tested the arch."},
            {"timestamp": "2026-09-01T00:00:00Z", "state": "upcoming", "summary": "Test the span."},
            {"timestamp": "soon", "state": "completed", "summary": "No date."},
        ]}}),
        json!({"title": "River"}),
        json!({"logbook": {"entries": {"timestamp": "2026-02-28T18:00:00Z", "summary": "Waters rose.", "health": {"status": "at-risk", "reason": "Flood"}}}}),
    ];
    with_records(&activities, |records| {
        let updates = Update::latest(records);
        let shown = updates
            .iter()
            .map(|update| (update.date.as_str(), update.summary.as_str(), update.health.as_deref()));
        let expected = [
            ("Feb 28, 2026", "Waters rose.", Some("at-risk")),
            ("Mar 1, 2026", "Tested the arch.", None),
        ];
        assert_eq!(shown.collect::<Vec<_>>(), expected, "ordered by instant, dated as recorded");
        let untitled = updates.iter().map(|update| update.title == update.path).collect::<Vec<_>>();
        assert_eq!(untitled, [true, false], "an untitled activity is named by its file");
    });
    with_records(&activities[1..2], |records| assert!(Update::latest(records).is_empty()));
}
