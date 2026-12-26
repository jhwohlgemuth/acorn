#![allow(
    clippy::arithmetic_side_effects,
    clippy::expect_used,
    clippy::indexing_slicing,
    clippy::panic,
    clippy::unwrap_used
)]
use super::*;
use std::collections::BTreeSet;

const ALL_SUPPORTED_PID_CASES: [(PID, &str, &str); 14] = [
    (PID::ARK, "https://n2t.net/ark:/13030/xf93gt2q", "invalid ARK value"),
    (PID::Arxiv, "https://arxiv.org/abs/2106.09685", "arXiv:2100.00000"),
    (PID::DOI, "https://doi.org/10.1000/182", "invalid DOI value"),
    (PID::Handle, "https://hdl.handle.net/10013/epic.10033", "invalid Handle value"),
    (PID::ISBN, "978-0-306-40627-0", "0-306-40615-3"),
    (PID::ISNI, "https://isni.org/isni/0000000492299539", "0000000492299538"),
    (PID::ORCID, "https://orcid.org/0000-0002-2057-9115", "0000-0002-2057-9114"),
    (PID::Patent, "US20250123456A2", "US ABC123 B2"),
    (PID::RAID, "RAID:10.83962/fb5be317", "11.83962/fb5be317"),
    (PID::ROR, "https://ror.org/01qz5mb56", "01qz5mb55"),
    (PID::RRID, "RRID:SCR_003512", "https://example.org/RRID:BAD"),
    (
        PID::SWHID,
        "swh:1:cnt:4d99d2d18326621ccdd70f5ea66c2e2ac236ad8b",
        "swh:2:cnt:4d99d2d18326621ccdd70f5ea66c2e2ac236ad8b",
    ),
    (PID::URN, "urn:uuid:6ba7b810-9dad-11d1-80b4-00c04fd430c8", "urn:-bad:artifact"),
    (PID::URL, "https://example.org/research/artifact", "ftp://example.org/research/artifact"),
];
const ALL_SUPPORTED_PID_FIXTURE: &str = include_str!("../../../../tests/fixtures/gather/all-supported-pids.txt");
const MOD_10_OR_11_CHECK_DIGIT_CASES: [(&str, Option<&[char]>); 6] = [
    ("0-306-40615-2", Some(&['2'])),
    ("0-8044-2957-X", Some(&['X'])),
    ("978-0-306-40627-0", Some(&['0'])),
    ("978-3-16-148410-0", Some(&['0'])),
    ("978-3-16-A48410-0", None),
    ("invalid", None),
];
const MOD_11_2_CHECK_DIGIT_CASES: [(&str, Option<&[char]>); 4] = [
    ("000000031415926", Some(&['9'])),
    ("0000000492299539", Some(&['9'])),
    ("0000 0004 9229 9539", Some(&['9'])),
    ("0000-0002-2816-415X", Some(&['X'])),
];
const MOD_97_10_CHECK_DIGIT_CASES: [(&str, Option<&[char]>); 6] = [
    ("0q6v6102", Some(&['0', '2'])),
    ("1qz5mb", Some(&['5', '6'])),
    ("1sjwvz", Some(&['9', '8'])),
    ("1wass4", Some(&['8', '0'])),
    ("2xn1ny", Some(&['0', '6'])),
    ("******", None),
];
const NOID_CHECK_DIGIT_CASES: [(&str, Option<&[char]>); 2] = [("13030/xf93gt2", Some(&['q'])), ("c8131/g3js3", Some(&['v']))];

#[test]
fn test_all_supported_pid_fixture_covers_valid_and_invalid_instances() {
    assert_eq!(ALL_SUPPORTED_PID_FIXTURE.replace("\r\n", "\n").split("\n\n").count(), 4);
    let fixture_kinds = ALL_SUPPORTED_PID_CASES.iter().map(|(kind, _, _)| kind.clone()).collect::<BTreeSet<_>>();
    let supported_kinds = PID::iter().filter(|kind| kind.is_discoverable()).collect::<BTreeSet<_>>();
    assert_eq!(fixture_kinds, supported_kinds);
    ALL_SUPPORTED_PID_CASES.iter().for_each(|(kind, valid, invalid)| {
        assert_eq!(
            ALL_SUPPORTED_PID_FIXTURE.matches(valid).count(),
            1,
            "fixture should contain one valid {kind}"
        );
        assert_eq!(
            ALL_SUPPORTED_PID_FIXTURE.matches(invalid).count(),
            1,
            "fixture should contain one invalid {kind}"
        );
        assert!(
            Identifier {
                kind: kind.clone(),
                value: (*valid).to_string(),
            }
            .normalized()
            .is_some_and(|identifier| identifier.kind == *kind),
            "expected valid {kind}: {valid}"
        );
        assert!(
            Identifier {
                kind: kind.clone(),
                value: (*invalid).to_string(),
            }
            .normalized()
            .is_none(),
            "expected invalid {kind}: {invalid}"
        );
    });
    let discovered_kinds = Identifier::find_all(ALL_SUPPORTED_PID_FIXTURE)
        .into_iter()
        .map(|identifier| identifier.kind)
        .collect::<BTreeSet<_>>();
    assert_eq!(discovered_kinds, supported_kinds);
}
#[test]
fn test_betanumeric() {
    assert!('9'.is_betanumeric());
    assert!(!'a'.is_betanumeric());
    assert!(!'/'.is_betanumeric());
    assert_eq!('0'.to_betanumeric_ordinal(), Some(0));
    assert_eq!('z'.to_betanumeric_ordinal(), Some(28));
}
#[test]
fn test_identifier_find_all_handles_escaped_slashes_for_supported_kinds() {
    let escaped = ALL_SUPPORTED_PID_FIXTURE.replace('/', r"\/");
    assert_eq!(Identifier::find_all(&escaped), Identifier::find_all(ALL_SUPPORTED_PID_FIXTURE));
}
#[test]
fn test_identifier_find_all_normalizes_and_deduplicates_escaped_doi() {
    [
        r#""https:\/\/doi.org\/10.15760\/etd.6294""#,
        r"10.15760\/etd.6294",
        r#"{"escaped":"https:\/\/doi.org\/10.15760\/etd.6294","plain":"https://doi.org/10.15760/etd.6294"}"#,
    ]
    .into_iter()
    .for_each(|content| {
        assert_eq!(
            Identifier::find_all(content),
            vec![Identifier {
                kind: PID::DOI,
                value: "10.15760/etd.6294".to_string(),
            }],
            "input: {content}"
        );
    });
}
#[test]
fn test_identifier_find_ambiguous_requires_valid_unlabeled_hyphenated_values() {
    let text = r#"{ "value": "0000-0002-1825-0097", "again": "0000-0002-1825-0097", "isni": "0000-0004-9229-9539" }"#;
    assert_eq!(Identifier::find_ambiguous(text), ["0000-0002-1825-0097", "0000-0004-9229-9539"]);
    [
        "0000-0002-1825-0098",
        "1234567890123456",
        "0000000218250097",
        "ORCID: 0000-0002-1825-0097",
        "https://orcid.org/0000-0002-1825-0097",
        "ISNI 0000-0004-9229-9539",
        "https://example.org/0000-0002-1825-0097",
        "id-0000-0002-1825-0097",
        "0000-0002-1825-0097-1",
        "not-an-identifier",
    ]
    .into_iter()
    .for_each(|value| assert!(Identifier::find_ambiguous(value).is_empty(), "unexpected ambiguous match: {value}"));
}
#[test]
fn test_identifier_normalize_uses_declared_kind() {
    let doi = Identifier {
        kind: PID::DOI,
        value: "https://doi.org/10.1234/ABC".to_string(),
    };
    let kind: &str = (&doi).into();
    assert_eq!(kind, "doi");
    assert_eq!(doi.normalized().unwrap().value, "10.1234/ABC");
    let mismatched = Identifier {
        kind: PID::ISBN,
        value: "https://doi.org/10.1234/ABC".to_string(),
    };
    assert!(mismatched.normalized().is_none());
}
#[test]
fn test_identifier_unknown_name_identifier_is_ambiguous() {
    assert!(Identifier::new("0000-0002-2057-9115").normalized().is_none());
    assert!(Identifier::new("0000000492299539").normalized().is_none());
    assert_eq!(Identifier::new("ORCID: 0000-0002-2057-9115").normalized().unwrap().kind, PID::ORCID);
    assert_eq!(Identifier::new("ISNI: 0000 0004 9229 9539").normalized().unwrap().kind, PID::ISNI);
}
#[test]
fn test_identifier_url_opens_what_has_a_resolver() {
    let url = |value: &str| Identifier::new(value).normalized().and_then(|identifier| identifier.url());
    assert_eq!(url("https://dx.doi.org/10.1234/ABC").as_deref(), Some("https://doi.org/10.1234/ABC"));
    assert_eq!(url("arXiv:2101.00001").as_deref(), Some("https://arxiv.org/abs/2101.00001"));
    assert_eq!(
        url("ark:/12148/btv1b8449691v").as_deref(),
        Some("https://n2t.net/ark:12148/btv1b8449691v")
    );
    assert_eq!(url("https://example.com/report").as_deref(), Some("https://example.com/report"));
    assert_eq!(url("ISBN 978-0-306-40615-7"), None);
    let script = Identifier {
        kind: PID::URL,
        value: "javascript:alert(1)".to_string(),
    };
    assert_eq!(script.url(), None);
    for kind in PID::iter().filter(|kind| !kind.can_resolve()) {
        let value = "https://example.com".to_string();
        assert_eq!(Identifier { kind, value }.url(), None);
    }
}
#[test]
fn test_identifier_urn_precedence_and_identity() {
    let isbn = Identifier::new("urn:isbn:0451450523").normalized().expect("expected valid ISBN URN");
    assert_eq!(isbn.kind, PID::ISBN);
    assert_eq!(Identifier::find_all("urn:isbn:0451450523"), [isbn]);
    let plain = Identifier::new("urn:example:A%2fb").normalized().expect("expected valid generic URN");
    let qualified = Identifier::new("URN:EXAMPLE:A%2Fb?+resolution?=query#fragment")
        .normalized()
        .expect("expected valid qualified URN");
    assert_eq!(plain.kind, PID::URN);
    assert_eq!(plain.identity_key(), qualified.identity_key());
    assert_ne!(plain.value, qualified.value);
}
#[test]
fn test_idutils_url_cases() {
    [
        (
            "http://nbn-resolving.org/urn:nbn:de:bvb:19-146642",
            "http://nbn-resolving.org/urn:nbn:de:bvb:19-146642",
        ),
        ("http://pubmed.ncbi.nlm.nih.gov/12082125/", "http://pubmed.ncbi.nlm.nih.gov/12082125"),
        ("https://example.org/end.),;:!?", "https://example.org/end"),
        ("https://viaf.org/viaf/75121530", "https://viaf.org/viaf/75121530"),
    ]
    .into_iter()
    .for_each(|(value, expected)| {
        let normalized = Identifier::new(value).normalized().expect("expected valid URL");
        assert_eq!(normalized.kind, PID::URL, "{value}");
        assert_eq!(normalized.value, expected, "{value}");
    });
}
#[test]
fn test_mod_10_or_11_check_digit() {
    MOD_10_OR_11_CHECK_DIGIT_CASES.into_iter().for_each(|(value, expected)| {
        assert_eq!(mod_10_or_11_check_digit(value).as_deref(), expected, "unexpected check digit for {value}");
    });
}
#[test]
fn test_mod_11_2_check_digit() {
    MOD_11_2_CHECK_DIGIT_CASES.into_iter().for_each(|(value, expected)| {
        assert_eq!(mod_11_2_check_digit(value).as_deref(), expected, "unexpected check digit for {value}");
    });
}
#[test]
fn test_mod_11_2_malformed_input_boundary() {
    ["", "x", "abc"]
        .into_iter()
        .for_each(|value| assert_eq!(mod_11_2_check_digit(value), Some(vec!['1']), "malformed value {value:?}"));
    assert_eq!(mod_11_2_check_digit("0000-0002"), Some(vec!['8']));
    assert_eq!(mod_11_2_check_digit("0000-0002-2816-415"), Some(vec!['X']));
    assert_eq!(mod_11_2_check_digit("0000-0002-2816-415X"), Some(vec!['X']));
    assert_eq!(mod_11_2_check_digit("000000049229953X"), Some(vec!['9']));
}
#[test]
fn test_mod_97_10_check_digit() {
    MOD_97_10_CHECK_DIGIT_CASES.into_iter().for_each(|(value, expected)| {
        assert_eq!(mod_97_10_check_digit(value).as_deref(), expected, "unexpected check digit for {value}");
    });
}
#[test]
fn test_noid_check_digit() {
    NOID_CHECK_DIGIT_CASES.into_iter().for_each(|(value, expected)| {
        assert_eq!(noid_check_digit(value).as_deref(), expected, "unexpected check digit for {value}");
    });
}
#[test]
fn test_normalize_discovery_identifiers() {
    assert_eq!(Identifier::new("https://doi.org/10.1234/ABC").normalized().unwrap().value, "10.1234/ABC");
    assert_eq!(Identifier::new("ISBN 978-0-306-40627-0").normalized().unwrap().kind, PID::ISBN);
    assert_eq!(Identifier::new("ark:/12345/abc").normalized().unwrap().kind, PID::ARK);
    assert_eq!(Identifier::new("RAID:10.12345/xyz").normalized().unwrap().kind, PID::RAID);
    assert_eq!(Identifier::new("RRID:SCR_003512").normalized().unwrap().kind, PID::RRID);
    assert_eq!(Identifier::new("hdl:10013/epic.10033").normalized().unwrap().kind, PID::Handle);
    assert_eq!(Identifier::new("10013/epic.10033").normalized().unwrap().kind, PID::Handle);
    assert_eq!(Identifier::new("US-123456-A1").normalized().unwrap().kind, PID::Patent);
    assert_eq!(
        Identifier::new("swh:1:cnt:ce013625030ba8dba906f756967f9e9ca394464a")
            .normalized()
            .unwrap()
            .kind,
        PID::SWHID
    );
}
#[test]
fn test_normalize_discovery_url_preserves_case_sensitive_components() {
    let normalized = Identifier::new("https://Example.org/Data/Artifact?Key=Value").normalized().unwrap();
    assert_eq!(normalized.kind, PID::URL);
    assert_eq!(normalized.value, "https://Example.org/Data/Artifact?Key=Value");
}
#[test]
fn test_normalize_pid_values_filters_invalid_values_and_duplicates() {
    assert_eq!(
        normalize::<ISNI>(vec![
            "https://isni.org/isni/0000000492299539".to_string(),
            "0000000492299538".to_string(),
            "0000 0004 9229 9539".to_string(),
        ]),
        ["0000000492299539"]
    );
    assert_eq!(
        normalize::<ORCID>(vec![
            "https://orcid.org/0000-0002-2057-9115".to_string(),
            "0000-0002-2057-9114".to_string(),
        ]),
        ["0000-0002-2057-9115"]
    );
}
#[test]
fn test_orcid_isni_is_valid_length_gates() {
    // ORCID requires the 19-character hyphenated identifier; ISNI requires 16 characters.
    assert!(ORCID::is_valid("0000-0004-9229-9539"));
    assert!(ORCID::is_valid("0000000492299539"));
    assert!(!ORCID::is_valid("0000 0004 9229 9539"));
    assert!(ISNI::is_valid("0000 0004 9229 9539"));
    assert!(ISNI::is_valid("0000-0004-9229-9539"));
    assert!(ISNI::is_valid("0000000492299539"));
    assert!(ORCID::is_valid("0000-0002-2816-415X") && ISNI::is_valid("0000-0002-2816-415X"));
    ["", "x", "0000-0002", "0000-0002-2816-415"]
        .into_iter()
        .for_each(|value| assert!(!ORCID::is_valid(value) && !ISNI::is_valid(value), "truncated {value:?}"));
}
#[test]
fn test_pid_display_and_serialization_use_lowercase_wire_names() {
    assert_eq!(PID::Arxiv.to_string(), "arxiv");
    assert_eq!(PID::RRID.to_string(), "rrid");
    assert_eq!(PID::URN.to_string(), "urn");
    assert_eq!(serde_json::to_string(&PID::DOI).unwrap(), r#""doi""#);
    assert_eq!(serde_json::to_string(&PID::URN).unwrap(), r#""urn""#);
    assert_eq!(serde_json::from_str::<PID>(r#""doi""#).unwrap(), PID::DOI);
    assert_eq!(serde_json::from_str::<PID>(r#""DOI""#).unwrap(), PID::DOI);
    assert_eq!(serde_json::from_str::<PID>(r#""URN""#).unwrap(), PID::URN);
}
#[test]
fn test_pid_from_str() {
    assert_eq!(PID::from("doi"), PID::DOI);
    assert_eq!(PID::from("ORCID"), PID::ORCID);
    assert_eq!(PID::from(" pidinst "), PID::PIDINST);
    assert_eq!(PID::from("RRID"), PID::RRID);
    assert_eq!(PID::from("SWHID"), PID::SWHID);
    assert_eq!(PID::from("URN"), PID::URN);
    assert_eq!(PID::from("unsupported"), PID::Unknown);
}
#[test]
fn test_pid_infer() {
    assert_eq!(PID::infer("doi"), PID::DOI);
    assert_eq!(PID::infer(String::from("https://orcid.org/")), PID::ORCID);
    assert_eq!(PID::infer("https://isni.org/isni/"), PID::ISNI);
    assert_eq!(PID::infer("unsupported"), PID::Unknown);
}
#[test]
fn test_rrid_is_discoverable_but_not_project_identifying() {
    assert!(PID::RRID.is_discoverable());
    assert!(!PID::RRID.is_project_identifier());
    let identifiers = Identifier::find_all("RRID:SCR_003512 https://n2t.net/RRID:SCR_003512");
    assert_eq!(identifiers, [Identifier::from(RRID::from_string("RRID:SCR_003512"))]);
}
#[test]
fn test_supports_discovery_excludes_urls_and_unknown_kinds() {
    let supported = PID::iter().filter(PID::supports_discovery).collect::<Vec<_>>();
    assert_eq!(
        supported,
        [
            PID::ARK,
            PID::Arxiv,
            PID::DOI,
            PID::Handle,
            PID::ISBN,
            PID::ISNI,
            PID::ORCID,
            PID::Patent,
            PID::RAID,
            PID::ROR,
            PID::RRID,
            PID::SWHID,
            PID::URN
        ]
    );
}
#[test]
fn test_swhid_identity_ignores_qualifiers() {
    let core = Identifier::new("swh:1:cnt:ce013625030ba8dba906f756967f9e9ca394464a")
        .normalized()
        .unwrap();
    let qualified = Identifier::new("swh:1:cnt:ce013625030ba8dba906f756967f9e9ca394464a;origin=https://example.org/source;lines=1-2")
        .normalized()
        .unwrap();
    assert_eq!(core.identity_key(), qualified.identity_key());
}
#[test]
fn test_urn_is_discoverable_but_not_project_identifying() {
    assert!(PID::URN.is_discoverable());
    assert!(PID::URN.supports_discovery());
    assert!(!PID::URN.is_project_identifier());
}
