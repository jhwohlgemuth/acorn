//! The page's WebMCP tools, which other agents in the browser can use too. They work only on the content in their input.
use super::{CapabilityName, Offer, Outcome, Prepared, Running, Workbench};
use crate::script;
use acorn_web::util::constants::assistant::TOOL_PREFIX;
use core::str::FromStr;
use serde_json::Value;

/// One WebMCP tool call; the tool checks its own input.
pub(super) struct WebMcpTool {
    /// Untrusted input.
    pub(super) input: Value,
    /// Which tool.
    pub(super) name: CapabilityName,
}
impl TryFrom<Value> for Offer {
    type Error = ();
    fn try_from(tool: Value) -> Result<Self, Self::Error> {
        let text = |field: &str| tool.get(field).and_then(Value::as_str).map(str::to_owned);
        text("name")
            .filter(|name| name.starts_with(TOOL_PREFIX))
            .and_then(|name| CapabilityName::from_str(&name).ok())
            .zip(text("description"))
            .zip(tool.get("input").cloned())
            .map(|((name, description), input)| Self { description, input, name })
            .ok_or(())
    }
}
impl Prepared for WebMcpTool {
    fn question(&self, _bench: &Workbench) -> Option<String> {
        None
    }
    fn run(self: Box<Self>, _bench: Workbench) -> Running {
        Box::pin(async move { script::webmcp_call(&self.name.to_string(), &self.input).await.map(Outcome::from) })
    }
    fn summary(&self) -> String {
        let words = self.name.to_string().trim_start_matches(TOOL_PREFIX).replace('_', " ");
        format!("Run the {words} tool")
    }
}
