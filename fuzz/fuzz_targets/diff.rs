#![no_main]
use acorn_diff::{ArrayDiffStrategy, DiffError, JsonDiffOptions, JsonPatch, UnifiedDiffOptions};
use core::str;
use libfuzzer_sys::fuzz_target;
use serde_json::Value;

/// Separates the original input from the revised input; it never occurs in UTF-8 text.
const SEPARATOR: u8 = 0xff;

/// Applies a headerless unified diff with LF-only line semantics, independently of the renderer.
fn apply_unified(before: &str, hunks: &str) -> String {
    let original = before.split_inclusive('\n').collect::<Vec<_>>();
    let rendered = hunks.split_inclusive('\n').collect::<Vec<_>>();
    let (output, next) = rendered
        .iter()
        .enumerate()
        .fold((String::new(), 0_usize), |(output, next), (index, line)| {
            let unterminated = rendered.get(index + 1).is_some_and(|following| following.starts_with('\\'));
            let text = match unterminated {
                | true => line[1..].strip_suffix('\n').expect("rendered lines end in a line feed"),
                | false => &line[1..],
            };
            match line.as_bytes()[0] {
                | b'@' => {
                    let start = hunk_start(line);
                    (output + &original[next..start].concat(), start)
                }
                | b' ' => {
                    assert_eq!(original[next], text, "context must match the original");
                    (output + text, next + 1)
                }
                | b'-' => {
                    assert_eq!(original[next], text, "removal must match the original");
                    (output, next + 1)
                }
                | b'+' => (output + text, next),
                | b'\\' => (output, next),
                | tag => panic!("unexpected line tag {tag}"),
            }
        });
    output + &original[next..].concat()
}
fn exercise_json(before: &str, after: &str) {
    if let (Ok(before), Ok(after)) = (serde_json::from_str::<Value>(before), serde_json::from_str::<Value>(after)) {
        [ArrayDiffStrategy::Positional, ArrayDiffStrategy::Sequence]
            .into_iter()
            .for_each(|strategy| {
                let options = JsonDiffOptions::new().with_array_strategy(strategy);
                let patch = options.diff(&before, &after).expect("fuzz inputs fit the default limits");
                let length = serialized(&patch).len();
                let exact = options.with_max_operations(patch.len()).with_max_output_bytes(length);
                assert_eq!(exact.diff(&before, &after).as_ref(), Ok(&patch), "limits must be inclusive");
                assert!(options.with_max_output_bytes(length - 1).diff(&before, &after).is_err());
                let oracle = serde_json::from_str::<json_patch::Patch>(&serialized(&patch)).expect("valid RFC 6902 patch");
                let mut actual = before.clone();
                json_patch::patch(&mut actual, &oracle).expect("patch must apply");
                assert_eq!(actual, after, "patch must produce the revised value");
            });
    }
}
fn exercise_unified(before: &str, after: &str) {
    let options = UnifiedDiffOptions::new();
    let output = options.diff(before, after, before, after).expect("fuzz inputs fit the default limits");
    assert_eq!(output.is_empty(), before == after, "only equal inputs have no diff");
    if !output.is_empty() {
        let (first, rest) = output.split_once('\n').expect("original label line");
        let (second, hunks) = rest.split_once('\n').expect("revised label line");
        assert!(first.starts_with("--- ") && second.starts_with("+++ ") && hunks.starts_with("@@ -"));
        assert!(!first.chars().chain(second.chars()).any(char::is_control), "labels must be escaped");
        assert_eq!(apply_unified(before, hunks), after, "diff must produce the revised text");
        let maximum = output.len() - 1;
        let mut truncated = String::new();
        let limited = options.with_max_output_bytes(maximum).write(before, after, before, after, &mut truncated);
        assert!(matches!(limited, Err(DiffError::LimitExceeded { .. })));
        assert!(truncated.len() <= maximum && output.starts_with(&truncated));
    }
}
/// Reads the zero-based original line where a hunk starts.
fn hunk_start(header: &str) -> usize {
    let range = header
        .strip_prefix("@@ -")
        .and_then(|rest| rest.split_once(" +"))
        .map(|(old, _)| old)
        .expect("hunk header");
    let (start, count) = range.split_once(',').unwrap_or((range, "1"));
    let start = start.parse::<usize>().expect("hunk start");
    match count {
        | "0" => start,
        | _ => start - 1,
    }
}
fn serialized(patch: &JsonPatch) -> String {
    serde_json::to_string(patch).expect("serializable patch")
}
fuzz_target!(|data: &[u8]| {
    let mut inputs = data.splitn(2, |byte| *byte == SEPARATOR).map(str::from_utf8);
    if let (Some(Ok(before)), Some(Ok(after))) = (inputs.next(), inputs.next()) {
        exercise_unified(before, after);
        exercise_json(before, after);
    }
});
