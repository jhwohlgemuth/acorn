#![allow(clippy::unwrap_used, reason = "fixture helpers panic on setup failure")]
use super::extraction::{Extractor, Field, FieldValues, Requirement, SelectorRequest, MAX_DOCUMENT_BYTES};
use scraper::{Html, Selector};

const FIXTURE: &str = include_str!("../../../../../tests/fixtures/gather/extraction.html");
const ORIGIN: &str = "fixture://gather/extraction.html";

fn extract(mappings: &[&str]) -> Vec<FieldValues> {
    let requests = SelectorRequest::parse_all(mappings).unwrap();
    Extractor::compile(requests).unwrap().extract(ORIGIN, FIXTURE).unwrap()
}
fn texts(values: &FieldValues) -> Vec<(usize, &str)> {
    values.values().iter().map(|value| (value.match_index(), value.text())).collect()
}

#[test]
fn test_attribute_values_preserve_raw_text_and_count_absent_matches() {
    let request = SelectorRequest::parse("sections.impact=[data-rad='impact'] a")
        .unwrap()
        .with_attribute("HREF")
        .unwrap();
    let values = Extractor::compile(vec![request]).unwrap().extract(ORIGIN, FIXTURE).unwrap();
    let values = values.first().unwrap();
    assert_eq!(texts(values), [(0, "https://example.org/impact?x=1&y=2")]);
    let labels = SelectorRequest::parse("sections.impact=a[data-label]")
        .unwrap()
        .with_attribute("data-label")
        .unwrap();
    let values = Extractor::compile(vec![labels]).unwrap().extract(ORIGIN, FIXTURE).unwrap();
    assert_eq!(texts(values.first().unwrap()), [(0, "Impact report"), (1, "Second report")]);
}
#[test]
fn test_compile_rejects_invalid_css_empty_and_duplicate_requests_before_extraction() {
    for selector in ["title=h1[", "title=::nope(", "title=p:nth-child(", "title=a >"] {
        let request = SelectorRequest::parse(selector).unwrap();
        assert!(Extractor::compile(vec![request]).is_err(), "{selector:?}");
    }
    assert!(Extractor::compile(Vec::new()).is_err());
    let title = SelectorRequest::parse("title=h1").unwrap();
    assert!(Extractor::compile(vec![title.clone(), title]).is_err());
}
#[test]
fn test_css_with_operators_selects_in_document_order() {
    let values = extract(&[
        "sections.approach=section[data-rad='approach'] > ul li:not(:empty)",
        "subtitle=p.subtitle, h2",
    ]);
    let (approach, subtitle) = (values.first().unwrap(), values.get(1).unwrap());
    assert_eq!(texts(approach), [(0, "Collect cores"), (2, "Model β uptake"), (4, "Publish maps")]);
    assert_eq!(texts(subtitle), [(0, "A regional survey")]);
    assert_eq!(
        Extractor::compile(SelectorRequest::parse_all(&["subtitle=p", "title=h1"]).unwrap())
            .unwrap()
            .requests()
            .map(SelectorRequest::field)
            .collect::<Vec<_>>(),
        [Field::Subtitle, Field::Title]
    );
}
#[test]
fn test_document_limit_and_origin_are_enforced() {
    let extractor = Extractor::compile(SelectorRequest::parse_all(&["title=h1"]).unwrap()).unwrap();
    let oversized = " ".repeat(MAX_DOCUMENT_BYTES + 1);
    assert!(extractor.extract(ORIGIN, &oversized).is_err());
    assert!(extractor.extract(" ", FIXTURE).is_err());
    assert!(extractor.extract(ORIGIN, "").unwrap().first().unwrap().values().is_empty());
}
#[test]
fn test_malformed_markup_is_recovered() {
    let values = extract(&["sections.capabilities=p.unclosed b", "sections.achievement=td"]);
    let (capabilities, achievement) = (values.first().unwrap(), values.get(1).unwrap());
    assert_eq!(texts(capabilities), [(0, "markup")]);
    assert_eq!(texts(achievement), [(0, "cell")]);
}
#[test]
fn test_required_fields_report_zero_and_empty_matches_as_unresolved() {
    let missing = SelectorRequest::parse("sections.challenge=.absent")
        .unwrap()
        .with_requirement(Requirement::Required);
    let empty = SelectorRequest::parse("subtitle=meta[name='citation_subtitle']")
        .unwrap()
        .with_attribute("content")
        .unwrap()
        .with_requirement(Requirement::Required);
    let found = SelectorRequest::parse("title=h1").unwrap().with_requirement(Requirement::Required);
    let values = Extractor::compile(vec![missing, empty, found]).unwrap().extract(ORIGIN, FIXTURE).unwrap();
    assert_eq!(values.iter().map(FieldValues::is_unresolved).collect::<Vec<_>>(), [true, true, false]);
    assert!(values.iter().all(|value| value.origin() == ORIGIN));
}
#[test]
fn test_scalar_fields_accept_one_value_and_reject_distinct_matches() {
    let values = extract(&["title=h1#title"]);
    assert_eq!(texts(values.first().unwrap()), [(0, "Soil carbon mapping")]);
    let request = SelectorRequest::parse("title=meta[name='citation_title']")
        .unwrap()
        .with_attribute("content")
        .unwrap();
    let values = Extractor::compile(vec![request]).unwrap().extract(ORIGIN, FIXTURE).unwrap();
    assert_eq!(texts(values.first().unwrap()), [(0, "Soil carbon mapping")]);
    let ambiguous = Extractor::compile(SelectorRequest::parse_all(&["sections.mission=div.mission"]).unwrap()).unwrap();
    assert!(ambiguous.extract(ORIGIN, FIXTURE).is_err());
}
#[test]
fn test_scrape_feature_parses_selects_text_and_attributes_in_document_order() {
    let document = Html::parse_document(
        r#"<!doctype html><title>ACORN</title><main><p data-kind="first">One <em>leaf</em></p><p data-kind="second">Two</p></main>"#,
    );
    let selector = Selector::parse("main > p[data-kind]").expect("fixture selector should compile");
    let matches: Vec<(Option<&str>, String)> = document
        .select(&selector)
        .map(|element| (element.value().attr("data-kind"), element.text().collect()))
        .collect();
    assert_eq!(matches, [(Some("first"), "One leaf".to_string()), (Some("second"), "Two".to_string())]);
}
#[test]
fn test_unicode_whitespace_and_duplicates_normalize() {
    let values = extract(&["sections.approach=li", "sections.impact=.missing"]);
    let (approach, impact) = (values.first().unwrap(), values.get(1).unwrap());
    assert_eq!(texts(approach).len(), 3);
    assert!(texts(approach).iter().all(|(_, text)| !text.contains("  ")));
    assert!(impact.values().is_empty());
    assert!(!impact.is_unresolved());
}
