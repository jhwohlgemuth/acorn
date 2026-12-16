//! Integration tests for portable `acorn sync` target settings.
use acorn_acre::{
    EnvironmentEntry, EnvironmentReference, GooseTarget, LlamaSwapTarget, OpenCodeTarget, ServerArgument, SyncConfiguration, VsCodeTarget,
};
use acorn_schema::validation::Validate;

#[test]
fn test_empty_targets_use_defaults() {
    let goose: GooseTarget = serde_json::from_str("{}").expect("goose");
    let opencode: OpenCodeTarget = serde_json::from_str("{}").expect("opencode");
    let vscode: VsCodeTarget = serde_json::from_str("{}").expect("vscode");
    assert_eq!(goose.host, GooseTarget::default().host);
    assert_eq!(goose.base_path, "v1/chat/completions");
    assert_eq!(opencode.provider_id, OpenCodeTarget::default().provider_id);
    assert_eq!(vscode.url, VsCodeTarget::default().url);
    assert_eq!((vscode.max_input_tokens, vscode.max_output_tokens), (28_672, 4_096));
    [goose.validate(), opencode.validate(), vscode.validate()]
        .into_iter()
        .for_each(|result| assert!(result.is_ok(), "{result:?}"));
}
#[test]
fn test_llama_swap_rejects_reserved_arguments_and_bad_environment() {
    assert!(matches!(ServerArgument::from("--port=8080"), ServerArgument::Reserved(_)));
    assert!(matches!(ServerArgument::from("--threads=4"), ServerArgument::Value(_)));
    let target: LlamaSwapTarget =
        serde_json::from_str(r#"{"extraArgs": ["--model=x", "--threads=4"], "environment": "NOT-A-PAIR"}"#).expect("llama-swap");
    assert!(target.validate().is_err());
    let valid: LlamaSwapTarget =
        serde_json::from_str(r#"{"extraArgs": "--threads=4", "environment": "CUDA_VISIBLE_DEVICES=0"}"#).expect("llama-swap");
    assert!(valid.validate().is_ok(), "{:?}", valid.validate());
    assert_eq!(EnvironmentEntry::from("A=B").as_str(), "A=B");
}
#[test]
fn test_llama_swap_model_overrides_reject_unknown_fields() {
    let result = serde_json::from_str::<LlamaSwapTarget>(r#"{"models": {"llama": {"contextSize": 4096, "unknown": true}}}"#);
    assert!(result.is_err());
}
#[test]
fn test_sync_configuration_reads_every_target_and_skips_paths_when_serialized() {
    let json = r#"{
        "goose": {"path": "./goose.yaml"},
        "llamaSwap": {"path": "./llama-swap.yaml", "modelsDirectory": "~/.models"},
        "opencode": {"path": "./opencode.jsonc", "defaultModel": "llama"},
        "vscode": {"path": "./chatLanguageModels.json", "mcpPath": ".vscode/mcp.json"}
    }"#;
    let configuration: SyncConfiguration = serde_json::from_str(json).expect("sync configuration");
    assert_eq!(
        configuration.goose.as_ref().and_then(|target| target.path.as_deref()),
        Some("./goose.yaml")
    );
    assert_eq!(
        configuration
            .llama_swap
            .as_ref()
            .and_then(|target| target.inner.models_directory.as_deref()),
        Some("~/.models")
    );
    let serialized = serde_json::to_string(&configuration).expect("serialize");
    ["./goose.yaml", ".vscode/mcp.json"]
        .into_iter()
        .for_each(|value| assert!(!serialized.contains(value), "{serialized}"));
}
#[test]
fn test_vscode_api_key_accepts_only_environment_references() {
    ["literal-key", "${input:key}", "${}", "${API-KEY}", " ${API_KEY}"]
        .into_iter()
        .for_each(|value| {
            assert!(
                serde_json::from_value::<VsCodeTarget>(serde_json::json!({"apiKey": value})).is_err(),
                "accepted {value}"
            )
        });
    let target: VsCodeTarget = serde_json::from_str(r#"{"apiKey": "${OPENAI_API_KEY}"}"#).expect("reference");
    assert_eq!(target.api_key.as_ref().map(EnvironmentReference::name), Some("OPENAI_API_KEY"));
    let serialized = serde_json::to_value(&target).expect("serialize");
    assert_eq!(serialized.get("apiKey").and_then(serde_json::Value::as_str), Some("${OPENAI_API_KEY}"));
}
#[test]
fn test_vscode_api_key_schema_states_the_reference_pattern() {
    let schema = serde_json::to_string(&schemars::schema_for!(VsCodeTarget)).expect("schema");
    assert!(schema.contains(r"^\\$\\{[A-Za-z_][A-Za-z0-9_]*\\}$"), "{schema}");
}
