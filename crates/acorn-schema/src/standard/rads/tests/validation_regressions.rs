use crate::codec::DocumentCodec;
use crate::standard::rads::{ResearchActivity, StructuredRights};
use crate::validation::Validate;
use acorn_core::util::MimeType;
use serde_json::{json, Value};

fn baseline() -> Value {
    let activity: ResearchActivity = serde_json::from_str(include_str!("../../../../../../tests/fixtures/data/valid_project/index.json")).unwrap();
    serde_json::to_value(activity).unwrap()
}
fn replace(pointer: &str, value: Value) -> ResearchActivity {
    let mut document = baseline();
    let (parent, key) = pointer.rsplit_once('/').unwrap();
    document.pointer_mut(parent).unwrap()[key] = value;
    serde_json::from_value(document).unwrap()
}

#[test]
fn test_aspect_rejects_blank_license_and_unknown_fields() {
    for kind in ["Real", "Synthetic"] {
        let data = json!({kind:{"license":" "}});
        let report = replace("/aspect", json!({"data":[data]})).validate().unwrap_err();
        assert!(report.iter().any(|issue| issue.path == format!("aspect.data[0].{kind}.license")));
        let mut document = baseline();
        document["aspect"] = json!({"data":[{kind:{"unexpected":true}}]});
        assert!(ResearchActivity::decode(&document.to_string(), &MimeType::Json).is_err());
        assert!(replace("/aspect", json!({"data":[{kind:{"license":"MIT"}}]})).validate().is_ok());
    }
}
#[test]
fn test_computation_ports_validate_nested_data() {
    for direction in ["inputs", "outputs"] {
        let activity = replace(
            "/aspect",
            json!({"computation":[{
                "identifier":"00000000-0000-4000-8000-000000000001", "stages":[{
                    "identifier":"00000000-0000-4000-8000-000000000002", "operation":"classical",
                    direction:[{"name":"00000000-0000-4000-8000-000000000003", "data":{"Real":{"license":" "}}}]
                }]
            }]}),
        );
        let report = activity.validate().unwrap_err();
        assert!(
            report
                .iter()
                .any(|issue| issue.path == format!("aspect.computation[0].stages[0].{direction}[0].data.Real.license")),
            "{report:?}"
        );
    }
}
#[test]
fn test_contact_collections_and_awards_reject_blank_text() {
    for (pointer, value, path) in [
        ("/contact/givenName", json!(" "), "contact.givenName"),
        ("/contact/familyName", json!(" "), "contact.familyName"),
        ("/contact/jobTitle", json!(" "), "contact.jobTitle"),
        ("/contact/organization", json!(" "), "contact.organization"),
        ("/sections/achievement", json!([" "]), "sections.achievement[0]"),
        ("/sections/approach", json!([" "]), "sections.approach[0]"),
        ("/sections/capabilities", json!([" "]), "sections.capabilities[0]"),
        ("/sections/impact", json!([" "]), "sections.impact[0]"),
        ("/sections/research/areas", json!([" "]), "sections.research.areas[0]"),
        (
            "/meta/outputs/0/funding/0/awards/0/identifier",
            json!(" "),
            "meta.outputs[0].funding[0].awards[0].identifier",
        ),
        ("/meta/spatial", json!([{"id":"", "place":[]}]), "meta.spatial[0].id"),
    ] {
        let report = replace(pointer, value).validate().unwrap_err();
        assert!(report.iter().any(|issue| issue.path == path), "{pointer}: {report:?}");
    }
}
#[test]
fn test_dated_roles_compare_instants() {
    for (start, end, valid) in [
        ("2026-01-02T00:00:00Z", "2026-01-01T00:00:00Z", false),
        ("2026-01-01T00:00:00Z", "2026-01-01T00:00:00Z", true),
        ("2026-01-01T02:00:00+02:00", "2026-01-01T01:00:00Z", true),
        ("2026-01-01T01:00:00Z", "2026-01-01T02:00:00+02:00", false),
    ] {
        let identifier = json!({"value":"https://ror.org/01qz5mb56", "scheme":"ROR"});
        for (field, role_key) in [("organizations", "organization"), ("contributors", "agent")] {
            let role = json!({role_key:identifier.clone(), "startDate":start, "endDate":end});
            let mut agent = json!({"name":"Agent", "identifiers":[], "roles":[role]});
            if field == "contributors" {
                agent["affiliations"] = json!([]);
            }
            let activity = replace(&format!("/meta/{field}"), json!([agent]));
            assert_eq!(activity.validate().is_ok(), valid, "{field}: {start}–{end}");
        }
    }
}
#[test]
fn test_decode_rejects_duplicate_fields_and_trailing_content() {
    let document = baseline().to_string();
    let duplicate = document.replacen('{', "{\"title\":\"Duplicate title\",", 1);
    assert!(ResearchActivity::decode(&duplicate, &MimeType::Json).is_err());
    assert!(ResearchActivity::decode(&format!("{document} {{}}"), &MimeType::Json).is_err());
}
#[test]
fn test_decode_reports_real_errors_without_missing_optional_fields() {
    let mut document = baseline();
    document["unexpected"] = json!(true);
    let errors = ResearchActivity::decode(&document.to_string(), &MimeType::Json).unwrap_err();
    assert_eq!(errors.len(), 1, "{errors:?}");
    assert_eq!(errors[0].path.as_deref(), Some("unexpected"));
    let mut document = baseline();
    document["title"] = json!(42);
    document["meta"]["identifier"] = json!(false);
    let errors = ResearchActivity::decode(&document.to_string(), &MimeType::Json).unwrap_err();
    for path in ["title", "meta.identifier"] {
        assert!(errors.iter().any(|error| error.path.as_deref() == Some(path)), "{errors:?}");
    }
    assert!(errors.iter().all(|error| !error.message.contains("missing field")), "{errors:?}");
}
#[test]
fn test_detail_fields_are_optional() {
    for (pointer, value) in [
        ("/meta/contributors", json!([{"name":"Doe, Jane"}])),
        (
            "/meta/contributors",
            json!([{"name":"Doe, Jane", "identifiers":[{"value":"https://orcid.org/0000-0002-1825-0097", "scheme":"ORCID"}]}]),
        ),
        ("/meta/organizations", json!([{"name":"Example University"}])),
        (
            "/meta/organizations",
            json!([{"name":"Oak Ridge National Laboratory", "identifiers":[{"value":"https://ror.org/01qz5mb56", "scheme":"ROR"}]}]),
        ),
        ("/meta/spatial", json!([{"id":"geo:35.9312,-84.3101"}])),
    ] {
        assert!(replace(pointer, value.clone()).validate().is_ok(), "{pointer}: {value}");
    }
}
#[test]
fn test_entry_errors_do_not_hide_later_errors() {
    let mut document = baseline();
    document["meta"]["rights"] = json!(["open", {"rightsIdentifer":"MIT", "extra":[{"nested":[1, 2]}]}, "MIT", {"rightsUri":4}]);
    document["meta"]["websites"] = json!(42);
    document["title"] = json!(42);
    let errors = ResearchActivity::decode(&document.to_string(), &MimeType::Json).unwrap_err();
    let paths = errors.iter().filter_map(|error| error.path.as_deref()).collect::<Vec<_>>();
    assert_eq!(errors.len(), 3, "{errors:?}");
    for path in ["meta.rights[1]", "meta.websites", "title"] {
        assert!(paths.contains(&path), "{path}: {errors:?}");
    }
}
#[test]
fn test_entry_errors_name_the_position_and_key() {
    for field in [
        "contributors",
        "funders",
        "keywords",
        "languages",
        "organizations",
        "related",
        "rights",
        "spatial",
    ] {
        for (value, path, message) in [
            (
                json!(["plain", {"mispelled":true}]),
                format!("meta.{field}[1]"),
                "unknown field `mispelled`",
            ),
            (
                json!(["plain", 42]),
                format!("meta.{field}[1]"),
                "invalid type: integer `42`, expected text or an object",
            ),
            (json!({"mispelled":true}), format!("meta.{field}"), "unknown field `mispelled`"),
            (json!(42), format!("meta.{field}"), "expected text, an object, or a list of them"),
        ] {
            let mut document = baseline();
            document["meta"][field] = value;
            let json = ResearchActivity::decode(&document.to_string(), &MimeType::Json).unwrap_err();
            assert_eq!(json.len(), 1, "{json:?}");
            assert_eq!(json[0].path.as_deref(), Some(path.as_str()), "{json:?}");
            assert!(json[0].message.contains(message), "{json:?}");
            let yaml = ResearchActivity::decode(&serde_norway::to_string(&document).unwrap(), &MimeType::Yaml).unwrap_err();
            assert!(yaml[0].message.contains(message) && yaml[0].message.contains(&path), "{yaml:?}");
            assert!(yaml[0].message.contains("line "), "{yaml:?}");
        }
        for value in [json!("plain"), json!(["plain"]), json!(null)] {
            let mut document = baseline();
            document["meta"][field] = value;
            assert!(ResearchActivity::decode(&document.to_string(), &MimeType::Json).is_ok(), "{field}");
        }
    }
    let mut document = baseline();
    document["meta"]["rights"] = json!(["open", {"rightsUri":42}]);
    let errors = ResearchActivity::decode(&document.to_string(), &MimeType::Json).unwrap_err();
    assert!(errors[0].message.starts_with("rightsUri: invalid type"), "{errors:?}");
    let duplicate = document
        .to_string()
        .replace("{\"rightsUri\":42}", "{\"access\":\"open\",\"access\":\"open\"}");
    let errors = ResearchActivity::decode(&duplicate, &MimeType::Json).unwrap_err();
    assert_eq!((errors.len(), errors[0].path.as_deref()), (1, Some("meta.rights[1]")), "{errors:?}");
    let nested = "meta:\n  identifier: example\n  rights:\n    - open\n    - rights: [{a: 1, a: 2}, 3]\n    - MIT\ntitle: Example\n";
    assert!(ResearchActivity::decode(nested, &MimeType::Yaml).is_err());
}
#[test]
fn test_geographic_bounds_allow_antimeridian_but_not_reversed_latitudes() {
    for (south, north, valid) in [(50, 20, false), (20, 50, true), (20, 20, true)] {
        let activity = replace(
            "/meta/outputs/0/geoLocations",
            json!([{"geoLocationBox":{
                "westBoundLongitude":170, "eastBoundLongitude":-170, "southBoundLatitude":south, "northBoundLatitude":north
            }}]),
        );
        assert_eq!(activity.validate().is_ok(), valid);
    }
}
#[test]
fn test_identifiers_are_unique_in_their_scope() {
    let platform = json!({"identifier":"platform", "name":"Platform", "resources":["CPU"]});
    let environment = json!({"identifier":"environment", "name":"Environment", "platforms":[platform.clone()]});
    let computation = json!({"identifier":"00000000-0000-4000-8000-000000000001", "stages":[{
        "identifier":"00000000-0000-4000-8000-000000000002", "operation":"classical"
    }]});
    for (pointer, value, path) in [
        (
            "/meta/infrastructure",
            json!([environment.clone(), environment.clone()]),
            "meta.infrastructure.environments[1].identifier",
        ),
        (
            "/meta/infrastructure",
            json!([{"identifier":"env", "name":"Env", "platforms":[platform.clone(),platform]}]),
            "meta.infrastructure.environments[0].platforms[1].identifier",
        ),
        (
            "/aspect",
            json!({"computation":[computation.clone(),computation]}),
            "aspect.computation[1].identifier",
        ),
    ] {
        let report = replace(pointer, value).validate().unwrap_err();
        assert!(
            report.iter().any(|issue| issue.path == path && issue.error.code == "duplicate"),
            "{report:?}"
        );
    }
    let mut other = environment.clone();
    other["identifier"] = json!("other-environment");
    assert!(replace("/meta/infrastructure", json!([environment, other])).validate().is_ok());
}
#[test]
fn test_infrastructure_holds_hardware_environments_or_both() {
    let environment = json!({"identifier":"cluster", "name":"Cluster", "platforms":[{"identifier":"node", "name":"Node", "resources":["CPU"]}]});
    let written = |value: Value| {
        let activity = replace("/meta/infrastructure", value);
        assert!(activity.validate().is_ok());
        let counts = (activity.meta.requirements().len(), activity.meta.environments().len());
        let first = serde_json::to_value(&activity).unwrap()["meta"]["infrastructure"].clone();
        let second = serde_json::to_value(replace("/meta/infrastructure", first.clone())).unwrap();
        assert_eq!(second["meta"]["infrastructure"], first);
        (counts, first)
    };
    for (value, counts) in [
        (json!("GPU"), (1, 0)),
        (json!(["CPU", {"GPU":{"count":4}}, "custom-chip"]), (3, 0)),
        (environment.clone(), (0, 1)),
        (json!([environment]), (0, 1)),
        (json!({"requires":"CPU", "environments":environment}), (1, 1)),
        (json!({"requires":["CPU", "GPU"]}), (2, 0)),
        (json!([]), (0, 0)),
    ] {
        assert_eq!(written(value.clone()).0, counts, "{value}");
    }
    let text = json!(["CPU", "Quantum", "custom-chip"]);
    assert_eq!(written(text.clone()).1, text);
    assert_eq!(written(json!({"requires":text})).1, text);
    let both = written(json!({"requires":["CPU"], "environments":[environment]})).1;
    assert_eq!(both["requires"], json!(["CPU"]));
    assert_eq!(both["environments"][0]["identifier"], "cluster");
    for (value, message) in [
        (json!(["CPU", environment]), "use `requires` and `environments` for both"),
        (json!({"requires":[environment]}), "requires: list hardware here"),
        (json!({"environments":["CPU"]}), "environments: list environments here"),
        (json!({"requires":["CPU"], "enviroments":[]}), "unknown field `enviroments`"),
        (json!({"requires":["CPU", 4]}), "requires[1]"),
        (json!([{"identifier":"cluster", "platforms":[]}]), "missing field `name`"),
    ] {
        let mut document = baseline();
        document["meta"]["infrastructure"] = value.clone();
        let error = ResearchActivity::decode(&document.to_string(), &MimeType::Json).unwrap_err();
        assert!(format!("{error:?}").contains(message), "{value}: {error:?}");
    }
    let mut document = baseline();
    document["meta"]["resources"] = json!(["CPU"]);
    assert!(ResearchActivity::decode(&document.to_string(), &MimeType::Json).is_err());
}
#[test]
fn test_language_codes_use_the_registry() {
    for (code, valid) in [
        ("eng", true),
        ("fra", true),
        ("jpn", true),
        ("ENG", true),
        ("sqi", true),
        ("und", true),
        ("qaa", false),
        ("!!!", false),
        ("zzz", false),
        ("en", false),
    ] {
        assert_eq!(replace("/meta/languages", json!([code])).validate().is_ok(), valid, "{code}");
    }
}
#[test]
fn test_logbook_entries_belong_to_the_containing_project() {
    for (project, valid) in [("valid-project", true), ("different-project", false)] {
        let activity = replace(
            "/logbook",
            json!({"entries":[{
                "identifier":"entry", "projectId":project, "timestamp":"2026-01-01T00:00:00Z",
                "category":"research", "state":"completed", "summary":"Research completed"
            }]}),
        );
        assert_eq!(activity.validate().is_ok(), valid, "{project}");
    }
}
#[test]
fn test_logbook_status_updates_belong_to_the_containing_project() {
    for (project, valid) in [("valid-project", true), ("different-project", false)] {
        let activity = replace(
            "/logbook",
            json!({"entries":[{
                "identifier":"status", "projectId":project, "timestamp":"2026-01-01T00:00:00Z",
                "range":{"left":"2025-12-01T00:00:00Z", "right":"2026-01-01T00:00:00Z"},
                "summary":"Research progressing", "significance":"Milestone delivered", "health":{"status":"on-track"}
            }]}),
        );
        assert_eq!(activity.validate().is_ok(), valid, "{project}");
    }
}
#[test]
fn test_organization_types_default_and_round_trip() {
    let authored = json!([
        "Example University",
        {"name":"Example Company", "identifiers":[{"value":"https://ror.org/01qz5mb56", "scheme":"ROR"}]},
        {"name":"Oak Ridge National Laboratory", "type":"ffrdc"},
    ]);
    let activity = replace("/meta/organizations", authored.clone());
    let types = activity
        .meta
        .organizations
        .iter()
        .flat_map(|values| values.iter().map(|value| value.organization_type.to_string()));
    assert_eq!(types.collect::<Vec<_>>(), ["organization", "organization", "FFRDC"]);
    assert_eq!(serde_json::to_value(&activity).unwrap()["meta"]["organizations"], authored);
    for name in [
        "agency",
        "center",
        "consortium",
        "directorate",
        "division",
        "facility",
        "ffrdc",
        "group",
        "institute",
        "office",
        "organization",
        "program",
    ] {
        assert!(
            replace("/meta/organizations", json!([{"name":"Example", "type":name}]))
                .validate()
                .is_ok(),
            "{name}"
        );
    }
    let mut document = baseline();
    document["meta"]["organizations"] = json!([{"name":"Example", "type":"universty"}]);
    let errors = ResearchActivity::decode(&document.to_string(), &MimeType::Json).unwrap_err();
    assert!(errors[0].message.starts_with("type: unknown variant `universty`"), "{errors:?}");
}
#[test]
fn test_prose_limits_count_characters() {
    for (pointer, limit) in [
        ("/sections/approach", 150),
        ("/sections/capabilities", 300),
        ("/sections/impact", 150),
        ("/sections/research/areas", 40),
    ] {
        assert!(replace(pointer, json!(["É".repeat(limit)])).validate().is_ok(), "{pointer}");
        assert!(replace(pointer, json!(["É".repeat(limit + 1)])).validate().is_err(), "{pointer}");
    }
    for (pointer, limit) in [("/title", 45), ("/subtitle", 75)] {
        assert!(replace(pointer, json!("É".repeat(limit))).validate().is_ok(), "{pointer}");
        assert!(replace(pointer, json!("É".repeat(limit + 1))).validate().is_err(), "{pointer}");
    }
}
#[test]
fn test_replaced_metadata_fields_are_unknown() {
    for field in ["access", "additionalType", "relatedResources", "spatialCoverage", "subjects"] {
        let mut document = baseline();
        document["meta"][field] = json!("facility");
        let errors = ResearchActivity::decode(&document.to_string(), &MimeType::Json).unwrap_err();
        assert!(
            errors.iter().any(|error| error.message.contains(&format!("unknown field `{field}`"))),
            "{field}: {errors:?}"
        );
    }
}
#[test]
fn test_rights_have_one_access_condition_and_embargoes_end() {
    for (rights, expected) in [
        (json!(["open", "MIT", "Copyright Example"]), None),
        (json!({"access":"embargoed", "embargoExpiry":"2027-06-30"}), None),
        (json!(["MIT", "open", {"rights":"Open", "access":"open"}]), Some("meta.rights[2].access")),
        (json!("embargoed"), Some("meta.rights[0].embargoExpiry")),
        (
            json!([{"access":"embargoed", "embargoExpiry":"next year"}]),
            Some("meta.rights[0].embargoExpiry"),
        ),
    ] {
        let report = replace("/meta/rights", rights.clone()).validate();
        let paths = report
            .err()
            .map(|report| report.iter().map(|issue| issue.path.clone()).collect::<Vec<_>>());
        assert_eq!(paths, expected.map(|path| vec![path.to_string()]), "{rights}");
    }
}
#[test]
fn test_rights_text_names_access_a_license_or_a_statement() {
    let rights = |text: &str| serde_json::to_value(StructuredRights::from(text.to_string())).unwrap();
    for (text, expected) in [
        ("open", json!({"access":"open"})),
        (" embargoed ", json!({"access":"embargoed"})),
        ("MIT", json!({"rightsIdentifier":"MIT"})),
        ("LicenseRef-Internal", json!({"rightsIdentifier":"LicenseRef-Internal"})),
        ("MIT OR Apache-2.0", json!({"rights":"MIT OR Apache-2.0"})),
        ("Copyright Example", json!({"rights":"Copyright Example"})),
    ] {
        assert_eq!(rights(text), expected, "{text}");
    }
}
#[test]
fn test_text_entries_are_written_back_as_text() {
    for (pointer, value) in [
        (
            "/meta/keywords",
            json!(["biology", {"subject":"Ecology", "subjectScheme":"ANZSRC"}, "geospatial"]),
        ),
        (
            "/meta/related",
            json!(["calibration-study", {"identifier":{"value":"10.1038/nature12373"}, "relationType":"References"}]),
        ),
        (
            "/meta/rights",
            json!(["open", "CC-BY-4.0", "Copyright Example", {"rightsIdentifier":"MIT OR Apache-2.0"}]),
        ),
        ("/meta/spatial", json!(["Oak Ridge, Tennessee", "geo:35.9312,-84.3101"])),
    ] {
        let written = serde_json::to_value(replace(pointer, value.clone())).unwrap();
        assert_eq!(written.pointer(pointer), Some(&value));
    }
}
#[test]
fn test_web_locations_require_http_authority() {
    for pointer in [
        "/contact/url",
        "/meta/websites/0/url",
        "/meta/outputs/0/access/url",
        "/meta/outputs/0/funding/0/awards/0/url",
    ] {
        for (value, valid) in [
            ("https:", false),
            ("https:///record", false),
            ("https://@/", false),
            ("https://:8080/", false),
            ("javascript:alert(1)", false),
            ("https://example.org/record", true),
            ("HTTPS://example.org/record", true),
            ("http://[::1]:8080/record", true),
            ("http://localhost:8080/record", true),
        ] {
            assert_eq!(replace(pointer, json!(value)).validate().is_ok(), valid, "{pointer}: {value}");
        }
    }
}
#[test]
fn test_yaml_round_trip_preserves_hardware_resources() {
    let original = ResearchActivity::decode(&baseline().to_string(), &MimeType::Json).unwrap();
    let yaml = original.encode(&MimeType::Yaml).unwrap();
    let decoded = ResearchActivity::decode(&yaml, &MimeType::Yaml).unwrap();
    assert_eq!(serde_json::to_value(&decoded).unwrap(), serde_json::to_value(&original).unwrap());
    assert!(decoded.validate().is_ok());
}
