//! Integration tests for portable ACRE options and policy shapes.
use acorn_acre::{ApplicationOptions, DeploymentConfig, ScriptManifestSource, WorkflowEffect};

#[test]
fn test_application_options_deserialize_power_automate_intake() {
    let options: ApplicationOptions = serde_json::from_str(
        r#"{"powerAutomate":{"callback_destination":"callback","package":"pkg","gitlab_project":"1","intake":{"branch":"main","path":"inbox.jsonl","poll_interval":30,"max_file":"10MB","max_record":"64KB"}}}"#,
    )
    .expect("application options");
    assert_eq!(options.power_automate.expect("power automate").package, "pkg");
}
#[test]
fn test_script_manifest_source_deserializes_inline_manifest() {
    let source: ScriptManifestSource =
        serde_json::from_str(r#"{"version":"1.0.0","scripts":{"version":"1.0.0","digest":"sha256:abc","hooks":"check","id":"lint"}}"#)
            .expect("script manifest");
    assert!(matches!(source, ScriptManifestSource::Inline(_)));
}
#[test]
fn test_workflow_effect_uses_kebab_case() {
    let effect: WorkflowEffect = serde_json::from_str(r#""completion-comment""#).expect("workflow effect");
    assert_eq!(effect, WorkflowEffect::CompletionComment);
    let _: DeploymentConfig = serde_json::from_str(r#"{"allow-forks":false,"destination":null,"workflows":{}}"#).expect("deployment config");
}
