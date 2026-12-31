use super::{license_checks, LicenseCatalog};
use crate::io::database::{schema::LicenseRow, schema::Table, Database, Operations};
use acorn_analysis::CheckBatch;
use acorn_schema::standard::rads::ResearchActivity;
use serde_json::{json, Value};
use std::path::PathBuf;
use tempfile::tempdir;

fn activity(rights: Value) -> ResearchActivity {
    let mut document: Value = serde_json::from_str(include_str!("../../../../../../tests/fixtures/data/valid_project/index.json")).unwrap();
    let meta = document.get_mut("meta").and_then(Value::as_object_mut).unwrap();
    meta.insert("rights".to_string(), rights);
    serde_json::from_value(document).unwrap()
}
fn populate(path: PathBuf) {
    let database = Database::<Table>::from_path(Some(path.clone()));
    database.migrate_table(Table::Licenses).unwrap();
    for (identifier, deprecated) in [("MIT", false), ("Apache-2.0", false), ("GPL-3.0", true), ("GPL-3.0-only", false)] {
        let row = LicenseRow::init().identifier(identifier).name(identifier).is_deprecated(deprecated);
        database.insert(row.is_free_software(true).is_open_source(true).build()).unwrap();
    }
}
fn findings(checks: &CheckBatch) -> Vec<(Option<&str>, Option<&str>)> {
    checks.iter().map(|check| (check.rule_id.as_deref(), check.locator.as_deref())).collect()
}
#[test]
fn test_license_checks_find_unknown_and_deprecated_ids() {
    let directory = tempdir().unwrap();
    let path = directory.path().join("acorn.db");
    populate(path.clone());
    let catalog = LicenseCatalog::read(Some(path));
    for (rights, expected) in [
        (json!(["MIT", "mit", "open", "LicenseRef-Internal", "Copyright NOPE-1"]), Vec::new()),
        (
            json!({"rightsIdentifier":"(MIT OR Apache-2.0) AND GPL-3.0-only WITH Example-exception"}),
            Vec::new(),
        ),
        (json!({"rightsIdentifier":"NOPE-1", "rightsIdentifierScheme":"Local"}), Vec::new()),
        (json!(["MIT", "GPL-3.0"]), vec![(Some("license.deprecated"), Some("meta.rights[1]"))]),
        (json!("NOPE-1"), vec![(Some("license.unknown"), Some("meta.rights[0]"))]),
        (
            json!({"rightsIdentifier":"MIT OR NOPE-1", "rightsIdentifierScheme":"SPDX"}),
            vec![(Some("license.unknown"), Some("meta.rights[0]"))],
        ),
    ] {
        let checks = license_checks(&activity(rights.clone()), || &catalog, "index.json");
        assert_eq!(findings(&checks), expected, "{rights}");
        assert!(checks.iter().all(|check| check.is_advisory()), "warnings are reported: {rights}");
    }
}
#[test]
fn test_license_checks_without_a_catalog_pass_with_a_notice() {
    let directory = tempdir().unwrap();
    let missing = directory.path().join("missing.db");
    assert!(matches!(LicenseCatalog::read(Some(missing.clone())), LicenseCatalog::Missing));
    assert!(!missing.exists(), "reading must not create a database");
    let empty = directory.path().join("empty.db");
    Database::<Table>::from_path(Some(empty.clone())).migrate_table(Table::Licenses).unwrap();
    assert!(matches!(LicenseCatalog::read(Some(empty)), LicenseCatalog::Missing));
    let checks = license_checks(&activity(json!(["open", "NOPE-1", "MIT"])), || &LicenseCatalog::Missing, "index.json");
    assert_eq!(findings(&checks), [(Some("license.unchecked"), Some("meta.rights[1]"))]);
    assert!(!checks.iter().any(|check| check.is_failure()));
    let unlicensed = activity(json!(["open", "Copyright Example"]));
    assert!(license_checks(&unlicensed, || unreachable!("the catalog is not needed"), "index.json").is_empty());
}
#[test]
fn test_license_checks_without_a_readable_catalog_say_why() {
    let directory = tempdir().unwrap();
    let path = directory.path().join("damaged.db");
    std::fs::write(
        &path,
        "this is not a database, only text that is long enough to be read as a header".repeat(20),
    )
    .unwrap();
    let catalog = LicenseCatalog::read(Some(path));
    assert!(matches!(catalog, LicenseCatalog::Unreadable(_)));
    let checks = license_checks(&activity(json!("MIT")), || &catalog, "index.json");
    assert_eq!(findings(&checks), [(Some("license.unchecked"), Some("meta.rights[0]"))]);
    assert!(checks
        .iter()
        .all(|check| check.message.contains("could not be read") && !check.message.contains("not downloaded")));
}
#[cfg(feature = "agentic")]
#[test]
fn test_names_accept_one_listed_or_common_id() {
    let directory = tempdir().unwrap();
    let path = directory.path().join("acorn.db");
    populate(path.clone());
    let accepted = |catalog: LicenseCatalog| {
        let names = ["MIT", "Apache-2.0", "BSD-3-Clause", "Proprietary", "MIT OR Apache-2.0", "GPLv3", ""];
        names.into_iter().filter(|name| catalog.names(name)).collect::<Vec<_>>()
    };
    assert_eq!(accepted(LicenseCatalog::read(Some(path))), ["MIT", "Apache-2.0"]);
    assert_eq!(accepted(LicenseCatalog::Missing), ["MIT", "Apache-2.0", "BSD-3-Clause"]);
}
