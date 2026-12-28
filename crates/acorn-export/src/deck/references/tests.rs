#![allow(clippy::expect_used, clippy::indexing_slicing, clippy::unwrap_used)]
use super::*;
use acorn_schema::standard::rads::Sections;

fn project(title: &str, publications: &[&str], mission: &str) -> ResearchActivity {
    let mut activity = ResearchActivity::init().title(title.to_string()).build();
    activity.meta = serde_json::from_value(serde_json::json!({"identifier":"works", "related":publications})).unwrap();
    activity.sections = Some(Sections {
        mission: mission.to_string(),
        ..Sections::default()
    });
    activity
}

#[test]
fn test_references_are_numbered_as_the_slides_list_them() {
    let [one, two] = [&["10.1234/a", "10.1234/b"], &["10.1234/b", "10.1234/c"]].map(|works| Reference::collect([&project("One", works, "")]));
    let mut blocks = [Block::References(one), Block::References(two)];
    Reference::number(&mut blocks);
    let numbers = blocks.iter().flat_map(|block| match block {
        | Block::References(references) => references.iter().map(|reference| reference.number).collect(),
        | _ => Vec::new(),
    });
    assert_eq!(numbers.collect::<Vec<_>>(), [1, 2, 2, 3]);
}
#[test]
fn test_references_are_read_from_fields_and_text() {
    let citation = "Kiran, M. Self-driving networks. SC Workshops, 2024. https://doi.org/10.1109/SCW63240.2024.00117";
    let one = project("One", &[citation], "It extends arXiv:2101.00001.");
    let two = project(
        "Two",
        &["10.1109/scw63240.2024.00117", "not an identifier"],
        "See https://example.com and version 1.2.3.",
    );
    let references = Reference::collect([&one, &two]);
    assert_eq!(references.len(), 2, "{references:?}");
    assert_eq!(references[0].projects, ["One", "Two"]);
    assert_eq!(references[0].title.as_deref(), Some(citation));
    assert_eq!(references[1].href().unwrap().as_str(), "https://arxiv.org/abs/2101.00001");
}
#[test]
fn test_references_end_where_their_identifier_does() {
    let reference = Reference::collect([&project("One", &["10.1234/ab"], "")]).remove(0);
    assert_eq!(reference.ends_in("10.1234/AB, not 10.1234/abc"), [10]);
    for other in ["10.1234/ab.2", "10.1234/ab-2", "10.1234/ab_2", "10.1234/ab/v1", "110.1234/ab"] {
        assert!(reference.ends_in(other).is_empty(), "{other}");
    }
    for named in ["(doi:10.1234/ab).", "https://doi.org/10.1234/ab/", "10.1234/ab - or", "10.1234/ab..."] {
        assert_eq!(reference.ends_in(named).len(), 1, "{named}");
    }
    let site = Reference::collect([&project("One", &["https://example.com"], "")]).remove(0);
    assert_eq!(
        site.ends_in("https://example.com/a, https://example.com?a=1 and https://example.com.")
            .len(),
        1
    );
}
#[test]
fn test_references_that_cannot_be_read_are_counted_by_field() {
    let mut work = project("One", &["10.1234/ab", "In press"], "");
    let output = |doi: Option<&str>, identifier: Option<&str>| ResearchOutput {
        doi: doi.map(ToString::to_string),
        identifier: identifier.map(ToString::to_string),
        ..ResearchOutput::init().title("Data").build()
    };
    let outputs = vec![
        output(Some("10.1234/cd"), None),
        output(None, Some("dataset-42")),
        output(None, None),
        output(Some("none"), Some("10.1234/ef")),
    ];
    work.meta.outputs = Some(outputs.into());
    assert_eq!(Reference::unread(&work), [("meta.related", 1), ("meta.outputs", 2)]);
    assert_eq!(Reference::collect([&work]).len(), 3);
}
