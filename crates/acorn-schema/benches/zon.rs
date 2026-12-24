//! ZON codec benchmarks for flat, nested and tabular documents.
use acorn_schema::standard::zon;
use core::hint::black_box;
use criterion::{criterion_group, criterion_main, BenchmarkId, Criterion, Throughput};
use serde_json::{json, Map, Value};

fn benchmark_codec(c: &mut Criterion) {
    let documents = [("flat", flat()), ("nested", nested()), ("tabular", tabular())];
    let mut group = c.benchmark_group("zon");
    documents.into_iter().for_each(|(name, value)| {
        zon::encode(&value).ok().into_iter().for_each(|encoded| {
            group.throughput(Throughput::Bytes(encoded.len() as u64));
            group.bench_with_input(BenchmarkId::new("encode", name), &value, |b, value| {
                b.iter(|| zon::encode(black_box(value)))
            });
            group.bench_with_input(BenchmarkId::new("decode", name), &encoded, |b, encoded| {
                b.iter(|| zon::decode_value(black_box(encoded)));
            });
        });
    });
    group.finish();
}
fn flat() -> Value {
    (0..1_000)
        .map(|index| (format!("key_{index}"), json!(format!("Plain value number {index}"))))
        .collect::<Map<_, _>>()
        .into()
}
fn nested() -> Value {
    let item = |index: i32| json!({"id": index, "score": 0.5, "tags": ["a", "b, c", {"deep": [index, [{"text": "say \"hi\"\n"}]]}]});
    json!({"root": (0..200).map(item).collect::<Vec<_>>()})
}
fn tabular() -> Value {
    let row = |index: i32| json!({"active": index % 2 == 0, "id": index, "name": format!("Person {index}"), "note": format!("Smith, \"{index}\"")});
    json!({"rows": (0..1_000).map(row).collect::<Vec<_>>()})
}
criterion_group!(benches, benchmark_codec);
criterion_main!(benches);
