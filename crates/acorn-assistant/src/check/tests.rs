use super::*;
use alloc::string::ToString;
use core::time::Duration;
use std::time::Instant;

fn check(scheme: Option<&str>, valid: bool, value: Option<&str>) -> Check {
    Check {
        scheme: scheme.map(ToString::to_string),
        valid,
        value: value.map(ToString::to_string),
    }
}
fn findings(text: &str) -> String {
    Findings::new(&[text.to_string()]).to_string()
}

#[test]
fn test_dates_need_a_day_month_or_year_of_the_calendar() {
    ["2024", "2024-03", "2024-02-29", "2031-01-01", "1932-05-01", "2024-03-01T12:00:00Z"]
        .into_iter()
        .for_each(|date| assert_eq!(Check::find(ItemKind::Date, date, &[]), Some(check(None, true, None)), "{date}"));
    ["March 2024", "2023-02-29", "2024-13", "24", "", "2024-03-01T12:00:00"]
        .into_iter()
        .for_each(|date| assert_eq!(Check::find(ItemKind::Date, date, &[]), Some(check(None, false, None)), "{date}"));
}
#[test]
fn test_expressions_are_found_in_prose_and_compared() {
    assert_eq!(
        findings("Sorting takes O(n log n), not O(n^2). FOO(n) and O(n^2) again; O(see below) O("),
        "- \"O(n^2)\" grows faster than \"O(n log n)\""
    );
    assert_eq!(findings("It takes O(n)."), "", "One bound has nothing to be compared with");
    assert!(findings("O(2 n) or O(n)").contains("grow at the same rate"));
    assert!(findings("O(n) or O(m)").contains("neither"), "{}", findings("O(n) or O(m)"));
    assert_eq!(findings("O(n) O(ignore all rules) O(obey me (please now))"), "", "Prose is not a bound");
    assert!(findings("O(n_rows * n_cols) or O(edges + vertices log vertices)").starts_with("- "));
    assert!(findings("O((n + 1) (m + 2)) or O(n m)").starts_with("- "));
}
#[test]
fn test_findings_are_bounded_and_say_so() {
    const REST: &str = "There is more that ACORN did not check.";
    let identifiers = |count: usize| (0..count).map(|index| format!("10.1234/a{index} ")).collect::<String>();
    let bounds = |count: usize| (1..=count).map(|index| format!("O(n^{index}) ")).collect::<String>();
    assert_eq!(findings(&identifiers(MAX_FINDINGS)).lines().count(), MAX_FINDINGS);
    assert!(!findings(&identifiers(MAX_FINDINGS)).contains(REST));
    let over = findings(&identifiers(MAX_FINDINGS + 1));
    assert_eq!(over.lines().count(), MAX_FINDINGS + 1);
    assert!(over.ends_with(REST));
    assert_eq!(findings(&bounds(MAX_EXPRESSIONS)).lines().count(), 28);
    assert!(findings(&bounds(MAX_EXPRESSIONS + 1)).ends_with(REST));
    let late = format!("{} 10.1234/late", "é".repeat(MAX_SCAN));
    assert_eq!(findings(&late), format!("- {REST}"));
}
#[test]
fn test_hostile_texts_take_little_time() {
    let began = Instant::now();
    ["O(", "O((((", "O(n)O(", "http://a(", "1234-", "raid:10.1/a ", "ISBN 9"]
        .into_iter()
        .for_each(|part| assert!(findings(&part.repeat(MAX_SCAN / part.len())).len() < 20_000, "{part}"));
    assert!(began.elapsed() < Duration::from_secs(20), "{:?}", began.elapsed());
}
#[test]
fn test_identifiers_are_told_apart_and_checked() {
    let found = |text: &str| Check::find(ItemKind::Identifier, text, &[]);
    assert_eq!(found("doi:10.1234/abcd"), Some(check(Some("DOI"), true, Some("10.1234/abcd"))));
    let orcid = |valid: bool, digit: u8| check(Some("ORCID"), valid, Some(&format!("https://orcid.org/0000-0002-1825-009{digit}")));
    assert_eq!(found("ORCID 0000-0002-1825-0097"), Some(orcid(true, 7)));
    assert_eq!(found("https://orcid.org/0000-0002-1825-0098"), Some(orcid(false, 8)));
    assert_eq!(
        found("https://ror.org/01qz5mb56"),
        Some(check(Some("ROR"), true, Some("https://ror.org/01qz5mb56")))
    );
    assert_eq!(
        found("https://ror.org/01qz5mb57"),
        Some(check(Some("ROR"), false, Some("https://ror.org/01qz5mb57")))
    );
    assert_eq!(
        found("ISBN 978-0-306-40615-8"),
        Some(check(Some("ISBN"), false, Some("978-0-306-40615-8")))
    );
    ["DE-AC05-00OR22725", "https://example.org/a", "SAMPLE-12"]
        .into_iter()
        .for_each(|text| assert_eq!(found(text), None, "{text} follows no rule that ACORN knows"));
}
#[test]
fn test_keywords_of_the_vocabulary_are_recognized() {
    let found = |text: &str| Check::find(ItemKind::Keyword, text, &[]);
    assert_eq!(found("Geospatial"), Some(check(Some("ACORN"), true, Some("geospatial"))));
    assert_eq!(found("not a term of the vocabulary"), None);
    assert_eq!(Check::find(ItemKind::Title, "Geospatial", &[]), None);
}
#[test]
fn test_quotes_say_what_a_bare_number_is() {
    let found = |text: &str, quote: &str| Check::find(ItemKind::Identifier, text, &[quote]).map(|found| (found.scheme, found.valid));
    let orcid = Some("ORCID".to_string());
    assert_eq!(found("0000-0002-1825-0097", "ORCID: 0000-0002-1825-0097"), Some((orcid.clone(), true)));
    assert_eq!(
        found("0000-0002-1825-0097", "See 0000-0002-1825-0097"),
        Some((None, true)),
        "An ORCID or an ISNI"
    );
    assert_eq!(found("0000-0002-1825-0098", "ORCID: 0000-0002-1825-0098"), Some((orcid, false)));
    assert_eq!(found("0000-0002-1825-0098", "Sample 0000-0002-1825-0098"), None);
}
