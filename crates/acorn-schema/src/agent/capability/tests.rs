use super::CapabilityName;
use strum::IntoEnumIterator;

#[test]
fn test_names_read_as_they_are_written() {
    let names = CapabilityName::iter().map(|name| name.to_string()).collect::<Vec<_>>();
    assert!(names.is_sorted(), "{names:?}");
    CapabilityName::iter().zip(&names).for_each(|(name, text)| {
        assert_eq!(serde_json::to_value(name).expect("name"), text.as_str());
        assert_eq!(text.parse(), Ok(name));
    });
    ["", "OpenPage", "open page", "open-page", "run_shell", "acorn_"]
        .into_iter()
        .for_each(|text| assert!(text.parse::<CapabilityName>().is_err(), "{text}"));
}
