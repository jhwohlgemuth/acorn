//! Typed evidence from recorded provider responses, from mapping to persisted conflicts.
use super::*;
use acorn_schema::standard::cff::Cff;
use acorn_schema::standard::rads::ResearchActivityMetadata;
use acorn_schema::validation::Validate;
use serde_json::{json, Value};

const DOI: &str = "10.1234/river-survey";
const ORCID: &str = "https://orcid.org/0000-0002-1825-0097";
const RAID: &str = "https://raid.org/10.83962/fb5be317";
fn database() -> Database<Table> {
    Database::from_path(Some(temp_dir().join(format!("acorn-provider-{}.db", nanoid::nanoid!()))))
}
fn fixture(provider: &str) -> Value {
    let content = include_str!("../../../../../../../tests/fixtures/enrichment/provider.json");
    serde_json::from_str::<Value>(content).unwrap()[provider].clone()
}
/// Typed fields of `meta`, after checking that the schema accepts all of them.
fn metadata(rad: &Value) -> Value {
    let mut meta = rad["meta"].clone();
    meta["identifier"] = json!("river-survey");
    let typed = serde_json::from_value::<ResearchActivityMetadata>(meta).unwrap();
    typed
        .typed_dates
        .iter()
        .flat_map(|values| values.iter())
        .for_each(|value| value.validate().unwrap());
    typed
        .contributors
        .iter()
        .flat_map(|values| values.iter())
        .for_each(|value| value.validate().unwrap());
    typed
        .funders
        .iter()
        .flat_map(|values| values.iter())
        .for_each(|value| value.validate().unwrap());
    typed
        .organizations
        .iter()
        .flat_map(|values| values.iter())
        .for_each(|value| value.validate().unwrap());
    typed
        .rights
        .iter()
        .flat_map(|values| values.iter())
        .for_each(|value| value.validate().unwrap());
    rad["meta"].clone()
}
fn osti() -> RemoteSearchResponse {
    RemoteSearchResponse::from_osti(osti::SearchResponse {
        project_total: 1,
        offset: 0,
        has_more: false,
        results: SearchResults::Projects(vec![serde_json::from_value(fixture("osti")).unwrap()]),
    })
    .unwrap()
}
fn raid(people: bool) -> Records {
    let record = |identifier: &str, identifier_type: PID, metadata: Value| Record::Discovery {
        identifier: identifier.to_string(),
        identifier_type,
        metadata: Some(metadata.to_string()),
        resolution_status: ResolutionStatus::Resolved,
        source: "proposal.txt".to_string(),
        source_format: "text".to_string(),
    };
    let person = people.then(|| record(ORCID, PID::ORCID, fixture("orcid")));
    let project = record(RAID, PID::RAID, fixture("raid"));
    Records(once(project).chain(person).collect(), Vec::new())
}
fn stored(database: &Database<Table>, key: &str) -> (Value, Vec<Value>) {
    let rows = database.research_activities_by_identity(&[key.to_string()]).unwrap();
    assert_eq!(rows.len(), 1);
    let rad = serde_json::from_str(rows[0].rad_json.as_deref().unwrap()).unwrap();
    (rad, serde_json::from_str(rows[0].provenance_json.as_deref().unwrap()).unwrap())
}

#[test]
fn test_cff_evidence_fills_typed_fields() {
    let cff = serde_json::from_value::<Cff>(fixture("cff")).unwrap();
    let candidate = ArtifactCandidate::from(cff);
    let meta = metadata(&candidate.to_partial_rad_json());
    assert_eq!(meta["typedDates"], json!([{"dateType": "Issued", "date": "2024-03-01T00:00:00Z"}]));
    assert_eq!(meta["rights"], json!([{"rightsIdentifier": "MIT", "rightsIdentifierScheme": "SPDX"}]));
    assert_eq!(meta["organizations"], json!([{"name": "River Survey Team"}]));
    assert_eq!(
        meta["contributors"],
        json!([
            {"name": "Josiah Carberry", "identifiers": [{"value": ORCID, "scheme": "ORCID"}]},
            {"name": "Sam van Rivers"},
        ])
    );
    assert_eq!(candidate.provenance.len(), 1);
    assert_eq!(candidate.provenance[0]["provider"], "cff");
    assert_eq!(candidate.provenance[0]["metadata"]["authors"][0]["affiliation"], "Example University");
}
#[test]
fn test_osti_evidence_fills_typed_fields() {
    let database = database();
    assert_eq!(osti().persist(&database, None).unwrap()[0].action, CandidateAction::Created);
    let (rad, provenance) = stored(&database, "osti-project:42");
    let meta = metadata(&rad);
    let role = |role: &str| json!({"agent": {"value": ORCID, "scheme": "ORCID"}, "role": role});
    assert_eq!(meta["typedDates"], json!([{"dateType": "Issued", "date": "2024-03-01T00:00:00Z"}]));
    assert_eq!(
        meta["contributors"],
        json!([
            {
                "name": "Josiah Carberry",
                "identifiers": [{"value": ORCID, "scheme": "ORCID"}],
                "roles": [role("developer"), role("DataCurator")],
            },
            {"name": "Sam Rivers"},
        ])
    );
    assert_eq!(
        meta["funders"],
        json!([
            {"name": "US Department of Energy", "awards": [{"identifier": "AC05-00OR22725"}]},
            "National Science Foundation",
        ])
    );
    assert!(meta.get("rights").is_none());
    assert_eq!(rad.get("notes"), None);
    let award = provenance[0].pointer("/metadata/sponsoring_organizations/2/primary_award");
    assert_eq!(award, Some(&json!("UNATTRIBUTED-1")), "an award without a sponsor stays in provenance");
    assert_eq!(osti().persist(&database, None).unwrap()[0].action, CandidateAction::Unchanged);
    assert_eq!(stored(&database, "osti-project:42"), (rad, provenance));
}
#[test]
fn test_partial_provider_dates_are_not_completed() {
    ["", "2024", "2024-03", "03/01/2024"].into_iter().for_each(|date| {
        let project = osti::Project {
            release_date: Some(date.to_string()),
            ..osti::Project::default()
        };
        assert!(StructuredMetadata::from(&project).is_empty(), "{date}");
    });
}
#[test]
fn test_raid_evidence_fills_typed_fields_and_reports_losses() {
    let candidates = raid(true).candidates();
    assert_eq!(candidates.len(), 1);
    let meta = metadata(&candidates[0].to_partial_rad_json());
    assert_eq!(meta["typedDates"], json!([{"dateType": "StartDate", "date": "2023-01-15T00:00:00Z"}]));
    assert_eq!(meta.get("rights"), None, "access to the RAiD metadata says nothing about the activity");
    let contributors = meta["contributors"].as_array().unwrap();
    assert_eq!(contributors.len(), 1);
    assert_eq!(contributors[0]["name"], "Josiah Carberry");
    assert_eq!(contributors[0]["roles"][0]["role"], "principal-investigator");
    assert_eq!(contributors[0]["roles"][0]["startDate"], "2023-01-15T00:00:00Z");
    assert_eq!(contributors[0]["roles"][0].get("endDate"), None);
    let organizations = meta["organizations"].as_array().unwrap();
    assert_eq!(organizations.len(), 1);
    assert_eq!(organizations[0]["name"], "Oak Ridge National Laboratory");
    assert_eq!(organizations[0]["roles"][0]["role"], "lead-research-organization");
    let evidence = candidates[0].provenance.iter().find(|value| value["provider"] == "raid").unwrap();
    let omitted = evidence["losses"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|loss| loss["lossType"] == "omitted")
        .map(|loss| loss["field"].as_str().unwrap())
        .collect::<Vec<_>>();
    assert_eq!(omitted, ["contributor[].position[].endDate", "contributor[]", "date.endDate", "access"]);
    assert_eq!(evidence["records"][0]["date"]["endDate"], "2025");
    assert_eq!(evidence["records"][0]["access"]["embargoExpiry"], "2026-06-30");
}
#[test]
fn test_raid_people_without_a_known_name_stay_in_provenance() {
    let candidates = raid(false).candidates();
    let meta = metadata(&candidates[0].to_partial_rad_json());
    assert_eq!(meta.get("contributors"), None);
    let evidence = candidates[0].provenance.iter().find(|value| value["provider"] == "raid").unwrap();
    assert_eq!(evidence["records"][0]["contributor"][0]["id"], ORCID);
}
#[test]
fn test_stored_values_win_over_provider_evidence() {
    let database = database();
    let authored = json!({"title": "River Survey", "meta": {
        "contributors": [{"name": "J. Carberry", "identifiers": [{"value": ORCID, "scheme": "ORCID"}]}],
        "funders": [{"name": "NASA", "awards": [{"identifier": "AC05-00OR22725"}]}],
        "typedDates": [{"dateType": "Issued", "date": "2020-01-01T00:00:00Z"}],
    }});
    let author = json!({"source": "index.json"});
    let candidate = ResearchActivityCandidate::new(authored.clone(), vec![format!("doi:{DOI}")], vec![author.clone()]);
    database.create_or_enrich(candidate).unwrap();
    assert_eq!(osti().persist(&database, None).unwrap()[0].action, CandidateAction::Conflict);
    let (rad, provenance) = stored(&database, "osti-project:42");
    let meta = metadata(&rad);
    assert_eq!(meta["typedDates"], authored["meta"]["typedDates"]);
    assert_eq!(meta["contributors"][0]["name"], "J. Carberry");
    assert_eq!(meta["contributors"][0]["roles"][0]["role"], "developer");
    assert_eq!(
        meta["funders"],
        json!([authored["meta"]["funders"][0], {"name": "US Department of Energy", "awards": []}, "National Science Foundation"])
    );
    assert_eq!(meta.get("sponsors"), None);
    assert_eq!(provenance[0], author);
    let conflicts = provenance.iter().filter(|value| value["kind"] == "field-conflict").collect::<Vec<_>>();
    let paths = conflicts
        .iter()
        .map(|conflict| conflict["path"].as_str().unwrap())
        .collect::<BTreeSet<_>>();
    assert_eq!(
        paths,
        BTreeSet::from([
            "meta.contributors[orcid:https://orcid.org/0000-0002-1825-0097].name",
            "meta.funders[us department of energy].awards[award:ac05-00or22725].funder",
            "meta.typedDates[Issued].date",
        ])
    );
    assert_eq!(osti().persist(&database, None).unwrap()[0].action, CandidateAction::Conflict);
    assert_eq!(
        stored(&database, "osti-project:42"),
        (rad, provenance),
        "replay adds neither values nor provenance"
    );
}
