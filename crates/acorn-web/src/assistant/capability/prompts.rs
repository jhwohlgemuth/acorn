//! ACORN's prompt templates.
use super::{Capability, CapabilityName, Listing, Outcome, Workbench};
use acorn_web::util::constants::assistant::ANSWER_RULES;
use schemars::JsonSchema;
use serde::Deserialize;
use strum::{Display, EnumIter};

pub(super) const CAPABILITIES: &[Listing] = &[Listing::of::<ReadPrompt>()];
/// Prompt template that ships with ACORN, as in `acorn infer`.
#[derive(Clone, Copy, Debug, Deserialize, Display, EnumIter, Eq, JsonSchema, PartialEq)]
#[schemars(inline)]
#[serde(rename_all = "kebab-case")]
#[strum(serialize_all = "kebab-case")]
pub(super) enum PromptName {
    /// Explain a topic in the simplest words, as to a five-year-old.
    Eli5,
    /// Extract the claims in a text, each with a quote as evidence.
    ExtractClaim,
    /// Find what a text leaves out, overlooks or repeats.
    FindGaps,
    /// Propose fixes for findings.
    SuggestFixes,
    /// Summarize a text.
    Summarize,
    /// Turn a text into a lesson for a beginner.
    Teach,
    /// Translate a text into another language.
    Translate,
}
/// Read a prompt template.
#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
struct ReadPrompt {
    template: PromptName,
}
impl PromptName {
    /// The template, then how to answer with it in the chat.
    pub(super) fn instructions(self) -> String {
        format!("{}\n\n{ANSWER_RULES}", self.source().trim_end())
    }
    /// The template with its header.
    pub(super) const fn source(self) -> &'static str {
        match self {
            | Self::Eli5 => include_str!("../../../../acorn-schema/assets/prompts/eli5.prompt"),
            | Self::ExtractClaim => include_str!("../../../../acorn-schema/assets/prompts/extract-claim.prompt"),
            | Self::FindGaps => include_str!("../../../../acorn-schema/assets/prompts/find-gaps.prompt"),
            | Self::SuggestFixes => include_str!("../../../../acorn-schema/assets/prompts/suggest-fixes.prompt"),
            | Self::Summarize => include_str!("../../../../acorn-schema/assets/prompts/summarize.prompt"),
            | Self::Teach => include_str!("../../../../acorn-schema/assets/prompts/teach.prompt"),
            | Self::Translate => include_str!("../../../../acorn-schema/assets/prompts/translate.prompt"),
        }
    }
}
impl Capability for ReadPrompt {
    const DESCRIPTION: &'static str = "Read one of ACORN's prompt templates, then do its task by following it. Read it first whenever the question is one that a template covers. Fill each {{ placeholder }} with what the person asked for, or else with the default in the template's header; the source text is the content the question is about. The template shapes only your `text`: keep your own output format, and write JSON that a template asks for in words.";
    const NAME: CapabilityName = CapabilityName::ReadPrompt;
    const READS: bool = false;
    async fn run(self, _bench: Workbench) -> Result<Outcome, String> {
        Ok(Outcome::from(self.template.instructions()))
    }
    fn summary(&self) -> String {
        format!("Read the {} prompt template", self.template)
    }
}
