use super::{ArrayDiffStrategy, DiffError, JsonDiffOptions, Limit, MissingNewlineHint, UnifiedDiffOptions};
use alloc::string::ToString;

#[test]
fn test_diff_error_display_names_limit_and_maximum() {
    let error = DiffError::LimitExceeded {
        limit: Limit::OutputBytes,
        maximum: 12,
    };
    assert_eq!(error.to_string(), "diff exceeded the output byte limit of 12");
    assert_eq!(DiffError::Sink.to_string(), "diff output sink failed");
}
#[test]
fn test_json_options_builders_set_each_field() {
    let options = JsonDiffOptions::new()
        .with_array_strategy(ArrayDiffStrategy::Positional)
        .with_max_alignment_work(1)
        .with_max_depth(2)
        .with_max_nodes(3)
        .with_max_operations(4)
        .with_max_output_bytes(5);
    assert_eq!(options.array_strategy(), ArrayDiffStrategy::Positional);
    assert_eq!(
        [
            options.max_alignment_work(),
            options.max_depth(),
            options.max_nodes(),
            options.max_operations(),
            options.max_output_bytes()
        ],
        [1, 2, 3, 4, 5]
    );
}
#[test]
fn test_json_options_default_matches_new_and_is_positional() {
    let options = JsonDiffOptions::default();
    assert_eq!(options, JsonDiffOptions::new());
    assert_eq!(options.array_strategy(), ArrayDiffStrategy::Positional);
    assert_eq!(options.max_depth(), 128);
    assert_eq!(options.max_nodes(), 1_000_000);
    assert_eq!(options.max_operations(), 100_000);
    assert_eq!(options.max_output_bytes(), 64 * 1024 * 1024);
    assert_eq!(options.max_alignment_work(), 1_000_000);
}
#[test]
fn test_limit_display_names_every_resource() {
    let names = [
        Limit::AlignmentWork,
        Limit::Depth,
        Limit::InputBytes,
        Limit::Lines,
        Limit::Nodes,
        Limit::Operations,
        Limit::OutputBytes,
    ]
    .map(|limit| limit.to_string());
    assert_eq!(
        names,
        ["alignment work", "depth", "input byte", "line", "node", "operation", "output byte"].map(ToString::to_string)
    );
}
#[test]
fn test_unified_options_builders_set_each_field() {
    let options = UnifiedDiffOptions::new()
        .with_context_radius(0)
        .with_max_input_bytes(1)
        .with_max_lines(2)
        .with_max_output_bytes(3)
        .with_missing_newline_hint(MissingNewlineHint::Omit);
    assert_eq!(
        [
            options.context_radius(),
            options.max_input_bytes(),
            options.max_lines(),
            options.max_output_bytes()
        ],
        [0, 1, 2, 3]
    );
    assert_eq!(options.missing_newline_hint(), MissingNewlineHint::Omit);
}
#[test]
fn test_unified_options_default_matches_compatibility_wrapper() {
    let options = UnifiedDiffOptions::default();
    assert_eq!(options, UnifiedDiffOptions::new());
    assert_eq!(options.context_radius(), 3);
    assert_eq!(options.missing_newline_hint(), MissingNewlineHint::Show);
    assert_eq!(options.max_input_bytes(), 16 * 1024 * 1024);
    assert_eq!(options.max_lines(), 200_000);
    assert_eq!(options.max_output_bytes(), 64 * 1024 * 1024);
}
#[test]
fn test_zero_limits_are_kept_rather_than_defaulted() {
    let json = JsonDiffOptions::new().with_max_depth(0).with_max_nodes(0).with_max_operations(0);
    assert_eq!([json.max_depth(), json.max_nodes(), json.max_operations()], [0, 0, 0]);
    let unified = UnifiedDiffOptions::new()
        .with_max_input_bytes(0)
        .with_max_lines(0)
        .with_max_output_bytes(0);
    assert_eq!([unified.max_input_bytes(), unified.max_lines(), unified.max_output_bytes()], [0, 0, 0]);
}
