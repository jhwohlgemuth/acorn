use super::error::ErrorKind;
use super::fair::{indicator, FairCounts, FairEvidence, FairEvidenceItem, FairIndicatorId, FairPrinciple, FairPriority, FairState};
use super::vale::ValeOutputItem;
use super::{Check, CheckBatch, CheckCategory, CheckSeverity, CheckSummary, Finding, StandardCheckCapabilities};
use crate::StandardCrosswalk;
use acorn_core::util::MimeType;
use acorn_core::validation::ValidationError;
use acorn_core::{Noul, Severity};
use acorn_schema::codec::DocumentCodec;
use acorn_schema::standard::{dublin_core::DublinCoreDocument, Standard};
use acorn_schema::validation::{Validate, ValidationReport};
use acorn_schema::{standard::dcat, standard::rads::ResearchActivity, OneOrMany, OneOrManyCodec};
use alloc::string::{String, ToString};
use alloc::{vec, vec::Vec};

fn batch(messages: &[&str]) -> CheckBatch {
    messages
        .iter()
        .map(|message| check_ok!(CheckCategory::Quality, message: (*message).to_string()))
        .collect()
}
fn fair_fixture(content: &str) -> Vec<Finding> {
    let value = serde_json::from_str(content).expect("valid FAIR fixture JSON");
    FairEvidence::from_value("fixture", "DCAT 3", &value)
        .assess()
        .into_iter()
        .map(Finding::from)
        .collect()
}
fn messages(checks: &CheckBatch) -> Vec<String> {
    checks.iter().map(|check| check.message.clone()).collect()
}

#[test]
fn test_acre_standard_serializes_to_machine_identifier() {
    assert_eq!(
        serde_json::to_value(Standard::ApplicationConfigurationResearchEnablement).expect("serialize ACRE standard"),
        "application-configuration-research-enablement"
    );
}
#[test]
fn test_check_batch_collection_flattens_in_insertion_order() {
    let checks = [batch(&["first", "second"]), batch(&["third"])].into_iter().collect::<CheckBatch>();
    assert_eq!(messages(&checks), vec!["first", "second", "third"]);
}
#[test]
fn test_check_batch_combine_is_associative_and_ordered() {
    let first = batch(&["first"]);
    let second = batch(&["second"]);
    let third = batch(&["third"]);
    let left = first.clone().combine(second.clone()).combine(third.clone());
    let right = first.combine(second.combine(third));
    assert_eq!(messages(&left), vec!["first", "second", "third"]);
    assert_eq!(messages(&left), messages(&right));
}
#[test]
fn test_check_batch_empty_is_identity_on_both_sides() {
    let checks = batch(&["first", "second"]);
    assert_eq!(messages(&checks.clone().combine(CheckBatch::empty())), messages(&checks));
    assert_eq!(messages(&CheckBatch::empty().combine(checks.clone())), messages(&checks));
}
#[test]
fn test_check_batch_iterates_and_round_trips_explicitly() {
    let checks = batch(&["first", "second"]);
    let borrowed = (&checks).into_iter().map(|check| check.message.as_str()).collect::<Vec<_>>();
    assert_eq!(borrowed, vec!["first", "second"]);
    let owned = checks.clone().into_iter().map(|check| check.message).collect::<Vec<_>>();
    assert_eq!(owned, vec!["first", "second"]);
    let vector: Vec<Check> = checks.clone().into();
    let round_trip = CheckBatch::from(vector);
    assert_eq!(messages(&round_trip), messages(&checks));
    assert_eq!(round_trip.len(), 2);
    assert!(!round_trip.is_empty());
    assert!(CheckBatch::empty().is_empty());
    assert_eq!(CheckBatch::single(check_ok!(CheckCategory::Quality)).len(), 1);
}
#[test]
fn test_check_capabilities_limit_oci_to_schema_and_quality() {
    assert!(Standard::Oci.supports_check(&CheckCategory::Schema));
    assert!(Standard::Czml.supports_check(&CheckCategory::Schema));
    assert!(!Standard::Czml.supports_check(&CheckCategory::Link));
    assert!(!Standard::Czml.supports_check(&CheckCategory::Fair));
    assert!(Standard::Oci.supports_check(&CheckCategory::Quality));
    assert!(!Standard::Oci.supports_check(&CheckCategory::Link));
    assert!(!Standard::Oci.supports_check(&CheckCategory::Prose));
}
#[test]
fn test_check_severity_from_portable_severity_keeps_every_level() {
    let mapped: Vec<CheckSeverity> = [Severity::Error, Severity::Warning, Severity::Info]
        .into_iter()
        .map(CheckSeverity::from)
        .collect();
    assert_eq!(mapped, [CheckSeverity::Error, CheckSeverity::Warning, CheckSeverity::Info]);
    let names: Vec<String> = mapped.iter().map(ToString::to_string).collect();
    assert_eq!(names, ["error", "warning", "info"]);
}
#[test]
fn test_check_summary_combine_is_associative() {
    let first = CheckSummary {
        schema: 1,
        ..CheckSummary::zero()
    };
    let second = CheckSummary {
        prose: 2,
        ..CheckSummary::zero()
    };
    let third = CheckSummary {
        crosswalk: 3,
        ..CheckSummary::zero()
    };
    assert_eq!(first.combine(second).combine(third), first.combine(second.combine(third)));
}
#[test]
fn test_check_summary_counts_every_category_and_multi_issue_checks() {
    let mut validation = ValidationReport::new();
    validation.add("title", ValidationError::new("length"));
    validation.add("contact.email", ValidationError::new("email"));
    let vale_item = serde_json::from_value::<ValeOutputItem>(serde_json::json!({
        "Action": { "Name": "replace", "Params": null },
        "Check": "Vale.Spelling",
        "Description": "",
        "Line": 1,
        "Link": "",
        "Message": "Prose issue",
        "Severity": "error",
        "Span": [1, 3],
        "Match": "bad"
    }))
    .expect("deserialize Vale fixture");
    let checks = CheckBatch::from(vec![
        check_err!(CheckCategory::Schema, errors: ErrorKind::Validator(validation)),
        check_err!(CheckCategory::Link),
        check_err!(CheckCategory::Prose, errors: ErrorKind::Vale(vec![vale_item.clone(), vale_item])),
        check_err!(CheckCategory::Quality),
        check_err!(CheckCategory::Compute),
        check_err!(CheckCategory::Readability),
        check_err!(CheckCategory::Crosswalk),
    ]);
    assert_eq!(
        CheckSummary::from(checks),
        CheckSummary {
            compute: 1,
            fair: 0,
            schema: 2,
            link: 1,
            prose: 2,
            quality: 1,
            readability: 1,
            crosswalk: 1,
        }
    );
}
#[test]
fn test_check_summary_zero_is_identity_on_both_sides() {
    let summary = CheckSummary {
        compute: 8,
        fair: 7,
        schema: 1,
        link: 2,
        prose: 3,
        quality: 4,
        readability: 5,
        crosswalk: 6,
    };
    assert_eq!(summary.combine(CheckSummary::zero()), summary);
    assert_eq!(CheckSummary::zero().combine(summary), summary);
}
#[test]
fn test_ckan_crosswalk_matches_golden_fixtures() {
    let fixtures = [
        (
            include_str!("../../../../tests/fixtures/schema/ckan/0sbdv-gh024.json"),
            include_str!("../../../../tests/fixtures/schema/dcat/0sbdv-gh024.json"),
        ),
        (
            include_str!("../../../../tests/fixtures/schema/ckan/6rpmk-n3x82.json"),
            include_str!("../../../../tests/fixtures/schema/dcat/6rpmk-n3x82.json"),
        ),
        (
            include_str!("../../../../tests/fixtures/schema/ckan/j5xbm-d7v43.json"),
            include_str!("../../../../tests/fixtures/schema/dcat/j5xbm-d7v43.json"),
        ),
        (
            include_str!("../../../../tests/fixtures/schema/ckan/resources.json"),
            include_str!("../../../../tests/fixtures/schema/dcat/resources.json"),
        ),
    ];
    fixtures.into_iter().for_each(|(source, expected)| {
        let output = Standard::Ckan
            .crosswalk(source, MimeType::Json, Standard::Dcat, MimeType::Json)
            .expect("CKAN fixture should crosswalk");
        let actual: serde_json::Value = serde_json::from_str(&output).expect("crosswalk output should be JSON");
        let expected: serde_json::Value = serde_json::from_str(expected).expect("golden DCAT fixture should be JSON");
        assert_eq!(actual, expected);
        let dataset: dcat::Dataset = serde_json::from_value(actual).expect("output should be a DCAT dataset");
        assert!(dataset.validate().is_ok());
    });
}
#[test]
fn test_ckan_crosswalk_reports_losses() {
    let source = include_str!("../../../../tests/fixtures/schema/ckan/0sbdv-gh024.json");
    let conversion = Standard::Ckan
        .crosswalk_with_warnings(source, MimeType::Json, Standard::Dcat, MimeType::Json)
        .expect("CKAN fixture should crosswalk");
    assert!(conversion.warnings().iter().any(|warning| warning.field == "metadata_created"));
    assert!(conversion.warnings().iter().any(|warning| warning.field == "metadata_modified"));
    assert!(conversion.warnings().iter().any(|warning| warning.field == "notes"));
    assert!(conversion.warnings().iter().any(|warning| warning.field == "url"));
    let resources = include_str!("../../../../tests/fixtures/schema/ckan/resources.json");
    let conversion = Standard::Ckan
        .crosswalk_with_warnings(resources, MimeType::Json, Standard::Dcat, MimeType::Json)
        .expect("CKAN resource fixture should crosswalk");
    assert!(conversion.warnings().iter().any(|warning| warning.field == "resources[1].url"));
    assert!(conversion.warnings().iter().any(|warning| warning.field == "resources[2].url"));
    assert!(conversion.warnings().iter().any(|warning| warning.field == "extras.local-review-state"));
    assert!(conversion.warnings().iter().any(|warning| warning.field == "plugin_flag"));
}
#[test]
fn test_combined_batch_summaries_equal_flattened_summary() {
    let first = CheckBatch::from(vec![check_err!(CheckCategory::Schema), check_err!(CheckCategory::Link)]);
    let second = CheckBatch::from(vec![
        check_err!(CheckCategory::Prose, message: "issue"),
        check_err!(CheckCategory::Crosswalk),
    ]);
    let combined_summary = CheckSummary::from(&first).combine(CheckSummary::from(&second));
    assert_eq!(combined_summary, CheckSummary::from(first.combine(second)));
}
#[test]
fn test_czml_crosswalk_is_unsupported_in_both_directions() {
    let source = Standard::Czml.crosswalk("[]", MimeType::Json, Standard::ResearchActivityData, MimeType::Json);
    let target = Standard::ResearchActivityData.crosswalk("{}", MimeType::Json, Standard::Czml, MimeType::Json);
    assert!(source
        .expect_err("CZML source crosswalk")
        .to_string()
        .contains("Unsupported metadata crosswalk pair"));
    assert!(target
        .expect_err("CZML target crosswalk")
        .to_string()
        .contains("Unsupported metadata crosswalk pair"));
}
#[test]
fn test_dublin_core_crosswalk_round_trips_datacite_through_turtle() {
    let datacite = r#"{
        "id": "10.5072/example",
        "type": "dois",
        "attributes": {
            "doi": "10.5072/example",
            "titles": [{ "title": "A dataset" }],
            "creators": [{ "name": "Ada Lovelace" }],
            "publisher": { "name": "Example Publisher" },
            "publicationYear": 2024,
            "types": { "resourceTypeGeneral": "Dataset" }
        }
    }"#;
    let turtle = Standard::Datacite
        .crosswalk(datacite, MimeType::Json, Standard::DublinCore, MimeType::Turtle)
        .expect("DataCite to Dublin Core");
    assert!(DublinCoreDocument::decode(&turtle, &MimeType::Turtle).is_ok());
    let restored = Standard::DublinCore
        .crosswalk(&turtle, MimeType::Turtle, Standard::Datacite, MimeType::Json)
        .expect("Dublin Core to DataCite");
    let value: serde_json::Value = serde_json::from_str(&restored).expect("DataCite JSON");
    assert_eq!(value.get("id").and_then(serde_json::Value::as_str), Some("10.5072/example"));
    assert_eq!(
        value.pointer("/attributes/titles/0/title").and_then(serde_json::Value::as_str),
        Some("A dataset")
    );
}
#[test]
fn test_fair_counts_report_support_and_coverage() {
    let counts = FairCounts {
        indeterminate: 2,
        not_applicable: 1,
        supported: 3,
        unsupported: 1,
    };
    assert_eq!(counts.support(), Noul::new(0.75).ok());
    assert_eq!(counts.coverage(), Noul::new(4.0 / 6.0).ok());
    assert_eq!(FairCounts::default().support(), None);
    assert_eq!(FairCounts::default().coverage(), None);
}
#[test]
fn test_fair_evidence_normalizes_and_assesses_serialized_metadata() {
    let value = serde_json::json!({
        "id": "10.1234/example",
        "attributes": {
            "titles": [{"title": "Example"}],
            "descriptions": [{"description": "Description"}],
            "creators": [{"name": "Researcher"}],
            "publisher": "Repository",
            "subjects": [{"subject": "science", "schemeURI": "https://example.org/vocab"}],
            "url": "https://example.org/data",
            "rightsList": [{"rightsIdentifier": "CC-BY-4.0"}],
            "formats": ["text/csv"]
        }
    });
    let findings = FairEvidence::from_value("10.1234/example", "DataCite 4.7", &value).assess();
    assert_eq!(findings.len(), 41);
    assert!(findings
        .iter()
        .any(|finding| finding.indicator.id == FairIndicatorId::RdaF2_01M && finding.state.is_supported()));
    assert!(findings
        .iter()
        .any(|finding| finding.indicator.id == FairIndicatorId::RdaA2_01M && finding.state.is_indeterminate()));
    assert!(findings
        .iter()
        .any(|finding| finding.indicator.id == FairIndicatorId::RdaA1_03D && finding.state.is_indeterminate()));
}
#[test]
fn test_fair_fixture_pair_covers_findings_and_fixed_metadata() {
    let findings = fair_fixture(include_str!("../../../../tests/fixtures/analyzer/fair/metadata-findings.json"));
    let actionable = findings
        .iter()
        .filter(|finding| !finding.success && finding.fair.as_ref().is_none_or(|fair| fair.target_uri.is_none()));
    assert!(actionable.count() >= 10);
    assert!(findings.iter().any(|finding| finding.severity == CheckSeverity::Info));
    assert!(findings.iter().any(|finding| finding.severity == CheckSeverity::Suggestion));

    let fixed = fair_fixture(include_str!("../../../../tests/fixtures/analyzer/fair/metadata-fixed.json"));
    let unresolved = fixed
        .iter()
        .filter(|finding| finding.fair.as_ref().is_none_or(|fair| fair.target_uri.is_none()))
        .filter(|finding| !finding.success)
        .map(|finding| finding.rule_id.clone())
        .collect::<Vec<_>>();
    assert!(unresolved.is_empty(), "fixed fixture has unresolved FAIR findings: {unresolved:?}");
}
#[test]
fn test_fair_identifier_checks_reject_non_pids() {
    ["https://example.org/data", "uuid:123e4567-e89b-12d3-a456-426614174000"]
        .into_iter()
        .for_each(|value| {
            let findings = FairEvidence {
                data_identifier: Some(FairEvidenceItem {
                    locator: "$.identifier".to_string(),
                    value: value.to_string(),
                }),
                resource: value.to_string(),
                ..FairEvidence::default()
            }
            .assess();
            [FairIndicatorId::RdaF1_01D, FairIndicatorId::RdaF1_02D].into_iter().for_each(|id| {
                assert!(findings
                    .iter()
                    .find(|finding| finding.indicator.id == id)
                    .is_some_and(|finding| finding.state.is_indeterminate()));
            });
        });
}
#[test]
fn test_fair_identifier_prefers_the_persistent_one_of_an_activity() {
    for (pid, expected) in [
        (serde_json::json!(["10.5072/example"]), "10.5072/example"),
        (
            serde_json::json!([{"scheme":"DOI", "schemeUri":"https://doi.org", "value":"10.5072/example"}]),
            "10.5072/example",
        ),
        (serde_json::json!([]), "jade-hare-observatory"),
    ] {
        let value = serde_json::json!({"meta":{"identifier":"jade-hare-observatory", "pid":pid}, "title":"Example"});
        let evidence = FairEvidence::from_value("fixture", "RADS", &value);
        let item = evidence.data_identifier.as_ref().map(|item| item.value.as_str());
        assert_eq!(item, Some(expected));
        let findings = evidence.assess();
        let persistent = findings
            .iter()
            .filter(|finding| matches!(finding.indicator.id, FairIndicatorId::RdaF1_01D | FairIndicatorId::RdaF1_02D));
        let supported = persistent.filter(|finding| finding.state == FairState::Supported).count();
        assert_eq!(supported, if expected.starts_with("10.") { 2 } else { 0 });
    }
}
#[test]
fn test_fair_indicator_uri_selection_uses_evidence_kind() {
    let evidence = FairEvidence {
        direct_uri: Some(FairEvidenceItem {
            locator: "$.downloadURL".to_string(),
            value: "https://example.org/data".to_string(),
        }),
        metadata_identifier: Some(FairEvidenceItem {
            locator: "$.metadataIdentifier".to_string(),
            value: "https://example.org/metadata".to_string(),
        }),
        ..FairEvidence::default()
    };
    assert_eq!(
        FairIndicatorId::RdaA1_02M.uri_from(&evidence).as_deref(),
        Some("https://example.org/metadata")
    );
    assert_eq!(
        FairIndicatorId::RdaA1_05D.uri_from(&evidence).as_deref(),
        Some("https://example.org/data")
    );
    assert_eq!(FairIndicatorId::RdaF1_01D.uri_from(&evidence), None);
}
#[test]
fn test_fair_protocol_checks_use_scheme_parsing() {
    [
        ("https://example.org/data", FairState::Supported),
        ("httpsish://example.org/data", FairState::Indeterminate),
    ]
    .into_iter()
    .for_each(|(value, expected)| {
        let finding = FairEvidence {
            access_uri: Some(FairEvidenceItem {
                locator: "$.url".to_string(),
                value: value.to_string(),
            }),
            ..FairEvidence::default()
        }
        .assess()
        .into_iter()
        .find(|finding| finding.indicator.id == FairIndicatorId::RdaA1_04D)
        .expect("registry contains RDA-A1-04D");
        assert_eq!(finding.state, expected);
    });
}
#[test]
fn test_fair_registry_has_expected_principles_and_priorities() {
    let indicators = indicator();
    assert_eq!(indicators.len(), 41);
    assert_eq!(indicators.iter().filter(|value| value.principle == FairPrinciple::Findable).count(), 7);
    assert_eq!(indicators.iter().filter(|value| value.principle == FairPrinciple::Accessible).count(), 12);
    assert_eq!(
        indicators.iter().filter(|value| value.principle == FairPrinciple::Interoperable).count(),
        12
    );
    assert_eq!(indicators.iter().filter(|value| value.principle == FairPrinciple::Reusable).count(), 10);
    assert_eq!(indicators.iter().filter(|value| value.priority == FairPriority::Essential).count(), 20);
    assert_eq!(indicators.iter().filter(|value| value.priority == FairPriority::Important).count(), 14);
    assert_eq!(indicators.iter().filter(|value| value.priority == FairPriority::Useful).count(), 7);
    assert_eq!(indicators.first().map(|value| value.indicator.as_str()), Some("F1"));
}
#[test]
fn test_json_lines_crosswalk_conversion_failures_include_record_index_and_line() {
    let content = "{\"identifier\":\"https://doi.org/10.5072/one\"}\n{\"title\":\"Missing identifier\"}\n";
    let error = Standard::Dcat
        .crosswalk(content, MimeType::JsonLines, Standard::Datacite, MimeType::JsonLines)
        .expect_err("the second DCAT record should fail conversion");
    let message = error.to_string();
    assert!(message.contains("index 1"), "unexpected error: {message}");
    assert!(message.contains("line 2"), "unexpected error: {message}");
}
#[test]
fn test_json_lines_crosswalk_preserves_order_and_cardinality() {
    let content = concat!(
        "{\"id\":\"10.5072/one\",\"type\":\"dois\",\"attributes\":{\"doi\":\"10.5072/one\"}}\n",
        "{\"id\":\"10.5072/two\",\"type\":\"dois\",\"attributes\":{\"doi\":\"10.5072/two\"}}\n",
    );
    let output = Standard::Datacite
        .crosswalk(content, MimeType::JsonLines, Standard::Datacite, MimeType::JsonLines)
        .expect("identity crosswalk should succeed");
    let records = OneOrMany::<serde_json::Value>::parse(&output, MimeType::JsonLines).expect("output should be valid JSON Lines");
    let identifiers = records
        .into_vec()
        .into_iter()
        .filter_map(|record| record.get("id").and_then(serde_json::Value::as_str).map(ToString::to_string))
        .collect::<Vec<_>>();
    assert_eq!(identifiers, vec!["10.5072/one", "10.5072/two"]);
    assert!(output.ends_with('\n'));
}
#[test]
fn test_json_lines_crosswalk_warnings_include_record_index_and_line() {
    let content = concat!(
        "{\"id\":\"10.5072/one\",\"type\":\"dois\",\"attributes\":{\"doi\":\"10.5072/one\"}}\n",
        "{\"id\":\"10.5072/two\",\"type\":\"dois\",\"attributes\":{\"doi\":\"10.5072/two\"}}\n",
    );
    let conversion = Standard::Datacite
        .crosswalk_with_warnings(content, MimeType::JsonLines, Standard::Dcat, MimeType::JsonLines)
        .expect("DataCite JSON Lines should crosswalk to DCAT");
    assert!(conversion
        .warnings()
        .iter()
        .any(|warning| warning.field.starts_with("record[0].line[1].")));
    assert!(conversion
        .warnings()
        .iter()
        .any(|warning| warning.field.starts_with("record[1].line[2].")));
}
#[test]
fn test_minimum_valid_rad_fixture_validates() {
    let activity = eserde::json::from_str::<ResearchActivity>(include_str!("../../../../tests/fixtures/analyzer/fair/metadata-minimal-rad.json"))
        .expect("minimum RAD fixture deserializes");
    assert!(activity.validate().is_ok());
}
