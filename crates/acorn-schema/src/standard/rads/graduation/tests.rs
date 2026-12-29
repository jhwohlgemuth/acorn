#![allow(clippy::indexing_slicing, clippy::unwrap_used)]
use super::super::logbook::{GraduationCandidates, Logbook, LogbookEntry, LogbookError};
use super::super::ResearchActivity;
use super::*;
use serde_json::{json, Value};

fn activity(meta: Value, entries: Vec<ActivityEntry>) -> ResearchActivity {
    let mut meta = meta;
    meta["identifier"] = json!("example-project");
    ResearchActivity {
        meta: serde_json::from_value(meta).unwrap(),
        logbook: Some(Logbook::init().entries(entries.into_iter().map(LogbookEntry::from).collect()).build()),
        ..ResearchActivity::default()
    }
}
fn administration(items: &[&str]) -> ActivityEntry {
    ActivityEntry {
        event_type: Some(LogbookEventType::Other),
        ..entry("administration", items)
    }
}
fn entry(category: &str, items: &[&str]) -> ActivityEntry {
    ActivityEntry::init()
        .identifier("evidence")
        .project_id("example-project")
        .timestamp("2026-09-05T12:00:00Z")
        .category(category)
        .state("completed")
        .summary("Doe, Jane")
        .items(items.iter().map(ToString::to_string).collect())
        .build()
}
/// Accept the only entry and return one metadata field, or the reason for the conflict.
fn graduate(meta: Value, entry: ActivityEntry, field: &str) -> Result<Value, String> {
    let before = activity(meta, vec![entry]);
    match before.graduate(&["evidence".to_string()]) {
        | Ok(after) => {
            assert!(after.logbook.as_ref().unwrap().entries[0].archived());
            assert!(GraduationCandidates::from(&after).0.is_empty());
            Ok(serde_json::to_value(&after.meta).unwrap()[field].clone())
        }
        | Err(LogbookError::GraduationConflict { identifier, reason }) => {
            assert_eq!(identifier, "evidence");
            Err(reason)
        }
        | Err(why) => Err(why.to_string()),
    }
}
fn proposals(entry: ActivityEntry) -> Vec<(MetadataField, String)> {
    let candidates = GraduationCandidates::from(&activity(json!({}), vec![entry])).0;
    candidates.into_iter().map(|candidate| (candidate.target, candidate.value)).collect()
}

#[test]
fn test_classification_entry_proposes_only_its_classification() {
    let classified = ActivityEntry {
        classification: Some(ClassificationLevel::Secret),
        ..administration(&["Start date: 2026-01-15", "License: MIT"])
    };
    assert_eq!(proposals(classified), [(MetadataField::Classification, "SECRET".to_string())]);
}
#[test]
fn test_classification_never_goes_down() {
    let classified = |level| ActivityEntry {
        classification: Some(level),
        ..administration(&[])
    };
    let raised = graduate(
        json!({"classification": "confidential"}),
        classified(ClassificationLevel::Secret),
        "classification",
    );
    assert_eq!(raised, Ok(json!("secret")));
    let lowered = graduate(
        json!({"classification": "secret"}),
        classified(ClassificationLevel::Confidential),
        "classification",
    );
    assert_eq!(lowered, Ok(json!("secret")));
}
#[test]
fn test_classification_raised_twice_does_not_depend_on_entry_order() {
    let classified = |identifier: &str, level| ActivityEntry {
        identifier: identifier.to_string(),
        classification: Some(level),
        ..administration(&[])
    };
    let entries = vec![
        classified("second", ClassificationLevel::Secret),
        classified("first", ClassificationLevel::Confidential),
    ];
    let graduated = activity(json!({}), entries)
        .graduate(&["first".to_string(), "second".to_string()])
        .unwrap();
    assert_eq!(graduated.meta.classification, Some(ClassificationLevel::Secret));
}
#[test]
fn test_conflict_keeps_every_selected_entry() {
    let person = ActivityEntry {
        identifier: "person".to_string(),
        ..entry("personnel", &[])
    };
    let stored = json!({"typedDates": [{"dateType": "StartDate", "date": "2026-01-15T00:00:00Z"}]});
    let before = activity(stored, vec![person, administration(&["Start date: 2025-01-15"])]);
    let error = before.graduate(&["person".to_string(), "evidence".to_string()]).unwrap_err();
    assert_eq!(
        error.to_string(),
        "Logbook entry 'evidence' was not graduated: the record has Start date 2026-01-15, not 2025-01-15. Correct the entry or the record, then graduate it again"
    );
}
#[test]
fn test_contributor_acceptance() {
    let stored = json!({"contributors": ["doe,  jane"]});
    let unchanged = graduate(stored, entry("personnel", &[]), "contributors").unwrap();
    assert_eq!(unchanged.as_array().map(Vec::len), Some(1));
    let reordered = graduate(json!({"contributors": ["Jane Doe"]}), entry("personnel", &[]), "contributors").unwrap();
    assert_eq!(reordered.as_array().map(Vec::len), Some(1));
    let added = graduate(json!({"contributors": ["Roe, Richard"]}), entry("personnel", &[]), "contributors").unwrap();
    assert_eq!(added[1]["name"], "Doe, Jane");
    let namesakes = json!({"contributors": ["Doe, Jane", "Doe, Jane"]});
    let conflict = graduate(namesakes, entry("personnel", &[]), "contributors");
    assert_eq!(conflict, Err("the record has several contributors named Doe, Jane".to_string()));
}
#[test]
fn test_date_acceptance() {
    let dates = || administration(&["Start date: 2026-01-15", "end date: 2026-12-31", "Kickoff: in Knoxville"]);
    let start = json!({"dateType": "StartDate", "date": "2026-01-15T00:00:00Z"});
    let end = json!({"dateType": "EndDate", "date": "2026-12-31T00:00:00Z"});
    assert_eq!(
        proposals(dates()),
        [(MetadataField::TypedDates, "Start date: 2026-01-15; End date: 2026-12-31".to_string())]
    );
    assert_eq!(graduate(json!({}), dates(), "typedDates"), Ok(json!([start, end])));
    assert_eq!(graduate(json!({"typedDates": [start]}), dates(), "typedDates"), Ok(json!([start, end])));
    let other = json!({"typedDates": [{"dateType": "EndDate", "date": "2027-01-01T00:00:00Z"}]});
    assert_eq!(
        graduate(other, dates(), "typedDates"),
        Err("the record has End date 2027-01-01, not 2026-12-31".to_string())
    );
}
#[test]
fn test_date_must_fit_the_stored_period() {
    let period = |kind: &str, date: &str| json!({"typedDates": [{"dateType": kind, "date": format!("{date}T00:00:00Z")}]});
    let ended = graduate(period("StartDate", "2026-06-01"), administration(&["End date: 2026-01-15"]), "typedDates");
    let reason = "the record has Start date 2026-06-01, which does not fit End date 2026-01-15";
    assert_eq!(ended, Err(reason.to_string()));
    let started = graduate(period("EndDate", "2026-01-15"), administration(&["Start date: 2026-06-01"]), "typedDates");
    let reason = "the record has End date 2026-01-15, which does not fit Start date 2026-06-01";
    assert_eq!(started, Err(reason.to_string()));
    let one_day = graduate(period("StartDate", "2026-01-15"), administration(&["End date: 2026-01-15"]), "typedDates");
    assert_eq!(one_day.unwrap().as_array().map(Vec::len), Some(2));
}
#[test]
fn test_date_with_an_offset_matches_its_calendar_day() {
    ["2026-01-15T00:00:00-05:00", "2026-01-15T09:30:00+02:00"].into_iter().for_each(|date| {
        let stored = json!([{"dateType": "StartDate", "date": date}]);
        let graduated = graduate(json!({"typedDates": stored}), administration(&["Start date: 2026-01-15"]), "typedDates");
        assert_eq!(graduated, Ok(stored), "{date}");
    });
}
#[test]
fn test_funding_acceptance() {
    let funding = || entry("funding", &["Funder: US Department of Energy", "Award: A-1", "Award: A-2"]);
    let doe = |awards: &[&str]| {
        let entries = awards.iter().map(|award| json!({"identifier": award})).collect::<Vec<_>>();
        json!({"name": "US Department of Energy", "awards": entries})
    };
    assert_eq!(
        proposals(funding()),
        [(
            MetadataField::Funders,
            "Funder: US Department of Energy; Award: A-1; Award: A-2".to_string()
        )]
    );
    assert_eq!(graduate(json!({}), funding(), "funders"), Ok(json!([doe(&["A-1", "A-2"])])));
    let named = json!({"funders": ["us department of energy", {"name": "NASA", "awards": [{"identifier": "N-1"}]}]});
    let merged = graduate(named, funding(), "funders").unwrap();
    assert_eq!(merged[0]["name"], "us department of energy");
    assert_eq!(merged[0]["awards"], doe(&["A-1", "A-2"])["awards"]);
    assert_eq!(merged.as_array().map(Vec::len), Some(2));
    let replayed = graduate(json!({"funders": [doe(&["a-1", "A-2"])]}), funding(), "funders").unwrap();
    assert_eq!(replayed[0], doe(&["a-1", "A-2"]));
    let credited = json!({"funders": [{"name": "NASA", "awards": [{"identifier": "A-2"}]}]});
    assert_eq!(
        graduate(credited, funding(), "funders"),
        Err("the record credits award A-2 to NASA".to_string())
    );
}
#[test]
fn test_funding_matches_doe_contract_with_and_without_prefix() {
    let funding = || entry("funding", &["Funder: US Department of Energy", "Award: AC05-00OR22725"]);
    let held = |name: &str| json!({"funders": [{"name": name, "awards": [{"identifier": "DE-AC05-00OR22725"}]}]});
    assert_eq!(
        graduate(held("US Department of Energy"), funding(), "funders"),
        Ok(held("US Department of Energy")["funders"].clone())
    );
    assert_eq!(
        graduate(held("Office of Science"), funding(), "funders"),
        Err("the record credits award AC05-00OR22725 to Office of Science".to_string())
    );
    assert_ne!(Award::comparable_number("DE-2"), Award::comparable_number("2"));
}
#[test]
fn test_license_address_is_compared_by_spdx_identifier() {
    let license = || administration(&["License: MIT"]);
    [
        "https://spdx.org/licenses/MIT",
        "http://spdx.org/licenses/MIT.html",
        "https://WWW.SPDX.org/licenses/mit/",
    ]
    .into_iter()
    .for_each(|address| {
        let known = graduate(json!({"rights": [{"rightsUri": address}]}), license(), "rights").unwrap();
        assert_eq!(known.as_array().map(Vec::len), Some(1), "{address}");
    });
    let other = graduate(
        json!({"rights": [{"rightsUri": "https://spdx.org/licenses/Apache-2.0"}]}),
        license(),
        "rights",
    );
    assert!(other.unwrap_err().contains("Apache-2.0, not MIT"));
    ["https://example.org/LICENSE", "https://example.org/spdx.org/licenses/MIT"]
        .into_iter()
        .for_each(|address| {
            let unknown = graduate(json!({"rights": [{"rightsUri": address}]}), license(), "rights").unwrap();
            assert_eq!(unknown.as_array().map(Vec::len), Some(2), "{address}");
        });
}
#[test]
fn test_preview_explains_conflicts() {
    let stored = json!({"rights": ["Apache-2.0"]});
    let funding = ActivityEntry {
        identifier: "funding".to_string(),
        ..entry("funding", &["Funder: NASA"])
    };
    let candidates = GraduationCandidates::from(&activity(stored, vec![administration(&["License: MIT"]), funding]));
    let conflicts = candidates.0.iter().map(|candidate| candidate.conflict.as_deref()).collect::<Vec<_>>();
    assert_eq!(conflicts, [Some("the record has license Apache-2.0, not MIT"), None]);
    assert!(candidates
        .render_note()
        .contains("License: MIT (conflict: the record has license Apache-2.0, not MIT)\n"));
    let value = serde_json::to_value(&candidates).unwrap();
    assert_eq!(
        value[1],
        json!({"entryIdentifier": "funding", "target": "funders", "value": "Funder: NASA"})
    );
}
#[test]
fn test_rights_acceptance() {
    let rights = || administration(&["License: MIT", "Rights: Copyright 2026 Example"]);
    let (license, statement) = (json!({"rightsIdentifier": "MIT"}), json!({"rights": "Copyright 2026 Example"}));
    assert_eq!(
        proposals(rights()),
        [(MetadataField::Rights, "License: MIT; Rights: Copyright 2026 Example".to_string())]
    );
    let metadata = serde_json::from_value::<ResearchActivityMetadata>(json!({"identifier": "a", "rights": [license, statement]})).unwrap();
    let expected = serde_json::to_value(metadata).unwrap()["rights"].clone();
    assert_eq!(graduate(json!({}), rights(), "rights"), Ok(expected.clone()));
    assert_eq!(
        graduate(json!({"rights": ["mit"]}), rights(), "rights").unwrap().as_array().map(Vec::len),
        Some(2)
    );
    assert_eq!(
        graduate(json!({"rights": ["Apache-2.0"]}), rights(), "rights"),
        Err("the record has license Apache-2.0, not MIT".to_string())
    );
}
#[test]
fn test_unclear_entries_propose_nothing() {
    let unclear = [
        administration(&["Start date: 2026"]),
        administration(&["Start date: soon"]),
        administration(&["Start date: 2026-01-15", "End date: later"]),
        administration(&["Start date: 2026-01-15", "Start date: 2026-02-15"]),
        administration(&["Start date: 2026-12-31", "End date: 2026-01-15"]),
        administration(&["License: MIT", "License: Apache-2.0"]),
        administration(&["License:"]),
        administration(&["The license is MIT"]),
        administration(&["Start date: 2026-01-15", "License: MIT"]),
        entry("administration", &["Start date: 2026-01-15"]),
        entry("funding", &["Award: A-1"]),
        entry("funding", &["Funder: ", "Award: A-1"]),
        entry("funding", &["Funder: NASA", "Funder: NSF"]),
        entry("research", &["Funder: NASA", "Start date: 2026-01-15", "License: MIT"]),
    ];
    unclear.into_iter().for_each(|entry| {
        let items = entry.items.clone();
        assert_eq!(proposals(entry), [], "{items:?}");
    });
}
