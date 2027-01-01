use super::{
    endpoint_mode, endpoint_options, native_routing_registry, remote_allowed, resolve_prompt, routing_registry, run_routed, structured_input,
    Backend, ConfiguredInference, FixOptions, InferenceArgs, InferenceBackendKind, Milliseconds,
};
use crate::cli::arguments::{AcpAgentKind, FieldInferenceKind, FieldModelArgs, InferenceEndpointMode};
use crate::cli::{Arguments, Commands};
use crate::test::agent::{with_fake, FAKE};
use acorn::agent::{HydratedPrompt, InferenceBackend, InferencePermissionPolicy, InferenceRequest};
use acorn::io::api::{openai::EndpointMode, Configuration};
use acorn::io::config::ApplicationConfiguration;
use acorn::io::mcp::config::{McpServerConfiguration, McpToolConfiguration, McpTransportConfiguration};
use acorn::io::mcp::{ExecutorBindingConfiguration, ExecutorConfiguration};
use acorn_core::{time::UnitOfTime, Untrusted};
use acorn_schema::agent::{FrontMatter, PromptFileAsset};
use acorn_schema::hardware::Memory;
use acorn_schema::software::Software;
use alloc::collections::BTreeMap;
use clap::Parser;
use core::cell::Cell;
use serde_json::json;
use std::path::PathBuf;

mod chat;
mod metadata;
mod prompt;
mod routing_scope;

fn arguments(backend: InferenceBackendKind) -> InferenceArgs {
    InferenceArgs::init().backend(backend).working_directory(PathBuf::from(".")).build()
}
fn field_model(agent: Option<AcpAgentKind>) -> FieldModelArgs {
    FieldModelArgs {
        agent,
        agent_executable: None,
        base_url: None,
        endpoint_mode: None,
        model: None,
        timeout: jiff::SignedDuration::from_secs(20),
    }
}

#[test]
fn test_acp_is_the_default_backend_shape() {
    let configured = ConfiguredInference::from_args(&arguments(InferenceBackendKind::Acp), false).expect("configure ACP");
    assert_eq!(configured.agent.as_deref(), Some(Software::OpenCode.command()));
    assert_eq!(configured.timeout, Milliseconds::new(30_000));
}
#[test]
fn test_acp_selects_claude_profile_and_executable_override() {
    let arguments = InferenceArgs::init()
        .backend(InferenceBackendKind::Acp)
        .agent(AcpAgentKind::Claude)
        .agent_executable(PathBuf::from("custom/claude-acp"))
        .working_directory(PathBuf::from("."))
        .build();
    let configured = ConfiguredInference::from_args(&arguments, false).expect("configure Claude ACP");
    assert_eq!(configured.agent.as_deref(), Some(Software::Claude.command()));
    assert!(matches!(
        configured.backend,
        Backend::Acp(ref client) if client.config().executable() == std::path::Path::new("custom/claude-acp")
    ));
}
#[test]
fn test_acp_selects_codex_profile_and_executable_override() {
    let arguments = InferenceArgs::init()
        .backend(InferenceBackendKind::Acp)
        .agent(AcpAgentKind::Codex)
        .agent_executable(PathBuf::from("custom/codex-acp"))
        .working_directory(PathBuf::from("."))
        .build();
    let configured = ConfiguredInference::from_args(&arguments, false).expect("configure Codex ACP");
    assert_eq!(configured.agent.as_deref(), Some(Software::Codex.command()));
    assert!(matches!(
        configured.backend,
        Backend::Acp(ref client) if client.config().executable() == std::path::Path::new("custom/codex-acp")
    ));
}
#[test]
fn test_cli_accepts_claude_agent() {
    let parsed = crate::cli::Arguments::try_parse_from(["acorn", "infer", "run", "summarize", "input.json", "--agent", "claude"]);
    assert!(parsed.is_ok(), "{parsed:?}");
}
#[test]
fn test_configured_fix_options_conversion_preserves_backend_defaults() {
    let configured = ConfiguredInference::from_args(&arguments(InferenceBackendKind::Acp), true).expect("configure ACP");
    let borrowed = FixOptions::from(&configured);
    let owned = FixOptions::from(configured);
    assert_eq!(borrowed, owned);
    assert_eq!(owned.timeout, Milliseconds::new(30_000));
}
#[test]
fn test_field_agents_are_named_and_refuse_endpoint_options() {
    let (adapter, ..) = field_model(Some(AcpAgentKind::Copilot))
        .adapter(FieldInferenceKind::Acp, false)
        .expect("Copilot adapter");
    let identity = adapter.identity();
    assert_eq!((identity.provider.as_str(), identity.model.as_str()), ("copilot", "default model"));
    let endpoint = FieldModelArgs {
        base_url: Some("http://localhost".to_string()),
        ..field_model(None)
    };
    assert!(endpoint.adapter(FieldInferenceKind::Acp, false).is_err());
    let agent = FieldModelArgs {
        model: Some("fixture".to_string()),
        ..field_model(Some(AcpAgentKind::Codex))
    };
    assert!(agent.adapter(FieldInferenceKind::Ollama, false).is_err());
}
#[test]
fn test_field_agents_answer_without_a_model_or_tools() {
    let ask = |agent: AcpAgentKind, body: &str| {
        let arguments = InferenceArgs::init().agent(agent).agent_executable(FAKE.1.clone()).no_tools(true).build();
        let configured = ConfiguredInference::from_args(&arguments, false).expect("configure agent");
        let request = InferenceRequest {
            agent: None,
            // The stand-in refuses a model that it does not list.
            model: Some("default model".to_string()),
            permission_policy: InferencePermissionPolicy::DenyMutation,
            prompt: HydratedPrompt {
                asset: PromptFileAsset::Summarize,
                body: body.to_string(),
                metadata: FrontMatter::init().name("test".to_string()).build(),
            },
            response_schema: None,
            timeout: 20_000.into(),
        };
        let runtime = tokio::runtime::Builder::new_current_thread().enable_all().build().expect("runtime");
        runtime.block_on(InferenceBackend::infer(&configured, &request)).map(|result| result.text)
    };
    with_fake(&[], || {
        [AcpAgentKind::Codex, AcpAgentKind::Copilot, AcpAgentKind::OpenCode]
            .into_iter()
            .for_each(|agent| {
                assert_eq!(ask(agent, "question").expect("reply"), Untrusted::new("fake response"));
                assert!(ask(agent, "uses-a-tool").is_err());
            });
    });
    with_fake(&[("ACORN_FAKE_POLICY", Some("accept"))], || {
        assert_eq!(ask(AcpAgentKind::Claude, "question").expect("reply"), Untrusted::new("fake response"));
    });
}
#[test]
fn test_ollama_selector_uses_local_chat_defaults_and_explicit_overrides() {
    let missing = InferenceArgs::init().backend(InferenceBackendKind::Ollama).build();
    assert!(ConfiguredInference::from_args(&missing, false)
        .expect_err("Ollama needs an explicit model")
        .to_string()
        .contains("--model is required with --backend ollama"));
    let defaults = InferenceArgs::init()
        .backend(InferenceBackendKind::Ollama)
        .model("local-model".to_string())
        .build();
    assert_eq!(endpoint_options(&defaults).domain(), "http://localhost:11434");
    assert_eq!(endpoint_mode(&defaults), EndpointMode::ChatCompletions);
    assert!(ConfiguredInference::from_args(&defaults, true).is_ok());
    let overrides = InferenceArgs::init()
        .backend(InferenceBackendKind::Ollama)
        .model("remote-model".to_string())
        .base_url("https://ollama.example.org".to_string())
        .endpoint_mode(InferenceEndpointMode::Responses)
        .build();
    assert_eq!(endpoint_options(&overrides).domain(), "https://ollama.example.org");
    assert_eq!(endpoint_mode(&overrides), EndpointMode::Responses);
    let invalid = InferenceArgs::init()
        .backend(InferenceBackendKind::Ollama)
        .model("local-model".to_string())
        .agent(AcpAgentKind::Codex)
        .build();
    assert!(ConfiguredInference::from_args(&invalid, false).is_err());
    let toolless = InferenceArgs { no_tools: true, ..defaults };
    let why = ConfiguredInference::from_args(&toolless, false).expect_err("Ollama runs no agent");
    assert!(why.to_string().contains("--no-tools is only valid with --backend acp"));
}
#[test]
fn test_openai_requires_a_model_and_rejects_acp_flags() {
    let missing = ConfiguredInference::from_args(&arguments(InferenceBackendKind::Openai), false);
    assert!(missing.is_err());
    let configured = InferenceArgs::init()
        .backend(InferenceBackendKind::Openai)
        .model("model".to_string())
        .build();
    assert!(ConfiguredInference::from_args(&configured, false).is_ok());
}
#[test]
fn test_remote_eligibility_requires_explicit_policy_and_online_mode() {
    let configuration = ApplicationConfiguration::parse(json!({
        "endpoints":[{"name":"remote","domain":"example.org","scheme":"https","resources":[]}],
        "executors":[{"id":"endpoint:remote","capabilityId":"acorn.remote","executor":{"type":"endpoint","endpoint":"remote","model":"fixture","data_policy":"allow-remote"}}]
    }).to_string()).expect("remote endpoint configuration");
    assert!(remote_allowed(&configuration, false));
    assert!(!remote_allowed(&configuration, true));
    assert!(!remote_allowed(&ApplicationConfiguration::default(), false));
}
#[test]
fn test_resolve_prompt_prefers_the_argument() {
    let read = Cell::new(false);
    let prompt = resolve_prompt(Some(" argument "), || {
        read.set(true);
        None
    })
    .expect("argument prompt");
    assert_eq!(prompt, "argument");
    assert!(!read.get());
}
#[test]
fn test_resolve_prompt_reads_standard_input() {
    let prompt = resolve_prompt(None, || Some(" piped prompt\n".to_string())).expect("piped prompt");
    assert_eq!(prompt, "piped prompt");
}
#[test]
fn test_resolve_prompt_rejects_missing_input() {
    assert!(resolve_prompt(None, || None).is_err());
    assert!(resolve_prompt(None, || Some(" \n".to_string())).is_err());
}
#[test]
fn test_routed_input_and_default_registry_contract() {
    assert_eq!(structured_input(Some("{}")).expect("object"), Some(serde_json::json!({})));
    assert!(structured_input(Some("[]")).is_err());
    assert!(structured_input(Some("{")).is_err());
    let registry = native_routing_registry(true).expect("route registry");
    let context = acorn::io::mcp::CapabilitySelectionContext::default();
    assert!(registry.capability_catalog(None, context).is_err());
    let scope = [
        "acorn.version",
        "acorn.check",
        "acorn.diff",
        "acorn.gather",
        "acorn.format::preview",
        "acorn.crosswalk::preview",
        "acorn.doctor",
        "acorn.export::schema",
        "acorn.export::batch",
        "acorn.export::bag",
        "acorn.export::document",
        "acorn.export::preview",
        "acorn.import::spec::preview",
        "acorn.import::spec::apply",
    ]
    .map(str::to_string);
    let catalog = registry.capability_catalog(Some(&scope), context).expect("scoped catalog");
    assert!(catalog.contains("acorn.version"));
    assert!(catalog.contains("acorn.check"));
    assert!(catalog.contains("acorn.diff"));
    assert!(catalog.contains("acorn.gather"));
    assert!(catalog.contains("acorn.format::preview"));
    assert!(catalog.contains("acorn.crosswalk::preview"));
    assert!(catalog.contains("acorn.doctor"));
    assert!(catalog.contains("acorn.export::schema"));
    assert!(catalog.contains("acorn.export::batch"));
    assert!(catalog.contains("acorn.export::bag"));
    assert!(catalog.contains("acorn.export::document"));
    assert!(catalog.contains("acorn.export::preview"));
    assert!(catalog.contains("acorn.import::spec::preview"));
    assert!(catalog.contains("acorn.import::spec::apply"));
    assert!(catalog.len() <= 32 * 1024);
}
#[tokio::test]
async fn test_routed_registry_composes_configured_local_bindings() {
    let configuration = ApplicationConfiguration::parse(
        json!({
            "endpoints":[{"name":"ollama","domain":"127.0.0.1","scheme":"http","port":11434,"resources":[]}],
            "executors":[
                {"id":"acp:summary","capabilityId":"acorn.summary","executor":{"type":"acp","profile":"codex"}},
                {"id":"endpoint:summary","capabilityId":"acorn.summary","executor":{"type":"endpoint","endpoint":"ollama","model":"fixture"}},
                {"id":"sidecar:future","capabilityId":"acorn.future","executor":{"type":"sidecar","profile":"future"}}
            ]
        })
        .to_string(),
    )
    .expect("configured adapters");
    let registry = routing_registry(&configuration, false, &InferenceArgs::default())
        .await
        .expect("compose configured bindings");
    let scope = ["acorn.check::fixes", "acorn.summary"].map(str::to_string);
    let catalog = registry
        .capability_catalog(Some(&scope), acorn::io::mcp::CapabilitySelectionContext::default())
        .expect("bounded configured catalog");
    assert!(catalog.contains("acorn.check::fixes"));
    assert!(registry
        .select_capability_binding("acorn.summary", Some("acp:summary"), None, Default::default())
        .is_ok());
    assert!(registry
        .select_capability_binding("acorn.summary", Some("endpoint:summary"), None, Default::default())
        .is_ok());
    let unavailable = registry
        .select_capability_binding("acorn.future", Some("sidecar:future"), None, Default::default())
        .expect_err("future sidecar unavailable");
    assert!(unavailable.to_string().contains("not installed"));
    assert!(!remote_allowed(&configuration, false));
}
#[tokio::test]
async fn test_routed_registry_skips_mcp_discovery_offline() {
    let configuration = ApplicationConfiguration {
        executors: vec![ExecutorBindingConfiguration {
            id: "mcp:fixture".to_string(),
            capability_id: "acorn.fixture".to_string(),
            executor: ExecutorConfiguration::Mcp {
                server: "fixture".to_string(),
                tool: "summarize".to_string(),
            },
        }],
        mcp: BTreeMap::from([(
            "fixture".to_string(),
            McpServerConfiguration {
                allowed: BTreeMap::from([(
                    "summarize".to_string(),
                    McpToolConfiguration {
                        effects: Vec::new(),
                        max_output: Memory::mb(1),
                        timeout: acorn_core::time::Seconds::new(30),
                    },
                )]),
                transport: McpTransportConfiguration::ChildProcess {
                    args: Vec::new(),
                    command: "must-not-start".to_string(),
                    environment: BTreeMap::new(),
                },
            },
        )]),
        ..ApplicationConfiguration::default()
    };
    let registry = routing_registry(&configuration, true, &InferenceArgs::default())
        .await
        .expect("offline registry skips MCP discovery");
    assert!(registry
        .select_capability_binding("acorn.version", None, None, Default::default())
        .is_ok());
    assert!(!remote_allowed(&configuration, true));
}
#[tokio::test]
async fn test_routed_request_rejects_legacy_round_limit() {
    let parsed = Arguments::try_parse_from(["acorn", "ask", "version", "--route", "--max-rounds", "2"]).expect("parse route");
    let arguments = parsed
        .command
        .and_then(|command| match command {
            | Commands::Infer(arguments) => Some(arguments),
            | _ => None,
        })
        .expect("infer command");
    let error = run_routed(&arguments, true).await.expect_err("round limit belongs to legacy mode");
    assert!(error.to_string().contains("legacy Needle loop"));
}
#[tokio::test]
async fn test_routed_request_rejects_unknown_scope_before_starting_needle() {
    let parsed = Arguments::try_parse_from(["acorn", "ask", "check this", "--route", "--capability", "acorn.unknown"]).expect("parse route");
    let arguments = parsed
        .command
        .and_then(|command| match command {
            | Commands::Infer(arguments) => Some(arguments),
            | _ => None,
        })
        .expect("infer command");
    let error = run_routed(&arguments, true).await.expect_err("unknown capability");
    assert!(error.to_string().contains("Unknown capability scope"));
}
