use super::super::{
    redact::{mask, sensitive_values, DocumentFormat, REDACTED},
    RenderedOutput,
};
use alloc::{borrow::Cow, collections::BTreeSet};
use serde_json::json;

fn set<const N: usize>(values: [&str; N]) -> BTreeSet<String> {
    values.into_iter().map(str::to_string).collect()
}

#[test]
fn test_mask_handles_json_escapes_in_written_and_existing_text() {
    let secrets = ["ab\"cd\\ef", "abc"];
    let written = serde_json::to_string(&json!({"apiKey": "ab\"cd\\ef", "env": ["KEY=ab\"cd\\ef"]})).unwrap();
    let masked = mask(&written, &secrets);
    assert!(!masked.contains("cd"), "{masked}");
    let existing = r#"{"apiKey": "abc", "other": "a\/b"}"#;
    assert_eq!(mask(existing, &secrets), format!(r#"{{"apiKey": "{REDACTED}", "other": "a\/b"}}"#));
}
#[test]
fn test_mask_leaves_partial_words_and_borrows_without_secrets() {
    let text = "{\"apiKey\": \"local\", \"id\": \"local-model\", \"name\": \"Localhost\"}\nkey: local\n";
    let masked = mask(text, &["local"]);
    assert_eq!(
        masked,
        format!("{{\"apiKey\": \"{REDACTED}\", \"id\": \"local-model\", \"name\": \"Localhost\"}}\nkey: {REDACTED}\n")
    );
    assert!(matches!(mask(text, &[]), Cow::Borrowed(_)));
}
#[test]
fn test_mask_quoted_and_escaped_embedded_secrets() {
    let cases = [
        (r#"server --api-key "first second" --port 8080"#, "first second"),
        ("server --api-key 'first second' --port 8080", "first second"),
        (r#"server --api-key=first\ second --port 8080"#, r"first\ second"),
        (r#"server --api-key="first \"second\" third" --port 8080"#, r#"first \"second\" third"#),
        (r#"server --api-key="first 'second' third" --port 8080"#, "first 'second' third"),
        (r#"HF_TOKEN="first second" server"#, "first second"),
        (r#"server --api-key "first second"#, "first second"),
    ];
    for (command, spelling) in cases {
        let json = serde_json::to_string(&json!({"cmd": command})).unwrap();
        let secrets = DocumentFormat::Json.secrets([json.as_str()]);
        let refs = secrets.iter().map(String::as_str).collect::<Vec<_>>();
        let masked = mask(&json, &refs);
        assert!(masked.contains(REDACTED), "command: {command}, masked: {masked}");
        assert!(!masked.contains("first"), "command: {command}, masked: {masked}");
        assert!(!masked.contains("second"), "command: {command}, masked: {masked}");
        assert!(!masked.contains("third"), "command: {command}, masked: {masked}");
        let yaml = format!("cmd: |\n  {command}\n");
        let secrets = DocumentFormat::Yaml.secrets([yaml.as_str()]);
        let refs = secrets.iter().map(String::as_str).collect::<Vec<_>>();
        let masked = mask(&yaml, &refs);
        assert!(!masked.contains(spelling), "command: {command}, masked: {masked}");
        assert!(!masked.contains("first"), "command: {command}, masked: {masked}");
        assert!(!masked.contains("second"), "command: {command}, masked: {masked}");
        let yaml = serde_norway::to_string(&json!({"cmd": command})).unwrap();
        let secrets = DocumentFormat::Yaml.secrets([yaml.as_str()]);
        let refs = secrets.iter().map(String::as_str).collect::<Vec<_>>();
        let masked = mask(&yaml, &refs);
        assert!(masked.contains(REDACTED), "command: {command}, masked: {masked}");
        assert!(!masked.contains("first"), "command: {command}, masked: {masked}");
        assert!(!masked.contains("second"), "command: {command}, masked: {masked}");
    }
}
#[test]
fn test_rendered_output_masks_escaped_secret_in_both_documents() {
    let before = json!({"cmd": r#"server --api-key="old \"secret\" value""#, "note": "old \"secret\" value"});
    let after = json!({"cmd": r"server --api-key new\ secret", "note": "new secret"});
    for (format, before, content) in [
        (
            DocumentFormat::Json,
            serde_json::to_string(&before).unwrap(),
            serde_json::to_string(&after).unwrap(),
        ),
        (
            DocumentFormat::Jsonc,
            format!("// old\n{}", serde_json::to_string(&before).unwrap()),
            format!("// new\n{}", serde_json::to_string(&after).unwrap()),
        ),
        (
            DocumentFormat::Yaml,
            serde_norway::to_string(&before).unwrap(),
            serde_norway::to_string(&after).unwrap(),
        ),
    ] {
        let output = RenderedOutput {
            target: "test",
            path: "config".into(),
            before,
            content,
            secrets: Vec::new(),
        }
        .with_secrets_from(format);
        for masked in [output.before(), output.content()] {
            assert!(masked.contains(REDACTED), "{format:?}: {masked}");
            assert!(!masked.contains("secret"), "{format:?}: {masked}");
        }
    }
}
#[test]
fn test_secrets_parse_each_format_and_ignore_invalid_text() {
    let yaml = "models:\n  qwen:\n    cmd: llama-server --api-key yaml-flag --port 8080\n    env:\n      - HF_TOKEN=yaml-env\n      - CUDA_VISIBLE_DEVICES=0\napiKeys:\n  - yaml-list\n";
    let jsonc = "{\n  // comment\n  \"provider\": {\"openai\": {\"options\": {\"apiKey\": \"jsonc-key\", \"baseURL\": \"http://x\"}}}\n}";
    assert_eq!(
        DocumentFormat::Yaml.secrets([yaml]).into_iter().collect::<BTreeSet<_>>(),
        set(["yaml-env", "yaml-flag", "yaml-list"])
    );
    assert_eq!(DocumentFormat::Jsonc.secrets([jsonc]), vec!["jsonc-key"]);
    assert!(DocumentFormat::Json.secrets(["not json", ""]).is_empty());
}
#[test]
fn test_sensitive_values_follow_secret_names_and_skip_references() {
    let document = json!({
        "servers": {"github": {"env": {"GITHUB_TOKEN": "env-token", "DEBUG": "1"}, "headers": {"Authorization": "Bearer header"}}},
        "providers": [{"apiKey": "provider-key"}, {"apiKey": "none"}, {"apiKey": "${OPENAI_API_KEY}"}, {"apiKey": "{env:KEY}"}],
        "args": ["--token=arg-token", "--name", "visible"],
        "maxInputTokens": 1024
    });
    let found = sensitive_values(&document, false).into_iter().collect::<BTreeSet<_>>();
    assert_eq!(found, set(["Bearer header", "arg-token", "env-token", "provider-key"]));
}
