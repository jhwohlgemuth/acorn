//! Review of a native enrichment preview and the model proposals that a person accepts.
use acorn_core::util::MimeType;
use acorn_schema::{
    codec::DocumentCodec,
    standard::rads::{ResearchActivity, Sections},
};
use serde::Deserialize;
use serde_json::{json, Value};

/// Text that a model proposes for one empty field. It changes nothing until a person accepts it.
#[derive(Clone, Debug, Deserialize, PartialEq)]
pub struct Proposal {
    /// How far the evidence supports the text: `quoted` or `supported`.
    pub confidence: String,
    /// Passage of the evidence that supports the text.
    #[serde(default)]
    pub excerpt: Option<String>,
    /// Path of the empty field.
    pub path: String,
    /// Proposed text, with one entry for each list item.
    pub values: Vec<String>,
}
/// What enrichment found, as the companion reports it.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Review(Value);
impl From<Value> for Review {
    fn from(value: Value) -> Self {
        Self(value)
    }
}
impl Proposal {
    /// Put accepted text in fields that are still empty and encode the activity in its own format.
    pub fn accept_all(proposals: &[Self], content: &str, format: &MimeType) -> Result<String, String> {
        let decoded = ResearchActivity::decode(content, format).map_err(|_| "The enriched copy is not a research activity".to_string());
        let filled = decoded.and_then(|activity| proposals.iter().try_fold(activity, |activity, proposal| proposal.fill(activity)));
        filled.and_then(|activity| activity.encode(format).map_err(|_| "Cannot write the accepted text".to_string()))
    }
    fn fill(&self, mut activity: ResearchActivity) -> Result<ResearchActivity, String> {
        let Self { path, values, .. } = self;
        let empty = json!({"approach": [], "challenge": "", "impact": [], "mission": "", "research": {"areas": [], "focus": ""}});
        let sections = match activity.sections.take() {
            | Some(sections) => Ok(sections),
            | None => serde_json::from_value::<Sections>(empty).map_err(|_| "Cannot add sections".to_string()),
        };
        sections.and_then(|mut sections| {
            let (text, list) = match path.as_str() {
                | "title" => (Some(&mut activity.title), None),
                | "sections.approach" => (None, Some(&mut sections.approach)),
                | "sections.challenge" => (Some(&mut sections.challenge), None),
                | "sections.impact" => (None, Some(&mut sections.impact)),
                | "sections.mission" => (Some(&mut sections.mission), None),
                | _ => (None, None),
            };
            let settled = match (text, list) {
                | (Some(field), _) if field.trim().is_empty() => {
                    *field = values.concat();
                    Ok(())
                }
                | (None, Some(field)) if field.iter().all(|entry| entry.trim().is_empty()) => {
                    field.clone_from(values);
                    Ok(())
                }
                | (None, None) => Err(format!("{path} cannot take a proposal")),
                | _ => Err(format!("{path} already has a value")),
            };
            settled.map(|()| {
                activity.sections = Some(sections);
                activity
            })
        })
    }
    /// Name the control that accepts this text.
    pub fn accept_label(&self) -> &'static str {
        match self.path.as_str() {
            | "title" => "Accept this title",
            | "sections.approach" => "Accept this approach",
            | "sections.challenge" => "Accept this challenge",
            | "sections.impact" => "Accept this impact",
            | "sections.mission" => "Accept this mission",
            | _ => "Accept this text",
        }
    }
    /// Describe why the text can be trusted as far as the evidence goes.
    pub fn basis(&self) -> &'static str {
        match self.confidence.as_str() {
            | "quoted" => "Quoted from the evidence",
            | _ => "Paraphrased from the evidence",
        }
    }
}
impl Review {
    fn entries(&self, pointer: &str) -> &[Value] {
        self.0.pointer(pointer).and_then(Value::as_array).map(Vec::as_slice).unwrap_or_default()
    }
    /// Describe who answered, what was dropped, or why there is no answer.
    fn model_notes(&self) -> Vec<String> {
        let assistance = self.0.get("assistance").unwrap_or(&Value::Null);
        let dropped = self.entries("/assistance/answered/rejected").iter();
        let reasons = dropped.filter_map(|rejection| rejection.get("reason").and_then(Value::as_str));
        let failure = assistance.pointer("/unavailable/request").and_then(Value::as_str);
        let is_unneeded = assistance.as_str() == Some("not-needed");
        reasons
            .map(|reason| format!("Dropped a proposal: {reason}"))
            .chain(failure.map(|why| format!("No usable answer: {why}")))
            .chain(is_unneeded.then(|| "Not asked, because no field that it may fill is empty".to_string()))
            .collect()
    }
    /// Describe what a person can do next in the panel.
    fn next_steps(&self) -> Vec<String> {
        let actions = self.entries("/nextActions").iter().filter_map(Value::as_str);
        let steps = actions.filter_map(|action| match action {
            | "choose-candidates" => Some("Choose a value for the fields with several candidates"),
            | "correct-values" => Some("Correct the invalid values"),
            | "fill-fields" => Some("Fill the fields that are still empty"),
            | "request-proposals" => Some("Ask a model for proposals from an evidence document"),
            | "resolve-conflicts" => Some("Compare your values with the ones that differ"),
            | "retry-providers" => Some("Preview again to retry the failed lookups"),
            | "review-proposals" => Some("Accept or decline the proposals"),
            | _ => None,
        });
        steps.map(str::to_owned).collect()
    }
    /// Return the proposals that wait for a decision.
    pub fn proposals(&self) -> Vec<Proposal> {
        let proposals = self.entries("/assistance/answered/proposals").iter();
        proposals.filter_map(|proposal| Proposal::deserialize(proposal).ok()).collect()
    }
    /// List what a person should read, without empty parts.
    pub fn sections(&self) -> Vec<(&'static str, Vec<String>)> {
        let steps = self.entries("/report/steps");
        let of = |key: &str| {
            let lines = steps.iter().flat_map(move |step| {
                let name = step.get("capability").and_then(Value::as_str).unwrap_or_default();
                let texts = step.get(key).and_then(Value::as_array).into_iter().flatten().filter_map(Value::as_str);
                texts.map(move |text| format!("{name}: {text}"))
            });
            lines.collect::<Vec<_>>()
        };
        let choices = self.entries("/report/decisions").iter().map(|decision| {
            let part = |key: &str| decision.get(key).and_then(Value::as_str).unwrap_or_default();
            format!("{}: {}", part("field"), part("reason"))
        });
        let unresolved = self.entries("/report/unresolved").iter();
        let missing = unresolved.filter(|field| field.get("reason").and_then(Value::as_str) == Some("missing"));
        let paths = missing.filter_map(|field| field.get("path").and_then(Value::as_str));
        let invalid = self.entries("/report/invalid").iter().filter_map(Value::as_str);
        let sections = [
            ("Added or changed", of("changed")),
            ("Conflicts, with your values kept", of("conflicts")),
            ("Failed lookups", of("failures")),
            ("Fields with several candidates", choices.collect()),
            ("Invalid values", invalid.map(str::to_owned).collect()),
            ("Still empty", paths.map(str::to_owned).collect()),
            ("Model", self.model_notes()),
            ("Next steps", self.next_steps()),
        ];
        sections.into_iter().filter(|(_, entries)| !entries.is_empty()).collect()
    }
}

#[cfg(test)]
mod tests;
