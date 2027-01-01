//! The skills that ship with the workspace.
use super::{Capability, CapabilityName, Listing, Outcome, Workbench};
use crate::script;
use acorn_web::util::constants::assistant::SKILL_DEFINITION;
use acorn_web::util::constants::ui::VERSION;
use dioxus::prelude::*;
use schemars::JsonSchema;
use serde::Deserialize;
use strum::Display;

pub(super) const CAPABILITIES: &[Listing] = &[Listing::of::<ReadSkill>()];
/// Skill that ships with the workspace.
#[derive(Clone, Copy, Debug, Deserialize, Display, Eq, JsonSchema, PartialEq)]
#[schemars(inline)]
#[serde(rename_all = "lowercase")]
#[strum(serialize_all = "lowercase")]
enum SkillName {
    /// Research activity data, metadata standards and the ACORN tools.
    Acorn,
    /// Mermaid and Pikchr diagrams.
    Diagrams,
    /// Plans and Epics in a `.wiki` folder.
    Planning,
    /// Rust code.
    Praxis,
}
/// Read a skill.
#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
struct ReadSkill {
    /// File of the skill, such as `references/style.md`; its main instructions when absent.
    file: Option<String>,
    skill: SkillName,
}
impl Capability for ReadSkill {
    const DESCRIPTION: &'static str =
        "Read the instructions of a skill that ships with the workspace, and the reference files they name, before work the skill covers.";
    const NAME: CapabilityName = CapabilityName::ReadSkill;
    const READS: bool = false;
    async fn run(self, _bench: Workbench) -> Result<Outcome, String> {
        let base = asset!("/assets/generated/skills").to_string();
        let file = self.file.as_deref().unwrap_or(SKILL_DEFINITION);
        script::read_skill(&base, VERSION, &self.skill.to_string(), file).await.map(Outcome::from)
    }
    fn summary(&self) -> String {
        format!("Read the {} skill", self.skill)
    }
}
