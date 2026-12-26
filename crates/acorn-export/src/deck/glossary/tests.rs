#![allow(clippy::expect_used, clippy::indexing_slicing, clippy::unwrap_used)]
use super::*;
use proptest::prelude::*;

fn glossary(texts: &[&str]) -> Glossary {
    let texts: Vec<String> = texts.iter().map(ToString::to_string).collect();
    Glossary::new(&BTreeMap::new(), &texts, &texts)
}

#[test]
fn test_glossary_finds_only_terms_that_are_words_of_their_own() {
    let terms = |text: &str| glossary(&[text]).0.into_keys().collect::<Vec<_>>();
    assert_eq!(terms("An API for HPC."), ["API", "HPC"]);
    assert!(terms("RAPID, API_KEY, https://example.com/API and api").is_empty());
}
#[test]
fn test_glossary_marks_each_term_once() {
    let glossary = glossary(&["HPC and ML on HPC"]);
    let mut seen = BTreeSet::new();
    let named = |passages: Vec<Passage<'_>>| {
        let named = passages.into_iter().filter(|passage| passage.meaning.is_some());
        named.map(|passage| passage.text.to_string()).collect::<Vec<_>>()
    };
    assert_eq!(named(glossary.passages("HPC and ML on HPC", &mut seen)), ["HPC", "ML"]);
    assert!(named(glossary.passages("HPC again", &mut seen)).is_empty());
}
#[test]
fn test_glossary_knows_the_acronyms_acorn_lists() {
    let glossary = glossary(&["ORNL runs LIDAR and RAJA under ISO rules on HPC"]);
    assert_eq!(glossary.meaning("ORNL"), Some("Oak Ridge National Laboratory"));
    assert_eq!(glossary.meaning("LIDAR"), Some("Light Detection and Ranging"));
    assert_eq!(glossary.meaning("RAJA"), None, "a name that stands for nothing is no term");
    assert_eq!(
        glossary.meaning("HPC"),
        Some("High-performance computing"),
        "an explained term comes first"
    );
    assert_eq!(glossary.meaning("ISO"), Some("International Organization for Standardization"));
}
#[test]
fn test_glossary_prefers_the_meaning_nearest_to_the_text() {
    let own = BTreeMap::from([("HPC".to_string(), "Ours".to_string())]);
    let texts = ["Hot plasma chamber (HPC) and machine learning (ML)", "HPC, ML, DOE"].map(String::from);
    let glossary = Glossary::new(&own, &texts, &texts);
    assert_eq!(glossary.meaning("HPC"), Some("Ours"), "a template's own meaning comes first");
    assert_eq!(glossary.meaning("ML"), Some("machine learning"), "then what the text says");
    assert!(glossary.meaning("DOE").unwrap().contains("Department of Energy"), "then the sponsors");
}
#[test]
fn test_glossary_reads_abbreviations_that_a_text_spells_out() {
    let read = |text: &str| {
        spelled_out(text)
            .into_iter()
            .map(|(term, meaning)| format!("{term}={meaning}"))
            .collect::<Vec<_>>()
    };
    assert_eq!(read("We use discontinuous Galerkin (DG) methods."), ["DG=discontinuous Galerkin"]);
    assert_eq!(read("Oak Ridge National Laboratory (ORNL)"), ["ORNL=Oak Ridge National Laboratory"]);
    assert_eq!(read("the high-performance computing (HPC) center"), ["HPC=high-performance computing"]);
    assert!(read("It ran for a year (2024) at a site (USA) near (HPC)").is_empty());
}
proptest! {
    #[test]
    fn test_glossary_keeps_every_letter(text in "[a-cA-C() .\u{e9}\u{7814}]{0,40}") {
        let own = BTreeMap::from(["A", "AB", "\u{e9}", "B C"].map(|term| (term.to_string(), "Meaning".to_string())));
        let texts = [text.clone()];
        let glossary = Glossary::new(&own, &texts, &texts);
        let passages = glossary.passages(&text, &mut BTreeSet::new());
        prop_assert_eq!(passages.into_iter().map(|passage| passage.text).collect::<String>(), text);
    }
}
