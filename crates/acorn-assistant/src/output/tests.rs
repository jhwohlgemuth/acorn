use super::*;
use crate::tests::replace;
use core::time::Duration;
use serde_json::json;
use std::time::Instant;

/// The doubling schema with its definitions where draft 4 has them.
fn at_root(schema: &Value) -> Value {
    serde_json::from_str(&schema.to_string().replace("$defs", "definitions")).expect("schema")
}
fn form(schema: &Value) -> Option<Form> {
    Form::new(&Output {
        schema: schema.as_object().cloned().expect("schema object"),
    })
}
/// `count` definitions that each refer twice to the next one.
fn doubling(count: usize) -> Value {
    let links = (0..count).zip(1_usize..).map(|(index, following)| {
        let next = json!({"$ref": format!("#/$defs/d{following}")});
        (format!("d{index}"), json!({"allOf": [next, {"allOf": [next]}]}))
    });
    let definitions = links.chain([(format!("d{count}"), json!({"type": "integer"}))]).collect::<Value>();
    json!({"$ref": "#/$defs/d0", "$defs": definitions})
}
/// `levels` schemas inside each other. Each asks the ones below what they cover.
fn covering(levels: usize, inner: &str) -> Value {
    let closed = |below: Value| match inner {
        | "if" => json!({"if": below, "then": {}, "unevaluatedProperties": false}),
        | _ => json!({inner: [below], "unevaluatedProperties": false}),
    };
    (0..levels).fold(json!({"properties": {"a": {}}}), |below, _| closed(below))
}
fn sample() -> Value {
    json!({"type": "object", "required": ["sample"], "additionalProperties": false, "properties": {"sample": {"type": "string"}}})
}

#[test]
fn test_data_is_held_to_its_limit() {
    let form = form(&sample()).expect("form");
    let sized = |length: usize| json!({"sample": "x".repeat(length)}).to_string();
    let overhead = sized(0).len();
    [65_536, 524_288].into_iter().for_each(|limit| {
        assert!(form.read(&sized(limit - overhead), limit).is_some(), "{limit}");
        assert!(form.read(&sized(limit - overhead + 1), limit).is_none(), "{limit}");
    });
    let spaced = format!("{}{}", " ".repeat(100), sized(0));
    assert!(
        form.read(&spaced, overhead).is_some(),
        "The limit is on the data, not on the space around it"
    );
}
#[test]
fn test_data_with_too_many_values_for_its_schema_is_refused_unchecked() {
    let mut schema = doubling(12);
    let item = schema.as_object_mut().and_then(|fields| fields.remove("$ref")).expect("reference");
    replace(&mut schema, "/$defs/d12", json!({}));
    let fields = schema.as_object_mut().expect("object");
    fields.insert("items".to_string(), json!({"$ref": item}));
    let form = form(&schema).expect("form");
    assert!(form.read(&json!(vec![1; 100]).to_string(), 524_288).is_some());
    let began = Instant::now();
    assert!(form.read(&json!(vec![1; 100_000]).to_string(), 524_288).is_none());
    assert!(form.read(&json!(vec![1; 500]).to_string(), 999).is_none());
    assert!(began.elapsed() < Duration::from_secs(1), "{:?}", began.elapsed());
    let simple = json!({"type": "array", "items": {"type": "integer"}});
    let plain = super::tests::form(&simple).expect("form");
    assert!(plain.read(&json!(vec![1; 100_000]).to_string(), 524_288).is_some());
}
#[test]
fn test_objects_are_found_in_fences_and_after_other_text() {
    let form = form(&sample()).expect("form");
    let expected = json!({"sample": "A"});
    let read = |content: &str| form.read(content, 65_536);
    [
        "{\"sample\": \"A\"}",
        "```json\n{\"sample\": \"A\"}\n```",
        "I fill {sample} first.\n{\"sample\": \"A\"}\nDone.",
    ]
    .into_iter()
    .for_each(|content| assert_eq!(read(content).as_ref(), Some(&expected), "{content}"));
    let refused = [
        "",
        "A",
        "\"A\"",
        "{\"sample\": 1}",
        "{\"sample\": \"A\", \"extra\": 1}",
        "{\"wrong\": {\"sample\": \"A\"}}",
        "Here: {\"wrong\": {\"sample\": \"A\"}}",
        "{\"sample\": \"A\"",
    ];
    refused.into_iter().for_each(|content| assert_eq!(read(content), None, "{content}"));
}
#[test]
fn test_other_values_must_be_the_whole_reply() {
    let list = form(&json!({"type": "array", "items": {"type": "object"}})).expect("form");
    let any = form(&json!({})).expect("form");
    let expected = json!([{"sample": "A"}]);
    assert_eq!(list.reply_form(), ReplyForm::Value);
    assert_eq!(any.reply_form(), ReplyForm::Value);
    assert_eq!(form(&sample()).expect("form").reply_form(), ReplyForm::Object);
    assert_eq!(form(&json!({"type": ["object"]})).expect("form").reply_form(), ReplyForm::Object);
    assert_eq!(form(&json!({"type": ["object", "null"]})).expect("form").reply_form(), ReplyForm::Value);
    [&list, &any].into_iter().for_each(|form| {
        assert_eq!(form.read(" [{\"sample\": \"A\"}]\n", 65_536).as_ref(), Some(&expected));
        assert_eq!(form.read("```\n[{\"sample\": \"A\"}]\n```", 65_536).as_ref(), Some(&expected));
        assert_eq!(
            form.read("Here: [{\"sample\": \"A\"}]", 65_536),
            None,
            "The object inside the list is not the reply"
        );
    });
}
#[test]
fn test_schemas_of_closed_objects_are_checked() {
    let closed = (0..6).fold(
        json!({"type": "string"}),
        |inner, _| json!({"allOf": [{"properties": {"a": inner}}], "properties": {"b": {}}, "unevaluatedProperties": false}),
    );
    let form = form(&closed).expect("form");
    let data = |last: &str| (0..6).fold(json!(last), |inner, _| json!({"a": inner, "b": 1})).to_string();
    assert!(form.read(&data("x"), 1000).is_some());
    assert!(form.read(&data("x").replace("\"x\"", "{\"c\": 1}"), 1000).is_none());
}
#[test]
fn test_schemas_that_ask_what_others_cover_are_bounded() {
    ["allOf", "anyOf", "oneOf", "if"].into_iter().for_each(|inner| {
        assert!(
            form(&covering(5, inner)).is_some_and(|form| form.read("{\"a\": 1}", 100).is_some()),
            "{inner}"
        );
        assert!(form(&covering(16, inner)).is_none(), "{inner}");
        assert!(form(&covering(30, inner)).is_none(), "{inner}");
    });
    let items = (0..30).fold(
        json!({"prefixItems": [{}]}),
        |below, _| json!({"anyOf": [below], "unevaluatedItems": false}),
    );
    assert!(form(&items).is_none());
    let named = (0..30).fold(
        json!({"properties": {"a": {}}}),
        |below, _| json!({"dependentSchemas": {"properties": {"allOf": [below], "unevaluatedProperties": false}}}),
    );
    assert!(form(&named).is_none(), "The name of a field is not a keyword");
}
#[test]
fn test_schemas_that_cost_too_much_are_refused() {
    assert!(form(&doubling(10)).is_some());
    let began = Instant::now();
    [14, 30, 200]
        .into_iter()
        .for_each(|count| assert!(form(&doubling(count)).is_none(), "{count}"));
    assert!(began.elapsed() < Duration::from_secs(5), "{:?}", began.elapsed());
    let anchored = json!({"$ref": "#first", "$defs": {
        "a": {"$anchor": "first", "allOf": vec![json!({"$ref": "#second"}); 200]},
        "b": {"$anchor": "second", "allOf": vec![json!({"type": "integer"}); 200]}
    }});
    assert!(form(&anchored).is_none(), "An anchor hides no work");
}
#[test]
fn test_schemas_that_hide_work_behind_an_id_are_refused() {
    const DRAFT: &str = "http://json-schema.org/draft-04/schema#";
    let costly = doubling(30);
    let hidden = at_root(&costly);
    let cheap = (0..=30).map(|index| (format!("d{index}"), json!({}))).collect::<Map<_, _>>();
    let part = |draft: Option<&str>| {
        let mut fields = hidden.as_object().cloned().expect("object");
        fields.insert("id".to_string(), json!("http://x.test/part"));
        draft.into_iter().for_each(|draft| {
            fields.insert("$schema".to_string(), json!(draft));
        });
        Value::from(fields)
    };
    let whole = |draft: &str, part: Value| {
        let definitions = cheap.clone().into_iter().chain([("part".to_string(), part)]).collect::<Value>();
        json!({"$schema": draft, "allOf": [{"$ref": "#/definitions/part"}], "definitions": definitions})
    };
    assert!(form(&whole(DRAFT, part(None))).is_none());
    assert!(form(&whole("https://json-schema.org/draft/2020-12/schema", part(Some(DRAFT)))).is_none());
    let plain = json!({"$schema": DRAFT, "id": "http://x.test/root", "type": "object", "properties": {"id": {"type": "string"}}});
    assert!(form(&plain).is_some_and(|form| form.read("{\"id\": \"a\"}", 100).is_some()));
    let data = json!({"examples": [{"id": "a"}], "type": "object"});
    assert!(form(&data).is_some(), "In later drafts `id` is any other word");
}
#[test]
fn test_schemas_that_nest_too_deep_are_refused() {
    let nested = |levels: usize, inner: Value| (0..levels).fold(inner, |inner, _| json!({"not": inner}));
    // Four definitions of 60 levels, each reached through the one before.
    let chained = |last: usize| {
        let link = |index: usize, levels: usize| (format!("d{index}"), nested(levels, json!({"$ref": format!("#/$defs/d{}", index + 1)})));
        let definitions = (0..3)
            .map(|index| link(index, 60))
            .chain([("d3".to_string(), nested(last, json!({"type": "integer"})))]);
        json!({"$ref": "#/$defs/d0", "$defs": definitions.collect::<Value>()})
    };
    // The root, its list of definitions, the last part and the string in it take the other levels.
    let fits = MAX_SCHEMA_DEPTH - 3 * 61 - 4;
    assert!(form(&chained(fits)).is_some_and(|form| form.read("1", 10).is_some() || form.read("\"x\"", 10).is_some()));
    assert!(form(&chained(fits + 1)).is_none());
}
#[test]
fn test_schemas_that_refer_to_themselves_are_checked() {
    let tree = json!({"$ref": "#/$defs/node", "$defs": {"node": {
        "type": "object",
        "required": ["name"],
        "properties": {"name": {"type": "string"}, "children": {"type": "array", "items": {"$ref": "#/$defs/node"}}}
    }}});
    let form_of_tree = form(&tree).expect("form");
    let read = |content: &Value| form_of_tree.read(&content.to_string(), 65_536);
    assert!(read(&json!({"name": "a", "children": [{"name": "b", "children": []}]})).is_some());
    assert!(read(&json!({"name": "a", "children": [{"children": []}]})).is_none());
    [json!({"$ref": "#"}), json!({"allOf": [{"$ref": "#"}]})]
        .iter()
        .for_each(|schema| assert!(form(schema).is_some_and(|form| form.read("1", 10).is_some()), "{schema}"));
}
#[test]
fn test_unusable_schemas_are_refused() {
    let refused = [
        json!({"type": "invented"}),
        json!({"$ref": "https://example.org/schema.json"}),
        json!({"$ref": "other.json"}),
        json!({"properties": {"a": {"$dynamicRef": "file:///etc/passwd"}}}),
        json!({"$schema": "https://example.org/meta"}),
        json!({"$ref": "#/$defs/missing"}),
        json!({"$ref": "#missing"}),
        json!({"$defs": {"a": {"$id": "https://example.org/a", "type": "string"}}}),
        json!({"pattern": "(?=a)b"}),
        json!({"pattern": "(a)\\1"}),
        json!({"pattern": "((a{100}){100}){100}"}),
        json!({"pattern": "("}),
    ];
    refused.iter().for_each(|schema| assert!(form(schema).is_none(), "{schema}"));
    let named = json!({"type": "object", "properties": {"$ref": {"type": "string"}, "$id": {"type": "string"}}});
    assert!(form(&named).is_some(), "A property can have any name");
    let costly = form(&json!({"pattern": "^(a+)+$"})).expect("form");
    let began = Instant::now();
    assert!(costly.read(&json!("a".repeat(50_000) + "!").to_string(), 65_536).is_none());
    assert!(began.elapsed() < Duration::from_secs(2), "{:?}", began.elapsed());
}
