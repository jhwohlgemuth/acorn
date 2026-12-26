use super::*;
#[test]
fn test_day_parse_resolves_calendar_bounds() {
    let october = Day::parse("oct").expect("month abbreviation");
    assert_eq!(october, Day::Month(Month::Oct));
    assert_eq!(
        october.bounds(2026),
        Some((
            Date::new(2026, 10, 1).expect("valid October start"),
            Date::new(2026, 11, 1).expect("valid November start")
        ))
    );
    let leap_day = Day::parse("29fEb").expect("day abbreviation");
    assert_eq!(leap_day, Day::Date { day: 29, month: Month::Feb });
    assert!(leap_day.bounds(2024).is_some());
    assert!(leap_day.bounds(2026).is_none());
    assert_eq!(
        Day::parse("DEC").and_then(|day| day.bounds(2029)).map(|(_, end)| end),
        Date::new(2030, 1, 1).ok()
    );
    assert!(Day::parse("JANUARY").is_none());
}
#[test]
fn test_hours_parse_written_durations() {
    let parsed = |value: &str| Hours::parse(value).map(Hours::get);
    assert_eq!(parsed("up to 5 active hours"), Some(5.0));
    assert_eq!(parsed("~2h"), Some(2.0));
    assert_eq!(parsed("3–4 hrs"), Some(4.0));
    assert_eq!(parsed("at most 45 minutes"), Some(0.75));
    assert_eq!(parsed("5"), None);
    assert_eq!(parsed("soon"), None);
}
#[test]
fn test_hours_reject_negative_and_non_finite_values() {
    assert_eq!(Hours::new(0.5).map(Hours::get), Some(0.5));
    assert!(Hours::new(0.0).is_some_and(|hours| !hours.is_positive()));
    assert_eq!(Hours::new(-1.0), None);
    assert_eq!(Hours::new(f64::INFINITY), None);
    assert_eq!(Hours::new(f64::NAN), None);
    assert_eq!([Hours::new(1.5), Hours::new(2.0)].into_iter().flatten().sum::<Hours>().get(), 3.5);
    assert_eq!(serde_json::to_string(&Hours::new(2.5)).unwrap_or_default(), "2.5");
}
#[test]
fn test_hours_round_to_a_tenth() {
    let shown = |value: f64| Hours::new(value).map(|hours| hours.rounded().to_string()).unwrap_or_default();
    assert_eq!([shown(0.0), shown(0.04), shown(2.0 / 3.0), shown(12.96)], ["0", "0", "0.7", "13"]);
    let most = Hours::new(f64::MAX).unwrap_or_default();
    assert_eq!(most.rounded(), most, "a rounded amount stays finite");
}
#[test]
fn test_hours_saturate_instead_of_overflowing() {
    let most = Hours::new(f64::MAX).unwrap_or_default();
    assert_eq!((most + most).get(), f64::MAX);
    assert_eq!([most, most, most].into_iter().sum::<Hours>().get(), f64::MAX);
    assert_eq!(Hours::parse("1e400 hours").map(Hours::get), None);
    assert_eq!(Hours::parse(&format!("{} hours", "9".repeat(400))).map(Hours::get), Some(f64::MAX));
    assert_eq!(Hours::from(Minutes::new(u64::MAX)).get(), u64::MAX as f64 / 60.0);
}
#[test]
fn test_millisecond_conversion_rejects_negative_values() {
    assert!(Milliseconds::try_from(SignedDuration::from_millis(-1)).is_err());
    assert_eq!(
        Milliseconds::try_from(SignedDuration::from_secs(2)).expect("convert duration").get(),
        2_000
    );
}
#[test]
fn test_microsecond_and_nanosecond_conversions() {
    assert_eq!(Nanoseconds::from(Microseconds::new(42)), Nanoseconds::new(42_000));
    assert_eq!(Microseconds::from(Nanoseconds::new(42_999)), Microseconds::new(42));
    assert_eq!(Microseconds::from(Milliseconds::new(2)), Microseconds::new(2_000));
    assert_eq!(Milliseconds::from(Microseconds::new(2_999)), Milliseconds::new(2));
    assert_eq!(Nanoseconds::from(Microseconds::new(u64::MAX)), Nanoseconds::new(u64::MAX));
}
#[test]
fn test_minutes_convert_to_hours_and_seconds() {
    assert_eq!(Hours::from(Minutes::new(90)).get(), 1.5);
    assert_eq!(Seconds::from(Minutes::new(2)), Seconds::new(120));
    assert_eq!(Duration::from(Minutes::new(1)), Duration::from_secs(60));
    assert_eq!(Minutes::from(3).to_string(), "3");
}
#[test]
fn test_month_abbreviations_round_trip_and_reject_unknown_values() {
    for (input, month, number) in [
        ("jan", Month::Jan, 1),
        ("fEb", Month::Feb, 2),
        ("MAR", Month::Mar, 3),
        ("APR", Month::Apr, 4),
        ("MAY", Month::May, 5),
        ("JUN", Month::Jun, 6),
        ("JUL", Month::Jul, 7),
        ("AUG", Month::Aug, 8),
        ("SEP", Month::Sep, 9),
        ("OCT", Month::Oct, 10),
        ("NOV", Month::Nov, 11),
        ("DEC", Month::Dec, 12),
    ] {
        assert_eq!(Month::from(input), month);
        assert_eq!(u8::try_from(month), Ok(number));
        assert_eq!(Month::try_from(number), Ok(month));
        assert_eq!(Month::from(month.to_string().as_str()), month);
    }
    assert_eq!(Month::from("JANUARY"), Month::Unknown);
    assert!(u8::try_from(Month::Unknown).is_err());
    assert!(Month::try_from(0).is_err());
    assert!(Month::try_from(13).is_err());
}
#[test]
fn test_seconds_and_milliseconds_convert_in_both_directions() {
    assert_eq!(Milliseconds::from(Seconds::new(2)), Milliseconds::new(2_000));
    assert_eq!(Seconds::from(Milliseconds::new(2_999)), Seconds::new(2));
    assert_eq!(Milliseconds::from(Seconds::new(u64::MAX)), Milliseconds::new(u64::MAX));
}
#[test]
fn test_second_conversion_rejects_negative_values() {
    assert!(Seconds::try_from(SignedDuration::from_millis(-1)).is_err());
    assert!(Seconds::try_from(SignedDuration::from_secs(-1)).is_err());
    assert_eq!(Seconds::try_from(SignedDuration::from_secs(2)).expect("convert duration").get(), 2);
}
