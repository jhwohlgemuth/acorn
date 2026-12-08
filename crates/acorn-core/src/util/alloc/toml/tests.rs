use super::{decode_toml_value, encode_toml_value, MAX_TOML_BYTES};
use crate::prelude::alloc::{format, ToString};
use proptest::prelude::*;
use serde_json::{json, Value};

proptest! {
    #[test]
    fn test_toml_value_round_trips_null_free_objects(
        name in "[a-z]{1,12}", count in any::<i64>(), ratio in -1.0e9_f64..1.0e9, tags in proptest::collection::vec("[a-z]{0,8}", 0..4), flag in any::<bool>(),
    ) {
        let value = json!({"name": name, "count": count, "ratio": ratio, "nested": {"tags": tags, "flag": flag}, "list": [{"id": 1}, {"id": 2}]});
        let encoded = encode_toml_value(&value).expect("null-free object encodes");
        prop_assert_eq!(decode_toml_value(&encoded).expect("encoded TOML decodes"), value);
    }
}
#[test]
fn test_decode_toml_value_converts_date_times_to_strings() {
    let value = decode_toml_value("offset = 1979-05-27T07:32:00Z\nlocal = 1979-05-27T07:32:00\ndate = 1979-05-27\ntime = 07:32:00\n")
        .expect("date-times decode");
    assert_eq!(
        value,
        json!({"offset": "1979-05-27T07:32:00Z", "local": "1979-05-27T07:32:00", "date": "1979-05-27", "time": "07:32:00"})
    );
}
#[test]
fn test_decode_toml_value_decodes_nested_tables_and_arrays() {
    let value =
        decode_toml_value("title = \"ACORN\"\n[meta]\nversion = 2\ntags = [\"a\", \"b\"]\n[[sections]]\nname = \"one\"\n").expect("TOML decodes");
    assert_eq!(
        value,
        json!({"title": "ACORN", "meta": {"version": 2, "tags": ["a", "b"]}, "sections": [{"name": "one"}]})
    );
}
#[test]
fn test_decode_toml_value_rejects_input_above_size_limit() {
    let content = format!("text = \"{}\"\n", "a".repeat(MAX_TOML_BYTES));
    assert!(decode_toml_value(&content).is_err_and(|why| why.contains("byte limit")));
}
#[test]
fn test_decode_toml_value_rejects_invalid_toml_and_excessive_nesting() {
    let nested = format!("value = {}1{}\n", "[".repeat(200), "]".repeat(200));
    assert!(decode_toml_value("title = ").is_err());
    assert!(decode_toml_value(&nested).is_err());
}
#[test]
fn test_decode_toml_value_rejects_non_finite_floats() {
    assert!(decode_toml_value("value = nan\n").is_err_and(|why| why.contains("JSON")));
    assert!(decode_toml_value("value = inf\n").is_err());
}
#[test]
fn test_encode_toml_value_drops_null_keys_at_any_depth() {
    let value = json!({"name": "ACORN", "missing": null, "meta": {"version": 1, "license": null}});
    let encoded = encode_toml_value(&value).expect("nulls are dropped");
    assert_eq!(
        decode_toml_value(&encoded).expect("encoded TOML decodes"),
        json!({"name": "ACORN", "meta": {"version": 1}})
    );
}
#[test]
fn test_encode_toml_value_rejects_unrepresentable_values() {
    assert!(encode_toml_value(&json!(["root", "array"])).is_err_and(|why| why.contains("root")));
    assert!(encode_toml_value(&json!({"items": [1, null]})).is_err_and(|why| why.contains("array")));
    assert!(encode_toml_value(&json!({"big": u64::MAX})).is_err_and(|why| why.contains(&i64::MAX.to_string())));
    assert!(encode_toml_value(&Value::Null).is_err());
}
#[test]
fn test_encode_toml_value_writes_values_before_tables() {
    let encoded = encode_toml_value(&json!({"a": {"b": 1}, "z": "last"})).expect("object encodes");
    let value_position = encoded.find("z = ").expect("plain value present");
    let table_position = encoded.find("[a]").expect("table present");
    assert!(value_position < table_position, "{encoded}");
}
