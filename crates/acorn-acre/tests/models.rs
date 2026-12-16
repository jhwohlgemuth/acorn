//! Integration tests for portable ACRE configuration shapes.
use acorn_acre::{DaemonConfiguration, ModelEntry, RegistryKind, RegistryProfile, RunnerTarget};

#[test]
fn test_daemon_configuration_defaults_bindings() {
    let configuration = DaemonConfiguration::default();
    assert_eq!(configuration.bind.grpc.as_deref(), Some("127.0.0.1:50051"));
    assert_eq!(configuration.bind.rpc.as_deref(), Some("127.0.0.1:8001"));
}
#[test]
fn test_model_and_runner_shapes_deserialize() {
    let model: ModelEntry = serde_json::from_str(r#""acme/model""#).expect("model selector");
    assert!(matches!(model, ModelEntry::Selector(value) if value == "acme/model"));
    let target: RunnerTarget = serde_json::from_str(r#""runner-host""#).expect("runner target");
    assert!(matches!(target, RunnerTarget::Host(value) if value == "runner-host"));
}
#[test]
fn test_registry_profile_validates_https_endpoint() {
    let profile = RegistryProfile {
        kind: RegistryKind::OCI,
        endpoint: "https://registry.example.org".to_string(),
        ..RegistryProfile::default()
    };
    assert!(acorn_schema::validation::Validate::validate(&profile).is_ok());
}
