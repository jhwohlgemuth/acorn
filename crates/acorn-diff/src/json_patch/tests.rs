use super::{DiffValue, JsonPatch, Operation, OperationKind, PointerError, Rfc6902};
use crate::{ArrayDiffStrategy, DiffError, JsonDiffOptions, Limit};
use alloc::{
    string::{String, ToString},
    vec::Vec,
};
use proptest::collection::{btree_map, vec};
use proptest::prelude::*;
use serde_json::{json, Value};

fn assert_patch_applies(before: Value, after: &Value) {
    let encoded = serde_json::to_value(before.diff(after)).expect("serializable patch");
    let oracle: json_patch::Patch = serde_json::from_value(encoded).expect("valid RFC 6902 patch");
    let mut actual = before;
    json_patch::patch(&mut actual, &oracle).expect("patch applies");
    assert_eq!(&actual, after);
}
fn applied(before: &Value, patch: JsonPatch) -> Value {
    let encoded = serde_json::to_value(patch).expect("serializable patch");
    let oracle: json_patch::Patch = serde_json::from_value(encoded).expect("valid RFC 6902 patch");
    let mut actual = before.clone();
    json_patch::patch(&mut actual, &oracle).expect("patch applies");
    actual
}
fn deep_array(depth: usize) -> Value {
    (1..depth).fold(json!([]), |inner, _| Value::Array(alloc::vec![inner]))
}
/// Drops a deep value iteratively; `serde_json::Value` drops recursively.
fn dismantle(value: Value) {
    let mut pending = alloc::vec![value];
    while let Some(next) = pending.pop() {
        match next {
            | Value::Array(items) => pending.extend(items),
            | Value::Object(members) => pending.extend(members.into_iter().map(|(_, member)| member)),
            | _ => {}
        }
    }
}
fn encoded(patch: &JsonPatch) -> Value {
    serde_json::to_value(patch).expect("serializable patch")
}
fn exceeded(limit: Limit, maximum: usize) -> Result<(), DiffError> {
    Err(DiffError::LimitExceeded { limit, maximum })
}
fn every_shape() -> [Operation; 6] {
    [
        Operation::add("/a", json!(1)).expect("valid pointer"),
        Operation::copy("/a", "/b").expect("valid pointers"),
        Operation::move_("/a", "/c").expect("valid pointers"),
        Operation::remove("/a").expect("valid pointer"),
        Operation::replace("/b", json!(2)).expect("valid pointer"),
        Operation::test("/b", json!(2)).expect("valid pointer"),
    ]
}
fn sequence() -> JsonDiffOptions {
    JsonDiffOptions::new().with_array_strategy(ArrayDiffStrategy::Sequence)
}
fn json_key() -> impl Strategy<Value = String> {
    prop_oneof![
        "[a-z]{1,8}",
        Just(String::new()),
        Just("/".to_string()),
        Just("~".to_string()),
        Just("a/b~c".to_string()),
        vec(any::<char>(), 0..8).prop_map(|characters| characters.into_iter().collect()),
    ]
}
fn json_value() -> impl Strategy<Value = Value> {
    let leaf = prop_oneof![
        Just(Value::Null),
        any::<bool>().prop_map(Value::Bool),
        any::<i64>().prop_map(|value| Value::Number(value.into())),
        ".{0,12}".prop_map(Value::String),
    ];
    leaf.prop_recursive(4, 64, 8, |inner| {
        prop_oneof![
            vec(inner.clone(), 0..8).prop_map(Value::Array),
            btree_map(json_key(), inner, 0..8).prop_map(|values| Value::Object(values.into_iter().collect())),
        ]
    })
}

#[test]
fn test_bounded_diff_bounds_operations_at_below_and_above_limit() {
    let before = json!({"a": 1, "b": 2, "c": 3});
    let after = json!({"a": 0, "b": 0, "c": 0});
    let options = JsonDiffOptions::new();
    assert_eq!(
        options.with_max_operations(3).diff(&before, &after).map(|patch| patch.operations().len()),
        Ok(3)
    );
    assert_eq!(
        options.with_max_operations(4).diff(&before, &after).map(|patch| patch.operations().len()),
        Ok(3)
    );
    let rejected = options.with_max_operations(2).diff(&before, &after);
    assert_eq!(
        rejected,
        Err(DiffError::LimitExceeded {
            limit: Limit::Operations,
            maximum: 2
        })
    );
}
#[test]
fn test_bounded_diff_counts_empty_patch_brackets() {
    let value = json!({"same": true});
    let options = JsonDiffOptions::new();
    assert_eq!(
        options.with_max_output_bytes(2).diff(&value, &value).map(|patch| patch.is_empty()),
        Ok(true)
    );
    let rejected = options.with_max_output_bytes(1).diff(&value, &value);
    assert_eq!(
        rejected,
        Err(DiffError::LimitExceeded {
            limit: Limit::OutputBytes,
            maximum: 1
        })
    );
}
#[test]
fn test_bounded_diff_preflights_both_documents() {
    let shallow = json!([]);
    let deep = deep_array(10);
    let options = JsonDiffOptions::new().with_max_depth(9);
    assert_eq!(
        options.diff(&shallow, &deep),
        Err(DiffError::LimitExceeded {
            limit: Limit::Depth,
            maximum: 9
        })
    );
    assert_eq!(
        options.diff(&deep, &shallow),
        Err(DiffError::LimitExceeded {
            limit: Limit::Depth,
            maximum: 9
        })
    );
    assert!(options.with_max_depth(10).diff(&deep, &shallow).is_ok());
}
#[test]
fn test_bounded_diff_rejects_front_insertion_beyond_operation_limit() {
    let before = Value::Array((0..64).map(Value::from).collect());
    let after = Value::Array(core::iter::once(Value::from(-1)).chain((0..64).map(Value::from)).collect());
    let options = JsonDiffOptions::new().with_max_operations(64);
    assert_eq!(
        options.diff(&before, &after),
        Err(DiffError::LimitExceeded {
            limit: Limit::Operations,
            maximum: 64
        })
    );
    let accepted = options.with_max_operations(65).diff(&before, &after).expect("all operations fit");
    let encoded = serde_json::to_value(accepted).expect("serializable patch");
    let oracle: json_patch::Patch = serde_json::from_value(encoded).expect("valid RFC 6902 patch");
    let mut actual = before;
    json_patch::patch(&mut actual, &oracle).expect("patch applies");
    assert_eq!(actual, after);
}
#[test]
fn test_bounded_diff_zero_operation_limit_accepts_equal_documents() {
    let value = json!({"a": [1, 2]});
    let options = JsonDiffOptions::new().with_max_operations(0);
    assert_eq!(options.diff(&value, &value), Ok(JsonPatch::default()));
    assert_eq!(
        options.diff(&value, &json!({"a": [1]})),
        Err(DiffError::LimitExceeded {
            limit: Limit::Operations,
            maximum: 0
        })
    );
}
#[test]
fn test_compatibility_trait_matches_inherent_constructors() {
    let through_trait = [
        <Operation as Rfc6902>::add("/a", json!(1)).expect("valid pointer"),
        <Operation as Rfc6902>::copy("/a", "/b").expect("valid pointers"),
        <Operation as Rfc6902>::move_("/a", "/c").expect("valid pointers"),
        <Operation as Rfc6902>::remove("/a").expect("valid pointer"),
        <Operation as Rfc6902>::replace("/b", json!(2)).expect("valid pointer"),
        <Operation as Rfc6902>::test("/b", json!(2)).expect("valid pointer"),
    ];
    assert_eq!(through_trait, every_shape());
    assert!(through_trait
        .iter()
        .zip(every_shape())
        .all(|(left, right)| Rfc6902::kind(left) == right.kind()));
    assert_eq!(
        <Operation as Rfc6902>::move_("/a", "/a/b"),
        Err(PointerError::MoveIntoChild {
            from: "/a".to_string(),
            path: "/a/b".to_string()
        })
    );
}
#[test]
fn test_escapes_json_pointer_tokens_and_applies() {
    let before = json!({"": 1, "a/b": 2, "m~n": 3, "snowman-☃": 4});
    let after = json!({"": 0, "a/b": 2, "m~n": 30, "snowman-☃": 4, "x/y~z": 5});
    assert_eq!(
        serde_json::to_value(before.diff(&after)).expect("serializable patch"),
        json!([
            {"op":"replace","path":"/","value":0},
            {"op":"replace","path":"/m~0n","value":30},
            {"op":"add","path":"/x~1y~0z","value":5}
        ])
    );
    assert_patch_applies(before, &after);
}
#[test]
fn test_generated_patch_applies_and_sorts_object_keys() {
    let before = json!({"z": 0, "remove": true, "array": [1, 2, 3]});
    let after = json!({"a": 1, "z": 2, "array": [1, 4, 5, 6]});
    let patch = before.diff(&after);
    let encoded = serde_json::to_value(&patch).expect("serializable patch");
    let oracle: json_patch::Patch = serde_json::from_value(encoded.clone()).expect("valid patch");
    let mut actual = before;
    json_patch::patch(&mut actual, &oracle).expect("patch applies");
    assert_eq!(actual, after);
    assert_eq!(encoded.pointer("/0/path"), Some(&json!("/remove")));
}
proptest! {
    #[test]
    fn test_bounded_diff_matches_compatibility_diff_and_counts_exact_bytes(before in json_value(), after in json_value()) {
        let expected = before.diff(&after);
        let bytes = serde_json::to_string(&expected).expect("serializable patch").len();
        let options = JsonDiffOptions::new().with_max_output_bytes(bytes);
        prop_assert_eq!(options.diff(&before, &after), Ok(expected));
        let maximum = bytes.saturating_sub(1);
        let tight = options.with_max_output_bytes(maximum).diff(&before, &after);
        prop_assert_eq!(tight, Err(DiffError::LimitExceeded { limit: Limit::OutputBytes, maximum }));
    }
    #[test]
    fn test_generated_patch_conforms_to_oracle(before in json_value(), after in json_value()) {
        let patch = before.diff(&after);
        let encoded = serde_json::to_value(&patch).expect("serializable patch");
        let oracle: json_patch::Patch = serde_json::from_value(encoded).expect("valid RFC 6902 patch");
        let mut actual = before;
        json_patch::patch(&mut actual, &oracle).expect("generated patch applies");
        prop_assert_eq!(actual, after);
    }
    #[test]
    fn test_sequence_patch_conforms_to_oracle(before in json_value(), after in json_value()) {
        let patch = sequence().with_max_alignment_work(usize::MAX).diff(&before, &after).expect("within limits");
        prop_assert_eq!(applied(&before, patch), after);
    }
    #[test]
    fn test_sequence_patch_conforms_to_oracle_on_small_arrays(
        before in vec(0_u8..4, 0..12),
        after in vec(0_u8..4, 0..12),
    ) {
        let before = Value::from(before);
        let after = Value::from(after);
        let patch = sequence().diff(&before, &after).expect("within limits");
        prop_assert_eq!(applied(&before, patch), after);
    }
}
#[test]
fn test_handles_empty_collections_and_root_replacement() {
    let empty = json!({});
    assert!(empty.diff(&json!({})).is_empty());
    let before = json!({"value": 1});
    let after = json!([]);
    assert_eq!(
        serde_json::to_value(before.diff(&after)).expect("serializable patch"),
        json!([{"op":"replace","path":"","value":[]}])
    );
    assert_patch_applies(before, &after);
    assert_eq!(
        serde_json::to_value(json!([]).diff(&json!([1]))).expect("serializable patch"),
        json!([{"op":"add","path":"/-","value":1}])
    );
}
#[test]
fn test_operation_accessors_expose_every_shape() {
    let kinds = every_shape().map(|operation| operation.kind());
    assert_eq!(
        kinds,
        [
            OperationKind::Add,
            OperationKind::Copy,
            OperationKind::Move,
            OperationKind::Remove,
            OperationKind::Replace,
            OperationKind::Test
        ]
    );
    let shapes = every_shape();
    let paths = shapes.iter().map(Operation::path).collect::<Vec<_>>();
    assert_eq!(paths, ["/a", "/b", "/c", "/a", "/b", "/b"]);
    let sources = shapes.iter().map(Operation::source).collect::<Vec<_>>();
    assert_eq!(sources, [None, Some("/a"), Some("/a"), None, None, None]);
    let values = shapes.iter().map(Operation::value).collect::<Vec<_>>();
    assert_eq!(values, [Some(&json!(1)), None, None, None, Some(&json!(2)), Some(&json!(2))]);
}
#[test]
fn test_patch_builds_and_iterates_without_serialization() {
    let patch = JsonPatch::from_operations(every_shape().to_vec());
    assert_eq!(patch.len(), 6);
    assert!(!patch.is_empty());
    assert_eq!(patch.iter().collect::<Vec<_>>(), every_shape().iter().collect::<Vec<_>>());
    assert_eq!((&patch).into_iter().count(), 6);
    let collected = every_shape().into_iter().collect::<JsonPatch>();
    assert_eq!(collected, patch);
    let mut extended = JsonPatch::default();
    extended.extend(every_shape());
    assert_eq!(extended, patch);
    assert_eq!(patch.clone().into_iter().collect::<Vec<_>>(), every_shape().to_vec());
    assert_eq!(patch.into_operations(), every_shape().to_vec());
}
#[test]
fn test_patch_from_generated_operations_round_trips() {
    let before = json!({"keep": 1, "drop": [1, 2], "change": {"a": true}});
    let after = json!({"keep": 1, "change": {"a": false}, "add": null});
    let generated = before.diff(&after);
    let rebuilt = JsonPatch::from_operations(generated.clone().into_operations());
    assert_eq!(rebuilt, generated);
    assert_patch_applies(before, &after);
}
#[test]
fn test_preflight_bounds_depth_at_below_and_above_limit() {
    let value = deep_array(5);
    let options = JsonDiffOptions::new();
    assert_eq!(options.with_max_depth(5).preflight(&value), Ok(()));
    assert_eq!(options.with_max_depth(6).preflight(&value), Ok(()));
    assert_eq!(options.with_max_depth(4).preflight(&value), exceeded(Limit::Depth, 4));
    assert_eq!(options.with_max_depth(1).preflight(&json!(1)), Ok(()));
    assert_eq!(options.with_max_depth(1).preflight(&json!([])), Ok(()));
    assert_eq!(options.with_max_depth(1).preflight(&json!([1])), exceeded(Limit::Depth, 1));
}
#[test]
fn test_preflight_bounds_nodes_at_below_and_above_limit() {
    let value = json!({"a": [1, 2], "b": {"c": null}});
    let options = JsonDiffOptions::new();
    assert_eq!(options.with_max_nodes(6).preflight(&value), Ok(()));
    assert_eq!(options.with_max_nodes(7).preflight(&value), Ok(()));
    assert_eq!(options.with_max_nodes(5).preflight(&value), exceeded(Limit::Nodes, 5));
}
#[test]
fn test_preflight_rejects_deep_values_without_recursion() {
    let value = deep_array(50_000);
    assert_eq!(JsonDiffOptions::new().preflight(&value), exceeded(Limit::Depth, 128));
    let accepted = JsonDiffOptions::new().with_max_depth(usize::MAX).preflight(&value);
    assert_eq!(accepted, Ok(()));
    dismantle(value);
}
#[test]
fn test_preflight_rejects_wide_container_before_queueing_members() {
    let value = Value::Array(alloc::vec![Value::Null; 10_000]);
    assert_eq!(JsonDiffOptions::new().with_max_nodes(100).preflight(&value), exceeded(Limit::Nodes, 100));
}
#[test]
fn test_preflight_reports_depth_before_nodes() {
    let options = JsonDiffOptions::new().with_max_depth(1).with_max_nodes(1);
    assert_eq!(options.preflight(&json!([1])), exceeded(Limit::Depth, 1));
}
#[test]
fn test_preflight_zero_limits_reject_every_value() {
    assert_eq!(
        JsonDiffOptions::new().with_max_depth(0).preflight(&json!(null)),
        exceeded(Limit::Depth, 0)
    );
    assert_eq!(
        JsonDiffOptions::new().with_max_nodes(0).preflight(&json!(null)),
        exceeded(Limit::Nodes, 0)
    );
}
#[test]
fn test_rejects_invalid_pointers_and_move_descendants() {
    assert!(Operation::remove("").is_ok());
    assert!(Operation::remove("/~0/~1").is_ok());
    assert!(matches!(Operation::remove("a"), Err(PointerError::MissingLeadingSlash(_))));
    assert!(matches!(Operation::remove("/~"), Err(PointerError::InvalidEscape(_))));
    assert!(matches!(Operation::remove("/~2"), Err(PointerError::InvalidEscape(_))));
    assert!(matches!(Operation::move_("", "/a"), Err(PointerError::MoveIntoChild { .. })));
    assert!(matches!(Operation::move_("/a", "/a/b"), Err(PointerError::MoveIntoChild { .. })));
    assert!(Operation::move_("/a", "/a").is_ok());
    assert!(Operation::move_("/a", "/ab").is_ok());
    assert!(Operation::move_("/a", "/a~1b").is_ok());
}
#[test]
fn test_sequence_falls_back_to_positional_at_work_ceiling() {
    let before = json!([1, 2, 3]);
    let after = json!([0, 1, 2, 3]);
    let positional = JsonDiffOptions::new().diff(&before, &after).expect("within limits");
    assert_eq!(
        sequence().with_max_alignment_work(1).diff(&before, &after),
        Ok(JsonPatch::from_operations(alloc::vec![
            Operation::add("/0", json!(0)).expect("valid pointer")
        ]))
    );
    assert_eq!(sequence().with_max_alignment_work(0).diff(&before, &after), Ok(positional));
}
#[test]
fn test_sequence_front_insertion_is_one_add() {
    let before = Value::Array((0..4096).map(Value::from).collect());
    let after = Value::Array(core::iter::once(Value::from(-1)).chain((0..4096).map(Value::from)).collect());
    let patch = sequence().diff(&before, &after).expect("within limits");
    assert_eq!(encoded(&patch), json!([{"op": "add", "path": "/0", "value": -1}]));
    assert_eq!(applied(&before, patch), after);
}
#[test]
fn test_sequence_handles_repeated_values_and_mixed_runs() {
    let cases = [
        (json!([1, 1, 1]), json!([1, 1])),
        (json!([1, 1]), json!([1, 1, 1, 1])),
        (json!([1, 2, 1, 2]), json!([2, 1, 2, 1])),
        (json!([1, 2, 3, 4, 5]), json!([0, 2, 9, 4, 6, 7])),
        (json!([{"a": 1}, {"b": 2}]), json!([{"a": 2}, {"b": 2}, {"c": 3}])),
        (json!([[1, 2], [3]]), json!([[3], [1, 2, 4]])),
        (json!([]), json!([1, 2])),
        (json!([1, 2]), json!([])),
    ];
    cases.into_iter().for_each(|(before, after)| {
        let patch = sequence().diff(&before, &after).expect("within limits");
        assert!(patch
            .iter()
            .all(|operation| matches!(operation.kind(), OperationKind::Add | OperationKind::Remove | OperationKind::Replace)));
        assert_eq!(applied(&before, patch), after);
    });
}
#[test]
fn test_sequence_recurses_into_replaced_elements() {
    let before = json!({"items": [{"id": 1, "x": true}, {"id": 2}]});
    let after = json!({"items": [{"id": 1, "x": false}, {"id": 2}]});
    let patch = sequence().diff(&before, &after).expect("within limits");
    assert_eq!(encoded(&patch), json!([{"op": "replace", "path": "/items/0/x", "value": false}]));
}
#[test]
fn test_sequence_respects_operation_limit() {
    let before = json!([1, 2, 3]);
    let after = json!([4, 5, 6]);
    let rejected = sequence().with_max_operations(2).diff(&before, &after);
    assert_eq!(
        rejected,
        Err(DiffError::LimitExceeded {
            limit: Limit::Operations,
            maximum: 2
        })
    );
}
#[test]
fn test_serializes_every_operation_shape() {
    let operations = [
        Operation::add("/a", json!(1)).expect("valid pointer"),
        Operation::copy("/a", "/b").expect("valid pointers"),
        Operation::move_("/a", "/b").expect("valid pointers"),
        Operation::remove("/a").expect("valid pointer"),
        Operation::replace("/a", json!(2)).expect("valid pointer"),
        Operation::test("/a", json!(1)).expect("valid pointer"),
    ];
    assert_eq!(operations[0].kind(), OperationKind::Add);
    assert_eq!(
        serde_json::to_value(operations).expect("serializable"),
        json!([
            {"op":"add","path":"/a","value":1},
            {"op":"copy","from":"/a","path":"/b"},
            {"op":"move","from":"/a","path":"/b"},
            {"op":"remove","path":"/a"},
            {"op":"replace","path":"/a","value":2},
            {"op":"test","path":"/a","value":1}
        ])
    );
}
