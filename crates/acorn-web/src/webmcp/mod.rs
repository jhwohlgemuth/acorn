//! The WebMCP page: every tool that an agent in the browser can run, linked to the page where a person does the same job.
use crate::abbreviation::Abbreviated;
use crate::script;
use crate::ui::Icon;
use acorn_schema::agent::CapabilityName;
use acorn_web::operations::Tool;
use acorn_web::util::constants::ui::WEBMCP_GUIDE_URL;
use alloc::collections::BTreeMap;
use core::cmp::Reverse;
use dioxus::prelude::*;
use serde::Deserialize;
use strum::EnumString;

/// Whether agents in this browser can run the tools.
#[derive(Clone, Copy, Debug, Default, EnumString, Eq, PartialEq)]
#[strum(serialize_all = "lowercase")]
enum Availability {
    /// The browser refused the tools, or they did not load.
    #[default]
    Failed,
    /// The browser has the tools.
    Installed,
    /// The browser has no WebMCP.
    Unsupported,
}
/// Page that does by hand what a WebMCP tool does for an agent.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum ToolPage {
    Settings,
    Tool(Tool),
}
/// One value in a tool's input.
#[derive(Clone, Debug, Deserialize, PartialEq)]
struct InputField {
    /// Values it can have, if it takes only some.
    #[serde(default, rename = "enum")]
    choices: Vec<String>,
    #[serde(default)]
    description: String,
}
/// The parts of a tool's input schema that the page shows.
#[derive(Clone, Debug, Deserialize, PartialEq)]
struct InputSchema {
    properties: BTreeMap<String, InputField>,
    #[serde(default)]
    required: Vec<String>,
}
/// A WebMCP tool as the page's adapter describes it.
#[derive(Clone, Debug, Deserialize, PartialEq)]
struct ToolListing {
    description: String,
    input: InputSchema,
    name: String,
    title: String,
}
impl Availability {
    /// What it means for the person reading the page.
    fn message(self) -> &'static str {
        match self {
            | Self::Failed => "This browser could not add the tools, so its agents cannot run them. The pages work as usual.",
            | Self::Installed => "This browser supports WebMCP. Its agents can run these tools while the workspace is open.",
            | Self::Unsupported => "This browser does not support WebMCP, so its agents cannot run these tools. The pages work as usual.",
        }
    }
}
impl InputSchema {
    /// How many fields are required and how many are optional.
    fn count(&self) -> String {
        let required = self.fields().iter().filter(|(_, _, needed)| *needed).count();
        let optional = self.properties.len().saturating_sub(required);
        [(required, "required"), (optional, "optional")]
            .into_iter()
            .filter(|(count, _)| *count > 0)
            .map(|(count, kind)| format!("{count} {kind}"))
            .collect::<Vec<_>>()
            .join(" · ")
    }
    /// Each field with its name and whether it is required, required fields first.
    fn fields(&self) -> Vec<(&String, &InputField, bool)> {
        let mut fields = self
            .properties
            .iter()
            .map(|(name, field)| (name, field, self.required.contains(name)))
            .collect::<Vec<_>>();
        fields.sort_by_key(|(_, _, required)| Reverse(*required));
        fields
    }
}
impl ToolPage {
    /// Address inside the workspace; on Review it names the tab, which would otherwise be the one last used.
    fn address(self) -> String {
        match self {
            | Self::Settings => "/settings".into(),
            | Self::Tool(tool) if tool.is_review() => format!("/review#{}", tool.slug()),
            | Self::Tool(tool) => format!("/{}", tool.slug()),
        }
    }
    fn icon(self) -> &'static str {
        match self {
            | Self::Settings => "settings",
            | Self::Tool(tool) => tool.icon(),
        }
    }
    /// Name of the page in the sidebar, then its tab if it has any.
    fn label(self) -> &'static str {
        match self {
            | Self::Settings => "Settings",
            | Self::Tool(Tool::Activity | Tool::Standard) => "Review · Metadata",
            | Self::Tool(Tool::BigO) => "Code · Big-O",
            | Self::Tool(Tool::Crosswalk) => "Convert",
            | Self::Tool(Tool::Diff) => "Compare",
            | Self::Tool(Tool::Discover) => "Discover",
            | Self::Tool(Tool::Fair) => "Review · FAIR assessment",
            | Self::Tool(Tool::Format) => "Format",
            | Self::Tool(Tool::Inspect) => "Inspect",
            | Self::Tool(Tool::Readability) => "Review · Readability",
        }
    }
    /// Page for the WebMCP tool called `name`, if it is one of ACORN's.
    fn of(name: &str) -> Option<Self> {
        name.parse::<CapabilityName>().ok().and_then(|name| match name {
            | CapabilityName::AcornAssessFairMetadata => Some(Self::Tool(Tool::Fair)),
            | CapabilityName::AcornCheckReadability => Some(Self::Tool(Tool::Readability)),
            | CapabilityName::AcornCompareBigO => Some(Self::Tool(Tool::BigO)),
            | CapabilityName::AcornCrosswalkMetadata => Some(Self::Tool(Tool::Crosswalk)),
            | CapabilityName::AcornDiffContent => Some(Self::Tool(Tool::Diff)),
            | CapabilityName::AcornDiscoverPersistentIdentifiers => Some(Self::Tool(Tool::Discover)),
            | CapabilityName::AcornFormatMetadata => Some(Self::Tool(Tool::Format)),
            | CapabilityName::AcornInspectPersistentIdentifier => Some(Self::Tool(Tool::Inspect)),
            | CapabilityName::AcornParseAcreMetadata
            | CapabilityName::AcornValidateMetadataStandard
            | CapabilityName::AcornValidateResearchActivity => Some(Self::Tool(Tool::Standard)),
            | CapabilityName::AcornValidateWorkspaceSettings => Some(Self::Settings),
            | _ => None,
        })
    }
}
#[component]
fn ToolCard(listing: ToolListing) -> Element {
    let ToolListing {
        description,
        input,
        name,
        title,
    } = listing;
    let count = input.count();
    let page = ToolPage::of(&name);
    let icon = page.map_or("link", ToolPage::icon);
    rsx! {
        section { class: "card webmcp-tool", "aria-labelledby": "webmcp-{name}",
            h2 { id: "webmcp-{name}", Icon { name: icon } "{title}" }
            code { class: "webmcp-tool-name", "{name}" }
            p { Abbreviated { text: description } }
            details { class: "webmcp-input",
                summary { "aria-label": "Input of {title}: {count}",
                    span { class: "webmcp-input-title", Icon { name: "input" } "Input" }
                    span { class: "webmcp-input-count", "{count}" }
                    span { class: "webmcp-input-preview",
                        for (field, _, required) in input.fields() { code { key: "{field}", "data-required": required, "{field}" } }
                    }
                }
                ul { class: "webmcp-fields",
                    for (field, InputField { choices, description }, required) in input.fields() {
                        li { key: "{field}",
                            div { class: "webmcp-field-heading",
                                code { "{field}" }
                                span { class: "webmcp-field-need", "data-required": required, if required { "Required" } else { "Optional" } }
                            }
                            if !description.is_empty() { p { Abbreviated { text: description.clone() } } }
                            if !choices.is_empty() {
                                ul { class: "webmcp-choices", "aria-label": "Allowed values of {field}",
                                    for choice in choices { li { key: "{choice}", code { "{choice}" } } }
                                }
                            }
                        }
                    }
                }
            }
            if let Some(page) = page {
                Link { to: NavigationTarget::Internal(page.address()), "Open {page.label()} →" }
            }
        }
    }
}
/// The tools as the page's adapter lists them, and whether this browser's agents can run them.
#[component]
pub(crate) fn WebMcp() -> Element {
    // The adapter has loaded or failed once its state is known, so the list is complete.
    let loaded = use_resource(|| async {
        let state = script::webmcp_state().await.unwrap_or_default();
        let tools = script::webmcp_tools().await.unwrap_or_default();
        let listings = tools.into_iter().filter_map(|tool| serde_json::from_value::<ToolListing>(tool).ok());
        (state.parse::<Availability>().unwrap_or_default(), listings.collect::<Vec<_>>())
    });
    rsx! {
        p { class: "lede", "Tools that an AI agent in your browser can run. Most link to the page where you can do the same yourself." }
        match loaded() {
            Some((availability, listings)) => rsx! {
                p { id: "webmcp-availability", role: "status", class: if availability == Availability::Installed { "status" } else { "status invalid" }, "{availability.message()}" }
                p { class: "small muted", "The tools run on this device. They use only the text that the agent gives them and change nothing in your workspace. The agent may send that text and the results to its own model. "
                    a { href: WEBMCP_GUIDE_URL, target: "_blank", rel: "noopener noreferrer", "What is WebMCP? ↗" }
                }
                if listings.is_empty() {
                    div { class: "card", p { "The tools did not load. Reload the page to try again." } }
                }
                div { class: "webmcp-tools",
                    // Each column holds its own cards, so an open input moves only those below it. One column reads in the same order.
                    for (index, column) in listings.chunks(listings.len().div_ceil(2).max(1)).enumerate() {
                        div { key: "{index}", class: "card-column",
                            for listing in column.iter().cloned() { ToolCard { key: "{listing.name}", listing } }
                        }
                    }
                }
            },
            None => rsx! { p { id: "webmcp-availability", role: "status", class: "small muted", "Loading the tools…" } },
        }
    }
}

#[cfg(test)]
mod tests;
