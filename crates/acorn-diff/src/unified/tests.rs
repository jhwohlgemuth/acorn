use super::unified_diff;
use crate::{DiffError, Limit, MissingNewlineHint, UnifiedDiffOptions};
use alloc::{format, string::String};
use core::fmt;

/// A sink that always fails.
struct FailingSink;
/// A sink that keeps everything it receives.
struct RecordingSink(String);
impl fmt::Write for FailingSink {
    fn write_str(&mut self, _: &str) -> fmt::Result {
        Err(fmt::Error)
    }
}
impl fmt::Write for RecordingSink {
    fn write_str(&mut self, text: &str) -> fmt::Result {
        self.0.push_str(text);
        Ok(())
    }
}
fn exceeded(limit: Limit, maximum: usize) -> DiffError {
    DiffError::LimitExceeded { limit, maximum }
}

#[test]
fn test_bounded_diff_matches_compatibility_wrapper_by_default() {
    let before = (0..20).map(|index| format!("line-{index}\n")).collect::<String>();
    let after = before.replace("line-7", "changed-7");
    let bounded = UnifiedDiffOptions::new().diff(&before, &after, "a/file", "b/file");
    assert_eq!(bounded, Ok(unified_diff(&before, &after, "a/file", "b/file")));
}
#[test]
fn test_bounds_input_bytes_at_below_and_above_limit() {
    let options = UnifiedDiffOptions::new();
    assert!(options.with_max_input_bytes(4).diff("abc\n", "abd\n", "a", "b").is_ok());
    assert!(options.with_max_input_bytes(5).diff("abc\n", "abd\n", "a", "b").is_ok());
    let before = options.with_max_input_bytes(3).diff("abc\n", "", "a", "b");
    assert_eq!(before, Err(exceeded(Limit::InputBytes, 3)));
    let after = options.with_max_input_bytes(3).diff("", "abc\n", "a", "b");
    assert_eq!(after, Err(exceeded(Limit::InputBytes, 3)));
}
#[test]
fn test_bounds_lines_at_below_and_above_limit() {
    let options = UnifiedDiffOptions::new();
    assert!(options.with_max_lines(2).diff("a\nb", "a\nc\n", "a", "b").is_ok());
    assert!(options.with_max_lines(3).diff("a\nb", "a\nc\n", "a", "b").is_ok());
    assert_eq!(options.with_max_lines(1).diff("a\nb", "a\n", "a", "b"), Err(exceeded(Limit::Lines, 1)));
    assert_eq!(options.with_max_lines(1).diff("a\n", "a\nc\n", "a", "b"), Err(exceeded(Limit::Lines, 1)));
}
#[test]
fn test_bounds_output_bytes_at_below_and_above_limit() {
    let expected = unified_diff("old\n", "new\n", "a", "b");
    let options = UnifiedDiffOptions::new().with_max_output_bytes(expected.len());
    assert_eq!(options.diff("old\n", "new\n", "a", "b"), Ok(expected.clone()));
    let roomy = options.with_max_output_bytes(expected.len().saturating_add(1));
    assert_eq!(roomy.diff("old\n", "new\n", "a", "b"), Ok(expected.clone()));
    let maximum = expected.len().saturating_sub(1);
    let tight = options.with_max_output_bytes(maximum).diff("old\n", "new\n", "a", "b");
    assert_eq!(tight, Err(exceeded(Limit::OutputBytes, maximum)));
}
#[test]
fn test_configures_context_radius_and_missing_newline_hint() {
    let options = UnifiedDiffOptions::new()
        .with_context_radius(0)
        .with_missing_newline_hint(MissingNewlineHint::Omit);
    let output = options.diff("keep\nold", "keep\nnew", "a", "b").expect("small inputs fit");
    assert_eq!(output, "--- a\n+++ b\n@@ -2 +2 @@\n-old\n+new\n");
    let hinted = options
        .with_missing_newline_hint(MissingNewlineHint::Show)
        .diff("keep\nold", "keep\nnew", "a", "b");
    assert!(hinted.expect("small inputs fit").contains("\\ No newline at end of file"));
}
#[test]
fn test_context_radius_splits_distant_hunks() {
    let before = (0..20).map(|index| format!("before-{index}\n")).collect::<String>();
    let after = before.replace("before-0", "after-0").replace("before-19", "after-19");
    let output = unified_diff(&before, &after, "a/file", "b/file");
    assert_eq!(output.lines().filter(|line| line.starts_with("@@")).count(), 2);
    assert!(!output.contains(" before-10"));
}
#[test]
fn test_crlf_lines_remain_lossless() {
    let output = unified_diff("same\r\nold\r\n", "same\r\nnew\r\n", "a/file", "b/file");
    assert!(output.contains("-old\r\n"));
    assert!(output.contains("+new\r\n"));
}
#[test]
fn test_escapes_header_labels_onto_one_line() {
    let label = "a\\b\tc\rd\ne\u{1b}[31mf\0g\u{7f}h\u{9b}i";
    let output = unified_diff("old\n", "new\n", label, "b/☃");
    let header = output.lines().next().expect("header line");
    assert_eq!(header, r"--- a\\b\tc\rd\ne\x1b[31mf\x00g\x7fh\u{9b}i");
    assert_eq!(output.lines().nth(1), Some("+++ b/☃"));
    assert!(output.lines().nth(2).is_some_and(|line| line.starts_with("@@")));
    assert!(!output.chars().any(|character| character.is_control() && character != '\n'));
}
#[test]
fn test_escapes_literal_escape_spellings_distinctly() {
    let literal = unified_diff("old\n", "new\n", r"a\nb", "b");
    let control = unified_diff("old\n", "new\n", "a\nb", "b");
    assert!(literal.starts_with(r"--- a\\nb"));
    assert!(control.starts_with(r"--- a\nb"));
    assert_ne!(literal, control);
}
#[test]
fn test_equal_content_has_no_diff() {
    assert!(unified_diff("same\n", "same\n", "a/file", "b/file").is_empty());
}
#[test]
fn test_includes_labels_hunk_and_missing_newline_hint() {
    let output = unified_diff("one\ntwo", "one\nthree", "a/file", "b/file");
    assert!(output.starts_with("--- a/file\n+++ b/file\n@@"));
    assert!(output.contains("-two"));
    assert!(output.contains("+three"));
    assert!(output.contains("\\ No newline at end of file"));
}
#[test]
fn test_reports_failing_sink() {
    let written = UnifiedDiffOptions::new().write("old\n", "new\n", "a", "b", &mut FailingSink);
    assert_eq!(written, Err(DiffError::Sink));
}
#[test]
fn test_unescaped_content_remains_raw() {
    let output = unified_diff("old\u{1b}[2J\n", "new\t\u{7f}\n", "a", "b");
    assert!(output.contains("-old\u{1b}[2J\n"));
    assert!(output.contains("+new\t\u{7f}\n"));
}
#[test]
fn test_writer_never_exceeds_output_ceiling() {
    let before = (0..200).map(|index| format!("before-{index}\n")).collect::<String>();
    let after = before.replace("before-", "after-");
    let full = unified_diff(&before, &after, "a", "b");
    (0..full.len()).step_by(97).for_each(|maximum| {
        let mut sink = RecordingSink(String::new());
        let options = UnifiedDiffOptions::new().with_max_output_bytes(maximum);
        let written = options.write(&before, &after, "a", "b", &mut sink);
        assert_eq!(written, Err(exceeded(Limit::OutputBytes, maximum)));
        assert!(sink.0.len() <= maximum);
        assert!(full.starts_with(&sink.0));
    });
}
#[test]
fn test_zero_limits_accept_empty_inputs_and_reject_content() {
    let options = UnifiedDiffOptions::new()
        .with_max_input_bytes(0)
        .with_max_lines(0)
        .with_max_output_bytes(0);
    assert_eq!(options.diff("", "", "a", "b"), Ok(String::new()));
    assert_eq!(options.diff("x", "", "a", "b"), Err(exceeded(Limit::InputBytes, 0)));
    let no_output = UnifiedDiffOptions::new().with_max_output_bytes(0);
    assert_eq!(no_output.diff("same\n", "same\n", "a", "b"), Ok(String::new()));
    assert_eq!(no_output.diff("old\n", "new\n", "a", "b"), Err(exceeded(Limit::OutputBytes, 0)));
}
