//! Local inference commands
use crate::{
    assets::draft_placeholder_bytes,
    cli::arguments::{AcpAgentKind, FieldInferenceKind, FieldModelArgs, Infer, InferenceArgs, InferenceBackendKind, InferenceEndpointMode},
    commands::{download::model::ModelDownloadInputExt, report},
    io::{read_stdin, write_stdout},
};
#[cfg(feature = "pdf")]
use crate::{commands::export::html, template::Converter};
#[cfg(feature = "chart")]
use acorn::io::chart::ChartOptions;
#[cfg(not(feature = "pdf"))]
use acorn::io::export::updates::html::ReportHtmlAssets;
use acorn::util::constants::{
    app::{APPLICATION, DEFAULT_NEEDLE_CONFIDENCE_THRESHOLD, DEFAULT_NEEDLE_MAX_ROUNDS},
    env::HUGGINGFACE_ENDPOINT,
};
use acorn::{
    agent::{InferenceBackend, InferenceCapabilities, InferenceFuture, InferencePermissionPolicy, InferenceRequest, InferenceResult},
    analyzer::{
        fix::{FixOptions, FixReport},
        host::service::AnalysisReport,
    },
    io::{
        acp::{self, AgentProcessConfig, AgentProfile, Claude, Codex, Copilot, OpenCode},
        api::{
            openai::{Client as OpenAiClient, EndpointMode, Generation, Options},
            operation::InvocationContext,
            Configuration,
        },
        config::ApplicationConfiguration,
        gather::{
            backend::BackendTransport,
            extraction::Field,
            inference::{
                InferenceCapability, InferenceLimits, InferenceParameters, ProviderAdapter, ProviderIdentity, MAX_INFERENCE_CONTENT_BYTES,
                MAX_INFERENCE_RESPONSE_BYTES,
            },
        },
        mcp::{
            BindingAvailability, BindingDefinition, BindingKind, CapabilityDefinition, CapabilitySelectionContext, EndpointDataPolicy,
            ExecutionContext, ExecutorConfiguration, ExportRenderServices, MutationAuthority, ToolRegistry,
        },
        sidecar::{needle::Needle, Sidecar},
        ApiResult,
    },
};
use acorn_core::util::SemanticVersion;
use acorn_core::{time::Milliseconds, Noul};
use acorn_host::fs::TempDir;
use acorn_schema::agent::tools::ToolEffects;
use acorn_schema::util::constants::app::DEFAULT_HUGGINGFACE_DOMAIN;
use acorn_schema::validation::Validate;
use alloc::sync::Arc;
use color_eyre::eyre::{eyre, Report, Result};
use core::time::Duration;
use jiff::SignedDuration;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::{
    env::{self, current_dir},
    io,
    path::PathBuf,
};

mod chat;
mod metadata;
pub(crate) mod prompt;
/// Model name recorded when an agent uses its own default.
const AGENT_DEFAULT_MODEL: &str = "default model";
/// Output tokens allowed for one answer; reasoning models spend part of this before they write.
const MAX_FIELD_OUTPUT_TOKENS: u32 = 8192;
/// Longest time one request may take under the gather inference contract.
const MAX_FIELD_TIMEOUT: SignedDuration = SignedDuration::from_mins(10);
const OLLAMA_LOCAL_URL: &str = "http://localhost:11434";
/// Adapter for the text fields of a research activity, with the settings of each request.
pub(crate) type FieldAdapter = (
    ProviderAdapter<BackendTransport<ConfiguredInference>>,
    InferenceParameters,
    InferenceLimits,
);
trait ExportRenderServicesExt {
    fn configured() -> ApiResult<Self>
    where
        Self: Sized;
}
#[derive(Clone, Debug)]
enum Backend {
    Acp(acp::Client),
    OpenAi(OpenAiClient),
}
/// Fully configured inference backend plus request defaults.
#[derive(Clone, Debug)]
pub(crate) struct ConfiguredInference {
    agent: Option<String>,
    backend: Backend,
    /// Private working directory of an agent without tools.
    _directory: Option<Arc<TempDir>>,
    model: Option<String>,
    timeout: Milliseconds,
}
#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
struct VersionInput {}
#[derive(JsonSchema, Serialize)]
#[serde(deny_unknown_fields)]
struct VersionOutput {
    version: String,
}
impl InferenceBackend for Backend {
    fn capabilities(&self) -> InferenceCapabilities {
        self.into()
    }
    fn infer<'a>(&'a self, request: &'a InferenceRequest) -> InferenceFuture<'a> {
        match self {
            | Self::Acp(client) => client.infer(request),
            | Self::OpenAi(client) => client.infer(request),
        }
    }
}
impl AcpAgentKind {
    /// Describe the agent without tools, in a private `working_directory`.
    fn content_only_config(self, executable: Option<PathBuf>, working_directory: PathBuf) -> io::Result<AgentProcessConfig> {
        match self {
            | Self::Claude => Claude::content_only_config(executable, working_directory),
            | Self::Codex => Codex::content_only_config(executable, working_directory),
            | Self::Copilot => Copilot::content_only_config(executable, working_directory),
            | Self::OpenCode => OpenCode::content_only_config(executable, working_directory),
        }
    }
    fn process_config(self, executable: Option<PathBuf>, working_directory: PathBuf) -> AgentProcessConfig {
        match self {
            | Self::Claude => Claude::process_config(executable, working_directory),
            | Self::Codex => Codex::process_config(executable, working_directory),
            | Self::Copilot => Copilot::process_config(executable, working_directory),
            | Self::OpenCode => OpenCode::process_config(executable, working_directory),
        }
    }
}
impl ConfiguredInference {
    /// Validate flags and construct the selected backend.
    pub(crate) fn from_args(arguments: &InferenceArgs, offline: bool) -> Result<Self> {
        arguments.validate().map_err(|why| eyre!(why)).and_then(|()| {
            Milliseconds::try_from(arguments.timeout)
                .map_err(|_| eyre!("--timeout is too large"))
                .and_then(|timeout| match arguments.backend {
                    | InferenceBackendKind::Acp if arguments.no_tools => Self::content_only(arguments, offline),
                    | InferenceBackendKind::Acp => Self::acp(arguments, offline, timeout),
                    | InferenceBackendKind::Ollama | InferenceBackendKind::Openai => Self::openai(arguments, offline, timeout),
                })
        })
    }
    /// Run one checked inference request.
    pub(crate) async fn infer(&self, request: &InferenceRequest) -> Result<InferenceResult> {
        self.backend.infer(request).await
    }
    /// Apply backend-specific selectors to one transport-neutral request.
    pub(crate) fn request(&self, request: InferenceRequest) -> InferenceRequest {
        request
            .with_agent(self.agent.clone())
            .with_model(self.model.clone())
            .with_permission_policy(InferencePermissionPolicy::DenyMutation)
            .with_timeout(self.timeout)
    }
    /// Generate bounded proposals from one already-computed analysis report.
    pub(crate) async fn suggest_fixes(&self, report: &AnalysisReport) -> Result<FixReport> {
        report.suggest_fixes(self, &FixOptions::from(self)).await
    }
    /// Apply sampling settings to an OpenAI-compatible backend; ACP agents choose their own.
    pub(crate) fn with_generation(self, generation: Generation) -> Self {
        let backend = match self.backend {
            | Backend::Acp(client) => Backend::Acp(client),
            | Backend::OpenAi(client) => Backend::OpenAi(client.with_generation(generation)),
        };
        Self { backend, ..self }
    }
    fn acp(arguments: &InferenceArgs, offline: bool, timeout: Milliseconds) -> Result<Self> {
        let working_directory = arguments
            .working_directory
            .clone()
            .map(Ok)
            .unwrap_or_else(current_dir)
            .map_err(color_eyre::Report::new);
        working_directory.map(|working_directory| {
            let kind = arguments.agent.unwrap_or_default();
            let config = kind.process_config(arguments.agent_executable.clone(), working_directory);
            Self::from_agent(config, arguments.model.clone(), offline, timeout)
        })
    }
    /// Configure an installed agent that sees only the text it is sent.
    fn content_only(arguments: &InferenceArgs, offline: bool) -> Result<Self> {
        let kind = arguments.agent.unwrap_or_default();
        let timeout = Milliseconds::try_from(arguments.timeout).map_err(|_| eyre!("--timeout is too large"));
        timeout.and_then(|timeout| {
            TempDir::create(APPLICATION).map_err(Report::from).and_then(|directory| {
                let config = kind.content_only_config(arguments.agent_executable.clone(), directory.path().to_path_buf());
                config.map_err(Report::from).map(|config| Self {
                    _directory: Some(Arc::new(directory)),
                    ..Self::from_agent(config, arguments.model.clone(), offline, timeout)
                })
            })
        })
    }
    fn from_agent(config: AgentProcessConfig, model: Option<String>, offline: bool, timeout: Milliseconds) -> Self {
        let agent = config.agent_id().to_string();
        let client = acp::Client::new(config.with_timeout(Duration::from(timeout)));
        Self {
            agent: Some(agent),
            backend: Backend::Acp(client.with_offline(offline)),
            _directory: None,
            model,
            timeout,
        }
    }
    fn openai(arguments: &InferenceArgs, offline: bool, timeout: Milliseconds) -> Result<Self> {
        let ollama = arguments.backend == InferenceBackendKind::Ollama;
        let backend_name = if ollama { "ollama" } else { "openai" };
        arguments
            .model
            .as_ref()
            .filter(|model| !model.trim().is_empty())
            .ok_or_else(|| eyre!("--model is required with --backend {backend_name}"))
            .map(|model| {
                let options = endpoint_options(arguments);
                let mode = endpoint_mode(arguments);
                let client = if ollama {
                    OpenAiClient::ollama(options, mode, model)
                } else {
                    OpenAiClient::new(options, mode, model)
                };
                Self {
                    agent: None,
                    backend: Backend::OpenAi(client.with_offline(offline)),
                    _directory: None,
                    model: Some(model.clone()),
                    timeout,
                }
            })
    }
}
impl InferenceBackend for ConfiguredInference {
    fn capabilities(&self) -> InferenceCapabilities {
        self.backend.capabilities()
    }
    /// Ask for the configured model, so an agent without one uses its own default.
    fn infer<'a>(&'a self, request: &'a InferenceRequest) -> InferenceFuture<'a> {
        let configured = request.clone().with_model(self.model.clone());
        Box::pin(async move { self.backend.infer(&configured).await })
    }
}
impl ExportRenderServicesExt for ExportRenderServices {
    fn configured() -> ApiResult<Self> {
        #[cfg(feature = "pdf")]
        let assets = html::assets();
        #[cfg(not(feature = "pdf"))]
        let assets: ApiResult<ReportHtmlAssets> = Ok(ReportHtmlAssets::default());
        assets.and_then(|assets| {
            draft_placeholder_bytes().map(|placeholder| {
                Self::new(
                    |activity, _source| {
                        #[cfg(feature = "pdf")]
                        {
                            ChartOptions::init()
                                .file_type("svg")
                                .build()
                                .render(activity.aspect.as_ref())
                                .and_then(|chart| activity.to_html(chart.as_deref()).map(|content| content.to_string()))
                        }
                        #[cfg(not(feature = "pdf"))]
                        {
                            let _ = activity;
                            Err(eyre!("PDF export requires the 'pdf' feature"))
                        }
                    },
                    |activity| {
                        #[cfg(feature = "chart")]
                        {
                            ChartOptions::init().file_type("png").build().render(activity.aspect.as_ref())
                        }
                        #[cfg(not(feature = "chart"))]
                        {
                            let _ = activity;
                            Ok(None)
                        }
                    },
                    assets,
                    placeholder,
                )
            })
        })
    }
}
impl FieldModelArgs {
    /// Configure one provider for text fields. No request is made.
    pub(crate) fn adapter(&self, kind: FieldInferenceKind, offline: bool) -> ApiResult<FieldAdapter> {
        let (backend, provider, temperature_milli) = match kind {
            // An agent chooses its own temperature.
            | FieldInferenceKind::Acp => (InferenceBackendKind::Acp, "acp", 1000),
            | FieldInferenceKind::Ollama => (InferenceBackendKind::Ollama, "ollama", 0),
            // Models with fixed sampling reject any other temperature.
            | FieldInferenceKind::Openai => (InferenceBackendKind::Openai, "openai", 1000),
        };
        let arguments = InferenceArgs {
            agent: self.agent,
            agent_executable: self.agent_executable.clone(),
            backend,
            base_url: self.base_url.clone(),
            endpoint_mode: self.endpoint_mode,
            model: self.model.clone(),
            timeout: self.timeout,
            ..InferenceArgs::default()
        };
        let parameters = InferenceParameters {
            max_output_tokens: MAX_FIELD_OUTPUT_TOKENS,
            seed: None,
            temperature_milli,
        };
        let limits = InferenceLimits {
            max_response_bytes: MAX_INFERENCE_RESPONSE_BYTES,
            timeout_millis: u64::try_from(self.timeout.as_millis()).unwrap_or(u64::MAX),
        };
        let capability = InferenceCapability {
            fields: Field::ALL.into_iter().collect(),
            max_content_bytes: MAX_INFERENCE_CONTENT_BYTES,
        };
        (self.timeout <= MAX_FIELD_TIMEOUT)
            .then_some(())
            .ok_or_else(|| eyre!("--timeout must be at most 10 minutes"))
            .and_then(|()| self.check_provider(kind))
            .and_then(|()| match kind {
                | FieldInferenceKind::Acp => ConfiguredInference::content_only(&arguments, offline),
                | FieldInferenceKind::Ollama | FieldInferenceKind::Openai => ConfiguredInference::from_args(&arguments, offline),
            })
            .map(|configured| {
                let identity = ProviderIdentity {
                    model: self.model.clone().unwrap_or_else(|| AGENT_DEFAULT_MODEL.to_owned()),
                    provider: configured.agent.clone().unwrap_or_else(|| provider.to_owned()),
                    revision: None,
                };
                let transport = BackendTransport::new(configured.with_generation(Generation::from(&parameters)));
                (ProviderAdapter::new(identity, capability, transport), parameters, limits)
            })
    }
    /// Refuse options that the chosen provider would ignore.
    fn check_provider(&self, kind: FieldInferenceKind) -> ApiResult<()> {
        let has_agent = self.agent.is_some() || self.agent_executable.is_some();
        let has_endpoint = self.base_url.is_some() || self.endpoint_mode.is_some();
        match (kind, has_agent, has_endpoint) {
            | (FieldInferenceKind::Acp, _, true) => Err(eyre!("--base-url and --endpoint-mode cannot be used with --inference acp")),
            | (FieldInferenceKind::Ollama | FieldInferenceKind::Openai, true, _) => Err(eyre!("--agent and --agent-executable need --inference acp")),
            | _ => Ok(()),
        }
    }
}
impl From<&ConfiguredInference> for FixOptions {
    fn from(configured: &ConfiguredInference) -> Self {
        Self {
            agent: configured.agent.clone(),
            model: configured.model.clone(),
            timeout: configured.timeout,
            ..Self::default()
        }
    }
}
impl From<ConfiguredInference> for FixOptions {
    fn from(configured: ConfiguredInference) -> Self {
        Self {
            agent: configured.agent,
            model: configured.model,
            timeout: configured.timeout,
            ..Self::default()
        }
    }
}
impl From<&Backend> for InferenceCapabilities {
    fn from(value: &Backend) -> Self {
        match value {
            | Backend::Acp(client) => client.capabilities(),
            | Backend::OpenAi(client) => client.capabilities(),
        }
    }
}
fn default_threshold() -> Noul {
    DEFAULT_NEEDLE_CONFIDENCE_THRESHOLD
}
fn endpoint_mode(arguments: &InferenceArgs) -> EndpointMode {
    match arguments.endpoint_mode.unwrap_or(if arguments.backend == InferenceBackendKind::Ollama {
        InferenceEndpointMode::ChatCompletions
    } else {
        InferenceEndpointMode::Responses
    }) {
        | InferenceEndpointMode::ChatCompletions => EndpointMode::ChatCompletions,
        | InferenceEndpointMode::Responses => EndpointMode::Responses,
    }
}
fn endpoint_options(arguments: &InferenceArgs) -> Options {
    match arguments.backend {
        | InferenceBackendKind::Ollama => match arguments.base_url.as_deref() {
            | Some(base_url) => Options::from_env().with_domain(base_url),
            | None => Options::default().with_domain(OLLAMA_LOCAL_URL),
        },
        | _ => match arguments.base_url.as_deref() {
            | Some(base_url) => Options::from_env().with_domain(base_url),
            | None => Options::from_env(),
        },
    }
}
fn native_routing_registry(offline: bool) -> ApiResult<ToolRegistry> {
    let effects = ToolEffects {
        read_only: true,
        destructive: false,
        idempotent: true,
        open_world: false,
    };
    let model_domain = env::var(HUGGINGFACE_ENDPOINT)
        .ok()
        .filter(|value| !value.trim().is_empty())
        .unwrap_or_else(|| DEFAULT_HUGGINGFACE_DOMAIN.to_string());
    ToolRegistry::default()
        .register_capability(CapabilityDefinition::new::<VersionInput, VersionOutput>(
            format!("{APPLICATION}.version"),
            SemanticVersion::from((1, 0, 0)),
            "Return the version of the running ACORN library.",
            effects,
        ))
        .and_then(|registry| {
            registry.register_capability_binding::<VersionInput, VersionOutput, _, _>(
                BindingDefinition::new::<VersionInput, VersionOutput>(
                    format!("native:{APPLICATION}.version"),
                    format!("{APPLICATION}.version"),
                    SemanticVersion::from((1, 0, 0)),
                    BindingKind::Native,
                    effects,
                    BindingAvailability::Ready,
                ),
                |_: VersionInput| async {
                    Ok(VersionOutput {
                        version: env!("CARGO_PKG_VERSION").to_string(),
                    })
                },
            )
        })
        .and_then(|registry| {
            current_dir().map_err(Into::into).and_then(|root| {
                let registry = registry
                    .register_analysis_capability(&root, offline)
                    .and_then(|registry| registry.register_diff_capability(&root))
                    .and_then(|registry| registry.register_big_o_capability())
                    .and_then(|registry| registry.register_gather_capabilities(&root, offline))
                    .and_then(|registry| registry.register_format_capabilities(&root, offline))
                    .and_then(|registry| registry.register_link_capabilities(&root))
                    .and_then(|registry| registry.register_swhid_capability(&root))
                    .and_then(|registry| registry.register_doctor_capability())
                    .and_then(|registry| registry.register_export_schema_capability())
                    .and_then(|registry| registry.register_export_batch_capability(&root))
                    .and_then(|registry| registry.register_export_crosswalk_capability(&root))
                    .and_then(|registry| registry.register_export_bag_capability(&root))
                    .and_then(|registry| registry.register_export_document_capability(&root))
                    .and_then(|registry| registry.register_export_preview_capability(&root))
                    .and_then(|registry| registry.register_export_updates_preview_capability(&root))
                    .and_then(|registry| {
                        ExportRenderServices::configured().and_then(|services| registry.register_export_render_capability(&root, offline, services))
                    })
                    .and_then(|registry| registry.register_import_spec_preview_capability(&root, offline))
                    .and_then(|registry| registry.register_import_spec_apply_capability(&root, offline))
                    .and_then(|registry| registry.register_import_model_preview_capability(model_domain.clone(), offline))
                    .and_then(|registry| registry.register_import_model_apply_capability(&root, model_domain.clone(), offline))
                    .and_then(|registry| registry.register_sync_preview_capability(&root))
                    .and_then(|registry| registry.register_sync_apply_capability(&root))
                    .and_then(|registry| {
                        registry.register_report_capabilities(&root, offline, move |input, root, destination, publish| {
                            let chrome_path = env::var_os("CHROME_PATH").map(std::path::PathBuf::from);
                            async move { report::execute_routed(input, root, destination, publish, offline, chrome_path).await }
                        })
                    })
                    .and_then(|registry| registry.register_download_bucket_capability(&root, offline))
                    .and_then(|registry| {
                        registry.register_download_model_capabilities(&root, offline, move |input, root, destination, preview| async move {
                            input.execute_routed(root, destination, preview, offline).await
                        })
                    })
                    .and_then(ToolRegistry::register_download_needle_status_capability)
                    .and_then(|registry| registry.register_download_needle_capability(offline));
                #[cfg(feature = "exec")]
                {
                    registry
                        .and_then(|registry| registry.register_exec_check_safe_capability(&root))
                        .and_then(|registry| registry.register_exec_manifest_check_capability(&root))
                        .and_then(|registry| registry.register_exec_check_capability(&root))
                        .and_then(|registry| registry.register_exec_hook_check_capability(&root, offline))
                }
                #[cfg(not(feature = "exec"))]
                {
                    registry
                }
            })
        })
}
fn remote_allowed(configuration: &ApplicationConfiguration, offline: bool) -> bool {
    !offline
        && configuration.executors.iter().any(|binding| match binding.executor {
            | ExecutorConfiguration::Mcp { .. }
            | ExecutorConfiguration::Endpoint {
                data_policy: EndpointDataPolicy::AllowRemote,
                ..
            } => true,
            | _ => false,
        })
}
fn resolve_prompt<ReadStdin>(prompt: Option<&str>, read: ReadStdin) -> ApiResult<String>
where
    ReadStdin: FnOnce() -> Option<String>,
{
    prompt
        .map(str::to_string)
        .or_else(read)
        .map(|value| value.trim().to_string())
        .filter(|value| !value.is_empty())
        .ok_or_else(|| eyre!("Provide a prompt argument or pipe a prompt through standard input"))
}
async fn routing_registry(configuration: &ApplicationConfiguration, offline: bool, inference: &InferenceArgs) -> ApiResult<ToolRegistry> {
    let prepared = ConfiguredInference::from_args(inference, offline).and_then(|configured| {
        let fix_options = FixOptions::from(&configured);
        let configured = Arc::new(configured);
        native_routing_registry(offline)
            .and_then(|registry| {
                current_dir()
                    .map_err(Into::into)
                    .and_then(|root| registry.register_analysis_fixes_capability(root, offline, Arc::clone(&configured), fix_options))
            })
            .and_then(|registry| registry.register_unavailable_sidecar_bindings(&configuration.executors))
            .and_then(|registry| registry.register_endpoint_bindings(configuration, offline))
            .and_then(|registry| {
                current_dir()
                    .map_err(Into::into)
                    .and_then(|root| registry.register_acp_bindings(configuration, root, offline))
            })
    });
    match prepared {
        | Err(why) => Err(why),
        | Ok(registry) if offline => Ok(registry),
        | Ok(registry) => registry.register_mcp_bindings(configuration, InvocationContext::default()).await,
    }
}
/// Run one bounded Needle inference request and print its native result as JSON.
pub(crate) async fn run(arguments: &Infer, offline: bool) -> ApiResult<()> {
    if arguments.interactive {
        chat::run(arguments, offline).await
    } else if arguments.prompt.is_some() && read_stdin().is_some_and(|piped| !piped.trim().is_empty()) {
        Err(eyre!("Provide a positional prompt or piped input, not both"))
    } else if arguments.route {
        run_routed(arguments, offline).await
    } else {
        tokio::select! {
            result = run_inference(arguments.prompt.as_deref(), arguments.custom_location.as_deref(), arguments.threshold.unwrap_or_else(default_threshold), arguments.max_rounds.unwrap_or(DEFAULT_NEEDLE_MAX_ROUNDS), offline) => result,
            signal = shutdown_signal() => signal.and(Err(eyre!("Needle inference cancelled"))),
        }
    }
}
async fn run_inference(prompt: Option<&str>, custom_location: Option<&str>, threshold: Noul, max_rounds: usize, offline: bool) -> ApiResult<()> {
    match resolve_prompt(prompt, read_stdin) {
        | Err(why) => Err(why),
        | Ok(prompt) => {
            let configured = match Needle::start(custom_location, offline).await {
                | Ok(sidecar) => sidecar.with_confidence_threshold(threshold).with_max_rounds(max_rounds),
                | Err(why) => Err(why),
            };
            match configured {
                | Ok(sidecar) => match sidecar.infer(prompt).await {
                    | Ok(result) => serde_json::to_string_pretty(&result)
                        .map_err(|why| eyre!("Failed to serialize Needle inference result — {why}"))
                        .map(|json| write_stdout(format!("{json}\n"))),
                    | Err(why) => Err(why),
                },
                | Err(why) => Err(why),
            }
        }
    }
}
async fn run_routed(arguments: &Infer, offline: bool) -> ApiResult<()> {
    let input = if arguments.max_rounds.is_some() {
        Err(eyre!("--max-rounds applies only to the legacy Needle loop"))
    } else {
        resolve_prompt(arguments.prompt.as_deref(), read_stdin)
            .and_then(|prompt| structured_input(arguments.input_json.as_deref()).map(|caller_arguments| (prompt, caller_arguments)))
    };
    let prepared = match input {
        | Err(why) => Err(why),
        | Ok((prompt, caller_arguments)) => {
            let configured = ApplicationConfiguration::load(&None).and_then(|configuration| {
                configuration
                    .validate()
                    .map_err(|why| eyre!("Invalid routing configuration — {why}"))
                    .map(|()| configuration)
            });
            match configured {
                | Err(why) => Err(why),
                | Ok(configuration) => routing_registry(&configuration, offline, &arguments.inference.shared())
                    .await
                    .map(|registry| (prompt, caller_arguments, registry, remote_allowed(&configuration, offline))),
            }
        }
    };
    let prepared = prepared
        .and_then(|(prompt, caller_arguments, registry, allow_remote)| {
            let selection = CapabilitySelectionContext {
                offline,
                allow_remote: false,
            };
            let scope = match arguments.capability.as_ref() {
                | Some(id) => {
                    let scope = vec![id.clone()];
                    registry.capability_catalog(Some(&scope), selection).map(|_| Some(scope))
                }
                | None => registry.scope_for_prompt(&prompt, selection).map(|scoped| {
                    tracing::debug!(
                        catalog_bytes = ?scoped.bytes,
                        unscoped_bytes = ?scoped.unscoped_bytes,
                        omitted = scoped.omitted,
                        "Needle prompt scope"
                    );
                    scoped.ids
                }),
            };
            scope.map(|scope| (prompt, caller_arguments, registry, scope, allow_remote))
        })
        .and_then(|(prompt, caller_arguments, registry, scope, allow_remote)| {
            let mutation = if arguments.apply {
                let grant = (
                    arguments.capability.as_ref(),
                    arguments.binding.as_ref(),
                    caller_arguments.as_ref(),
                    arguments.destination.as_ref(),
                );
                match grant {
                    | (Some(capability_id), Some(binding_id), Some(arguments_value), Some(destination)) => {
                        if arguments_value["destination"] == destination.as_str() {
                            Ok(Some(MutationAuthority {
                                capability_id: capability_id.clone(),
                                binding_id: binding_id.clone(),
                                arguments: arguments_value.clone(),
                                destination: destination.clone(),
                            }))
                        } else {
                            Err(eyre!("--destination must exactly match --input-json destination"))
                        }
                    }
                    | _ => Err(eyre!("--apply requires --capability, --binding, --input-json, and --destination")),
                }
            } else {
                Ok(None)
            };
            mutation.map(|mutation| (prompt, caller_arguments, registry, scope, mutation, allow_remote))
        });
    match prepared {
        | Err(why) => Err(why),
        | Ok((prompt, caller_arguments, registry, scope, mutation, allow_remote)) => {
            let prompt = match caller_arguments.as_ref() {
                | Some(value) => format!("{prompt}\n\nCaller-supplied structured arguments (copy exactly): {value}"),
                | None => prompt,
            };
            let context = ExecutionContext {
                selection: CapabilitySelectionContext { offline, allow_remote },
                preview: arguments.route_preview || arguments.capability.is_none(),
                binding_override: arguments.binding.clone(),
                caller_arguments,
                mutation,
                ..ExecutionContext::default()
            };
            match Needle::start_with_scoped_registry(arguments.custom_location.as_deref(), offline, registry, scope).await {
                | Err(why) => Err(why),
                | Ok(sidecar) => sidecar
                    .with_confidence_threshold(arguments.threshold.unwrap_or_else(default_threshold))
                    .route_once(prompt, context)
                    .await
                    .and_then(|result| {
                        serde_json::to_string_pretty(&result).map_err(|why| eyre!("Failed to serialize routed inference result — {why}"))
                    })
                    .map(|json| write_stdout(format!("{json}\n"))),
            }
        }
    }
}
async fn shutdown_signal() -> ApiResult<()> {
    #[cfg(unix)]
    {
        match tokio::signal::unix::signal(tokio::signal::unix::SignalKind::terminate()) {
            | Ok(mut terminate) => tokio::select! {
                signal = tokio::signal::ctrl_c() => signal.map_err(Into::into),
                _ = terminate.recv() => Ok(()),
            },
            | Err(why) => Err(why.into()),
        }
    }
    #[cfg(not(unix))]
    {
        tokio::signal::ctrl_c().await.map_err(Into::into)
    }
}
fn structured_input(raw: Option<&str>) -> ApiResult<Option<Value>> {
    raw.map(|raw| {
        serde_json::from_str::<Value>(raw)
            .map_err(|why| eyre!("Invalid --input-json value — {why}"))
            .and_then(|value| {
                if value.is_object() {
                    Ok(value)
                } else {
                    Err(eyre!("--input-json must be a JSON object"))
                }
            })
    })
    .transpose()
}
#[cfg(test)]
mod tests;
