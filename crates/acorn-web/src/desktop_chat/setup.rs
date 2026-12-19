//! Guided setup for the browser assistant service, shown in the Settings page's Oakley section.
use super::OakleyState;
use crate::{
    script,
    ui::{ChoiceField, Icon},
};
use dioxus::prelude::*;
use wasm_bindgen::JsCast;

/// Where the ACORN assistant service listens by default.
pub(crate) const LOCAL_SERVICE: &str = "http://127.0.0.1:8787";
/// Shown in the command when the browser cannot make a random secret.
const SECRET_PLACEHOLDER: &str = "<a secret of 32 or more characters>";
/// The shell the start command is written for.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Shell {
    /// macOS or Linux shells such as bash and zsh.
    Posix,
    /// Windows PowerShell.
    PowerShell,
}
/// Where the assistant service sends messages.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Source {
    /// A hosted OpenAI-compatible provider reached over HTTPS.
    Hosted,
    /// LM Studio's local OpenAI-compatible server.
    LmStudio,
    /// Ollama running on this computer.
    Ollama,
}
impl Shell {
    /// The command that starts the assistant service from the ACORN source folder with `variables` set.
    pub(crate) fn command(self, variables: &[(&str, String)]) -> String {
        let lines = variables.iter().map(|(name, value)| match self {
            | Self::Posix => format!("{name}='{}' \\", value.replace('\'', "'\\''")),
            | Self::PowerShell => format!("$env:{name} = '{}'", value.replace('\'', "''")),
        });
        ["cd crates/acorn-web/assistant".to_owned()]
            .into_iter()
            .chain(lines)
            .chain(["npm start".to_owned()])
            .collect::<Vec<_>>()
            .join("\n")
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
    /// Reads a choice value written by [`Shell::value`].
    pub(crate) fn from_value(value: &str) -> Self {
        match value {
            | "powershell" => Self::PowerShell,
            | _ => Self::Posix,
        }
    }
    /// The choice value for this shell.
    pub(crate) fn value(self) -> &'static str {
        match self {
            | Self::Posix => "posix",
            | Self::PowerShell => "powershell",
        }
    }
}
impl Source {
    /// Reads a choice value written by [`Source::value`].
    pub(crate) fn from_value(value: &str) -> Self {
        match value {
            | "hosted" => Self::Hosted,
            | "lmstudio" => Self::LmStudio,
            | _ => Self::Ollama,
        }
    }
    /// The provider's mark shown before its name: the Ollama and LM Studio logos, or a globe for a hosted provider.
    fn logo(self) -> Element {
        match self {
            | Self::Hosted => rsx! { Icon { name: "globe" } },
            | Self::LmStudio => rsx! { span { class: "provider-logo", dangerous_inner_html: include_str!("logos/lmstudio.svg") } },
            | Self::Ollama => rsx! { span { class: "provider-logo", dangerous_inner_html: include_str!("logos/ollama.svg") } },
        }
    }
    /// What to do before starting the service, and an optional command for it.
    fn prepare(self) -> (&'static str, Option<&'static str>) {
        match self {
            | Self::Hosted => ("Save your provider's API key in a file. In the command below, replace the values in angle brackets with your provider's API URL, a model name, the key file's path and where the provider keeps messages.", None),
            | Self::LmStudio => ("In LM Studio, download a model and start its local server on port 1234. In the command below, replace <model name> with the model's name as LM Studio shows it.", None),
            | Self::Ollama => ("Install Ollama, then download a model in a terminal:", Some("ollama pull llama3.2")),
        }
    }
    /// The service settings for this source, with the access secret and this page's origin.
    pub(crate) fn variables(self, secret: &str, origin: &str) -> Vec<(&'static str, String)> {
        let provider: &[(&str, &str)] = match self {
            | Self::Hosted => &[
                ("ACORN_ASSISTANT_BASE_URL", "<https://api.example.com/v1>"),
                ("ACORN_ASSISTANT_MODEL", "<model name>"),
                ("ACORN_ASSISTANT_PROVIDER_KEY_FILE", "<path to key file>"),
                ("ACORN_ASSISTANT_DATA_HANDLING", "<Where messages go and how long they are kept>"),
            ],
            | Self::LmStudio => &[
                ("ACORN_ASSISTANT_BASE_URL", "http://127.0.0.1:1234/v1"),
                ("ACORN_ASSISTANT_MODEL", "<model name>"),
                ("ACORN_ASSISTANT_DATA_HANDLING", "Messages go to LM Studio on this computer."),
            ],
            | Self::Ollama => &[
                ("ACORN_ASSISTANT_BASE_URL", "http://127.0.0.1:11434/v1"),
                ("ACORN_ASSISTANT_MODEL", "llama3.2"),
                ("ACORN_ASSISTANT_DATA_HANDLING", "Messages go to Ollama on this computer."),
            ],
        };
        [
            ("ACORN_ASSISTANT_ACCESS", secret.to_owned()),
            ("ACORN_ASSISTANT_ORIGINS", origin.to_owned()),
            ("ACORN_ASSISTANT_PROVIDER", "openai-compatible".to_owned()),
        ]
        .into_iter()
        .chain(provider.iter().map(|(name, value)| (*name, (*value).to_owned())))
        .collect()
    }
    /// The choice value for this source.
    pub(crate) fn value(self) -> &'static str {
        match self {
            | Self::Hosted => "hosted",
            | Self::LmStudio => "lmstudio",
            | Self::Ollama => "ollama",
        }
    }
}
/// A 64-character random access secret from the browser's `crypto.randomUUID`, or a placeholder when it is unavailable.
fn random_secret() -> String {
    let crypto = js_sys::Reflect::get(&js_sys::global(), &"crypto".into()).ok();
    let uuid = crypto
        .as_ref()
        .and_then(|crypto| js_sys::Reflect::get(crypto, &"randomUUID".into()).ok())
        .and_then(|function| function.dyn_into::<js_sys::Function>().ok());
    let next = || {
        uuid.as_ref()
            .zip(crypto.as_ref())
            .and_then(|(function, crypto)| function.call0(crypto).ok())
            .and_then(|value| value.as_string())
            .unwrap_or_default()
            .replace('-', "")
    };
    Some([next(), next()].concat())
        .filter(|secret| secret.len() >= 32)
        .unwrap_or_else(|| SECRET_PLACEHOLDER.to_owned())
}
/// Three numbered steps that start the assistant service and fill in its connection.
#[component]
pub(crate) fn ServiceSetup(working: bool) -> Element {
    let OakleyState {
        mut access,
        mut browser_consent,
        mut service,
        mut service_input,
        mut turns,
        ..
    } = use_context::<OakleyState>();
    let mut source = use_signal(|| Source::Ollama);
    let mut shell = use_signal(Shell::detect);
    let secret = use_signal(random_secret);
    let origin = js_sys::Reflect::get(&js_sys::global(), &"location".into())
        .and_then(|location| js_sys::Reflect::get(&location, &"origin".into()))
        .ok()
        .and_then(|value| value.as_string())
        .unwrap_or_default();
    let command = shell().command(&source().variables(&secret(), &origin));
    let (prepare, prepare_command) = source().prepare();
    rsx! {
        details { class: "oakley-service-examples",
            summary { "Set up an assistant service" }
            div { class: "oakley-service-examples-body",
                p { "Run the ACORN assistant service on this computer. It passes your messages to the model you choose." }
                div { class: "oakley-setup-choices",
                    ChoiceField { label: "Model Provider", value: source().value(), disabled: working,
                        choices: [(Source::Ollama, "Ollama"), (Source::LmStudio, "LM Studio"), (Source::Hosted, "Hosted")].into_iter().map(|(choice, label)| (choice.value().into(), label.into(), "")).collect(),
                        leading: [Source::Ollama, Source::LmStudio, Source::Hosted].into_iter().map(Source::logo).collect(),
                        width: 112, widths: Vec::new(), onchange: move |value: String| source.set(Source::from_value(&value)),
                    }
                    ChoiceField { label: "Shell", value: shell().value(), disabled: working,
                        choices: [(Shell::PowerShell, "PowerShell"), (Shell::Posix, "macOS/Linux")].into_iter().map(|(choice, label)| (choice.value().into(), label.into(), "")).collect(),
                        width: 96, widths: Vec::new(), onchange: move |value: String| shell.set(Shell::from_value(&value)),
                    }
                }
                ol { class: "oakley-setup-steps",
                    li {
                        p { "{prepare}" }
                        if let Some(text) = prepare_command { pre { "{text}" } }
                    }
                    li {
                        p { "In a terminal, start the service from your ACORN source folder. It needs Node 22.18 or later." }
                        pre { "{command}" }
                        button { r#type: "button", onclick: move |_| script::copy_text(&command), Icon { name: "copy" } "Copy command" }
                    }
                    li {
                        p { "Fill in the service origin and access bearer, then select " strong { "Connect" } "." }
                        button { r#type: "button", disabled: working, onclick: move |_| {
                            service_input.set(LOCAL_SERVICE.to_owned());
                            if secret() != SECRET_PLACEHOLDER { access.set(secret()); }
                            if service.peek().is_some() { service.set(None); browser_consent.set(None); turns.set(Vec::new()); }
                        }, Icon { name: "link" } "Use these settings" }
                    }
                }
                p { class: "oakley-setup-note", "This page made the access secret in the command. It is not saved; copy the command again after reloading." }
            }
        }
    }
}

#[cfg(test)]
mod tests;
