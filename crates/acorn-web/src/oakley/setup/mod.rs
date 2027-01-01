//! Guided setup for the browser assistant service, shown in the Settings page's Oakley section.
use super::{available, OakleyChoiceRow};
use crate::{
    abbreviation::Abbreviated,
    syntax::CodeBlock,
    ui::{ChoiceField, Icon},
};
use acorn_acre::{
    util::constants::{DEFAULT_MODEL, DEFAULT_ORIGIN},
    AssistantAgent,
};
use core::{fmt, iter::once};
use dioxus::prelude::*;
use serde_json::{json, Map, Value};

/// What keeps the assistant service running. It displays as its choice value, which `From<&str>` reads.
#[derive(Clone, Copy, Debug, PartialEq, strum::Display)]
#[strum(serialize_all = "lowercase")]
pub(crate) enum Host {
    /// The acornd background service.
    Acornd,
    /// `acorn serve assistant` in a terminal.
    Cli,
}
/// How acornd was installed, which decides how it takes up a changed configuration. It displays as its choice value.
#[derive(Clone, Copy, Debug, PartialEq, strum::Display)]
#[strum(serialize_all = "lowercase")]
pub(crate) enum Install {
    /// From a signed bundle. The installer gives acornd its own copy of the configuration.
    Bundle,
    /// From source-built programs. acornd reads the configuration where it is.
    Source,
}
/// The shell the acornd commands are written for. It displays as its choice value.
#[derive(Clone, Copy, Debug, PartialEq, strum::Display)]
#[strum(serialize_all = "lowercase")]
pub(crate) enum Shell {
    /// macOS or Linux shells such as bash and zsh.
    Posix,
    /// Windows PowerShell.
    PowerShell,
}
/// Where the assistant service sends messages. It displays as its choice value.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Source {
    /// An agent installed on the computer that runs the service.
    Agent(AssistantAgent),
    /// A hosted OpenAI-compatible provider reached over HTTPS.
    Hosted,
    /// LM Studio's local OpenAI-compatible server.
    LmStudio,
    /// Ollama running on this computer.
    Ollama,
}
/// One command of the acornd activation.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct ActivationStep {
    command: String,
    /// What the command does, and which values the person replaces in it.
    guide: &'static str,
    /// The name of the button that copies the command.
    label: &'static str,
}
/// Assistant service settings for one source. The service has a default for each one left out.
pub(crate) struct Settings {
    agent: Option<AssistantAgent>,
    base_url: Option<&'static str>,
    key_file: Option<&'static str>,
    model: Option<&'static str>,
}
impl From<&str> for Host {
    fn from(value: &str) -> Self {
        match value {
            | "acornd" => Self::Acornd,
            | _ => Self::Cli,
        }
    }
}
impl From<&str> for Install {
    fn from(value: &str) -> Self {
        match value {
            | "source" => Self::Source,
            | _ => Self::Bundle,
        }
    }
}
impl Settings {
    /// The command that runs the service in a terminal, with a flag only where a default does not fit. It holds no secret.
    ///
    /// Single quotes mean the same in every shell for these values.
    pub(crate) fn command(&self, origin: Option<&str>) -> String {
        let options = [
            ("--base-url", self.base_url),
            ("--model", self.model),
            ("--provider-key-file", self.key_file),
            ("--origin", origin),
        ];
        let options = options
            .into_iter()
            .filter_map(|(name, value)| value.map(|value| format!("{name} '{value}'")));
        once("acorn serve assistant".to_owned())
            .chain(self.agent.map(|agent| format!("--agent {}", <&str>::from(agent))))
            .chain(options)
            .collect::<Vec<_>>()
            .join(" ")
    }
    /// The configuration that has acornd run the service, with a setting only where a default does not fit. It holds no secret.
    pub(crate) fn configuration(&self, origin: Option<&str>) -> String {
        let object = |fields: Vec<(&str, Option<Value>)>| {
            let fields = fields.into_iter().filter_map(|(name, value)| value.map(|value| (name.to_owned(), value)));
            Some(fields.collect::<Map<_, _>>()).filter(|fields| !fields.is_empty())
        };
        let provider = object(vec![
            ("agent", self.agent.map(|agent| json!(agent))),
            ("baseUrl", self.base_url.map(Value::from)),
            ("key", self.key_file.map(|file| json!({ "file": file }))),
            ("model", self.model.map(Value::from)),
        ]);
        let provider = provider.map(|provider| {
            let kind = if self.agent.is_some() { "acp" } else { "openai-compatible" };
            let kind = ("type".to_owned(), json!(kind));
            once(kind).chain(provider).collect::<Value>()
        });
        let assistant = object(vec![("origins", origin.map(|origin| json!([origin]))), ("provider", provider)]);
        let switch = json!({ "assistant": { "enabled": true } });
        let document = object(vec![("assistant", assistant.map(Value::Object)), ("daemon", Some(switch))]);
        format!("{:#}", document.map(Value::Object).unwrap_or_default())
    }
}
impl From<&str> for Shell {
    fn from(value: &str) -> Self {
        match value {
            | "powershell" => Self::PowerShell,
            | _ => Self::Posix,
        }
    }
}
impl Shell {
    /// The steps that load acornd's configuration, check the service, and show the access bearer it made.
    pub(crate) fn activation(self, install: Install) -> [ActivationStep; 3] {
        let configuration = "'<path to your configuration>'";
        let show = match self {
            | Self::Posix => {
                "cat ~/.local/share/acorn/assistant-access 2>/dev/null || cat ~/Library/'Application Support'/org.ornl.acorn/assistant-access"
            }
            | Self::PowerShell => r#"Get-Content "$env:LOCALAPPDATA\ornl\acorn\data\assistant-access""#,
        };
        let load = match install {
            | Install::Bundle => format!("acorn daemon install --config {configuration} --bundle '<path to the signed bundle>'"),
            | Install::Source => format!("acorn daemon reload --config {configuration}"),
        };
        let load_guide = match install {
            | Install::Bundle => "acornd keeps its own copy of the configuration, so install it again to load the settings. Replace both paths in angle brackets first.",
            | Install::Source => "Load the settings. Replace the path in angle brackets first.",
        };
        let check = match install {
            | Install::Bundle => "acorn daemon service-status".to_owned(),
            | Install::Source => format!("acorn daemon service-status --config {configuration}"),
        };
        let check_guide = match install {
            | Install::Bundle => "Check that the assistant service is running.",
            | Install::Source => "Check that the assistant service is running. Replace the path in angle brackets first.",
        };
        [
            ActivationStep {
                command: load,
                guide: load_guide,
                label: "Copy load command",
            },
            ActivationStep {
                command: check,
                guide: check_guide,
                label: "Copy check command",
            },
            ActivationStep {
                command: show.to_owned(),
                guide: "Show the access bearer.",
                label: "Copy access bearer command",
            },
        ]
    }
    /// The language that highlights this shell's commands.
    fn language(self) -> &'static str {
        match self {
            | Self::Posix => "bash",
            | Self::PowerShell => "powershell",
        }
    }
    /// PowerShell on Windows, otherwise a POSIX shell.
    fn detect() -> Self {
        let agent = js_sys::Reflect::get(&js_sys::global(), &"navigator".into())
            .and_then(|navigator| js_sys::Reflect::get(&navigator, &"userAgent".into()))
            .ok()
            .and_then(|value| value.as_string())
            .unwrap_or_default();
        if agent.contains("Windows") {
            Self::PowerShell
        } else {
            Self::Posix
        }
    }
}
impl fmt::Display for Source {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(match self {
            | Self::Agent(agent) => (*agent).into(),
            | Self::Hosted => "hosted",
            | Self::LmStudio => "lmstudio",
            | Self::Ollama => "ollama",
        })
    }
}
impl From<&str> for Source {
    fn from(value: &str) -> Self {
        Self::ALL.into_iter().find(|source| source.to_string() == value).unwrap_or(Self::Ollama)
    }
}
impl Source {
    /// Every source, in the order shown.
    const ALL: [Self; 7] = [
        Self::Ollama,
        Self::LmStudio,
        Self::Agent(AssistantAgent::Claude),
        Self::Agent(AssistantAgent::Codex),
        Self::Agent(AssistantAgent::Copilot),
        Self::Agent(AssistantAgent::OpenCode),
        Self::Hosted,
    ];
    /// The name shown for this source.
    pub(super) fn label(self) -> String {
        match self {
            | Self::Agent(agent) => agent.to_string(),
            | Self::Hosted => "Hosted".to_owned(),
            | Self::LmStudio => "LM Studio".to_owned(),
            | Self::Ollama => "Ollama".to_owned(),
        }
    }
    /// The mark shown before the name: a logo, or an icon where the app ships none.
    fn logo(self) -> Element {
        match self {
            | Self::Agent(AssistantAgent::OpenCode) => rsx! { Icon { name: "code" } },
            | Self::Agent(agent) => {
                let mark: &str = agent.into();
                let src = format!("{}#{mark}", asset!("/assets/agent-marks.svg"));
                rsx! { img { class: "choice-mark", src, alt: "", width: "14", height: "14", "data-mark": mark } }
            }
            | Self::Hosted => rsx! { Icon { name: "globe" } },
            | Self::LmStudio => rsx! { span { class: "provider-logo", dangerous_inner_html: include_str!("../logos/lmstudio.svg") } },
            | Self::Ollama => rsx! { span { class: "provider-logo", dangerous_inner_html: include_str!("../logos/ollama.svg") } },
        }
    }
    /// What to do before starting the service, and an optional command for it.
    pub(super) fn prepare(self) -> (&'static str, Option<String>) {
        match self {
            | Self::Agent(AssistantAgent::Claude) => ("Claude needs an extra npm package to connect to ACORN. Install Claude Code and Node.js 22 or later. Then install the package and sign in, in a terminal:", Some("npm install -g @agentclientprotocol/claude-agent-acp\nclaude auth login".to_owned())),
            | Self::Agent(AssistantAgent::Codex) => ("Codex needs an extra npm package, version 2.17 or later, to connect to ACORN. Install Codex and Node.js 22 or later. Then install the package and sign in, in a terminal:", Some("npm install -g @agentclientprotocol/codex-acp\ncodex login".to_owned())),
            | Self::Agent(AssistantAgent::Copilot) => ("GitHub Copilot needs no other package to connect to ACORN. Install Node.js 22 or later. Then install GitHub Copilot CLI 1.0.120 or later and sign in, in a terminal:", Some("npm install -g @github/copilot\ncopilot login".to_owned())),
            | Self::Agent(AssistantAgent::OpenCode) => ("OpenCode needs no extra package. Install OpenCode 2.2.6 or later. Then sign in to a model provider in a terminal:", Some("opencode auth login".to_owned())),
            | Self::Hosted => ("Any provider with an OpenAI-compatible API works. Save your API key in a file. In the next step, replace the values in angle brackets with the provider's API URL, a model name and the key file's path.", None),
            | Self::LmStudio => ("In LM Studio, download a model and start its local server on port 1234. In the next step, replace <model name> with the model's name as LM Studio shows it.", None),
            | Self::Ollama => ("Install Ollama, then download a model in a terminal:", Some(format!("ollama pull {DEFAULT_MODEL}"))),
        }
    }
    /// The service settings that differ from the defaults for this source. Values in angle brackets are for the user to replace.
    pub(crate) fn settings(self) -> Settings {
        let (base_url, key_file, model) = match self {
            | Self::Agent(_) | Self::Ollama => (None, None, None),
            | Self::Hosted => (Some("<https://api.example.com/v1>"), Some("<path to key file>"), Some("<model name>")),
            | Self::LmStudio => (Some("http://127.0.0.1:1234/v1"), None, Some("<model name>")),
        };
        let agent = match self {
            | Self::Agent(agent) => Some(agent),
            | Self::Hosted | Self::LmStudio | Self::Ollama => None,
        };
        Settings {
            agent,
            base_url,
            key_file,
            model,
        }
    }
}
/// The origin to allow instead of the service's default, if the page needs one.
///
/// ACORN Desktop sends requests itself, without an origin, and the published web app is allowed by default.
fn allowed_origin(native: bool, page: String) -> Option<String> {
    Some(page).filter(|page| !native && page != DEFAULT_ORIGIN)
}
/// Numbered steps that start the assistant service and fill in its connection.
#[component]
pub(crate) fn ServiceSetup(working: bool) -> Element {
    let mut host = use_signal(|| Host::Cli);
    let mut install = use_signal(|| Install::Bundle);
    let mut source = use_signal(|| Source::Ollama);
    let mut shell = use_signal(Shell::detect);
    let page = js_sys::Reflect::get(&js_sys::global(), &"location".into())
        .and_then(|location| js_sys::Reflect::get(&location, &"origin".into()))
        .ok()
        .and_then(|value| value.as_string())
        .unwrap_or_default();
    let origin = allowed_origin(available(), page);
    let settings = source().settings();
    let command = settings.command(origin.as_deref());
    let configuration = settings.configuration(origin.as_deref());
    let activation = shell().activation(install());
    let (prepare, prepare_command) = source().prepare();
    rsx! {
        details { class: "oakley-service-examples",
            summary { "Set up an assistant service" }
            div { class: "oakley-service-examples-body",
                p { Abbreviated { text: "Run the ACORN assistant service on this computer. It passes your messages to a model in Ollama, LM Studio or any provider with an OpenAI-compatible API, or to Claude, Codex, GitHub Copilot or OpenCode installed beside it. Claude and Codex each need an extra npm package." } }
                div { class: "oakley-setup-choices",
                    ChoiceField { label: "Answer with", value: source().to_string(), disabled: working,
                        choices: Source::ALL.into_iter().map(|choice| (choice.to_string(), choice.label(), "")).collect(),
                        leading: Source::ALL.into_iter().map(Source::logo).collect(),
                        width: 112, widths: Vec::new(), page: 2, onchange: move |value: String| source.set(value.as_str().into()),
                    }
                    OakleyChoiceRow { icon: "play", label: "Run with", value: host().to_string(), disabled: working,
                        choices: [(Host::Cli, "acorn", "Runs until you close the terminal"), (Host::Acornd, "acornd", "Keeps running in the background")].into_iter().map(|(choice, label, title)| (choice.to_string(), label.into(), title.into())).collect::<Vec<_>>(),
                        onchange: move |value: String| host.set(value.as_str().into()),
                    }
                    if host() == Host::Acornd {
                        OakleyChoiceRow { icon: "download", label: "install from", value: install().to_string(), disabled: working,
                            choices: [(Install::Bundle, "Signed bundle", "The Linux and Windows release"), (Install::Source, "Source build", "Includes every install on macOS")].into_iter().map(|(choice, label, title)| (choice.to_string(), label.into(), title.into())).collect::<Vec<_>>(),
                            onchange: move |value: String| install.set(value.as_str().into()),
                        }
                        OakleyChoiceRow { icon: "code", label: "Shell", value: shell().to_string(), disabled: working,
                            choices: [(Shell::PowerShell, "PowerShell"), (Shell::Posix, "macOS/Linux")].into_iter().map(|(choice, label)| (choice.to_string(), label.into(), String::new())).collect::<Vec<_>>(),
                            onchange: move |value: String| shell.set(value.as_str().into()),
                        }
                    }
                }
                ol { class: "oakley-setup-steps",
                    li {
                        p { Abbreviated { text: prepare } }
                        if let Some(text) = prepare_command { CodeBlock { text, language: "bash", label: "Copy preparation commands" } }
                        if matches!(source(), Source::Agent(_)) { p { "The agent answers without its tools, so it cannot read files or run commands." } }
                    }
                    match host() {
                        | Host::Cli => rsx! {
                            li {
                                p { "In a terminal, start the service. It runs until you close the terminal." }
                                CodeBlock { text: command, language: "bash", label: "Copy start command" }
                            }
                        },
                        | Host::Acornd => rsx! {
                            li {
                                p { "Add these settings to the configuration file that you installed acornd with. Keep its other settings." }
                                CodeBlock { text: configuration, language: "json", label: "Copy settings" }
                            }
                            li {
                                p { "In a terminal, start the assistant service with these settings." }
                                ol { class: "oakley-setup-substeps",
                                    for step in activation {
                                        li {
                                            p { "{step.guide}" }
                                            CodeBlock { text: step.command, language: shell().language(), label: step.label }
                                        }
                                    }
                                }
                            }
                        },
                    }
                    li {
                        p { "Paste the access bearer " if host() == Host::Cli { "that the terminal shows" } else { "that the last command shows" } " into the field above, then select " strong { "Connect" } "." }
                    }
                }
                p { class: "oakley-setup-note", "The service makes the access bearer on its first start and keeps it in a file that only your account can read. Later starts use the same one." }
            }
        }
    }
}

#[cfg(test)]
mod tests;
