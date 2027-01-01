//! ASPECT assessment: how a technology shares work with people, acts on its surroundings, where it runs and how proven it is.
use super::edit::draft;
use super::{Capability, CapabilityName, Card, Listing, Outcome, Workbench};
use acorn_schema::standard::rads::aspect::{AspectAttribute, AspectFramework};
use acorn_web::session::{document, SuppliedFile};
use dioxus::prelude::*;
use schemars::{generate::SchemaSettings, JsonSchema, Schema, SchemaGenerator};
use serde::Deserialize;
use serde_json::{json, Value};
use strum::IntoEnumIterator;

pub(super) const CAPABILITIES: &[Listing] = &[Listing::of::<AssessAspect>()];
/// Assess a project with ASPECT.
#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
struct AssessAspect {
    /// The levels, each only when the project states or shows it.
    #[schemars(schema_with = "levels_schema")]
    aspect: AspectFramework,
    /// Add the assessment to the activity as an unsaved draft. Only when the person asked for that.
    #[serde(default)]
    draft: bool,
    /// Workspace path of the research activity.
    path: String,
}
impl Capability for AssessAspect {
    const DESCRIPTION: &'static str = "Assess a research activity with ASPECT (autonomy, motivity, portability, maturity) and show the person the rose chart. Read the activity first and pick each level from its text; leave a level out rather than guess. Explain each level in your answer.";
    const NAME: CapabilityName = CapabilityName::AssessAspect;
    async fn run(self, bench: Workbench) -> Result<Outcome, String> {
        bench.file(&self.path).and_then(|file| {
            let text = bench.unsaved(&file).or(&file.content);
            let activity = document(&file.path, &text).filter(Value::is_object);
            let stated = activity
                .as_ref()
                .and_then(|value| value.get("aspect"))
                .map_or_else(|| Ok(AspectFramework::default()), AspectFramework::deserialize);
            let assessed = stated.map(|stated| stated.with_levels(&self.aspect));
            match (activity, assessed) {
                | (Some(_), Ok(assessed)) if !self.aspect.levels().is_empty() => {
                    let (aspect, levels) = (json!(assessed), assessed.levels());
                    let summary: Vec<Value> = levels
                        .iter()
                        .map(|level| json!({"attribute": level.attribute.to_string(), "level": level.to_string(), "meaning": level.meaning}))
                        .collect();
                    let output = json!({"shown": true, "levels": summary, "drafted": self.draft});
                    let card = Card::Aspect {
                        aspect: aspect.clone(),
                        path: file.path.clone(),
                    };
                    let outcome = Outcome {
                        card: Some(card),
                        output: output.to_string(),
                    };
                    if self.draft {
                        bench.add_aspect(&file.path, &aspect).map(|()| outcome)
                    } else {
                        Ok(outcome)
                    }
                }
                | (Some(_), Ok(_)) => Err("State at least one level.".into()),
                | (None, _) => Err(format!("{} is not a research activity.", file.path)),
                | (Some(_), Err(why)) => Err(format!("The assessment does not fit the ASPECT framework: {why}.")),
            }
        })
    }
    fn summary(&self) -> String {
        format!("Assess {} with ASPECT", self.path)
    }
}
impl Workbench {
    /// Put the assessment into the activity at `path` as an unsaved draft, and keep the rest of its text.
    pub(crate) fn add_aspect(&self, path: &str, aspect: &Value) -> Result<(), String> {
        self.file(path).and_then(|file| {
            self.editable(&file).and_then(|content| {
                let current = SuppliedFile {
                    path: file.path.clone(),
                    content: content.into(),
                };
                let text = current.with_field("aspect", aspect);
                text.ok_or_else(|| "Only a JSON activity can take the assessment this way. Use edit_file for this format.".to_owned())
                    .and_then(|text| draft(self, &file, text).map(|_| ()))
            })
        })
    }
}
/// JSON Schema of [`AspectFramework`] with only its levels. The data and computation fields would take most of what one request may hold.
fn levels_schema(_generator: &mut SchemaGenerator) -> Schema {
    let settings = SchemaSettings::default().with(|options| options.inline_subschemas = true);
    let mut schema = AspectFramework::json_schema(&mut settings.into_generator());
    let names = AspectAttribute::iter()
        .map(|attribute| attribute.to_string().to_lowercase())
        .collect::<Vec<_>>();
    if let Some(Value::Object(properties)) = schema.get_mut("properties") {
        properties.retain(|name, _| names.contains(name));
    }
    schema.remove("description");
    schema
}
