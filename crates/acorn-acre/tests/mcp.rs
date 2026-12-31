//! Integration tests for portable MCP allowlists and executor bindings.
#![allow(clippy::expect_used)]
extern crate alloc;

use acorn_acre::{
    AcpProfile, Endpoint, ExecutorBindingConfiguration, ExecutorConfiguration, McpEffect, McpServerConfiguration, McpToolConfiguration,
    McpTransportConfiguration,
};
use acorn_core::{
    time::{Seconds, UnitOfTime},
    OneOrMany,
};
use acorn_schema::{hardware::Memory, validation::Validate};
use alloc::collections::BTreeMap;

fn binding(executor: ExecutorConfiguration) -> ExecutorBindingConfiguration {
    ExecutorBindingConfiguration {
        id: "binding:one".to_string(),
        capability_id: "acorn.summary".to_string(),
        executor,
    }
}
fn endpoint(name: &str) -> Endpoint {
    serde_json::from_value(serde_json::json!({"name": name, "domain": "localhost:11434", "resources": []})).expect("endpoint")
}
fn servers() -> BTreeMap<String, McpServerConfiguration> {
    let server: McpServerConfiguration =
        serde_json::from_str(r#"{"transport": {"type": "child-process", "command": "research-mcp"}, "allowed": {"resolve": {}}}"#).expect("server");
    BTreeMap::from([("research".to_string(), server)])
}
fn streamable(url: &str) -> McpTransportConfiguration {
    McpTransportConfiguration::StreamableHttp {
        bearer_token_env: None,
        url: url.to_string(),
    }
}

#[test]
fn test_acp_profile_rejection_lists_trusted_names() {
    assert_eq!(AcpProfile::parse("opencode"), Ok(AcpProfile::OpenCode));
    assert_eq!(
        AcpProfile::parse("untrusted").expect_err("untrusted profile"),
        "ACP profile must be one of: claude, codex, copilot, opencode"
    );
}
#[test]
fn test_effects_serialize_in_kebab_case() {
    assert_eq!(
        serde_json::to_string(&McpEffect::FilesystemRead).expect("serialize"),
        r#""filesystem-read""#
    );
    assert!(serde_json::from_str::<McpEffect>(r#""FilesystemRead""#).is_err());
}
#[test]
fn test_executor_binding_rejects_invalid_identifiers_and_profiles() {
    let invalid = ExecutorBindingConfiguration {
        id: "x".repeat(129),
        capability_id: "acorn summary".to_string(),
        executor: ExecutorConfiguration::Acp {
            profile: "untrusted".to_string(),
            model: Some(" ".to_string()),
        },
    };
    assert_eq!(invalid.validate().expect_err("invalid binding").len(), 4);
    let valid = binding(ExecutorConfiguration::Sidecar {
        profile: "summary".to_string(),
    });
    assert!(valid.validate().is_ok());
}
#[test]
fn test_executor_references_resolve_servers_tools_and_endpoints() {
    let servers = servers();
    let endpoints = OneOrMany::from(vec![endpoint("local-model")]);
    let mcp = |server: &str, tool: &str| {
        binding(ExecutorConfiguration::Mcp {
            server: server.to_string(),
            tool: tool.to_string(),
        })
    };
    let endpoint_binding = binding(ExecutorConfiguration::Endpoint {
        endpoint: "local-model".to_string(),
        model: "llama".to_string(),
        data_policy: Default::default(),
    });
    assert!(mcp("research", "resolve").validate_references(&servers, None).is_ok());
    assert!(mcp("missing", "resolve").validate_references(&servers, None).is_err());
    assert!(mcp("research", "other").validate_references(&servers, None).is_err());
    assert!(endpoint_binding.validate_references(&servers, Some(&endpoints)).is_ok());
    assert!(endpoint_binding.validate_references(&servers, None).is_err());
    let ambiguous = OneOrMany::from(vec![endpoint("local-model"), endpoint("local-model")]);
    assert!(endpoint_binding.validate_references(&servers, Some(&ambiguous)).is_err());
}
#[test]
fn test_server_requires_name_and_allowlist() {
    assert!(McpServerConfiguration::validate_name(" ").is_err());
    assert!(McpServerConfiguration::validate_name("research").is_ok());
    let empty = McpServerConfiguration {
        allowed: BTreeMap::new(),
        transport: streamable("https://example.org/mcp"),
    };
    assert!(empty.validate().is_err());
    assert!(servers().values().all(|server| server.validate().is_ok()));
}
#[test]
fn test_streamable_http_requires_secure_remote_urls() {
    [
        "http://example.org/mcp",
        "file:///tmp/mcp",
        "https://user:secret@example.org/mcp",
        "https:///mcp",
        "example.org/mcp",
    ]
    .into_iter()
    .for_each(|url| assert!(streamable(url).validate().is_err(), "accepted {url}"));
    [
        "https://example.org/mcp",
        "HTTPS://example.org/mcp",
        "http://localhost:3000/mcp",
        "http://127.0.0.1/mcp",
        "http://[::1]:3000/mcp",
    ]
    .into_iter()
    .for_each(|url| assert!(streamable(url).validate().is_ok(), "rejected {url}"));
}
#[test]
fn test_tool_defaults_and_limits() {
    let tool: McpToolConfiguration = serde_json::from_str("{}").expect("default tool");
    assert_eq!(tool.max_output, Memory::mb(1));
    assert_eq!(tool.timeout, Seconds::new(30));
    assert!(tool.validate().is_ok());
    let invalid = McpToolConfiguration {
        effects: vec![McpEffect::Mutation, McpEffect::Mutation],
        max_output: Memory::mb(0),
        timeout: Seconds::new(0),
    };
    assert_eq!(invalid.validate().expect_err("invalid tool").len(), 3);
}
#[test]
fn test_transport_debug_is_redacted_and_unknown_fields_rejected() {
    let transport = McpTransportConfiguration::ChildProcess {
        args: vec!["--token".to_string(), "literal-secret".to_string()],
        command: "secret-command".to_string(),
        environment: BTreeMap::from([("TOKEN".to_string(), "SECRET_ENV".to_string())]),
    };
    let debug = format!("{transport:?}");
    ["SECRET_ENV", "literal-secret", "secret-command"]
        .into_iter()
        .for_each(|secret| assert!(!debug.contains(secret), "{debug}"));
    assert!(serde_json::from_str::<McpTransportConfiguration>(r#"{"type":"child-process","command":"server","url":"secret"}"#).is_err());
}
