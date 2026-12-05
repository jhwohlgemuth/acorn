use super::*;

#[test]
fn test_report_excludes_local_only_urns_from_resolution() {
    let value = json!({"records":[
        {"identifier":"URN:ACORN:graph:node:activity:616263","identifier_type":"urn"},
        {"identifier":"10.1234/example","identifier_type":"doi"}
    ]});
    let report = report_values(&value).join("\n");
    let selected = identifiers(&report);
    let local_urns = urns(&report);
    assert_eq!(selected.len(), 1);
    assert_eq!(selected.first().map(|identifier| &identifier.kind), Some(&PID::DOI));
    assert_eq!(local_urns.len(), 1);
    assert_eq!(
        local_urns.first().map(|identifier| identifier.value.as_str()),
        Some("urn:acorn:graph:node:activity:616263")
    );
}
#[test]
fn test_embedded_identifiers_in_urns_stay_local() {
    let text = "urn:doi:10.1234/example urn:hdl:20.500.12345/abc 10.1234/standalone";
    let selected = identifiers(text);
    assert_eq!(selected.len(), 1, "{selected:?}");
    assert_eq!(selected.first().map(|identifier| identifier.value.as_str()), Some("10.1234/standalone"));
    assert_eq!(urns(text).len(), 2);
}
#[test]
fn test_report_extraction_and_public_selection() {
    let value = json!({"records":[{"identifier":"10.1234/example"},{"identifier":"10.1234/example"},{"identifier":"https://orcid.org/0000-0002-1825-0097"}],"notes":"10.9999/not-a-selected-identifier"});
    let selected = identifiers(&report_values(&value).join("\n"));
    assert_eq!(selected.len(), 2);
    assert_eq!(selected.first().unwrap().value, "10.1234/example");
}
#[test]
fn test_report_retains_handle_type() {
    let value = json!({"records":[{"identifier":"20.500.12345/example","identifier_type":"handle"}]});
    let selected = identifiers(&report_values(&value).join("\n"));
    assert_eq!(selected.len(), 1);
    assert_eq!(selected.first().unwrap().kind, PID::Handle);
}
#[test]
fn test_report_retains_registry_types() {
    for (kind, value) in [
        (PID::ISNI, "000000012281955X"),
        (PID::ORCID, "0000-0002-1825-0097"),
        (PID::RAID, "10.83962/fb5be317"),
    ] {
        let report = json!({"records":[{"identifier":value,"identifier_type":kind.to_string()}]});
        let selected = identifiers(&report_values(&report).join("\n"));
        assert_eq!(selected.len(), 1, "{kind}: {selected:?}");
        assert_eq!(selected.first().unwrap().kind, kind);
    }
}
