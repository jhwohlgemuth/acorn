//! The overview of Oakley's connection, shown below the chat's message box.
use super::{setup, OakleyState};
use crate::assistant::Service;
use crate::ui::Icon;
use dioxus::prelude::*;
use strum::AsRefStr;

/// Whether Oakley can answer, or the first thing that keeps it from answering.
#[derive(AsRefStr, Clone, Copy, Debug, Eq, PartialEq)]
#[strum(serialize_all = "kebab-case")]
pub(super) enum Readiness {
    /// No assistant service is connected.
    Disconnected,
    /// The endpoint has no model yet.
    ModelMissing,
    /// An agent cannot answer while only local endpoints are allowed.
    Offline,
    /// Oakley can answer.
    Ready,
    /// The person has not allowed sending messages yet.
    Unconfirmed,
}
/// What answers Oakley's messages.
#[derive(Clone, Debug, Eq, PartialEq)]
pub(super) enum Route {
    /// An agent installed on this computer, by the name shown for it.
    Agent(String),
    /// An OpenAI-compatible endpoint.
    Endpoint {
        /// The model to ask; empty until the person names one.
        model: String,
        /// The endpoint's origin.
        origin: String,
    },
    /// A local Needle model.
    Needle,
    /// An assistant service, once it is connected.
    Service(Option<Service>),
}
impl OakleyState {
    /// What answers with the current choices.
    pub(super) fn route(&self, is_service: bool) -> Route {
        let model = (self.endpoint_model)();
        let origin = (self.endpoint_origin)();
        match (self.transport)().as_str() {
            | _ if is_service => Route::Service((self.service)()),
            | "endpoint" => Route::Endpoint { model, origin },
            | "needle" => Route::Needle,
            | _ => Route::Agent(setup::Source::from((self.agent)().as_str()).label()),
        }
    }
}
impl Readiness {
    /// The icon beside the label.
    fn icon(self) -> &'static str {
        match self {
            | Self::Disconnected | Self::ModelMissing | Self::Offline => "alert",
            | Self::Ready => "check",
            | Self::Unconfirmed => "shield",
        }
    }
    /// The state in a few words.
    pub(super) fn label(self) -> &'static str {
        match self {
            | Self::Disconnected => "Not connected",
            | Self::ModelMissing => "Needs a model",
            | Self::Offline => "Blocked by Offline",
            | Self::Ready => "Ready",
            | Self::Unconfirmed => "Needs your OK",
        }
    }
}
impl Route {
    /// What answers and where it runs, most telling part first.
    pub(super) fn describe(&self) -> String {
        let host = |origin: &str| origin.split_once("://").map_or(origin, |(_, host)| host).to_owned();
        let parts = match self {
            | Self::Agent(name) => vec![name.clone(), "agent on this computer".to_owned()],
            | Self::Endpoint { model, origin } => vec![model.trim().to_owned(), host(origin.trim())],
            | Self::Needle => vec!["Needle".to_owned(), "model on this computer".to_owned()],
            | Self::Service(None) => vec!["needs an assistant service".to_owned()],
            | Self::Service(Some(service)) => {
                let provider = match service.provider.as_str() {
                    | "acp" => "installed agent",
                    | "fixture" => "test replies",
                    | _ => "OpenAI-compatible",
                };
                vec![service.model.clone(), provider.to_owned(), host(&service.origin)]
            }
        };
        parts.into_iter().filter(|part| !part.is_empty()).collect::<Vec<_>>().join(" · ")
    }
    /// The first thing that keeps this route from answering, if any does.
    pub(super) fn readiness(&self, is_confirmed: bool, is_offline: bool) -> Readiness {
        match self {
            | Self::Service(None) => Readiness::Disconnected,
            | Self::Endpoint { model, .. } if model.trim().is_empty() => Readiness::ModelMissing,
            | Self::Agent(_) if is_offline => Readiness::Offline,
            | _ if is_confirmed => Readiness::Ready,
            | _ => Readiness::Unconfirmed,
        }
    }
}
/// Whether Oakley can answer, what answers and what it can get, with a link to change that.
#[component]
pub(super) fn ConnectionOverview(readiness: Readiness, route: Route, sharing: String) -> Element {
    let details = match readiness {
        | Readiness::Disconnected => route.describe(),
        | _ => format!("{} · {sharing}", route.describe()),
    };
    rsx! {
        div { class: "oakley-overview", role: "group", "aria-label": "Connection overview", "data-readiness": readiness.as_ref(),
            Icon { name: readiness.icon() }
            p { strong { "{readiness.label()}" } " · {details}" }
            super::panel::SettingsLink { label: "Connection settings" }
        }
    }
}
/// What goes along with the messages, given whether loaded content is shared and how many files are loaded.
pub(super) fn sharing(is_shared: bool, files: usize) -> String {
    match (is_shared, files) {
        | (false, _) => "Gets only your messages".to_owned(),
        | (true, 0) => "No loaded files to share".to_owned(),
        | (true, 1) => "Can share 1 loaded file".to_owned(),
        | (true, count) => format!("Can share {count} loaded files"),
    }
}
