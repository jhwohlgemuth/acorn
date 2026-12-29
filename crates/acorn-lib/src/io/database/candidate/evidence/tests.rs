use super::*;
use serde_json::json;

const ARPA_E: &str = "https://ror.org/03q1rgc19";
const ORCID_A: &str = "https://orcid.org/0000-0002-1825-0097";
const ORCID_B: &str = "https://orcid.org/0000-0002-2057-9115";
const ORNL: &str = "https://ror.org/01qz5mb56";
struct Case {
    name: &'static str,
    field: &'static str,
    stored: Value,
    observed: Value,
    expected: Value,
    conflicts: Vec<&'static str>,
}
impl Case {
    /// Merge once, check the outcome, then merge the same evidence again and expect the same record and conflicts.
    fn check(self) {
        let Self {
            name,
            field,
            stored,
            observed,
            expected,
            conflicts,
        } = self;
        let (record, observed) = (json!({"meta": {(field): stored}}), json!({"meta": {(field): observed}}));
        let (merged, found) = merge_values(record, observed.clone(), String::new());
        assert_eq!(merged, json!({"meta": {(field): expected}}), "{name}");
        assert_eq!(paths(&found), conflicts, "{name}");
        let (replayed, repeated) = merge_values(merged.clone(), observed, String::new());
        assert_eq!(replayed, merged, "{name}: replay changed the record");
        assert_eq!(repeated, found, "{name}: replay changed the conflicts");
    }
}
fn paths(conflicts: &[Value]) -> Vec<&str> {
    conflicts.iter().filter_map(|conflict| conflict["path"].as_str()).collect()
}
fn person(name: &str, orcid: &str) -> Value {
    json!({"name": name, "identifiers": [{"value": orcid, "scheme": "ORCID"}]})
}

#[test]
fn test_aliased_fields_never_appear_twice() {
    let stored = json!({"meta": {"sponsors": ["NASA"], "dates": [{"dateType": "Issued", "date": "2024-01-01T00:00:00Z"}]}});
    let observed = json!({"meta": {
        "funders": [{"name": "NASA", "awards": [{"identifier": "A-1"}]}],
        "typedDates": [{"dateType": "StartDate", "date": "2023-01-01T00:00:00Z"}],
    }});
    let (merged, conflicts) = merge_values(stored, observed, String::new());
    assert_eq!(
        merged,
        json!({"meta": {
            "sponsors": [{"name": "NASA", "awards": [{"identifier": "A-1"}]}],
            "dates": [
                {"dateType": "Issued", "date": "2024-01-01T00:00:00Z"},
                {"dateType": "StartDate", "date": "2023-01-01T00:00:00Z"},
            ],
        }})
    );
    assert_eq!(conflicts, Vec::<Value>::new());
}
#[test]
fn test_award_evidence() {
    let doe = json!({"name": "US Department of Energy", "awards": [{"identifier": "DE-AC05-00OR22725"}]});
    [
        Case {
            name: "identical award in another spelling",
            field: "funders",
            stored: json!([doe]),
            observed: json!([{"name": "us department of energy", "awards": [{"identifier": "de-ac05-00or22725"}]}]),
            expected: json!([doe]),
            conflicts: vec![],
        },
        Case {
            name: "award added to an authored name",
            field: "funders",
            stored: json!(["US Department of Energy"]),
            observed: json!([doe]),
            expected: json!([doe]),
            conflicts: vec![],
        },
        Case {
            name: "missing award keeps the authored form",
            field: "funders",
            stored: json!(["US Department of Energy"]),
            observed: json!([{"name": "US Department of Energy"}]),
            expected: json!(["US Department of Energy"]),
            conflicts: vec![],
        },
        Case {
            name: "second award of one funder",
            field: "funders",
            stored: json!([doe]),
            observed: json!([{"name": "US Department of Energy", "awards": [{"identifier": "DE-2"}]}]),
            expected: json!([{"name": "US Department of Energy", "awards": [{"identifier": "DE-AC05-00OR22725"}, {"identifier": "DE-2"}]}]),
            conflicts: vec![],
        },
        Case {
            name: "DOE contract without its prefix",
            field: "funders",
            stored: json!([doe]),
            observed: json!([{"name": "US Department of Energy", "awards": [{"identifier": "AC05-00OR22725"}]}]),
            expected: json!([doe]),
            conflicts: vec![],
        },
        Case {
            name: "award credited to another funder",
            field: "funders",
            stored: json!([doe]),
            observed: json!([{"name": "NASA", "awards": [{"identifier": "DE-AC05-00OR22725"}, {"identifier": "N-1"}]}]),
            expected: json!([doe, {"name": "NASA", "awards": [{"identifier": "N-1"}]}]),
            conflicts: vec!["meta.funders[nasa].awards[award:de-ac05-00or22725].funder"],
        },
        Case {
            name: "funder without awards stays readable",
            field: "funders",
            stored: json!([{"name": "NASA", "awards": []}]),
            observed: json!([{"name": "NASA", "ror": "https://ror.org/027ka1x80", "awards": []}]),
            expected: json!([{"name": "NASA", "ror": "https://ror.org/027ka1x80", "awards": []}]),
            conflicts: vec![],
        },
        Case {
            name: "award title differs",
            field: "funders",
            stored: json!([{"name": "NASA", "awards": [{"identifier": "N-1", "title": "Rivers"}]}]),
            observed: json!([{"name": "NASA", "awards": [{"identifier": "N-1", "title": "Lakes", "url": "https://example.org/n-1"}]}]),
            expected: json!([{"name": "NASA", "awards": [{"identifier": "N-1", "title": "Rivers"}]}]),
            conflicts: vec!["meta.funders[nasa].awards[award:n-1].title"],
        },
    ]
    .into_iter()
    .for_each(Case::check);
}
#[test]
fn test_date_evidence() {
    let start = json!({"dateType": "StartDate", "date": "2023-01-01T00:00:00Z"});
    [
        Case {
            name: "same instant in another offset",
            field: "typedDates",
            stored: json!([start]),
            observed: json!([{"dateType": "StartDate", "date": "2023-01-01T02:00:00+02:00"}]),
            expected: json!([start]),
            conflicts: vec![],
        },
        Case {
            name: "same calendar day at a local midnight",
            field: "typedDates",
            stored: json!([{"dateType": "Issued", "date": "2024-03-01T00:00:00-05:00"}]),
            observed: json!([{"dateType": "Issued", "date": "2024-03-01T00:00:00Z"}]),
            expected: json!([{"dateType": "Issued", "date": "2024-03-01T00:00:00-05:00"}]),
            conflicts: vec![],
        },
        Case {
            name: "another type",
            field: "typedDates",
            stored: json!([start]),
            observed: json!([{"dateType": "EndDate", "date": "2024-01-01T00:00:00Z"}]),
            expected: json!([start, {"dateType": "EndDate", "date": "2024-01-01T00:00:00Z"}]),
            conflicts: vec![],
        },
        Case {
            name: "different start is not combined with the stored one",
            field: "typedDates",
            stored: json!([start]),
            observed: json!([{"dateType": "StartDate", "date": "2022-01-01T00:00:00Z", "information": "Kickoff"}]),
            expected: json!([start]),
            conflicts: vec!["meta.typedDates[StartDate].date"],
        },
        Case {
            name: "coverage may hold several dates",
            field: "typedDates",
            stored: json!([{"dateType": "Coverage", "date": "2023-01-01T00:00:00Z"}]),
            observed: json!([{"dateType": "Coverage", "date": "2024-01-01T00:00:00Z"}]),
            expected: json!([{"dateType": "Coverage", "date": "2023-01-01T00:00:00Z"}, {"dateType": "Coverage", "date": "2024-01-01T00:00:00Z"}]),
            conflicts: vec![],
        },
        Case {
            name: "a single stored object gains a second date",
            field: "typedDates",
            stored: start.clone(),
            observed: json!([start, {"dateType": "Issued", "date": "2024-01-01T00:00:00Z"}]),
            expected: json!([start, {"dateType": "Issued", "date": "2024-01-01T00:00:00Z"}]),
            conflicts: vec![],
        },
    ]
    .into_iter()
    .for_each(Case::check);
}
#[test]
fn test_fields_are_added_by_name() {
    let typed = StructuredMetadata::default()
        .with(MetadataField::Funders, ["DOE"])
        .with(MetadataField::TypedDates, [1]);
    assert_eq!(StructuredMetadata::default().with("funders", ["DOE"]).with("typedDates", [1]), typed);
    assert_eq!(StructuredMetadata::default().with("sponsors", ["DOE"]).with("dates", [1]), typed);
    let unknown = Map::from(StructuredMetadata::default().with("funder", ["DOE"]));
    assert_eq!(
        Value::Object(unknown),
        json!({"funder": ["DOE"]}),
        "a name that RADS does not define is kept"
    );
}
#[test]
fn test_organization_evidence() {
    let role = |start: &str| json!({"organization": {"value": ORNL, "scheme": "ROR"}, "role": "Contractor", "startDate": start});
    let ornl = json!({"name": "Oak Ridge National Laboratory", "identifiers": [{"value": ORNL, "scheme": "ROR"}]});
    [
        Case {
            name: "ROR text gains a name",
            field: "organizations",
            stored: json!([ORNL]),
            observed: json!([ornl]),
            expected: json!([ornl]),
            conflicts: vec![],
        },
        Case {
            name: "ROR text adds nothing to a named organization",
            field: "organizations",
            stored: json!([ornl]),
            observed: json!([ORNL]),
            expected: json!([ornl]),
            conflicts: vec![],
        },
        Case {
            name: "another ROR with the same name",
            field: "organizations",
            stored: json!([ornl]),
            observed: json!([{"name": "Oak Ridge National Laboratory", "identifiers": [{"value": ARPA_E, "scheme": "ROR"}]}]),
            expected: json!([ornl, {"name": "Oak Ridge National Laboratory", "identifiers": [{"value": ARPA_E, "scheme": "ROR"}]}]),
            conflicts: vec![],
        },
        Case {
            name: "role starts at another time",
            field: "organizations",
            stored: json!([{"name": "ORNL", "identifiers": [{"value": ORNL, "scheme": "ROR"}], "roles": [role("2023-01-01T00:00:00Z")]}]),
            observed: json!([{"name": "ORNL", "identifiers": [{"value": ORNL, "scheme": "ROR"}], "roles": [role("2024-01-01T00:00:00Z")]}]),
            expected: json!([{"name": "ORNL", "identifiers": [{"value": ORNL, "scheme": "ROR"}], "roles": [role("2023-01-01T00:00:00Z")]}]),
            conflicts: vec!["meta.organizations[ror:https://ror.org/01qz5mb56].roles[contractor].startDate"],
        },
    ]
    .into_iter()
    .for_each(Case::check);
}
#[test]
fn test_person_evidence() {
    let role = |name: &str, start: &str, end: &str| json!({"agent": {"value": ORCID_A, "scheme": "ORCID"}, "role": name, "startDate": start, "endDate": end});
    let flagged = |leader: bool| json!([{"name": "Ada", "identifiers": [{"value": ORCID_A, "scheme": "ORCID"}], "roles": [{"agent": {"value": ORCID_A, "scheme": "ORCID"}, "role": "Leader", "leader": leader}]}]);
    let with_roles = |roles: Value| json!([{"name": "Ada", "identifiers": [{"value": ORCID_A, "scheme": "ORCID"}], "roles": roles}]);
    let open = |start: &str| json!({"agent": {"value": ORCID_A, "scheme": "ORCID"}, "role": "Leader", "startDate": start});
    let first = role("Leader", "2020-01-01T00:00:00Z", "2021-01-01T00:00:00Z");
    let later = role("Leader", "2022-01-01T00:00:00Z", "2023-01-01T00:00:00Z");
    [
        Case {
            name: "name gains an identifier",
            field: "contributors",
            stored: json!(["Ada Lovelace"]),
            observed: json!([person("ada  lovelace", ORCID_A)]),
            expected: json!([person("Ada Lovelace", ORCID_A)]),
            conflicts: vec![],
        },
        Case {
            name: "family name first",
            field: "contributors",
            stored: json!(["Lovelace, Ada"]),
            observed: json!([person("Ada Lovelace", ORCID_A)]),
            expected: json!([person("Lovelace, Ada", ORCID_A)]),
            conflicts: vec![],
        },
        Case {
            name: "same name with different identifiers",
            field: "contributors",
            stored: json!([person("Ada Lovelace", ORCID_A)]),
            observed: json!([person("Ada Lovelace", ORCID_B)]),
            expected: json!([person("Ada Lovelace", ORCID_A), person("Ada Lovelace", ORCID_B)]),
            conflicts: vec![],
        },
        Case {
            name: "identifier in another spelling",
            field: "contributors",
            stored: json!([person("Ada Lovelace", ORCID_A)]),
            observed: json!([person("Ada Lovelace", "0000-0002-1825-0097")]),
            expected: json!([person("Ada Lovelace", ORCID_A)]),
            conflicts: vec![],
        },
        Case {
            name: "one identifier with two names",
            field: "contributors",
            stored: json!([person("Ada Lovelace", ORCID_A)]),
            observed: json!([person("A. King", ORCID_A)]),
            expected: json!([person("Ada Lovelace", ORCID_A)]),
            conflicts: vec!["meta.contributors[orcid:https://orcid.org/0000-0002-1825-0097].name"],
        },
        Case {
            name: "a name that two people share",
            field: "contributors",
            stored: json!([person("Ada", ORCID_A), person("Ada", ORCID_B)]),
            observed: json!([{"name": "Ada", "affiliations": [{"value": ORNL}]}]),
            expected: json!([person("Ada", ORCID_A), person("Ada", ORCID_B)]),
            conflicts: vec!["meta.contributors[ada]"],
        },
        Case {
            name: "role held twice",
            field: "contributors",
            stored: with_roles(json!([first])),
            observed: with_roles(json!([first, later])),
            expected: with_roles(json!([first, later])),
            conflicts: vec![],
        },
        Case {
            name: "one source states two periods without the first end",
            field: "contributors",
            stored: with_roles(json!([])),
            observed: with_roles(json!([open("2019-01-01T00:00:00Z"), open("2023-01-01T00:00:00Z")])),
            expected: with_roles(json!([open("2019-01-01T00:00:00Z"), open("2023-01-01T00:00:00Z")])),
            conflicts: vec![],
        },
        Case {
            name: "leadership is contradicted",
            field: "contributors",
            stored: flagged(true),
            observed: flagged(false),
            expected: flagged(true),
            conflicts: vec!["meta.contributors[orcid:https://orcid.org/0000-0002-1825-0097].roles[leader].leader"],
        },
    ]
    .into_iter()
    .for_each(Case::check);
}
#[test]
fn test_rights_evidence() {
    [
        Case {
            name: "same license as text and object",
            field: "rights",
            stored: json!(["MIT"]),
            observed: json!([{"rightsIdentifier": "mit"}]),
            expected: json!(["MIT"]),
            conflicts: vec![],
        },
        Case {
            name: "license gains its scheme",
            field: "rights",
            stored: json!(["MIT"]),
            observed: json!([{"rightsIdentifier": "MIT", "rightsIdentifierScheme": "SPDX"}]),
            expected: json!([{"rightsIdentifier": "MIT", "rightsIdentifierScheme": "SPDX"}]),
            conflicts: vec![],
        },
        Case {
            name: "another license is not a second license",
            field: "rights",
            stored: json!(["MIT"]),
            observed: json!(["Apache-2.0"]),
            expected: json!(["MIT"]),
            conflicts: vec!["meta.rights[license:apache-2.0]"],
        },
        Case {
            name: "license page of the stored license",
            field: "rights",
            stored: json!(["MIT"]),
            observed: json!([{"rightsIdentifier": "MIT"}, {"rightsUri": "https://example.org/LICENSE"}]),
            expected: json!(["MIT", {"rightsUri": "https://example.org/LICENSE"}]),
            conflicts: vec![],
        },
        Case {
            name: "SPDX address of the same license",
            field: "rights",
            stored: json!([{"rightsUri": "https://spdx.org/licenses/MIT"}]),
            observed: json!([{"rightsIdentifier": "MIT"}]),
            expected: json!([{"rightsUri": "https://spdx.org/licenses/MIT", "rightsIdentifier": "MIT"}]),
            conflicts: vec![],
        },
        Case {
            name: "one source may state several licenses",
            field: "rights",
            stored: json!([]),
            observed: json!(["MIT", "Apache-2.0"]),
            expected: json!(["MIT", "Apache-2.0"]),
            conflicts: vec![],
        },
        Case {
            name: "access condition joins a license",
            field: "rights",
            stored: json!(["MIT"]),
            observed: json!([{"access": "open"}]),
            expected: json!(["MIT", {"access": "open"}]),
            conflicts: vec![],
        },
        Case {
            name: "embargo does not change open access",
            field: "rights",
            stored: json!(["open"]),
            observed: json!([{"access": "embargoed", "embargoExpiry": "2030-01-01"}]),
            expected: json!(["open"]),
            conflicts: vec!["meta.rights[access].access"],
        },
    ]
    .into_iter()
    .for_each(Case::check);
}
#[test]
fn test_unidentified_fields_keep_exact_matching() {
    let (merged, conflicts) = merge_values(
        json!({"meta": {"partners": ["ORNL"]}, "contributors": ["Ada"]}),
        json!({"meta": {"partners": ["ornl"]}, "contributors": ["ada"]}),
        String::new(),
    );
    assert_eq!(merged, json!({"meta": {"partners": ["ORNL", "ornl"]}, "contributors": ["Ada", "ada"]}));
    assert_eq!(conflicts, Vec::<Value>::new());
}
