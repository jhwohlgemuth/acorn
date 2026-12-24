#![allow(clippy::arithmetic_side_effects, clippy::expect_used, missing_docs)]
//! Reports heap blocks, total bytes and peak bytes for each benchmark case.
//!
//! This is separate from the timing benchmark because the profiling allocator slows every allocation.
use acorn_diff::{ArrayDiffStrategy, JsonDiffOptions, UnifiedDiffOptions};
use core::hint::black_box;
use dhat::{Alloc, HeapStats, Profiler};
use serde_json::{json, Map, Value};

#[global_allocator]
static ALLOCATOR: Alloc = Alloc;
const SIZES: [usize; 3] = [16, 256, 4096];

fn lines(size: usize, changed: Option<usize>) -> String {
    (0..size)
        .map(|index| if Some(index) == changed { "changed line\n" } else { "repeated line\n" })
        .collect()
}
fn object(size: usize, changed: Option<usize>) -> Value {
    Value::Object(
        (0..size)
            .map(|index| (format!("field-{index:05}"), json!(if Some(index) == changed { -1 } else { index as i64 })))
            .collect::<Map<String, Value>>(),
    )
}
/// Runs `operation` once under a fresh profiler and prints its heap use.
fn report<T>(name: &str, size: usize, operation: impl FnOnce() -> T) {
    let profiler = Profiler::builder().testing().build();
    let output = black_box(operation());
    let HeapStats {
        total_blocks,
        total_bytes,
        max_bytes,
        ..
    } = HeapStats::get();
    drop(output);
    drop(profiler);
    println!("| {name} | {size} | {total_blocks} | {total_bytes} | {max_bytes} |");
}
fn sequence(values: impl IntoIterator<Item = i64>) -> Value {
    Value::Array(values.into_iter().map(Value::from).collect())
}
fn main() {
    let positional = JsonDiffOptions::new().with_max_alignment_work(usize::MAX);
    let aligned = positional.with_array_strategy(ArrayDiffStrategy::Sequence);
    println!("| Case | Size | Blocks | Total bytes | Peak bytes |\n|---|---:|---:|---:|---:|");
    SIZES.into_iter().for_each(|size| {
        let elements = size as i64;
        let (before, after) = (object(size, None), object(size, Some(size / 2)));
        report("Object, one field changed", size, || positional.diff(&before, &after));
        let (before, after) = (sequence(0..elements), sequence(-1..elements));
        report("Array front insert, positional", size, || positional.diff(&before, &after));
        report("Array front insert, sequence", size, || aligned.diff(&before, &after));
        let (before, after) = (sequence(0..elements), sequence(0..=elements));
        report("Array append, positional", size, || positional.diff(&before, &after));
        let (before, after) = (lines(size, None), lines(size, Some(size / 2)));
        report("Unified, one line changed", size, || {
            UnifiedDiffOptions::new().diff(&before, &after, "before", "after")
        });
    });
}
