use super::{HydratedPrompt, PromptContext, PromptDataFormat};
use crate::error::ApiResult;
use acorn_core::prelude::{String, ToString};
use acorn_core::util::constants::app::FRONT_MATTER_REQUIRED;
use acorn_core::util::{frontmatter_and_body, longest_character_run, MarkdownSupport};
use acorn_schema::agent::{FrontMatter, PromptFileAsset, PromptTemplate};
use acorn_schema::standard::zon;
use acorn_schema::validation::Validate;
use color_eyre::eyre::{eyre, Report};
use core::marker::PhantomData;
use serde::Serialize;
use serde_json::Value;

const RESERVED_DATA_KEYS: [&str; 2] = ["config", "data"];
const UNRESOLVED_TEMPLATE_MARKERS: [&str; 3] = ["{#", "{%", "{{"];
pub(super) trait PromptFileAssetExt {
    fn hydrate(self, prompt: Prompt<Rendered>) -> Result<HydratedPrompt, Prompt<Rejected>>;
}
#[derive(Debug)]
pub(super) struct Prompt<State> {
    content: String,
    state: PhantomData<State>,
}
/// Pure prompt hydrator for embedded prompt assets.
pub struct PromptHydrator;
#[derive(Debug)]
pub(super) struct Raw;
#[derive(Debug)]
pub(super) struct Rejected;
#[derive(Debug)]
pub(super) struct Rendered;
impl Prompt<Raw> {
    pub(super) fn render<T>(self, prompt: &PromptContext<T>, format: PromptDataFormat) -> Result<Prompt<Rendered>, Prompt<Rejected>>
    where
        T: Serialize,
    {
        serde_json::to_value(&prompt.data)
            .map_err(|why| Prompt::<Rejected>::new(format!("Failed to serialize prompt data — {why}")))
            .and_then(|data| match &data {
                | Value::Object(fields) => match RESERVED_DATA_KEYS.iter().find(|key| fields.contains_key(**key)) {
                    | Some(key) => Err(Prompt::<Rejected>::new(format!("Prompt data contains reserved key '{key}'"))),
                    | None => Ok(data),
                },
                | _ => Err(Prompt::<Rejected>::new("Prompt data must serialize as an object".to_string())),
            })
            .and_then(|data| {
                let rendered = |data: Value| {
                    PromptTemplate::render_content(&self.content, &prompt.config, data)
                        .map_err(|why| Prompt::<Rejected>::new(format!("Failed to render prompt template — {why}")))
                };
                // Data can hold template syntax of its own, such as a shared file, so only the template is checked for leftovers.
                without_markers(&data)
                    .and_then(rendered)
                    .and_then(|content| Prompt::<Rendered>::new(content).validate())
                    .and_then(|_| rendered(data.clone()))
                    .and_then(|content| {
                        format
                            .data_block(&data)
                            .map(|input| format!("{}\n\n{input}", content.trim_end()))
                            .map_err(Prompt::<Rejected>::new)
                    })
            })
            .map(Prompt::<Rendered>::new)
    }
}
impl Prompt<Rejected> {
    pub(super) fn into_error(self) -> Report {
        eyre!(self.content)
    }
    fn missing_parts() -> Self {
        Self::new(format!("Rendered prompt {FRONT_MATTER_REQUIRED} and a non-empty body"))
    }
}
impl Prompt<Rendered> {
    fn into_parts(self) -> Result<(FrontMatter, String), Prompt<Rejected>> {
        let (frontmatter, body) = frontmatter_and_body(self.content);
        frontmatter
            .filter(|(_, frontmatter)| !frontmatter.trim().is_empty())
            .ok_or_else(Prompt::<Rejected>::missing_parts)
            .and_then(|(format, frontmatter)| {
                FrontMatter::from_front_matter_as(&frontmatter, &format)
                    .map_err(|why| Prompt::<Rejected>::new(format!("Failed to parse rendered prompt frontmatter — {why}")))
            })
            .and_then(|metadata| {
                metadata
                    .validate()
                    .map_err(|why| Prompt::<Rejected>::new(format!("Invalid rendered prompt frontmatter — {why}")))
                    .map(|()| metadata)
            })
            .and_then(|metadata| match body.trim().is_empty() {
                | true => Err(Prompt::<Rejected>::missing_parts()),
                | false => Ok((metadata, body.trim().to_string())),
            })
    }
    fn validate(self) -> Result<Self, Prompt<Rejected>> {
        match UNRESOLVED_TEMPLATE_MARKERS.iter().find(|marker| self.content.contains(**marker)) {
            | Some(marker) => Err(Prompt::<Rejected>::new(format!(
                "Rendered prompt contains unresolved template syntax '{marker}'"
            ))),
            | None => Ok(self),
        }
    }
}
impl<State> Prompt<State> {
    pub(super) fn new(content: String) -> Self {
        Self { content, state: PhantomData }
    }
}
impl PromptDataFormat {
    pub(super) fn data_block(self, data: &Value) -> Result<String, String> {
        match self {
            | Self::Json => serde_json::to_string_pretty(data)
                .map(|encoded| ("JSON", "json", encoded))
                .map_err(|why| format!("Failed to serialize prompt data as JSON — {why}")),
            | Self::Zon => zon::encode(data)
                .map(|encoded| ("ZON", "zon", encoded))
                .map_err(|why| format!("Failed to serialize prompt data as ZON — {why}")),
        }
        .map(|(label, language, encoded)| {
            // Isolate data from instructions; exceeding embedded runs prevents the payload from closing its Markdown block.
            let fence = "`".repeat(longest_character_run(&encoded, '`').saturating_add(1).max(3));
            format!("# Input Data ({label})\n\n{fence}{language}\n{encoded}\n{fence}")
        })
    }
}
impl PromptFileAssetExt for PromptFileAsset {
    fn hydrate(self, prompt: Prompt<Rendered>) -> Result<HydratedPrompt, Prompt<Rejected>> {
        prompt.into_parts().map(|(metadata, body)| HydratedPrompt { asset: self, body, metadata })
    }
}
impl PromptHydrator {
    /// Render and validate one embedded prompt without process, filesystem, or network access.
    pub fn hydrate<T>(asset: PromptFileAsset, context: &PromptContext<T>) -> ApiResult<HydratedPrompt>
    where
        T: Serialize,
    {
        Self::hydrate_with_format(asset, context, PromptDataFormat::default())
    }
    /// Render and validate one embedded prompt using an explicit prompt-data format.
    pub fn hydrate_with_format<T>(asset: PromptFileAsset, context: &PromptContext<T>, format: PromptDataFormat) -> ApiResult<HydratedPrompt>
    where
        T: Serialize,
    {
        asset
            .load()
            .map_err(|why| eyre!(why))
            .map(Prompt::<Raw>::new)
            .and_then(|prompt| prompt.render(context, format).map_err(Prompt::into_error))
            .and_then(|prompt| asset.hydrate(prompt).map_err(Prompt::into_error))
    }
}
/// Copy prompt data with the template markers in its text blanked out.
fn without_markers(data: &Value) -> Result<Value, Prompt<Rejected>> {
    // JSON puts no marker between values, so every match lies inside a string.
    let blanked = UNRESOLVED_TEMPLATE_MARKERS
        .iter()
        .fold(data.to_string(), |text, marker| text.replace(marker, "  "));
    serde_json::from_str(&blanked).map_err(|why| Prompt::<Rejected>::new(format!("Failed to check prompt data — {why}")))
}
