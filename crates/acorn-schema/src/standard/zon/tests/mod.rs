use super::{decode::decode_value_with_limits, decode_value, encode, encode::encode_value_with_limits, Limits, ZonError, ZonErrorCode, LIMITS};
use alloc::collections::BTreeSet;
use alloc::string::{String, ToString};
use alloc::{format, vec, vec::Vec};
use proptest::prelude::*;
use proptest::test_runner::FileFailurePersistence;
use serde_json::{json, Map, Number, Value};

/// Every stable error code the codec can report.
const CODES: [ZonErrorCode; 12] = [
    ZonErrorCode::E001,
    ZonErrorCode::E002,
    ZonErrorCode::E003,
    ZonErrorCode::E004,
    ZonErrorCode::E101,
    ZonErrorCode::E102,
    ZonErrorCode::E103,
    ZonErrorCode::E104,
    ZonErrorCode::E301,
    ZonErrorCode::E302,
    ZonErrorCode::E303,
    ZonErrorCode::E304,
];
/// Malformed documents with the code, line and column each one must report.
const REJECTED: [(&str, &str, usize, usize); 49] = [
    ("@(2):id\n1", "E001", 1, 1),
    ("a:1\nrows:@(2):id\n1", "E001", 2, 6),
    ("@(1):id\n1\n2", "E001", 3, 1),
    ("@(1):id,name\n1", "E002", 2, 2),
    ("@(1):id\n1,Ω,3", "E002", 2, 3),
    ("\n@(1):id\n\n1, 2", "E002", 4, 4),
    ("@(x):id", "E003", 1, 3),
    ("@(2:id", "E003", 1, 3),
    ("rows:@(1.5):id\n1", "E003", 1, 8),
    ("rows:@2x:id\n1", "E003", 1, 7),
    ("  @(1):id\n1", "E003", 1, 1),
    ("g{a:@1}", "E003", 1, 6),
    ("@(0):", "E004", 1, 6),
    ("@(1):id,,name\n1,2,3", "E004", 1, 9),
    ("rows:@(1):id,\"\"\n1,2", "E004", 1, 14),
    ("@(1):id,name,id\n1,2,3", "E004", 1, 14),
    ("a:\"bad\\q\"", "E101", 1, 7),
    ("a:'Ω\\q'", "E101", 1, 5),
    ("\"b\\q\":1", "E101", 1, 3),
    ("g{a:\"b\\q\"}", "E101", 1, 7),
    ("a:\"[1,\\\"x\\\\q\\\"]\"", "E101", 1, 10),
    ("@(1):id\n\"x\"\"\\q\"", "E101", 2, 5),
    ("@(1):\"i\\q\"\n1", "E101", 1, 8),
    ("a:b\u{1}", "E101", 1, 4),
    ("b\u{1}:1", "E101", 1, 2),
    ("a:\"b\\n\u{1}\"", "E101", 1, 7),
    ("g{a:\"b\\n\u{1}\"}", "E101", 1, 9),
    ("@(1):id\n\"x\"\"\u{1}\"", "E101", 2, 5),
    ("a:\"open", "E102", 1, 3),
    ("a:\"open\\\"", "E102", 1, 8),
    ("g{a:\"open}", "E102", 1, 5),
    ("@(1):id,name\n1,\"open", "E102", 2, 3),
    ("@(1):id\n\"x\\\"", "E102", 2, 3),
    ("a:01", "E103", 1, 3),
    ("a: +5", "E103", 1, 4),
    ("a:1e", "E103", 1, 3),
    ("a:1e999", "E103", 1, 3),
    ("g{a:1.2.3}", "E103", 1, 5),
    ("@(1):id,at\n1, 2024-01-01", "E103", 2, 4),
    ("a:\"[1,\\\"x\\\",01]\"", "E103", 1, 13),
    ("a:[1", "E103", 1, 5),
    ("a:[1]2", "E103", 1, 6),
    ("a:1\r\n\r\n a:2", "E103", 3, 2),
    ("g{a:1,a:2}", "E103", 1, 7),
    ("a:1\nb", "E103", 2, 1),
    ("\u{feff}a:1", "E103", 1, 1),
    (":1", "E104", 1, 1),
    ("a:1\n\"\":@(1):id\n1", "E104", 2, 1),
    ("g{a:1,\"\":2}", "E104", 1, 7),
];
const UNLIMITED: Limits = Limits {
    array_items: usize::MAX,
    depth: usize::MAX,
    document_bytes: usize::MAX,
    line_bytes: usize::MAX,
    object_keys: usize::MAX,
    table_name_bytes: usize::MAX,
};
/// A value, the smallest limit that accepts it, the limit to apply and the code reported below it.
type LimitCase = (Value, usize, fn(usize) -> Limits, &'static str);
fn code<T>(result: Result<T, ZonError>) -> Option<String> {
    result.err().map(|error| error.code().to_string())
}
/// Compare values as JSON numbers, because canonical ZON does not mark integral floats.
fn equivalent(left: &Value, right: &Value) -> bool {
    match (left, right) {
        | (Value::Array(left), Value::Array(right)) => {
            left.len() == right.len() && left.iter().zip(right).all(|(left, right)| equivalent(left, right))
        }
        | (Value::Number(left), Value::Number(right)) => left == right || (left.is_f64() || right.is_f64()) && left.as_f64() == right.as_f64(),
        | (Value::Object(left), Value::Object(right)) => {
            left.len() == right.len() && left.iter().all(|(key, left)| right.get(key).is_some_and(|right| equivalent(left, right)))
        }
        | _ => left == right,
    }
}
fn nested(depth: usize, wrap: impl Fn(Value) -> Value) -> Value {
    (0..depth).fold(json!(1), |value, _| wrap(value))
}
fn supported_string() -> impl Strategy<Value = String> {
    prop_oneof![
        any::<String>(),
        "[\\[\\]{}\"'\\\\,:@(1) \n\r\tntΩ🦀]{0,24}",
        "(true|FALSE|nil|none|null|T|@\\(1\\):a|-?[0-9]{1,4}(\\.[0-9]{1,3})?([eE][+-]?[0-9]{1,2})?)",
    ]
    .prop_filter("ZON excludes most control characters", |value| {
        value
            .chars()
            .all(|character| !character.is_control() || matches!(character, '\n' | '\r' | '\t'))
    })
    .prop_filter("a document cannot start with a byte order mark", |value| !value.starts_with('\u{feff}'))
}
fn supported_value() -> impl Strategy<Value = Value> {
    let number = prop_oneof![
        any::<i64>().prop_map(Number::from),
        any::<u64>().prop_map(Number::from),
        any::<f64>().prop_filter_map("JSON numbers are finite", Number::from_f64),
        (any::<i32>(), -30..30).prop_filter_map("JSON numbers are finite", |(value, power)| Number::from_f64(
            f64::from(value) * 10f64.powi(power)
        )),
    ];
    let leaf = prop_oneof![
        Just(Value::Null),
        any::<bool>().prop_map(Value::Bool),
        number.prop_map(Value::Number),
        supported_string().prop_map(Value::String),
    ];
    let key = || supported_string().prop_filter("ZON keys are not empty", |key| !key.is_empty());
    let table = (proptest::collection::btree_set(key(), 1..4), 1..4usize).prop_flat_map({
        let leaf = leaf.clone();
        move |(columns, rows)| {
            proptest::collection::vec(proptest::collection::vec(leaf.clone(), columns.len()), rows).prop_map(move |rows| {
                rows.into_iter()
                    .map(|cells| columns.iter().cloned().zip(cells).collect::<Map<_, _>>())
                    .map(Value::Object)
                    .collect()
            })
        }
    });
    prop_oneof![4 => leaf, 1 => table].prop_recursive(4, 64, 8, move |inner| {
        prop_oneof![
            proptest::collection::vec(inner.clone(), 0..6).prop_map(Value::Array),
            proptest::collection::vec((key(), inner), 0..6).prop_map(|fields| Value::Object(fields.into_iter().collect())),
        ]
    })
}

proptest! {
    #![proptest_config(ProptestConfig::with_failure_persistence(
        FileFailurePersistence::Direct("tests/proptest-regressions/zon/tests.txt")
    ))]
    #[test]
    fn reports_malformed_text_within_the_source(source in "([ab]|[:@(){},\\[\\]\"'\\\\ \n]|[01.e-]|\r\n|Ω|T){0,40}") {
        match decode_value(&source) {
            | Ok(value) => prop_assert!(equivalent(&decode_value(&encode(&value).unwrap()).unwrap(), &value)),
            | Err(error) => {
                let line = source.lines().nth(error.line().unwrap() - 1).unwrap();
                prop_assert!((1..=line.chars().count() + 1).contains(&error.column().unwrap()));
                prop_assert_eq!(error.context(), Some(line.trim_end()));
            }
        }
    }
    #[test]
    fn round_trips_supported_values(value in supported_value()) {
        let encoded = encode(&value).unwrap();
        let decoded = decode_value(&encoded).unwrap();
        prop_assert!(equivalent(&decoded, &value), "{encoded}\n{decoded}\n{value}");
        prop_assert_eq!(&encode(&decoded).unwrap(), &encoded);
        prop_assert_eq!(decode_value(&encoded.replace('\n', " \r\n\r\n")).unwrap(), decoded);
    }
}
#[test]
fn test_accepts_every_syntax_family() {
    [
        ("", json!({})),
        ("\r\n \n", json!({})),
        ("null", json!(null)),
        ("tRuE", json!(true)),
        ("f", json!(false)),
        ("-1.5E+2", json!(-150.0)),
        ("plain text", json!("plain text")),
        ("'it\\'s'", json!("it's")),
        ("\"\\\\ \\\" \\' \\n \\r \\t\"", json!("\\ \" ' \n \r \t")),
        ("\"{}\"", json!({})),
        ("[]", json!([])),
        ("[1, [T,\"x\"] ,]", json!([1, [true, "x"]])),
        ("\"[1,{a:b}]\"", json!([1, {"a": "b"}])),
        ("@2", json!("@2")),
        ("@(2", json!("@(2")),
        ("@(0):id", json!([])),
        ("@(1):id,\"na,me\"\n1,\"a\"\"b\\n,\"", json!([{"id": 1, "na,me": "a\"b\n,"}])),
        ("@2:id\nnil\n''", json!([{"id": null}, {"id": ""}])),
        ("a:", json!({"a": ""})),
        ("a: 1 ", json!({"a": 1})),
        ("a:0e5\nb:0", json!({"a": 0.0, "b": 0})),
        ("'a:b':1", json!({"a:b": 1})),
        ("a:\"b\"c\"", json!({"a": "b\"c"})),
        ("a:b:c", json!({"a": "b:c"})),
        ("a{b{c:1},d:[]}", json!({"a": {"b": {"c": 1}, "d": []}})),
        ("a:{b:1}\nc:\"{d:\\\"2\\\"}\"", json!({"a": {"b": 1}, "c": {"d": "2"}})),
        ("a:\"\\\"[]\\\"\"", json!({"a": "[]"})),
        ("a:1\nrows:@(1):id\n2\nb:3", json!({"a": 1, "rows": [{"id": 2}], "b": 3})),
        ("a:1\n@1:@(2):b", json!({"a": 1, "@1": "@(2):b"})),
    ]
    .into_iter()
    .for_each(|(source, expected)| assert_eq!(decode_value(source), Ok(expected), "{source:?}"));
}
#[test]
fn test_canonicalizes_numbers_and_normalizes_accepted_layout() {
    let value = json!({
        "large": serde_json::from_str::<Value>("1e20").unwrap(),
        "small": serde_json::from_str::<Value>("1.25e-3").unwrap(),
        "zero": serde_json::from_str::<Value>("-0.0").unwrap()
    });
    assert_eq!(encode(&value).unwrap(), "large:100000000000000000000\nsmall:0.00125\nzero:0");
    assert_eq!(decode_value("large:1e20  \r\n\r\nsmall:0.00125\r\nzero:-0.0\r\n").unwrap(), value);
}
#[test]
fn test_decodes_integral_floats_beyond_exact_display_as_integers() {
    let value = json!([1e16, 1e19, -1e18, 1e21]);
    let encoded = encode(&value).unwrap();
    assert_eq!(
        encoded,
        "\"[10000000000000000,10000000000000000000,-1000000000000000000,1000000000000000000000]\""
    );
    let decoded = decode_value(&encoded).unwrap();
    assert_eq!(
        decoded,
        json!([
            10_000_000_000_000_000_u64,
            10_000_000_000_000_000_000_u64,
            -1_000_000_000_000_000_000_i64,
            1e21
        ])
    );
    assert!(equivalent(&decoded, &value));
}
#[test]
fn test_decodes_long_rows_with_many_quotes_in_linear_time() {
    let cell = format!("x{}", "\"".repeat(500_000));
    let source = format!("@(1):a,b\n1,{}{cell}", " ".repeat(500_000));
    assert!(source.len() < LIMITS.line_bytes);
    assert_eq!(decode_value(&source).unwrap(), json!([{"a": 1, "b": cell}]));
}
#[test]
fn test_decodes_pinned_typescript_reference_fixture() {
    let zon = include_str!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../tests/fixtures/zon/reference-aliases.zonf"));
    let expected = serde_json::from_str::<Value>(include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../tests/fixtures/zon/reference-aliases.json"
    )))
    .unwrap();
    let decoded = decode_value(zon).unwrap();
    assert_eq!(decoded, expected);
    assert_eq!(decode_value(&encode(&decoded).unwrap()).unwrap(), expected);
}
#[test]
fn test_decodes_reference_aliases() {
    assert_eq!(
        decode_value("@2:id,name\n1,'Alice'\n2,Bob\n").unwrap(),
        json!([{"id": 1, "name": "Alice"}, {"id": 2, "name": "Bob"}])
    );
    assert_eq!(
        decode_value("a:true\nb:FALSE\nc:nil\nd:1e3").unwrap(),
        json!({"a": true, "b": false, "c": null, "d": 1000.0})
    );
}
#[test]
fn test_encodes_canonical_object_and_table() {
    let value = json!({
        "context": {"task": "Our favorite hikes together", "season": "spring_2025"},
        "users": [
            {"active": true, "id": 1, "name": "Alice"},
            {"active": false, "id": 2, "name": "Bob"}
        ]
    });
    assert_eq!(
        encode(&value).unwrap(),
        "context{season:spring_2025,task:Our favorite hikes together}\nusers:@(2):active,id,name\nT,1,Alice\nF,2,Bob"
    );
    assert_eq!(decode_value(&encode(&value).unwrap()).unwrap(), value);
}
#[test]
fn test_encodes_irregular_arrays_as_quoted_compounds() {
    let value = json!({
        "items": [1, "T", {"id": 2}],
        "literal": "[not-an-array]",
        "literal_array": ["[]"]
    });
    let encoded = encode(&value).unwrap();
    assert!(encoded.contains("items:\"[1,\\\"T\\\",{id:2}]\""));
    assert_eq!(decode_value(&encoded).unwrap(), value);
}
#[test]
fn test_encodes_table_columns_sorted() {
    let value = json!([{"name": "Alice", "id": 1}, {"id": 2, "name": "Bob"}]);
    assert_eq!(encode(&value).unwrap(), "@(2):id,name\n1,Alice\n2,Bob");
}
#[test]
fn test_error_from_code_defaults_optional_context() {
    let error = ZonError::from(ZonErrorCode::E104);
    assert_eq!(error.code(), "E104");
    assert_eq!(error.column(), None);
    assert_eq!(error.context(), None);
    assert_eq!(error.line(), None);
    assert_eq!(error.message(), "An object key is empty.");
    assert_eq!(ZonErrorCode::E104.message(), "An object key is empty.");
    assert_eq!(ZonErrorCode::E104.to_string(), "E104");
}
#[test]
fn test_limits_agree_between_encoding_and_decoding() {
    let array_items = |array_items| Limits { array_items, ..UNLIMITED };
    let depth = |depth| Limits { depth, ..UNLIMITED };
    let document_bytes = |document_bytes| Limits { document_bytes, ..UNLIMITED };
    let line_bytes = |line_bytes| Limits { line_bytes, ..UNLIMITED };
    let object_keys = |object_keys| Limits { object_keys, ..UNLIMITED };
    let table_name_bytes = |table_name_bytes| Limits {
        table_name_bytes,
        ..UNLIMITED
    };
    let row = json!({"a": 1, "b": 2});
    let cases: Vec<LimitCase> = vec![
        (json!([1, 2, 3]), 3, array_items, "E303"),
        (json!({"k": [1, 2, 3]}), 3, array_items, "E303"),
        (json!({"k": {"k": [1, 2, 3]}}), 3, array_items, "E303"),
        (json!([row, row, row]), 3, array_items, "E303"),
        (json!({"k": [row, row, row]}), 3, array_items, "E303"),
        (json!({"a": 1, "b": 2}), 2, object_keys, "E304"),
        (json!({"k": row}), 2, object_keys, "E304"),
        (json!([1, row]), 2, object_keys, "E304"),
        (json!([row]), 2, object_keys, "E304"),
        (json!({"a": 1, "b": 2, "k": [{"a": 1}]}), 3, object_keys, "E304"),
        (json!({"a": 1}), 1, depth, "E103"),
        (json!([row]), 2, depth, "E103"),
        (json!({"k": [row]}), 3, depth, "E103"),
        (json!({"k": {"k": {"k": []}}}), 3, depth, "E103"),
        (nested(5, |value| json!([value])), 5, depth, "E103"),
        (nested(5, |value| json!({"k": value})), 5, depth, "E103"),
        (nested(5, |value| json!([1, {"k": value}])), 10, depth, "E103"),
        (json!({"a": "Ω"}), 4, document_bytes, "E301"),
        (json!({"a": 1, "b": "wide"}), 6, line_bytes, "E302"),
        (json!([row, row, row]), 6, table_name_bytes, "E301"),
        (json!({"k": [{"Ω\n": 1}, {"Ω\n": 2}]}), 6, table_name_bytes, "E301"),
        (json!({"k": [row, row], "l": [1, {"m": [row]}], "n": [row]}), 6, table_name_bytes, "E301"),
    ];
    cases.into_iter().for_each(|(value, bound, limits, expected)| {
        let encoded = encode(&value).unwrap();
        [bound, bound + 1].into_iter().for_each(|accepted| {
            assert_eq!(encode_value_with_limits(&value, limits(accepted)).as_ref(), Ok(&encoded), "{encoded}");
            assert_eq!(decode_value_with_limits(&encoded, limits(accepted)).as_ref(), Ok(&value), "{encoded}");
        });
        assert_eq!(
            code(encode_value_with_limits(&value, limits(bound - 1))).as_deref(),
            Some(expected),
            "{encoded}"
        );
        assert_eq!(
            code(decode_value_with_limits(&encoded, limits(bound - 1))).as_deref(),
            Some(expected),
            "{encoded}"
        );
    });
}
#[test]
fn test_limits_apply_before_later_syntax_errors() {
    let limits = Limits {
        array_items: 1,
        object_keys: 1,
        ..LIMITS
    };
    [
        ("[1,2,01]", "E303", 1, 4),
        ("@(2):id\n01\n02", "E303", 1, 3),
        ("a:1\nb:01", "E304", 2, 1),
        ("g{a:1,b:01}", "E304", 1, 7),
        ("@(1):a,b\n01,02", "E304", 1, 8),
    ]
    .into_iter()
    .for_each(|(source, code, line, column)| {
        let error = decode_value_with_limits(source, limits).unwrap_err();
        assert_eq!(
            (error.code(), error.line(), error.column()),
            (code, Some(line), Some(column)),
            "{source:?}"
        );
    });
}
#[test]
fn test_nesting_beyond_the_depth_limit_is_rejected_without_recursing() {
    let levels = 200_000;
    [
        ("", "a{", "}"),
        ("", "[", "]"),
        ("a:", "[", "]"),
        ("a:", "{a:", "}"),
        ("a:{b", "{a", "}"),
        ("a:'[", "{a", "}]'"),
    ]
    .into_iter()
    .for_each(|(prefix, open, close)| {
        let source = format!("{prefix}{}{}", open.repeat(levels), close.repeat(levels));
        assert!(source.len() < LIMITS.line_bytes);
        assert_eq!(code(decode_value(&source)).as_deref(), Some("E103"), "{prefix}{open}");
    });
}
#[test]
fn test_rejects_malformed_documents_at_exact_locations() {
    REJECTED.into_iter().for_each(|(source, code, line, column)| {
        let error = decode_value(source).expect_err(source);
        assert_eq!(
            (error.code(), error.line(), error.column()),
            (code, Some(line), Some(column)),
            "{source:?}"
        );
    });
    let covered = REJECTED.into_iter().map(|(_, code, _, _)| code).chain(["E301", "E302", "E303", "E304"]);
    assert_eq!(covered.collect::<BTreeSet<_>>(), CODES.iter().map(AsRef::as_ref).collect());
}
#[test]
fn test_rejects_tables_that_repeat_long_column_names() {
    let source = format!("a:1\nk:@(2000):{}\n{}", "n".repeat(1_000_000), "1\n".repeat(2_000));
    let error = decode_value(&source).unwrap_err();
    assert_eq!((error.code(), error.line(), error.column()), ("E301", Some(2), Some(3)));
}
#[test]
fn test_reports_bounded_context_from_the_source_line() {
    let source = format!("a:1\n\nb:\"{}\\q\"", "Ω".repeat(400));
    let error = decode_value(&source).unwrap_err();
    assert_eq!((error.line(), error.column()), (Some(3), Some(404)));
    assert_eq!(error.context().map(|context| context.chars().count()), Some(160));
    assert!(error.context().is_some_and(|context| context.starts_with("b:\"Ω")));
    assert_eq!(error.to_string(), format!("E101 at 3:404: {}", ZonErrorCode::E101.message()));
}
#[test]
fn test_round_trips_csv_quoting_unicode_and_literal_aliases() {
    let value = json!({
        "rows": [
            {"note": "a,b", "text": "say \"hi\""},
            {"note": "line\nbreak", "text": "'alias' Ω"}
        ]
    });
    let encoded = encode(&value).unwrap();
    assert!(encoded.contains("\"a,b\""));
    assert!(encoded.contains("\"say \"\"hi\"\"\""));
    assert_eq!(decode_value(&encoded).unwrap(), value);
}
#[test]
fn test_round_trips_literals_wrapped_in_any_number_of_quotes() {
    [1, 2, 99, 100, 101, 102, 100_000].into_iter().for_each(|layers| {
        let quotes = "'".repeat(layers);
        let value = json!({"text": format!("{quotes}[]{quotes}")});
        assert_eq!(decode_value(&encode(&value).unwrap()).as_ref(), Ok(&value), "{layers}");
    });
}
#[test]
fn test_round_trips_values_at_the_depth_limit() {
    [
        nested(LIMITS.depth, |value| json!([value])),
        nested(LIMITS.depth, |value| json!({"k": value})),
    ]
    .into_iter()
    .for_each(|value| assert_eq!(decode_value(&encode(&value).unwrap()).unwrap(), value));
    assert_eq!(code(encode(&nested(LIMITS.depth + 1, |value| json!([value])))).as_deref(), Some("E103"));
}
