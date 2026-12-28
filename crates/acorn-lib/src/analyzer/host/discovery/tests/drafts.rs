use super::*;
use serde_json::{json, Value};

#[test]
fn test_drafts_are_opt_in_and_group_project_identities() {
    let records = Records::from(vec![SourceDocument::init()
        .content("doi:10.1234/example doi:10.1234/example https://orcid.org/0000-0002-1825-0097 https://ror.org/01qz5mb56")
        .source("fixture.txt")
        .format("text")
        .build()]);
    let report = Report::new(&[], records, 1);
    let ordinary = serde_json::to_value(&report).unwrap();
    assert!(ordinary.get("drafts").is_none());
    let reviewed = serde_json::to_value(report.with_drafts(VocabularyFuzzyMode::Strict, None)).unwrap();
    let drafts = reviewed["drafts"].as_array().unwrap();
    assert_eq!(drafts.len(), 1);
    assert_eq!(drafts[0]["data"]["meta"]["pid"], json!(["10.1234/example"]));
    assert!(drafts[0]["identities"]
        .as_array()
        .unwrap()
        .iter()
        .any(|value| value.as_str().unwrap().contains("10.1234/example")));
    assert!(!drafts[0]["provenance"].as_array().unwrap().is_empty());
    assert_eq!(reviewed["discoveries"], ordinary["discoveries"]);
    assert!(reviewed.get("candidates").is_none());
}
#[test]
fn test_remote_drafts_preserve_project_fields_and_exclude_people() {
    let remote: RemoteSearchResponse = serde_json::from_value(json!({
        "provider":"osti","total":2,"offset":0,"has_more":false,"matches":[
            {"entity":"project","identifier":"42","title":"Research software","pid":"10.1234/example","url":"https://example.org/project","metadata":{},"description":"Source description","technology":["rust"]},
            {"entity":"person","identifier":"person-1","title":"Contributor","metadata":{}}
        ]
    })).unwrap();
    let report = Report::new(&[], Records::default(), 1)
        .with_remote(vec![remote])
        .with_drafts(VocabularyFuzzyMode::Strict, Some("https://ror.org/01qz5mb56"));
    let value: Value = serde_json::from_str(&report.serialize(OutputFormat::Json).unwrap()).unwrap();
    let drafts = value["drafts"].as_array().unwrap();
    assert_eq!(drafts.len(), 1);
    assert_eq!(drafts[0]["data"]["title"], "Research software");
    assert_eq!(drafts[0]["data"]["notes"], "Source description");
    assert_eq!(drafts[0]["data"]["meta"]["technology"], json!(["rust"]));
    assert_eq!(drafts[0]["data"]["meta"]["organizations"], json!(["https://ror.org/01qz5mb56"]));
    assert!(value.get("candidates").is_none());
}
