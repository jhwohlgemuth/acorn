use super::*;

#[test]
fn test_ror_selection_keeps_an_organization_listed_under_another_name() {
    let ror = "https://ror.org/01qz5mb56";
    let mut activity = ResearchActivity::default();
    for identifier in [
        serde_json::json!({"value":ror, "scheme":"ROR"}),
        serde_json::json!({"value":ror}),
        serde_json::json!({"value":"https://ror.org/041m9xr71", "scheme":"ROR"}),
    ] {
        let is_listed = identifier["value"] == ror;
        let listed = serde_json::json!({"name":"Oak Ridge National Laboratory", "identifiers":[identifier]});
        activity.meta.organizations = Some(vec![serde_json::from_value(listed).unwrap()].into());
        let records = vec![ror_record(ror, "example.org")];
        let (resolved, _, _) = activity.select_ror("Example Laboratory", records.into());
        let organizations = resolved.meta.organizations.unwrap().into_vec();
        assert_eq!(organizations.len(), if is_listed { 1 } else { 2 });
        assert_eq!(organizations[0].identifiers.len(), 1);
    }
}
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
