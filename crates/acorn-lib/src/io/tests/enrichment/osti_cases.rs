use super::*;
use crate::io::enrichment::EnrichmentMetadata;
use crate::util::constants::app::ENRICHMENT_FIELDS;
use acorn_schema::validation::Validate;
use serde_json::{json, Value};

const DOI: &str = "10.1234/river-survey";
const ORCID: &str = "https://orcid.org/0000-0002-1825-0097";
/// Activity that already holds the given `meta` fields.
fn activity(fields: Value) -> ResearchActivity {
    let mut meta = json!({"identifier": "river-survey", "pid": [DOI]});
    meta.as_object_mut().unwrap().extend(fields.as_object().unwrap().clone());
    ResearchActivity {
        meta: serde_json::from_value(meta).unwrap(),
        subtitle: Some("Authored subtitle".to_string()),
        ..ResearchActivity::default()
    }
}
/// Recorded DOE CODE project, with some of its fields replaced.
fn project(fields: Value) -> osti::Project {
    let content = include_str!("../../../../../../tests/fixtures/enrichment/provider.json");
    let mut project = serde_json::from_str::<Value>(content).unwrap()["osti"].clone();
    project.as_object_mut().unwrap().extend(fields.as_object().unwrap().clone());
    serde_json::from_value(project).unwrap()
}
fn meta(activity: &ResearchActivity) -> Value {
    serde_json::to_value(&activity.meta).unwrap()
}

#[test]
fn test_osti_added_people_are_not_looked_up_by_name() {
    let original = activity(json!({"contributors": [{"name": "Ada Lake"}]}));
    let looked_up = |activity: &ResearchActivity| {
        OrcidBatch::new(activity.orcid_people(None))
            .requests
            .iter()
            .map(|request| request.paths.clone())
            .collect::<Vec<_>>()
    };
    let other = original
        .clone()
        .with_enrichment_provenance(Provider::Osti, None, vec!["subtitle".to_string()]);
    let (enriched, _) = original.with_osti_project(project(json!({}))).unwrap();
    let recorded = enriched.with_enrichment_provenance(Provider::Osti, None, vec!["meta.contributors".to_string()]);
    let is_contributor = |paths: &Vec<String>| paths.iter().any(|path| path.starts_with("meta.contributors"));
    assert!(looked_up(&original).iter().any(is_contributor));
    assert!(looked_up(&other).iter().any(is_contributor));
    assert!(!looked_up(&recorded).iter().any(is_contributor));
}
#[test]
fn test_osti_conflicts_keep_authored_values() {
    let authored = json!({
        "typedDates": [{"dateType": "Issued", "date": "2020-01-01T00:00:00Z", "information": "First release"}],
        "funders": [{"name": "Another Sponsor", "awards": [{"identifier": "DE-AC05-00OR22725"}]}],
    });
    let original = activity(authored);
    let (enriched, conflicts) = original.with_osti_project(project(json!({}))).unwrap();
    assert_eq!(meta(&enriched)["typedDates"], meta(&original)["typedDates"]);
    assert_eq!(meta(&enriched)["funders"][0], meta(&original)["funders"][0]);
    assert_eq!(conflicts.len(), 2, "{conflicts:?}");
    let dated = conflicts.iter().find(|text| text.starts_with("meta.typedDates")).unwrap();
    assert!(
        dated.contains("keeps 2020-01-01T00:00:00Z, but the provider states 2024-03-01T00:00:00Z"),
        "{dated}"
    );
    let funded = conflicts.iter().find(|text| text.starts_with("meta.funders")).unwrap();
    assert!(
        funded.contains("keeps Another Sponsor, but the provider states US Department of Energy"),
        "{funded}"
    );
}
#[test]
fn test_osti_fills_an_empty_record() {
    let (enriched, conflicts) = activity(json!({})).with_osti_project(project(json!({}))).unwrap();
    let role = |role: &str| json!({"agent": {"value": ORCID, "scheme": "ORCID"}, "role": role});
    let meta = meta(&enriched);
    assert!(conflicts.is_empty());
    assert_eq!(meta["typedDates"], json!([{"dateType": "Issued", "date": "2024-03-01T00:00:00Z"}]));
    assert_eq!(
        meta["contributors"],
        json!([
            {
                "name": "Josiah Carberry",
                "affiliations": [],
                "identifiers": [{"value": ORCID, "scheme": "ORCID"}],
                "roles": [role("developer"), role("DataCurator")],
            },
            {"name": "Sam Rivers", "affiliations": [], "identifiers": [], "roles": []},
        ])
    );
    assert_eq!(
        meta["funders"],
        json!([{"name": "US Department of Energy", "awards": [{"identifier": "AC05-00OR22725"}]}])
    );
    assert_eq!(enriched.subtitle.as_deref(), Some("Authored subtitle"));
    assert_eq!(enriched.meta.pid.len(), 1);
    enriched
        .meta
        .contributors
        .iter()
        .flat_map(|values| values.iter())
        .for_each(|value| value.validate().unwrap());
    enriched
        .meta
        .funders
        .iter()
        .flat_map(|values| values.iter())
        .for_each(|value| value.validate().unwrap());
    enriched
        .meta
        .typed_dates
        .iter()
        .flat_map(|values| values.iter())
        .for_each(|value| value.validate().unwrap());
}
#[test]
fn test_osti_fills_gaps_in_authored_entries() {
    let authored = json!({"contributors": [{"name": "Carberry, Josiah"}, {"name": "Ada Lake"}], "keywords": ["ai"]});
    let original = activity(authored);
    let (enriched, conflicts) = original.with_osti_project(project(json!({}))).unwrap();
    let people = enriched.meta.contributors.clone().unwrap().into_vec();
    let names = people.iter().map(|person| person.name.as_str()).collect::<Vec<_>>();
    assert!(conflicts.is_empty(), "{conflicts:?}");
    assert_eq!(names, ["Carberry, Josiah", "Ada Lake", "Sam Rivers"]);
    assert_eq!(people[0].identifiers[0].value, ORCID);
    assert_eq!(meta(&enriched)["keywords"], meta(&original)["keywords"]);
}
#[test]
fn test_osti_ignores_a_partial_release_date() {
    let (enriched, conflicts) = activity(json!({}))
        .with_osti_project(project(json!({"release_date": "2024-03"})))
        .unwrap();
    assert!(enriched.meta.typed_dates.is_none());
    assert!(enriched.meta.contributors.is_some());
    assert!(conflicts.is_empty());
}
#[test]
fn test_osti_leaves_out_a_project_with_another_doi() {
    let original = activity(json!({"pid": ["10.1234/paper", DOI]}));
    let (kept, conflicts) = original.with_osti_project(project(json!({"doi": "10.1234/other-survey"}))).unwrap();
    assert_eq!(meta(&kept), meta(&original));
    assert_eq!(conflicts.len(), 1);
    assert!(conflicts[0].contains("10.1234/other-survey"), "{conflicts:?}");
    for (record, doi) in [
        (original, json!("https://doi.org/10.1234/RIVER-SURVEY")),
        (activity(json!({})), Value::Null),
        (activity(json!({"pid": []})), json!("10.1234/other-survey")),
    ] {
        let (enriched, conflicts) = record.with_osti_project(project(json!({"doi": doi}))).unwrap();
        assert!(enriched.meta.contributors.is_some());
        assert!(conflicts.is_empty(), "{conflicts:?}");
    }
}
#[test]
fn test_osti_provenance_names_typed_fields() {
    let original = activity(json!({}));
    let (enriched, _) = original.with_osti_project(project(json!({}))).unwrap();
    let [before, after] = [&original, &enriched].map(|activity| serde_json::to_value(activity).unwrap());
    let fields = ResearchActivity::enrichment_fields(&before, &after);
    assert_eq!(fields, ["meta.contributors", "meta.funders", "meta.typedDates"]);
    assert!(fields.iter().all(|field| ENRICHMENT_FIELDS.contains(&field.as_str())));
}
#[test]
fn test_osti_replay_changes_nothing() {
    let (once, _) = activity(json!({})).with_osti_project(project(json!({}))).unwrap();
    let (twice, conflicts) = once.with_osti_project(project(json!({}))).unwrap();
    assert_eq!(meta(&twice), meta(&once));
    assert!(conflicts.is_empty());
}
#[test]
fn test_osti_selects_only_the_requested_doi() {
    let other = project(json!({"code_id": 7, "doi": "10.1234/other-survey"}));
    let unnamed = project(json!({"code_id": 8, "doi": null}));
    let matching = project(json!({"doi": "https://doi.org/10.1234/RIVER-SURVEY"}));
    let requested = activity(json!({}));
    let select = |projects: Vec<osti::Project>| {
        requested
            .select_osti(osti::SearchResults::Projects(projects))
            .map(|project| project.code_id)
    };
    assert_eq!(select(vec![other.clone(), unnamed.clone(), matching]), Some(42));
    assert_eq!(select(vec![other, unnamed.clone()]), None);
    let unidentified = activity(json!({"pid": []}));
    assert!(unidentified.select_osti(osti::SearchResults::Projects(vec![unnamed])).is_none());
}
