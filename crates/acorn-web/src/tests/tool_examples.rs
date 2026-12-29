//! Tests of the research activity examples that the browser tools load.
use acorn_core::util::MimeType;
use acorn_schema::codec::DocumentCodec;
use acorn_schema::standard::crosswalk::RaidExportOptions;
use acorn_schema::standard::rads::ResearchActivity;
use acorn_schema::{OneOrMany, Validate};
use alloc::collections::BTreeSet;
use serde_json::{json, Value};

const REVIEW: &str = include_str!("../../assets/examples/validation-review.json");
const VALID: [(&str, &str); 3] = [
    ("computing", include_str!("../../assets/examples/computing.json")),
    ("publications", include_str!("../../assets/examples/publications.json")),
    ("summary", include_str!("../../assets/examples/summary.json")),
];

fn activity(content: &str) -> ResearchActivity {
    ResearchActivity::decode(content, &MimeType::Json).expect("research activity")
}
fn is_text(value: &Value) -> bool {
    value.is_string() || value.as_array().is_some_and(|items| items.iter().all(Value::is_string))
}
#[test]
fn test_examples_give_fictional_people_placeholder_orcids() {
    let placeholders = ["https://orcid.org/0000-0000-0000-0001", "https://orcid.org/0000-0002-1825-0097"];
    for (name, content) in VALID {
        let people = activity(content).meta.contributors;
        let identifiers = people.iter().flat_map(OneOrMany::iter).flat_map(|person| &person.identifiers);
        for identifier in identifiers {
            assert!(placeholders.contains(&identifier.value.as_str()), "{name}: {}", identifier.value);
        }
    }
}
#[test]
fn test_examples_show_short_mixed_and_detailed_forms() {
    let forms = VALID.map(|(name, content)| {
        let record = serde_json::from_str::<Value>(content).expect(name);
        ["/meta/pid", "/meta/raid", "/meta/rights", "/meta/infrastructure"].map(|field| record.pointer(field).is_some_and(is_text))
    });
    let [computing, publications, summary] = forms;
    assert_eq!(computing, [false; 4], "detailed form");
    assert_eq!(publications, [false, true, false, false], "mixed form");
    assert_eq!(summary, [true; 4], "short form");
}
#[test]
fn test_examples_validate_and_export() {
    let options = RaidExportOptions {
        allow_infer: true,
        inference_date: Some("2026-06-01".into()),
        identifier: None,
    };
    let mut licenses = BTreeSet::new();
    let mut statuses = BTreeSet::new();
    for (name, content) in VALID {
        let record = activity(content);
        assert!(record.validate().is_ok(), "{name}: {:?}", record.validate());
        assert!(record.to_datacite_project().is_ok(), "{name}: {:?}", record.to_datacite_project().err());
        assert!(record.to_raid(&options).is_ok(), "{name}: {:?}", record.to_raid(&options).err());
        let rights = record.meta.rights.iter().flat_map(OneOrMany::iter);
        let license = rights.filter_map(|rights| rights.rights_identifier.clone()).collect::<String>();
        assert!(licenses.insert(license), "{name} repeats a license");
        let document = serde_json::from_str::<Value>(content).expect(name);
        let outputs = document.pointer("/meta/outputs").and_then(Value::as_array).expect("outputs");
        let accesses = outputs.iter().filter_map(|output| output.get("access"));
        for access in accesses {
            let status = access.get("status").and_then(Value::as_str).expect("access status").to_owned();
            assert_eq!(access.get("open"), Some(&json!(status != "closed")), "{name}: {access}");
            statuses.insert(status);
        }
    }
    assert_eq!(statuses, ["closed", "gold", "green"].map(String::from).into());
}
#[test]
fn test_review_example_reports_rights_and_identifier_errors() {
    let record = serde_json::from_str::<Value>(REVIEW).expect("review example");
    let rights = record.pointer("/meta/rights").and_then(Value::as_array).and_then(|rights| rights.last());
    let embargo = json!({"rights":"Available after publication","access":"embargoed"});
    assert_eq!(rights, Some(&embargo), "an embargo without a date");
    let errors = activity(REVIEW).validate().expect_err("the example is flawed on purpose").to_string();
    for expected in ["pid", "rights", "embargo"] {
        assert!(errors.contains(expected), "{expected}: {errors}");
    }
}
