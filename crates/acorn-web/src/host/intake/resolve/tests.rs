use super::*;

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
