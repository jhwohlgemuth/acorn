//! Installed agents that answer for the assistant service over the Agent Client Protocol (ACP).
use acorn::{
    agent::{HydratedPrompt, InferenceFinishReason, InferencePermissionPolicy, InferenceRequest},
    io::acp::{AgentInstallation, AgentProfile, Claude, Client, Codex, Copilot, Error, OpenCode},
};
use acorn_acre::AssistantAgent;
use acorn_assistant::{Agent, AgentError, AgentReply};
use acorn_host::{fs::TempDir, terminal::Label};
use acorn_schema::agent::{FrontMatter, PromptFileAsset};
use alloc::sync::Arc;
use color_eyre::eyre::{Report, Result};
use std::{
    env,
    ffi::OsString,
    path::{Path, PathBuf},
};
use tokio::sync::Semaphore;
use tracing::info;

/// Agent processes that run at once. Later requests wait until their deadline.
const MAX_PROCESSES: usize = 4;
/// Name of the prompt in agent requests, and of the private directory.
const NAME: &str = "acorn-assistant";
/// Longest a request can run, in milliseconds. It is only a backstop: the service drops a request at its own deadline, which is never longer,
/// and that stops the agent.
const TIMEOUT: u64 = 1_800_000;
/// An agent whose installation was checked when the service started.
#[derive(Debug)]
pub(super) struct InstalledAgent {
    client: Client,
    /// Working directory for every session. It holds only the settings that turn the agent's tools off.
    _directory: Arc<TempDir>,
    installation: AgentInstallation,
    model: Option<String>,
    places: Semaphore,
}
impl Agent for InstalledAgent {
    fn answer(&self, prompt: String) -> AgentReply<'_> {
        Box::pin(self.ask(prompt))
    }
}
impl InstalledAgent {
    async fn ask(&self, prompt: String) -> Result<acorn_core::Untrusted, AgentError> {
        let request = InferenceRequest {
            agent: None,
            model: self.model.clone(),
            permission_policy: InferencePermissionPolicy::DenyMutation,
            prompt: HydratedPrompt {
                asset: PromptFileAsset::Script(NAME.to_string()),
                body: prompt,
                metadata: FrontMatter::init().name(NAME.to_string()).build(),
            },
            response_schema: None,
            timeout: TIMEOUT.into(),
        };
        let place = self.places.acquire().await;
        let result = self.client.infer_installed(&request, self.installation.clone()).await;
        drop(place);
        match result {
            | Ok(result) if result.finish_reason == InferenceFinishReason::Stop => Ok(result.text),
            | Ok(result) if result.finish_reason == InferenceFinishReason::Length => Err(AgentError::Truncated),
            | Ok(_) => Err(AgentError::Request),
            | Err(why) => Err(reason(&why)),
        }
    }
    /// Return the same agent with places of its own, so that requests to one never wait for requests to the other.
    pub(super) fn separate(&self) -> Self {
        Self {
            client: self.client.clone(),
            _directory: Arc::clone(&self._directory),
            installation: self.installation.clone(),
            model: self.model.clone(),
            places: Semaphore::new(MAX_PROCESSES),
        }
    }
    /// Check that `agent` is installed, and prepare a private directory whose settings turn its tools off.
    ///
    /// The agent inherits the service's environment without the `withheld` variables.
    pub(super) fn start(agent: AssistantAgent, executable: Option<PathBuf>, model: Option<String>, withheld: Vec<OsString>) -> Result<Self> {
        let path = executable.as_deref().and_then(search_path).map(|path| (OsString::from("PATH"), path));
        TempDir::create(NAME).map_err(Report::from).and_then(|directory| {
            let private = directory.path().to_path_buf();
            let config = match agent {
                | AssistantAgent::Claude => Claude::content_only_config(executable, private),
                | AssistantAgent::Codex => Codex::content_only_config(executable, private),
                | AssistantAgent::Copilot => Copilot::content_only_config(executable, private),
                | AssistantAgent::OpenCode => OpenCode::content_only_config(executable, private),
            };
            config.map_err(Report::from).and_then(|config| {
                let environment = config.environment().clone().into_iter().chain(path).collect::<Vec<_>>();
                let client = Client::new(config.with_environment(environment).with_withheld_variables(withheld));
                client.check_installation().map_err(Report::from).map(|installation| {
                    let version = installation.version.map(|version| format!(" {version}")).unwrap_or_default();
                    info!("{} {agent}{version} without its tools", Label::using());
                    Self {
                        client,
                        _directory: Arc::new(directory),
                        installation,
                        model,
                        places: Semaphore::new(MAX_PROCESSES),
                    }
                })
            })
        })
    }
}
/// Reduce a failure to a reason without agent text, which could hold part of a conversation.
fn reason(why: &Error) -> AgentError {
    match why {
        | Error::ChildExit { .. } | Error::Process { .. } => AgentError::Process,
        | Error::ModelUnavailable { .. } => AgentError::Model,
        | Error::Negotiation { .. } | Error::Session { .. } => AgentError::Session,
        | Error::ToolUsed { .. } => AgentError::Tool,
        | _ => AgentError::Request,
    }
}
/// Return the search path with the folder of a full `executable` path first.
///
/// The npm adapters ask the search path for Node.js, which is usually installed beside them. A background service has a short search path.
fn search_path(executable: &Path) -> Option<OsString> {
    let folder = executable.parent().filter(|_| executable.is_absolute());
    folder.and_then(|folder| {
        let known = env::var_os("PATH");
        let folders = known.iter().flat_map(env::split_paths);
        env::join_paths([folder.to_path_buf()].into_iter().chain(folders)).ok()
    })
}
/// Name the variables that came from a `.env` file, which an agent must not receive.
///
/// ACORN loads the file beside `config` and the nearest one around the current folder.
/// They can hold secrets for other tasks, or settings that change how the agent runs.
/// Only the agent's own sign-in stays, and only from the file beside `config`.
pub(super) fn withheld_variables(agent: AssistantAgent, config: Option<&Path>) -> Vec<OsString> {
    let beside = config.and_then(|config| dotenvy::from_path_iter(config.with_file_name(".env")).ok());
    let is_sign_in = |name: &str| agent.sign_in_variables().contains(&name);
    let is_loaded = |(name, value): &(String, String)| env::var(name).is_ok_and(|current| current == *value);
    let own = beside.into_iter().flatten().flatten().filter(is_loaded).collect::<Vec<_>>();
    let nearest = dotenvy::dotenv_iter().into_iter().flatten().flatten().filter(is_loaded);
    let foreign = nearest.filter(|variable| !own.contains(variable)).collect::<Vec<_>>();
    own.into_iter()
        .filter(|(name, _)| !is_sign_in(name))
        .chain(foreign)
        .map(|(name, _)| OsString::from(name))
        .collect()
}

#[cfg(test)]
mod tests;
