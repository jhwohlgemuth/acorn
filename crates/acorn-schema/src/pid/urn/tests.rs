use super::*;

const INVALID_URNS: [&str; 14] = [
    "http:example.org",
    "urn:a:value",
    "urn:-bad:value",
    "urn:bad-:value",
    "urn:example:",
    "urn:example:%",
    "urn:example:%2",
    "urn:example:%GG",
    "urn:example:naïve",
    "urn:example:value?query",
    "urn:example:value?+",
    "urn:example:value?=",
    "urn:example:value?+resolution?=",
    "urn:example:value##fragment",
];

#[test]
fn test_urn_components_and_normalization() {
    let urn = URN::from_string("URN:Example:A%2fb/Case?+resolve/me?=query/value#Fragment");
    assert_eq!(urn.schema_uri(), "urn");
    assert_eq!(urn.identifier(), "example:A%2Fb/Case");
    assert_eq!(urn.prefix().as_deref(), Some("example"));
    assert_eq!(urn.suffix().as_deref(), Some("A%2Fb/Case"));
    assert_eq!(urn.r_component.as_deref(), Some("resolve/me"));
    assert_eq!(urn.q_component.as_deref(), Some("query/value"));
    assert_eq!(urn.f_component.as_deref(), Some("Fragment"));
    assert_eq!(urn.to_string(), "urn:example:A%2Fb/Case?+resolve/me?=query/value#Fragment");
    assert!(urn.url().is_empty());
}
#[test]
fn test_urn_discovery_respects_boundaries_and_punctuation() {
    let content = "(urn:uuid:6ba7b810-9dad-11d1-80b4-00c04fd430c8), https://example.org/urn:example:not-discovered; URN:NBN:de:bvb:19-146642. Is urn:example:question valid?";
    let discovered = URN::find_all(content).into_iter().map(|urn| urn.to_string()).collect::<Vec<_>>();
    assert_eq!(
        discovered,
        [
            "urn:uuid:6ba7b810-9dad-11d1-80b4-00c04fd430c8",
            "urn:nbn:de:bvb:19-146642",
            "urn:example:question",
        ]
    );
}
#[test]
fn test_urn_equivalence_ignores_optional_components() {
    let plain = URN::from_string("urn:example:A%2fb");
    let qualified = URN::from_string("URN:EXAMPLE:A%2Fb?+resolution?=query#fragment");
    assert_eq!(plain.equivalence_key(), "urn:example:A%2Fb");
    assert_eq!(plain.equivalence_key(), qualified.equivalence_key());
    assert_ne!(plain.to_string(), qualified.to_string());
}
#[test]
fn test_urn_graph_names_round_trip_without_reinterpretation() {
    [
        "urn:acorn:graph:node:project:0123456789abcdef",
        "urn:acorn:graph:class:ResearchActivity",
        "urn:acorn:graph:predicate:identifier",
    ]
    .into_iter()
    .for_each(|value| assert_eq!(URN::format(value), value));
}
#[test]
fn test_urn_rejects_invalid_generic_syntax() {
    INVALID_URNS
        .into_iter()
        .for_each(|value| assert!(!URN::is_valid(value), "unexpected valid URN: {value}"));
}
#[test]
fn test_urn_serializes_components() {
    let urn = URN::from_string("urn:example:value?=query#fragment");
    let serialized = serde_json::to_string(&urn).expect("URN should serialize");
    let deserialized = serde_json::from_str::<URN>(&serialized).expect("URN should deserialize");
    assert_eq!(deserialized, urn);
}
#[test]
fn test_urn_valid_rfc_examples() {
    [
        "urn:example:a123,456",
        "urn:example:a123,456?+abc",
        "urn:example:a123,456?=xyz",
        "urn:example:a123,456?+abc?=xyz#789",
        "urn:example:a123,456?+abc?+def?=xyz?+uvw?=rst",
        "urn:example:a123,456?=xyz?+uvw?=rst",
        "urn:nbn:de:bvb:19-146642",
        "urn:uuid:6ba7b810-9dad-11d1-80b4-00c04fd430c8",
    ]
    .into_iter()
    .for_each(|value| assert!(URN::is_valid(value), "unexpected invalid URN: {value}"));
}
