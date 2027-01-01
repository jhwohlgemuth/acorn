//! How the workspace looks.
use super::{Capability, CapabilityName, Listing, Outcome, Workbench};
use crate::oakley::DockEdge;
use crate::script;
use dioxus::prelude::*;
use schemars::JsonSchema;
use serde::Deserialize;
use strum::Display;

pub(super) const CAPABILITIES: &[Listing] = &[Listing::of::<SetAppearance>()];
/// Edge of the window.
#[derive(Clone, Copy, Debug, Deserialize, Display, Eq, JsonSchema, PartialEq)]
#[schemars(inline)]
#[serde(rename_all = "lowercase")]
#[strum(serialize_all = "lowercase")]
enum Edge {
    Bottom,
    Right,
    Top,
}
/// Color theme.
#[derive(Clone, Copy, Debug, Deserialize, Display, Eq, JsonSchema, PartialEq)]
#[schemars(inline)]
#[serde(rename_all = "lowercase")]
#[strum(serialize_all = "lowercase")]
enum Theme {
    Dark,
    Grid,
    Light,
    Retro,
    /// Follow the computer.
    System,
    Uswds,
}
/// Change how the workspace looks.
#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
struct SetAppearance {
    /// Show only icons in the sidebar.
    compact_sidebar: Option<bool>,
    /// Edge of the window that holds your dock.
    oakley_dock: Option<Edge>,
    theme: Option<Theme>,
}
impl Capability for SetAppearance {
    const DESCRIPTION: &'static str = "Change the theme, the width of the sidebar or where you are docked. Set only what the person asked for.";
    const NAME: CapabilityName = CapabilityName::SetAppearance;
    const READS: bool = false;
    async fn run(self, bench: Workbench) -> Result<Outcome, String> {
        let (mut compact_sidebar, mut dock) = (bench.compact_sidebar, bench.dock);
        if let Some(theme) = self.theme {
            script::choose_theme(&theme.to_string());
        }
        if let Some(compact) = self.compact_sidebar {
            compact_sidebar.set(compact);
            script::set_sidebar_collapsed(compact);
        }
        if let Some(edge) = self.oakley_dock {
            let name = edge.to_string();
            dock.set(DockEdge::saved(Some(&name)));
            script::set_oakley_dock(&name);
        }
        match (self.theme, self.compact_sidebar, self.oakley_dock) {
            | (None, None, None) => Err("Nothing to change was given.".into()),
            | _ => Ok(Outcome::from("The workspace looks as asked.")),
        }
    }
    fn summary(&self) -> String {
        "Change the appearance".into()
    }
}
