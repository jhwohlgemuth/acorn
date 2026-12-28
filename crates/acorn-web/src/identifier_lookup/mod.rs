//! Where an identifier leads and how to cite it, looked up only when someone asks.
use crate::abbreviation::Abbreviated;
use crate::desktop_chat;
use crate::script;
use crate::syntax::{CodeBlock, CopyButton};
use crate::ui::{ChoiceField, Icon};
use acorn_schema::pid::{Identifier, PID};
use acorn_web::presentation::{items, text};
use core::str::FromStr;
use dioxus::prelude::*;
use serde::Deserialize;
use serde_json::Value;
use strum::{AsRefStr, EnumString};

/// Formatting tags that CiteAs puts in citations.
const CITATION_TAGS: [&str; 6] = ["b", "em", "i", "strong", "sub", "sup"];
/// What a service said about an identifier.
#[derive(Clone, Debug, PartialEq)]
enum Answer<T> {
    /// It did not answer, or not in a way that can be read.
    Failed,
    Found(T),
    /// It has nothing for the identifier.
    Missing,
}
/// Styles that CiteAs formats citations in, by its own short names.
#[derive(AsRefStr, Clone, Copy, Debug, Default, EnumString, PartialEq)]
#[strum(serialize_all = "kebab-case")]
enum CitationStyle {
    #[default]
    Apa,
    #[strum(serialize = "chicago-author-date")]
    Chicago,
    #[strum(serialize = "harvard1")]
    Harvard,
    #[strum(serialize = "modern-language-association-with-url")]
    Mla,
    Nature,
    Vancouver,
}
/// A citation as plain text.
#[derive(Clone, Debug, PartialEq)]
struct Citation {
    style: CitationStyle,
    text: String,
}
/// What the services said, with nothing for one that was not asked.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Lookup {
    citations: Option<Answer<Vec<Citation>>>,
    target: Option<Answer<String>>,
}
/// What the services sent back, with nothing for one that was not asked.
#[derive(Debug, Deserialize)]
pub(crate) struct Replies {
    citeas: Option<Reply>,
    handle: Option<Reply>,
}
/// One response; status 0 means that none came.
#[derive(Debug, Deserialize)]
struct Reply {
    body: Value,
    status: u16,
}
/// Which services can say more about an identifier.
#[derive(Clone, Debug, PartialEq)]
struct Services {
    /// What CiteAs is asked about, for the types it can cite.
    cite: Option<String>,
    /// Address of the resolver that knows where the identifier leads.
    resolver: Option<&'static str>,
}
impl Citation {
    /// Read one entry of a CiteAs response, leaving out styles that the workspace has no name for.
    fn read(entry: &Value) -> Option<Self> {
        let untagged = CITATION_TAGS.iter().fold(text(entry, "citation").to_owned(), |text, tag| {
            text.replace(&format!("<{tag}>"), "").replace(&format!("</{tag}>"), "")
        });
        let plain = [("&lt;", "<"), ("&gt;", ">"), ("&quot;", "\""), ("&#39;", "'"), ("&amp;", "&")]
            .iter()
            .fold(untagged, |text, (entity, character)| text.replace(entity, character));
        CitationStyle::from_str(text(entry, "style_shortname"))
            .ok()
            .map(|style| Self {
                style,
                text: plain.trim().to_owned(),
            })
            .filter(|citation| !citation.text.is_empty())
    }
}
impl CitationStyle {
    fn label(self) -> &'static str {
        match self {
            | Self::Apa => "APA",
            | Self::Chicago => "Chicago",
            | Self::Harvard => "Harvard",
            | Self::Mla => "MLA",
            | Self::Nature => "Nature",
            | Self::Vancouver => "Vancouver",
        }
    }
}
impl From<Replies> for Lookup {
    fn from(replies: Replies) -> Self {
        Self {
            citations: replies.citeas.map(|reply| reply.citations()),
            target: replies.handle.map(|reply| reply.target()),
        }
    }
}
impl Lookup {
    /// Whether every service that was asked answered, so asking again is only a refresh.
    fn answered(&self) -> bool {
        self.citations != Some(Answer::Failed) && self.target != Some(Answer::Failed)
    }
    /// Whether a resolver confirmed that the identifier leads somewhere.
    pub(crate) fn resolves(&self) -> bool {
        matches!(self.target, Some(Answer::Found(_)))
    }
}
impl Reply {
    /// Citations in a CiteAs response. Without a title it knows nothing, and its citations only repeat the address.
    fn citations(&self) -> Answer<Vec<Citation>> {
        let citations = items(&self.body, "citations").iter().filter_map(Citation::read).collect::<Vec<_>>();
        let known = !text(&self.body, "title").trim().is_empty() && !citations.is_empty();
        match (self.status, known) {
            | (200, true) => Answer::Found(citations),
            | (200, false) | (404, _) => Answer::Missing,
            | _ => Answer::Failed,
        }
    }
    /// Web address registered for a DOI or Handle.
    fn target(&self) -> Answer<String> {
        let address = items(&self.body, "values")
            .iter()
            .filter(|value| text(value, "type") == "URL")
            .filter_map(|value| value.get("data"))
            .map(|data| text(data, "value"))
            .find(|address| address.starts_with("https://") || address.starts_with("http://"));
        match (self.status, address) {
            | (200, Some(address)) => Answer::Found(address.to_owned()),
            | (200, None) | (404, _) => Answer::Missing,
            | _ => Answer::Failed,
        }
    }
}
impl Services {
    /// Services for an identifier, or `None` when no public service can add to its own address.
    fn of(identifier: &Identifier) -> Option<Self> {
        let (cite, resolver) = match identifier.kind {
            | PID::Arxiv => (identifier.url(), None),
            | PID::DOI => (Some(identifier.value.clone()), Some("https://doi.org")),
            | PID::Handle => (None, Some("https://hdl.handle.net")),
            | _ => (None, None),
        };
        (cite.is_some() || resolver.is_some()).then_some(Self { cite, resolver })
    }
    /// Label of the button that asks, and what that sends where.
    fn wording(&self) -> (&'static str, &'static str) {
        match (self.cite.is_some(), self.resolver) {
            | (true, Some(_)) => ("Look up link and citation", "Sends only this identifier to doi.org and CiteAs."),
            | (true, None) => ("Look up citation", "Sends only this identifier to CiteAs."),
            | (false, _) => ("Look up link", "Sends only this identifier to hdl.handle.net."),
        }
    }
}
/// Citation in the chosen style, with a button to copy it.
#[component]
fn CitationText(citations: Vec<Citation>) -> Element {
    let mut style = use_signal(CitationStyle::default);
    let shown = citations.iter().find(|citation| citation.style == style()).or(citations.first()).cloned();
    rsx! {
        if let Some(shown) = shown {
            section { class: "identifier-citation", "aria-labelledby": "identifier-citation-heading",
                header {
                    h3 { id: "identifier-citation-heading", "Citation" }
                    ChoiceField { label: "Style", value: shown.style.as_ref().to_owned(), width: 64, widths: Vec::new(),
                        choices: citations.iter().map(|citation| (citation.style.as_ref().to_owned(), citation.style.label().to_owned(), "")).collect(),
                        onchange: move |value: String| style.set(CitationStyle::from_str(&value).unwrap_or_default())
                    }
                }
                CodeBlock { text: shown.text, language: "text", label: "Copy citation" }
                p { class: "small muted", "From CiteAs. Check it before you publish it." }
            }
        }
    }
}
/// Address of a valid identifier, with where it leads once a resolver has said.
#[component]
pub(crate) fn IdentifierLinks(identifier: Identifier, found: Option<Lookup>) -> Element {
    let target = found.and_then(|found| found.target);
    rsx! {
        if let Some(url) = identifier.url() {
            dl { class: "identifier-links",
                dt { "Resolver link" }
                dd { a { href: "{url}", target: "_blank", rel: "noopener noreferrer", "{url}" } CopyButton { text: url.clone(), label: "Copy resolver link", icon_only: true } }
                if let Some(Answer::Found(address)) = target {
                    dt { "Leads to" }
                    dd { a { href: "{address}", target: "_blank", rel: "noopener noreferrer", "{address}" } CopyButton { text: address.clone(), label: "Copy address", icon_only: true } }
                }
            }
        }
    }
}
/// Asks where a valid identifier leads and how to cite it, and shows the citation. The caller shows the links.
///
/// `found` is what `lookup` holds for this identifier.
#[component]
pub(crate) fn IdentifierLookup(identifier: Identifier, found: Option<Lookup>, lookup: Signal<Option<(Identifier, Lookup)>>) -> Element {
    let mut asking = use_signal(|| None::<Identifier>);
    let services = Services::of(&identifier);
    let native = desktop_chat::available();
    let busy = asking().as_ref() == Some(&identifier);
    let answered = found.as_ref().is_some_and(Lookup::answered);
    let (ask, sends) = services.as_ref().map(Services::wording).unwrap_or_default();
    let label = if answered { "Look up again" } else { ask };
    let target = found.as_ref().and_then(|found| found.target.clone());
    let citations = found.as_ref().and_then(|found| found.citations.clone());
    let onclick = {
        let identifier = identifier.clone();
        let services = services.clone();
        move |_| {
            let identifier = identifier.clone();
            let services = services.clone().filter(|_| !busy);
            async move {
                if let Some(Services { cite, resolver }) = services {
                    asking.set(Some(identifier.clone()));
                    let answer = script::look_up_identifier(resolver, &identifier.value, cite.as_deref())
                        .await
                        .unwrap_or_else(|_| Lookup {
                            citations: cite.map(|_| Answer::Failed),
                            target: resolver.map(|_| Answer::Failed),
                        });
                    let latest = asking.peek().as_ref() == Some(&identifier);
                    if latest {
                        lookup.set(Some((identifier, answer)));
                        asking.set(None);
                    }
                }
            }
        }
    };
    // The button stays the same element when the citation appears above it, and is not `disabled` while it waits, because a disabled button loses keyboard focus.
    rsx! {
        div { role: "status",
            match &target {
                Some(Answer::Failed) => rsx! { p { class: "status invalid", "The resolver did not answer. Check your connection and try again." } },
                Some(Answer::Missing) => rsx! { p { class: "status invalid", "Not registered: the resolver has no web address for this identifier." } },
                _ => rsx! {},
            }
            match &citations {
                Some(Answer::Failed) => rsx! { p { class: "status invalid", "CiteAs did not answer. Check your connection and try again." } },
                Some(Answer::Missing) => rsx! { p { class: "muted", "CiteAs has no citation for this identifier." } },
                _ => rsx! {},
            }
        }
        if let Some(Answer::Found(citations)) = citations { CitationText { citations } }
        if services.is_some() && native {
            p { class: "small muted", Abbreviated { text: "ACORN Desktop does not look up citations here. Use Resolve identifiers in document intake for registered metadata." } }
        } else if services.is_some() {
            div { class: "actions identifier-lookup", "data-answered": answered,
                button { r#type: "button", "aria-disabled": busy, "aria-busy": busy, onclick, Icon { name: "link" } if busy { "Looking up…" } else { "{label}" } }
                span { class: "small muted", "{sends}" }
            }
        } else if identifier.url().is_some() {
            p { class: "small muted", "CiteAs has citations for DOIs and arXiv identifiers only." }
        }
    }
}

#[cfg(test)]
mod tests;
