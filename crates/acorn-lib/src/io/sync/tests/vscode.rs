use super::super::{
    vscode::{Config, Inner},
    McpSync, Options, SyncTarget,
};
use crate::test::utils::temp_dir;
use crate::util::constants::app::DEFAULT_VSCODE_CONFIG_PATH;
use crate::util::StringConversion;
use acorn_schema::agent::ModelDetails;
use directories::BaseDirs;
use serde_json::Value;
use std::{
    env::{self, current_exe},
    fs::{create_dir_all, remove_dir_all, write},
    path::PathBuf,
};

#[test]
fn test_api_key_rejects_literal_values_when_parsed() {
    ["literal-key", "${input:key}", "$OPENAI_API_KEY", "${1KEY}"]
        .into_iter()
        .for_each(|value| {
            assert!(
                serde_json::from_value::<Inner>(serde_json::json!({"apiKey": value})).is_err(),
                "accepted {value}"
            )
        });
    let inner: Inner = serde_json::from_value(serde_json::json!({"apiKey": "${ACORN_TEST_VSCODE_KEY}"})).expect("reference");
    assert_eq!(inner.api_key.as_ref().map(|reference| reference.name()), Some("ACORN_TEST_VSCODE_KEY"));
    let serialized = serde_json::to_value(&inner).expect("serialize");
    assert_eq!(serialized.get("apiKey").and_then(Value::as_str), Some("${ACORN_TEST_VSCODE_KEY}"));
}
#[test]
fn test_render_masks_previous_and_resolved_api_keys() {
    env::set_var("ACORN_TEST_VSCODE_RENDER_KEY", "resolved-render-key");
    let dir = temp_dir("vscode-redact");
    create_dir_all(&dir).unwrap();
    let path = dir.join("chatLanguageModels.json");
    let existing = serde_json::json!([
        {"name": "Other", "vendor": "openai", "apiKey": "other-provider-key", "models": []},
        {"name": "Local (llama-swap)", "vendor": "customendpoint", "apiKey": "previous-key", "models": []}
    ]);
    write(&path, existing.to_string()).unwrap();
    let config = Config {
        path: Some(path.display().to_string()),
        inner: serde_json::from_value(serde_json::json!({"apiKey": "${ACORN_TEST_VSCODE_RENDER_KEY}"})).expect("reference"),
    };
    let models = [ModelDetails::init().id("qwen").build()];
    let output = config.render(Options::init().models(&models).build()).expect("render");
    let shown = format!("{}{}", output.before(), output.content());
    ["resolved-render-key", "previous-key", "other-provider-key"]
        .into_iter()
        .for_each(|secret| assert!(!shown.contains(secret), "{secret} shown"));
    assert!(output.content().contains("[REDACTED]"));
    assert!(output.content.contains("resolved-render-key"));
    let _ = remove_dir_all(dir);
}
#[test]
fn test_resolve_path_normalizes_explicit_path() {
    let path = "custom/Code/User/chatLanguageModels.json";
    assert_eq!(
        Config::resolve_path(Some(path)).unwrap(),
        PathBuf::from(path.to_string().to_cross_platform_path())
    );
}
#[test]
fn test_resolve_path_uses_platform_config_directory() {
    let expected = BaseDirs::new()
        .map(|directories| directories.config_dir().join(DEFAULT_VSCODE_CONFIG_PATH))
        .unwrap();
    assert_eq!(Config::resolve_path(None).unwrap(), expected);
}
#[test]
fn test_upsert_mcp_preserves_unrelated_servers_and_sandbox() {
    let executable = current_exe().expect("current test executable");
    let existing = serde_json::json!({"servers":{"other":{"command":"other"}},"sandbox":{"enabled":true}});
    let updated = Config::default().upsert_mcp(existing, &executable, false).expect("upsert MCP");
    assert_eq!(updated.pointer("/servers/acorn/type").and_then(Value::as_str), Some("stdio"));
    assert!(updated.pointer("/servers/other").is_some());
    assert_eq!(updated.pointer("/sandbox/enabled").and_then(Value::as_bool), Some(true));
}
#[test]
fn test_upsert_preserves_unrelated_provider_and_prunes_managed_models() {
    let existing = serde_json::json!([
        {"name": "Other", "vendor": "openai", "models": []},
        {"name": "Local (llama-swap)", "vendor": "customendpoint", "apiKey": "saved", "models": [{"id": "stale"}]}
    ]);
    let models = [ModelDetails::init().id("qwen").name("Qwen").build()];
    let additive = Config::default().upsert(existing.clone(), &models, false, None).unwrap();
    assert_eq!(additive.as_array().unwrap().len(), 2);
    assert!(additive.pointer("/1/models/0/id").is_some_and(|id| id == "stale"));
    assert_eq!(additive.pointer("/1/apiKey").and_then(Value::as_str), Some("saved"));
    let pruned = Config::default().upsert(existing, &models, true, None).unwrap();
    assert_eq!(pruned.pointer("/1/models/0/id").and_then(Value::as_str), Some("qwen"));
    assert_eq!(pruned.pointer("/1/apiType").and_then(Value::as_str), Some("chat-completions"));
}
#[test]
fn test_resolve_api_key_reads_environment() {
    env::set_var("ACORN_TEST_VSCODE_RESOLVED_KEY", "resolved-value");
    let config = Config {
        inner: serde_json::from_value(serde_json::json!({"apiKey": "${ACORN_TEST_VSCODE_RESOLVED_KEY}"})).expect("reference"),
        ..Config::default()
    };
    let models = [ModelDetails::init().id("qwen").build()];
    let api_key = config.resolve_api_key(false).expect("resolved key");
    let updated = config.upsert(serde_json::json!([]), &models, false, api_key.as_ref()).expect("upsert");
    assert_eq!(updated.pointer("/0/apiKey").and_then(Value::as_str), Some("resolved-value"));
}
#[test]
fn test_resolve_api_key_rejects_unset_variable_except_in_preview() {
    let config = Config {
        inner: serde_json::from_value(serde_json::json!({"apiKey": "${ACORN_TEST_VSCODE_UNSET_KEY}"})).expect("reference"),
        ..Config::default()
    };
    let message = config.resolve_api_key(false).expect_err("unset variable").to_string();
    assert!(message.contains("ACORN_TEST_VSCODE_UNSET_KEY"), "{message}");
    let preview = config.resolve_api_key(true).expect("preview placeholder").expect("placeholder");
    assert_eq!(secrecy::ExposeSecret::expose_secret(&preview), "${ACORN_TEST_VSCODE_UNSET_KEY}");
}
