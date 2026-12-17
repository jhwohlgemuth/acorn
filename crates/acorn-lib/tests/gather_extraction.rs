//! Exercise gather contracts without enabling host analysis or adding parser dependencies.
#![cfg(feature = "std")]

extern crate alloc;

#[path = "../src/io/gather/extraction.rs"]
mod extraction;

#[cfg(feature = "scrape")]
#[test]
fn test_extractor_reads_shared_fixture() {
    let requests = extraction::SelectorRequest::parse_all(&["title=h1#title"]).unwrap();
    let extractor = extraction::Extractor::compile(requests).unwrap();
    let values = extractor
        .extract("extraction.html", include_str!("../../../tests/fixtures/gather/extraction.html"))
        .unwrap();
    assert_eq!(values.first().unwrap().values().first().unwrap().text(), "Soil carbon mapping");
    assert!(extractor
        .extract("oversized.html", &" ".repeat(extraction::MAX_DOCUMENT_BYTES + 1))
        .is_err());
    assert_eq!(extractor.requests().count(), 1);
}
