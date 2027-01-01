use super::*;
use serde_json::json;
use strum::IntoEnumIterator;

/// The adapter that defines the tools.
const ADAPTER: &str = include_str!("../../../acorn-wasm/web/webmcp.js");
fn tool_names() -> Vec<String> {
    CapabilityName::iter()
        .map(|name| name.to_string())
        .filter(|name| name.starts_with("acorn_"))
        .collect()
}

#[test]
fn test_availability_reads_the_state_of_the_adapter() {
    [
        ("installed", Availability::Installed),
        ("unsupported", Availability::Unsupported),
        ("failed", Availability::Failed),
        ("disposed", Availability::Failed),
        ("", Availability::Failed),
    ]
    .into_iter()
    .for_each(|(state, expected)| assert_eq!(state.parse::<Availability>().unwrap_or_default(), expected, "{state}"));
}
#[test]
fn test_every_tool_is_one_of_the_adapter() {
    let defined = ADAPTER.lines().filter(|line| line.contains("_TOOL_NAME = \"acorn_")).count();
    let names = tool_names();
    assert_eq!(names.len(), defined);
    names
        .iter()
        .for_each(|name| assert!(ADAPTER.contains(&format!("_TOOL_NAME = \"{name}\"")), "{name}"));
}
#[test]
fn test_every_tool_opens_its_page_if_it_has_one() {
    let pages = tool_names()
        .into_iter()
        .map(|name| (ToolPage::of(&name).map(|page| (page.address(), page.label())), name))
        .collect::<Vec<_>>();
    let expected = [
        ("acorn_assess_fair_metadata", "/review#fair", "Review · FAIR assessment"),
        ("acorn_check_readability", "/review#readability", "Review · Readability"),
        ("acorn_compare_big_o", "/big-o", "Code · Big-O"),
        ("acorn_crosswalk_metadata", "/crosswalk", "Convert"),
        ("acorn_diff_content", "/diff", "Compare"),
        ("acorn_discover_persistent_identifiers", "/discover", "Discover"),
        ("acorn_export_schema", "", ""),
        ("acorn_format_metadata", "/format", "Format"),
        ("acorn_inspect_persistent_identifier", "/inspect", "Inspect"),
        ("acorn_parse_acre_metadata", "/review#metadata-standard", "Review · Metadata"),
        ("acorn_validate_metadata_standard", "/review#metadata-standard", "Review · Metadata"),
        ("acorn_validate_research_activity", "/review#metadata-standard", "Review · Metadata"),
        ("acorn_validate_workspace_settings", "/settings", "Settings"),
    ]
    .map(|(name, address, label)| ((!address.is_empty()).then(|| (address.to_owned(), label)), name.to_owned()));
    assert_eq!(pages, expected);
    assert_eq!(ToolPage::of("open_page"), None);
    assert_eq!(ToolPage::of("unknown"), None);
}
#[test]
fn test_input_lists_required_fields_first() {
    let schema = json!({
        "additionalProperties": false,
        "properties": {
            "assumptions": { "default": {}, "description": "Growth of a symbol.", "type": "object" },
            "left": { "type": "string" },
            "mode": { "enum": ["json-patch", "unified"], "type": "string" }
        },
        "required": ["left", "mode"],
        "type": "object"
    });
    let input = serde_json::from_value::<InputSchema>(schema).unwrap();
    let fields = input
        .fields()
        .into_iter()
        .map(|(name, field, required)| (name.as_str(), field.choices.len(), required))
        .collect::<Vec<_>>();
    assert_eq!(fields, [("left", 0, true), ("mode", 2, true), ("assumptions", 0, false)]);
    assert_eq!(input.count(), "2 required · 1 optional");
}
