use super::*;

#[test]
fn test_ror_selection_preserves_exact_choices_and_passive_results() {
    let activity = ResearchActivity {
        contact: ContactPoint {
            organization: "Example Laboratory".to_string(),
            ..ContactPoint::default()
        },
        ..ResearchActivity::default()
    };
    let records = vec![
        ror_record("https://ror.org/01first", "first.org"),
        ror_record("https://ror.org/02second", "second.org"),
    ];
    let (unchanged, conflict, choices) = activity.select_ror("Example Laboratory", records.clone().into());
    assert!(unchanged.meta.organizations.is_none());
    assert!(conflict.is_none());
    let decision = ResearchActivity::ror_decision(&Location::from("activity.json"), &choices)
        .expect("decision")
        .expect("exact choices");
    assert_eq!(decision.candidates.len(), 2);
    assert_eq!(decision.origin, EnrichmentOrigin::Provider(Provider::Ror));
    let narrowed = ResearchActivity {
        contact: ContactPoint {
            email: "person@first.org".to_string(),
            ..activity.contact.clone()
        },
        ..activity.clone()
    };
    let (resolved, conflict, choices) = narrowed.select_ror("Example Laboratory", records.into());
    let organizations = resolved.meta.organizations.unwrap().into_vec();
    let named = organizations
        .iter()
        .map(|listed| (listed.name.as_str(), listed.ror().map(|ror| ror.value.as_str())))
        .collect::<Vec<_>>();
    assert_eq!(named, [("Example Laboratory", Some("https://ror.org/01first"))]);
    assert!(conflict.is_none());
    assert!(choices.is_empty());
    let (missing, conflict, choices) = activity.select_ror("Example Laboratory", Vec::new().into());
    assert!(missing.meta.organizations.is_none());
    assert!(conflict.is_none());
    assert!(choices.is_empty());
}
