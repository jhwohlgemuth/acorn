use super::*;

fn request() -> Request {
    Request {
        consent: true,
        offline: false,
        orcid_profile: None,
        raid_profile: None,
        identifiers: vec![Identifier {
            kind: PID::DOI,
            value: "10.1234/example".into(),
        }],
    }
}

#[cfg(unix)]
#[test]
fn test_exact_literal_resolution_and_partial_report() {
    let (_guard,_directory,companion,digest)=super::super::super::tests::fixture(concat!(
        "if [ \"$1\" = --version ]; then echo 'acorn-cli ",env!("CARGO_PKG_VERSION"),"'; exit; fi\n",
        "[ \"$1 $2 $3 $4 $5 $6 $7\" = '--quiet --no-local-database --no-clear-cache gather --resolve --drafts --text' ] || exit 5\n",
        "[ \"$8\" = '10.1234/example' ] || exit 6\nshift 8\n[ \"$1\" = --output ] || exit 7\nprintf '{\"resolution_status\":\"failed\"}' > \"$2\"\nexit 1"
    ));
    let report = run_with_credentials(&companion, &digest, &request(), &[], CancellationToken::new()).unwrap();
    assert_eq!(report.pointer("/report/resolution_status").unwrap(), "failed");
}
#[cfg(unix)]
#[test]
fn test_orcid_requires_scoped_secret_and_withholds_echoes() {
    let identifier = Identifier {
        kind: PID::ORCID,
        value: "0000-0002-1825-0097".into(),
    }
    .normalized()
    .unwrap();
    let selected = Request {
        identifiers: vec![identifier],
        orcid_profile: Some("default".into()),
        ..request()
    };
    assert!(selected.validate().is_ok(), "{:?}", selected.validate());
    let (_guard,_directory,companion,digest)=super::super::super::tests::fixture(concat!(
        "if [ \"$1\" = --version ]; then echo 'acorn-cli ",env!("CARGO_PKG_VERSION"),"'; exit; fi\n",
        "[ \"$ORCID_API_TOKEN\" = fixture-token ] || exit 5\nwhile [ \"$1\" != --output ]; do shift; done\nshift\nprintf '{\"echo\":\"%s\"}' \"$ORCID_API_TOKEN\" > \"$1\""
    ));
    assert!(run_with_credentials(&companion, &digest, &selected, &[], CancellationToken::new()).is_err());
    let failure = run_with_credentials(
        &companion,
        &digest,
        &selected,
        &[("ORCID_API_TOKEN", "fixture-token")],
        CancellationToken::new(),
    )
    .unwrap_err();
    assert!(failure.contains("withheld"), "{failure}");
    assert!(!failure.contains("fixture-token"));
    let encoded: Value = serde_json::from_str(r#"{"nested":[{"echo":"fixture\u002dtoken"}]}"#).unwrap();
    assert!(contains_secret(&encoded, "fixture-token"));
    assert!(Request {
        orcid_profile: Some("unexpected".into()),
        ..request()
    }
    .validate()
    .is_err());
}
#[cfg(unix)]
#[test]
fn test_raid_uses_only_its_scoped_credential() {
    let identifier = Identifier {
        kind: PID::RAID,
        value: "https://raid.org/10.83962/fb5be317".into(),
    }
    .normalized()
    .unwrap();
    let selected = Request {
        identifiers: vec![identifier],
        raid_profile: Some("service-point".into()),
        ..request()
    };
    assert!(selected.validate().is_ok(), "{:?}", selected.validate());
    assert_eq!(selected.profiles(), vec![("https://api.raid.org", "RAID_API_TOKEN", "service-point")]);
    let (_guard, _directory, companion, digest) = super::super::super::tests::fixture(concat!(
        "if [ \"$1\" = --version ]; then echo 'acorn-cli ",
        env!("CARGO_PKG_VERSION"),
        "'; exit; fi\n",
        "[ \"$RAID_API_TOKEN\" = fixture-raid ] && [ -z \"$ORCID_API_TOKEN\" ] && [ \"$8\" = 'https://raid.org/10.83962/fb5be317' ] || exit 5\n",
        "while [ \"$1\" != --output ]; do shift; done\nshift\nprintf '{\"records\":[]}' > \"$1\""
    ));
    assert!(run_with_credentials(
        &companion,
        &digest,
        &selected,
        &[("ORCID_API_TOKEN", "wrong-provider")],
        CancellationToken::new()
    )
    .is_err());
    assert!(run_with_credentials(
        &companion,
        &digest,
        &selected,
        &[("RAID_API_TOKEN", "fixture-raid")],
        CancellationToken::new()
    )
    .is_ok());
}
#[test]
fn test_reviewed_identifier_authority() {
    assert!(request().validate().is_ok());
    assert!(Request { consent: false, ..request() }.validate().is_err());
    assert!(Request { offline: true, ..request() }.validate().is_err());
    for identifiers in [
        vec![],
        vec![request().identifiers.first().unwrap().clone(); 21],
        vec![Identifier {
            kind: PID::URL,
            value: "https://example.org".into(),
        }],
        vec![Identifier {
            kind: PID::DOI,
            value: "10.1234/example\n0000-0002-1825-0097".into(),
        }],
    ] {
        assert!(Request { identifiers, ..request() }.validate().is_err());
    }
}
#[test]
fn test_supported_public_identifier_round_trips() {
    for (kind, value) in [
        (PID::DOI, "10.1234/example"),
        (PID::Arxiv, "arXiv:2101.00001"),
        (PID::Handle, "hdl:20.500.12345/example"),
        (PID::ROR, "https://ror.org/01qz5mb56"),
        (PID::ISNI, "https://isni.org/isni/0000000492299539"),
        (PID::SWHID, "swh:1:rev:0123456789012345678901234567890123456789"),
    ] {
        let identifier = Identifier { kind, value: value.into() }.normalized().unwrap();
        let request = Request {
            identifiers: vec![identifier],
            ..request()
        };
        assert!(
            request.validate().is_ok(),
            "{value}: {:?}; reviewed {:?}; discovered {:?}",
            request.validate(),
            request.identifiers,
            Identifier::find_all(&request.text())
        );
    }
}
