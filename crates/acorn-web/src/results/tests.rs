use super::*;
use crate::page_settings::PageSettings;
use dioxus::core::Mutation;
use serde_json::json;

/// Give a result the saved settings that the app provides, with nothing saved.
fn with_page_settings(dom: VirtualDom) -> VirtualDom {
    dom.in_scope(ScopeId::ROOT, || provide_context(PageSettings::load()));
    dom
}
#[test]
fn test_complexity_samples_plot_submitted_expressions_and_assumptions() {
    let assumptions = json!({"n": "growing", "k": "fixed-positive"});
    let samples = complexity_samples("O(n log n + k)", "O(n^2)", &assumptions).expect("supported expressions should produce samples");
    assert_eq!(samples.len(), 13);
    assert_eq!(samples.first().copied(), Some(ComplexitySample { n: 1, left: 2.0, right: 1.0 }));
    assert_eq!(
        samples.last().copied(),
        Some(ComplexitySample {
            n: 4096,
            left: 4096.0 * 4096.0_f64.ln() + 2.0,
            right: 16_777_216.0
        })
    );
    let path = complexity_path(
        &samples,
        samples.iter().map(|sample| sample.right.ln_1p()).fold(0.0_f64, f64::max),
        |sample| sample.left,
    );
    assert!(path.starts_with('M'), "path must begin with a move: {path}");
    assert_eq!(path.matches('L').count(), 12, "path must connect every sample: {path}");
    let fast = complexity_samples("O(n^n)", "O(n^2)", &assumptions).expect("finite prefix should remain graphable");
    assert_eq!(fast.last().map(|sample| sample.n), Some(128));
    assert!(complexity_samples("O(polylog(n))", "O(n)", &assumptions).is_none());
}
#[test]
fn test_json_patch_hierarchy_preserves_operation_details() {
    let value = json!({
        "changed": true,
        "mode": "json-patch",
        "operations": [
            {"op": "add", "path": "/authors/0", "value": {"name": "Ada"}},
            {"op": "move", "from": "/draft", "path": "/published"}
        ]
    });
    let mut dom = with_page_settings(VirtualDom::new_with_props(Difference, DifferenceProps { value }));
    let mutations = dom.rebuild_to_vec();
    let text = mutations
        .edits
        .iter()
        .filter_map(|edit| match edit {
            | Mutation::CreateTextNode { value, .. } | Mutation::SetText { value, .. } => Some(value.as_str()),
            | _ => None,
        })
        .collect::<Vec<_>>();
    for expected in ["1", "add", "/authors/0", "Ada", "2", "move", "/draft", "/published"] {
        assert!(text.contains(&expected), "missing {expected:?}: {text:?}");
    }
}
#[test]
fn test_latex_notation_converts_parsed_expressions_only() {
    let latex = latex_notation("O(n log n)").expect("valid notation should convert");
    assert_ne!(latex, "O(n log n)");
    assert!(latex.contains("log"), "LaTeX should keep the logarithm: {latex}");
    assert_eq!(latex_notation("not big o"), None);
}
#[test]
fn test_validation_places_unlocated_checks_before_source_groups() {
    let value = Rc::new(json!({"valid": false, "diagnostics": [
        {"category": "schema", "path": "$.title", "message": "Located title", "line": 1, "character": 2},
        {"category": "schema", "path": "$.missing", "message": "Missing field"},
    ]}));
    let mut dom = with_page_settings(VirtualDom::new_with_props(
        Validation,
        ValidationProps {
            value,
            source: None,
            tool: Tool::Activity,
        },
    ));
    let mutations = dom.rebuild_to_vec();
    let text = mutations
        .edits
        .iter()
        .filter_map(|edit| match edit {
            | Mutation::CreateTextNode { value, .. } | Mutation::SetText { value, .. } => Some(value.as_str()),
            | _ => None,
        })
        .collect::<Vec<_>>();
    let document = text
        .iter()
        .position(|value| *value == "Document checks")
        .expect("document group should render");
    let schema = text.iter().position(|value| *value == "Schema").expect("source group should render");
    assert!(document < schema, "document checks should precede source groups: {text:?}");
    for message in ["Missing field", "Located title"] {
        assert_eq!(
            text.iter().filter(|value| **value == message).count(),
            1,
            "{message} should render once: {text:?}"
        );
    }
}
#[test]
fn test_validation_shows_a_lone_diagnostic_that_the_filter_would_hide() {
    let value = Rc::new(json!({"valid": true, "diagnostics": [
        {"category": "schema", "severity": "suggestion", "path": "a", "message": "Suggestion issue"},
    ]}));
    let tool = Tool::Activity;
    let mut dom = with_page_settings(VirtualDom::new_with_props(Validation, ValidationProps { value, source: None, tool }));
    let mutations = dom.rebuild_to_vec();
    let shown = mutations.edits.iter().any(|edit| match edit {
        | Mutation::CreateTextNode { value, .. } | Mutation::SetText { value, .. } => value == "Suggestion issue",
        | _ => false,
    });
    assert!(shown, "a single diagnostic has no Settings section to bring it back");
}
#[test]
fn test_validation_shows_only_errors_and_warnings_by_default() {
    let value = Rc::new(json!({"valid": false, "diagnostics": [
        {"category": "schema", "severity": "error", "path": "a", "message": "Error issue"},
        {"category": "schema", "severity": "warning", "path": "b", "message": "Warning issue"},
        {"category": "schema", "severity": "suggestion", "path": "c", "message": "Suggestion issue"},
        {"category": "schema", "severity": "info", "path": "d", "message": "Info issue"},
    ]}));
    let mut dom = with_page_settings(VirtualDom::new_with_props(
        Validation,
        ValidationProps {
            value,
            source: None,
            tool: Tool::Activity,
        },
    ));
    let mutations = dom.rebuild_to_vec();
    let text = mutations
        .edits
        .iter()
        .filter_map(|edit| match edit {
            | Mutation::CreateTextNode { value, .. } | Mutation::SetText { value, .. } => Some(value.as_str()),
            | _ => None,
        })
        .collect::<Vec<_>>();
    assert!(text.contains(&"Error issue"), "errors visible: {text:?}");
    assert!(text.contains(&"Warning issue"), "warnings visible: {text:?}");
    assert!(!text.contains(&"Suggestion issue"), "suggestions hidden: {text:?}");
    assert!(!text.contains(&"Info issue"), "info hidden: {text:?}");
}
#[test]
fn test_validation_truncates_visible_diagnostics_and_reports_full_count() {
    let diagnostics = (0..101)
        .map(|index| json!({"category": "schema", "severity": "error", "path": format!("field.{index}"), "message": format!("Issue {index}")}))
        .collect::<Vec<_>>();
    let value = Rc::new(json!({"valid": false, "diagnostics": diagnostics}));
    let mut dom = with_page_settings(VirtualDom::new_with_props(
        Validation,
        ValidationProps {
            value,
            source: None,
            tool: Tool::Activity,
        },
    ));
    let mutations = dom.rebuild_to_vec();
    let text = mutations
        .edits
        .iter()
        .filter_map(|edit| match edit {
            | Mutation::CreateTextNode { value, .. } | Mutation::SetText { value, .. } => Some(value.as_str()),
            | _ => None,
        })
        .collect::<Vec<_>>();
    assert!(text.iter().any(|item| item.contains("101 diagnostics")), "full count: {text:?}");
    assert!(text.contains(&"Showing 100 of 101 diagnostics"));
    assert_eq!(text.iter().filter(|item| item.starts_with("Issue ")).count(), 100);
    assert!(!text.contains(&"Issue 100"));
}
