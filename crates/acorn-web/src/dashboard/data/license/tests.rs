use super::*;
use serde_json::json;

fn label(rights: Value) -> &'static str {
    let entries = rights.as_array().cloned().unwrap_or_default();
    Terms::label(&entries.iter().collect::<Vec<_>>())
}

#[test]
fn test_expression_follows_alternatives_combinations_and_parentheses() {
    let cases = [
        ("MIT", Some(Terms::Open)),
        ("mpl-2.0", Some(Terms::Open)),
        ("GPL-2.0+", Some(Terms::Open)),
        ("GPL-2.0-only WITH Classpath-exception-2.0", Some(Terms::Open)),
        ("MIT OR LicenseRef-Commercial", Some(Terms::Open)),
        ("LicenseRef-Commercial or CC-BY-4.0", Some(Terms::Other)),
        ("MIT AND LicenseRef-Commercial", Some(Terms::Closed)),
        ("MIT AND CC-BY-4.0", Some(Terms::Open)),
        ("MIT OR Apache-2.0 AND LicenseRef-Commercial", Some(Terms::Open)),
        ("(MIT OR Apache-2.0) AND LicenseRef-Commercial", Some(Terms::Closed)),
        ("LicenseRef-A AND (LicenseRef-B OR (MIT))", Some(Terms::Closed)),
        ("BUSL-1.1", Some(Terms::Other)),
        ("DocumentRef-x:LicenseRef-y", Some(Terms::Closed)),
        ("Proprietary", Some(Terms::Closed)),
        (") MIT ( (", Some(Terms::Open)),
        ("OR AND", None),
        (" ", None),
    ];
    for (expression, expected) in cases {
        assert_eq!(Terms::from_expression(expression), expected, "{expression}");
    }
    let nested = format!("{}MIT", "(".repeat(100_000));
    assert_eq!(Terms::from_expression(&nested), Some(Terms::Open));
}
#[test]
fn test_label_reads_short_and_detailed_rights() {
    let cases = [
        (json!(["MIT", "open"]), "Open source"),
        (
            json!([{"rights": "Data", "rightsIdentifier": "CC-BY-4.0"}, {"rights": "Software", "rightsIdentifier": "Apache-2.0"}]),
            "Open source",
        ),
        (json!([{"rightsUri": "https://opensource.org/license/mit"}]), "Open source"),
        (json!([{"rightsUri": "https://spdx.org/licenses/ISC.html"}]), "Open source"),
        (json!(["MIT OR Apache-2.0"]), "Open source"),
        (json!(["(mit or LicenseRef-Commercial) and CC-BY-4.0"]), "Open source"),
        (json!(["GPL-2.0-only WITH Classpath-exception-2.0"]), "Open source"),
        (json!([{"rights": "MIT AND LicenseRef-Commercial"}]), "Closed source"),
        (json!(["Fair and reasonable"]), "Other terms"),
        (json!(["MIT OR"]), "Other terms"),
        (json!(["MIT License", "open"]), "Open source"),
        (
            json!([{"rightsIdentifier": "Apache 2.0", "rightsIdentifierScheme": "SPDX"}]),
            "Open source",
        ),
        (
            json!([{"rights": "MIT License", "rightsUri": "https://example.org/license"}]),
            "Open source",
        ),
        (
            json!([{"rights": "All rights reserved", "rightsUri": "https://example.org/license"}]),
            "Closed source",
        ),
        (json!([{"rightsUri": "https://creativecommons.org/licenses/by/4.0/"}]), "Other terms"),
        (json!([{"rightsUri": " "}]), NOT_STATED),
        (json!(["LicenseRef-Internal"]), "Closed source"),
        (json!(["Copyright Example, all rights reserved"]), "Closed source"),
        (json!(["MIT", {"rights": "Closed-source plug-ins"}]), "Open and closed source"),
        (json!(["CC-BY-4.0", "open"]), "Other terms"),
        (json!(["Copyright Example Organization"]), "Other terms"),
        (json!([{"rightsIdentifier": "MIT", "rightsIdentifierScheme": "Local"}]), "Other terms"),
        (json!(["open"]), NOT_STATED),
        (json!([{"access": "embargoed", "embargoExpiry": "2027-06-30"}, " ", 7]), NOT_STATED),
        (json!([]), NOT_STATED),
    ];
    for (rights, expected) in cases {
        assert_eq!(label(rights.clone()), expected, "{rights}");
    }
}
#[test]
fn test_names_of_open_source_licenses_need_no_id() {
    let open = [
        "MIT License",
        "The MIT Licence",
        "Apache 2.0",
        "Apache License, Version 2.0",
        "apache license v2",
        "BSD 3-Clause \"New\" or \"Revised\" License",
        "BSD 2-Clause Simplified License",
        "Boost Software License 1.0",
        "Eclipse Public License 2.0",
        "European Union Public Licence 1.2",
        "GNU Affero General Public License v3.0",
        "GNU General Public License v2.0 only",
        "GNU General Public License v3 or later",
        "GNU GPL v3+",
        "GNU Lesser General Public License v2.1",
        "GPLv3",
        "ISC License",
        "Mozilla Public License 2.0",
        "SIL Open Font License 1.1",
        "The Unlicense",
    ];
    let unnamed = [
        "",
        "License",
        "Not the MIT License",
        "BSD License",
        "BSL 1.1",
        "Business Source License 1.1",
        "Creative Commons Attribution 4.0",
        "GNU General Public License",
        "GPL v9",
        "MIT License, but not for commercial use",
        "See LicenseRef-Commercial for terms",
    ];
    for name in open {
        assert_eq!(Terms::from_name(name), Some(Terms::Open), "{name}");
    }
    for name in unnamed {
        assert_eq!(Terms::from_name(name), None, "{name}");
    }
}
#[test]
fn test_open_source_licenses_are_unique_and_have_no_plus() {
    let names = OPEN_SOURCE_LICENSES.map(str::to_lowercase).into_iter().collect::<BTreeSet<_>>();
    assert_eq!(names.len(), OPEN_SOURCE_LICENSES.len());
    assert!(names.iter().all(|name| !name.ends_with('+')));
}
