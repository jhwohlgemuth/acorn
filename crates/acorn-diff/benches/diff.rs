#![allow(clippy::arithmetic_side_effects, clippy::expect_used, missing_docs)]
use acorn_diff::{unified_diff, ArrayDiffStrategy, DiffValue, JsonDiffOptions, UnifiedDiffOptions};
use core::hint::black_box;
use criterion::{criterion_group, criterion_main, BenchmarkId, Criterion};
use serde_json::{json, Map, Value};

const SIZES: [usize; 3] = [16, 256, 4096];

/// Builds a line sequence that shares few aligned lines with another `modulus`, the slow case for Myers' algorithm.
fn interleaved(size: usize, modulus: usize) -> String {
    (0..size).map(|index| format!("line {}\n", index * index % modulus)).collect()
}
fn object(size: usize, changed: Option<usize>) -> Value {
    Value::Object(
        (0..size)
            .map(|index| (format!("field-{index:05}"), json!(if Some(index) == changed { -1 } else { index as i64 })))
            .collect::<Map<String, Value>>(),
    )
}
fn sequence(values: impl IntoIterator<Item = i64>) -> Value {
    Value::Array(values.into_iter().map(Value::from).collect())
}
fn lines(size: usize, changed: Option<usize>) -> String {
    (0..size)
        .map(|index| if Some(index) == changed { "changed line\n" } else { "repeated line\n" })
        .collect()
}
fn patch_label(size: usize, before: &Value, after: &Value) -> String {
    let patch = before.diff(after);
    format!(
        "{size}/ops={}/bytes={}",
        patch.operations().len(),
        serde_json::to_string(&patch).expect("serializable patch").len()
    )
}
fn bench_ceilings(criterion: &mut Criterion) {
    let mut group = criterion.benchmark_group("diff.ceiling");
    let sequence_options = JsonDiffOptions::new().with_array_strategy(ArrayDiffStrategy::Sequence);
    let half = sequence_options.max_alignment_work().isqrt() / 2;
    let (before, after) = (sequence(0..half as i64), sequence((0..half as i64).map(|value| -1 - value)));
    group.sample_size(10);
    group.bench_function(BenchmarkId::new("sequence_disjoint", half), |bencher| {
        bencher.iter(|| sequence_options.diff(black_box(&before), black_box(&after)))
    });
    let options = UnifiedDiffOptions::new();
    [options.max_lines() / 4, options.max_lines()].into_iter().for_each(|size| {
        let (before, after) = (interleaved(size, 997), interleaved(size, 1009));
        group.bench_function(BenchmarkId::new("unified_interleaved", size), |bencher| {
            bencher.iter(|| options.diff(black_box(&before), black_box(&after), "before", "after"))
        });
    });
    group.finish();
}
fn bench_json(criterion: &mut Criterion) {
    let mut group = criterion.benchmark_group("diff.json");
    SIZES.into_iter().for_each(|size| {
        let cases = [
            ("object_one_field", object(size, None), object(size, Some(size / 2))),
            ("array_append", sequence(0..size as i64), sequence(0..=size as i64)),
            (
                "array_front_insert",
                sequence(0..size as i64),
                sequence(core::iter::once(-1).chain(0..size as i64)),
            ),
        ];
        cases.iter().for_each(|(name, before, after)| {
            group.bench_with_input(BenchmarkId::new(*name, patch_label(size, before, after)), &size, |bencher, _| {
                bencher.iter(|| black_box(before).diff(black_box(after)))
            });
            [("bounded", ArrayDiffStrategy::Positional), ("sequence", ArrayDiffStrategy::Sequence)]
                .into_iter()
                .for_each(|(suffix, strategy)| {
                    let options = JsonDiffOptions::new().with_array_strategy(strategy).with_max_alignment_work(usize::MAX);
                    let operations = options.diff(before, after).expect("within limits").len();
                    let identifier = BenchmarkId::new(format!("{name}_{suffix}"), format!("{size}/ops={operations}"));
                    group.bench_with_input(identifier, &size, |bencher, _| {
                        bencher.iter(|| options.diff(black_box(before), black_box(after)))
                    });
                });
        });
    });
    group.finish();
}
fn bench_unified(criterion: &mut Criterion) {
    let mut group = criterion.benchmark_group("diff.unified");
    SIZES.into_iter().for_each(|size| {
        let before = lines(size, None);
        let after = lines(size, Some(size / 2));
        let bytes = unified_diff(&before, &after, "before", "after").len();
        group.bench_with_input(
            BenchmarkId::new("repetitive_one_line", format!("{size}/bytes={bytes}")),
            &size,
            |bencher, _| bencher.iter(|| unified_diff(black_box(&before), black_box(&after), "before", "after")),
        );
        let options = UnifiedDiffOptions::new();
        group.bench_with_input(BenchmarkId::new("repetitive_one_line_bounded", size), &size, |bencher, _| {
            bencher.iter(|| options.diff(black_box(&before), black_box(&after), "before", "after"))
        });
    });
    group.finish();
}
criterion_group!(benches, bench_ceilings, bench_json, bench_unified);
criterion_main!(benches);
