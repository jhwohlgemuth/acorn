use super::*;

const JSON: &str = r#"{"name": "Site", "depth": 3, "active": true, "tags": ["a", "b"], "place": {"lon": -84.3, "lat": 35.9}}"#;
fn convert(content: &str, input: &MimeType, output: &MimeType) -> String {
    StructuredData::decode(content, input)
        .and_then(|data| data.encode(output))
        .expect("supported conversion")
}

#[test]
fn test_decode_applies_yaml_merge_keys_only_in_yaml() {
    let merged = convert("base: &base\n  a: 1\nsite:\n  <<: *base\n  b: 2\n", &MimeType::Yaml, &MimeType::Json);
    let value = serde_json::from_str::<serde_json::Value>(&merged).unwrap();
    assert_eq!(value.get("site"), Some(&serde_json::json!({"a": 1, "b": 2})));
    assert!(convert(r#"{"<<": {"a": 1}}"#, &MimeType::Json, &MimeType::Json).contains("<<"));
}
#[test]
fn test_decode_rejects_scalars_and_formats_without_structure() {
    for (content, format) in [
        ("just a sentence", MimeType::Yaml),
        ("3", MimeType::Json),
        ("{", MimeType::Json),
        ("# Title", MimeType::Markdown),
        ("a: 1\n---\nb: 2\n", MimeType::Yaml),
    ] {
        assert!(StructuredData::decode(content, &format).is_err(), "{format}: {content}");
    }
}
#[test]
fn test_encode_keeps_field_order_between_json_and_yaml() {
    let yaml = convert(JSON, &MimeType::Json, &MimeType::Yaml);
    assert_eq!(
        yaml,
        "name: Site\ndepth: 3\nactive: true\ntags:\n- a\n- b\nplace:\n  lon: -84.3\n  lat: 35.9\n"
    );
    let json = convert(&yaml, &MimeType::Yaml, &MimeType::Json);
    let names = ["name", "depth", "active", "tags", "place", "lon", "lat"].map(|name| json.find(&format!("\"{name}\"")));
    assert!(names.is_sorted() && names.iter().all(Option::is_some), "{json}");
}
#[test]
fn test_encode_rejects_what_a_format_cannot_hold() {
    let list = StructuredData::decode("[1, 2]", &MimeType::Json).unwrap();
    assert!(list.encode(&MimeType::Toml).is_err());
    assert!(list.encode(&MimeType::Yaml).is_ok());
    for format in [MimeType::Cff, MimeType::LdJson, MimeType::Markdown, MimeType::Turtle] {
        assert!(list.encode(&format).is_err(), "{format}");
    }
}
#[test]
fn test_every_format_pair_keeps_the_data() {
    let expected = serde_json::from_str::<serde_json::Value>(JSON).unwrap();
    for input in WRITABLE_FORMATS {
        let source = convert(JSON, &MimeType::Json, &input);
        for output in WRITABLE_FORMATS {
            let converted = convert(&source, &input, &output);
            assert_eq!(decode_value(&converted, &output).unwrap(), expected, "{input} to {output}");
        }
    }
}
#[test]
fn test_infer_finds_the_format_of_unknown_data() {
    for (content, expected) in [
        (JSON, Some(MimeType::Json)),
        ("// note\n{\"a\": 1}", Some(MimeType::Jsonc)),
        ("[site]\nname = \"A\"\n", Some(MimeType::Toml)),
        ("site:\n  name: A\n", Some(MimeType::Yaml)),
        ("depth:3\nname:Site", Some(MimeType::Zon)),
        ("just a sentence", None),
        ("<note>to: someone</note>", None),
        ("{}", Some(MimeType::Json)),
        ("# Only a heading", None),
        ("", None),
    ] {
        assert_eq!(StructuredData::infer(content).map(|(format, _)| format), expected, "{content}");
    }
}
#[test]
fn test_losses_name_dropped_and_replaced_values() {
    let data = StructuredData::decode("a: null\nb:\n- c: ~\n  d: .nan\n", &MimeType::Yaml).unwrap();
    let fields = |format| data.losses(&format).into_iter().map(|loss| loss.field).collect::<Vec<_>>();
    assert_eq!(fields(MimeType::Toml), ["a", "b[0].c", "b[0].d"]);
    assert_eq!(fields(MimeType::Json), ["b[0].d"]);
    assert!(fields(MimeType::Yaml).is_empty());
}
