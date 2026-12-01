use super::*;

#[test]
fn test_consent_and_input_limits() {
    let request = AskRequest {
        agent: AskAgent::Codex,
        endpoint: None,
        needle: false,
        offline: false,
        consent: false,
        message: "Explain".into(),
        context: String::new(),
        turns: Vec::new(),
    };
    assert!(request.validate().is_err());
    let request = AskRequest { consent: true, ..request };
    assert!(request.validate().is_ok());
    assert!(AskRequest {
        message: " ".into(),
        ..request
    }
    .validate()
    .is_err());
}
#[test]
fn test_needle_preview_requires_one_offline_prompt() {
    let base = json!({"agent":"codex","needle":true,"offline":true,"consent":true,"message":"--apply is inert text","context":"","turns":[]});
    assert!(serde_json::from_value::<AskRequest>(base.clone()).unwrap().validate().is_ok());
    for (key, value) in [
        ("consent", json!(false)),
        ("offline", json!(false)),
        ("context", json!("private file")),
        ("turns", json!([{"role":"user","text":"old"}])),
    ] {
        let mut changed = base.clone();
        changed.as_object_mut().unwrap().insert(key.into(), value);
        assert!(serde_json::from_value::<AskRequest>(changed).unwrap().validate().is_err(), "{key}");
    }
}
#[test]
fn test_picker_extensions_match_supported_workspace_formats() {
    let extensions = OPEN_TEXT_FORMATS.iter().flat_map(MimeType::file_extensions).collect::<Vec<_>>();
    assert_eq!(
        extensions,
        ["cff", "json", "jsonld", "json-ld", "md", "markdown", "rdf", "rdfxml", "rdf-xml", "ttl", "turtle", "txt", "yaml", "yml"]
    );
    for extension in extensions {
        assert!(OPEN_TEXT_FORMATS.contains(&MimeType::from(format!("selected.{extension}"))));
    }
}
#[test]
fn test_unknown_native_authority_is_rejected() {
    assert!(serde_json::from_value::<AskRequest>(
        json!({"agent":"codex","consent":true,"message":"hello","context":"","turns":[],"path":"/tmp/secret"})
    )
    .is_err());
    assert!(serde_json::from_value::<AskRequest>(json!({"agent":"shell","consent":true,"message":"hello","context":"","turns":[]})).is_err());
}
