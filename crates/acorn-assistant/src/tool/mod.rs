//! The ACORN tools that the model of a research profile can ask for.
//!
//! A model asks by name in its reply, and the service runs only what is listed here. [`Tool`] works on text alone, without files or a network.
//! A [`Lookup`] asks one of a fixed set of public registries, through the program that hosts the service and only when the operator allows it.
use crate::{
    contract::profile::{ChatRequest, Check, ToolUse},
    output::fenced,
    profile::apart,
    provider::embedded,
    util::constants::{
        check::MAX_SCAN,
        contract::profile::{MAX_CALLS, MAX_FINDINGS},
        tool::{
            LOOKUP_TIME, MAX_DIAGNOSTICS, MAX_INPUT, MAX_LINES, MAX_OUTPUT, MAX_OUTPUTS, MAX_QUERY, MAX_TERMS, RESULTS, TOOLS_FIRST, TOOLS_LEFT,
            TOOLS_SPENT,
        },
    },
};
use acorn_analysis::{readability::ReadabilityType, FairEvidence, FairProfile, FairState};
use acorn_core::{
    big_o::ComparisonInput,
    similarity::{compare, ComparisonOptions, SimilarityMethod, SimilarityPreprocessing},
    util::MimeType,
};
use acorn_diff::UnifiedDiffOptions;
use acorn_schema::{
    codec::{decode_value, DocumentCodec},
    pid::{raid, Identifier, PID},
    standard::{cff::Cff, crosswalk::Crosswalk, datacite, dublin_core::DublinCoreDocument, invenio, rads::ResearchActivity, Standard},
    vocabulary::{VocabularyFuzzyMode, VocabularyKind},
};
use acorn_service::{AcornService, CheckReadabilityRequest, SchemaSource, ValidateStandardRequest};
use alloc::{boxed::Box, collections::BTreeMap, string::String, vec::Vec};
use core::{fmt::Debug, future::Future, pin::Pin};
use serde::{Deserialize, Serialize};
use serde_json::{json, Map, Value};
use strum::VariantNames;
use thiserror::Error;
use tokio::time::timeout;

/// Future returned by [`Lookups::find`].
pub type LookupReply<'a> = Pin<Box<dyn Future<Output = Result<Value, LookupError>> + Send + 'a>>;
/// Access to the public research registries.
///
/// The service only defines this interface and checks every [`Lookup`] first. The program that hosts it sends the requests.
pub trait Lookups: Debug + Send + Sync {
    /// Ask the registry that `lookup` is for, and return the fields that matter.
    fn find(&self, lookup: Lookup) -> LookupReply<'_>;
}
/// A question for one public registry. Its fields are everything that is sent.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize, VariantNames)]
#[serde(tag = "name", content = "input", rename_all = "snake_case", deny_unknown_fields)]
#[strum(serialize_all = "snake_case")]
pub enum Lookup {
    /// Find software in DOE CODE, which OSTI runs.
    FindDoeSoftware {
        /// Words to look for.
        query: String,
    },
    /// Find an organization and its ROR.
    FindOrganization {
        /// Name of the organization.
        organization: String,
    },
    /// Find a researcher and their ORCID.
    FindPerson(PersonQuery),
    /// Find a publication or dataset and its DOI.
    FindWork {
        /// Words of its title.
        title: String,
    },
    /// Get the citation of a work.
    GetCitation {
        /// DOI of the work. CiteAs opens addresses that it is given, so it is given nothing else.
        doi: String,
    },
    /// Check that a DOI, Handle or SWHID exists.
    ResolveIdentifier {
        /// The identifier.
        identifier: String,
    },
}
/// Reason a lookup found nothing. No variant holds text of the registry or the request.
#[derive(Clone, Copy, Debug, Eq, Error, PartialEq)]
pub enum LookupError {
    /// The registry could not be reached or its reply could not be used.
    #[error("the registry gave no usable answer, which says nothing about what was asked")]
    Failed,
    /// The registry does not know the identifier.
    #[error("the registry has no record of it")]
    Missing,
}
/// What is known of a researcher.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct PersonQuery {
    /// Family name.
    pub family_name: String,
    /// Given names.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub given_names: Option<String>,
    /// Where the person works or worked.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub organization: Option<String>,
}
/// Syntax of a record.
#[derive(Clone, Copy, Debug, Default, Deserialize)]
#[serde(rename_all = "kebab-case")]
enum Syntax {
    #[default]
    Json,
    JsonLd,
    Markdown,
    RdfXml,
    Toml,
    Turtle,
    Yaml,
}
/// A tool that works on text alone.
#[derive(Clone, Debug, Deserialize, VariantNames)]
#[serde(tag = "name", content = "input", rename_all = "snake_case", deny_unknown_fields)]
#[strum(serialize_all = "snake_case")]
enum Tool {
    AssessFair {
        content: String,
        #[serde(default)]
        format: Syntax,
        standard: Standard,
    },
    CheckReadability {
        text: String,
    },
    CompareBigO {
        left: String,
        right: String,
    },
    CompareTexts {
        after: String,
        before: String,
    },
    ConvertMetadata {
        content: String,
        #[serde(default)]
        format: Syntax,
        from: Standard,
        to: Standard,
    },
    DescribeStandard {
        standard: Standard,
    },
    FindIdentifiers {
        text: String,
    },
    MatchKeywords {
        terms: Vec<String>,
    },
    ValidateMetadata {
        content: String,
        #[serde(default)]
        format: Syntax,
        standard: Standard,
    },
}
/// What a reply of a model is.
#[derive(Debug, Eq, PartialEq)]
pub(crate) enum Step {
    /// The model asks for tools.
    Ask(Vec<Value>),
    /// The model replies to the task.
    Reply(String),
}
/// The tools used for one request so far.
#[derive(Debug, Default)]
pub(crate) struct Record {
    /// Each request of the model with its result, or the reason there is none.
    entries: Vec<(Value, Result<Value, String>)>,
    /// What the app learns: every tool that ran and every lookup that was sent.
    uses: Vec<ToolUse>,
}
impl Lookup {
    /// Ask the registry, if the operator allows it. Returns the result and, once anything was sent, what it was.
    async fn ask(self, lookups: Option<&dyn Lookups>) -> (Result<Value, String>, Option<ToolUse>) {
        match lookups {
            | Some(lookups) => {
                let sent = json!(self);
                let used = ToolUse {
                    input: sent.get("input").cloned().unwrap_or_default(),
                    name: sent.get("name").and_then(Value::as_str).unwrap_or_default().into(),
                    output: None,
                    source: Some(self.source().into()),
                };
                let found = timeout(LOOKUP_TIME, lookups.find(self)).await.unwrap_or(Err(LookupError::Failed));
                (found.map_err(|why| why.to_string()), Some(used))
            }
            | None => (Err("lookups are turned off here".into()), None),
        }
    }
    /// Trim every field. Returns the reason when one is blank or too long, or is not an identifier where one is needed.
    fn checked(self) -> Result<Self, String> {
        let words = |text: String| {
            let spaced = text.split_whitespace().collect::<Vec<_>>().join(" ");
            let is_short = (1..=MAX_QUERY).contains(&spaced.chars().count());
            let problem = || format!("every field needs 1 to {MAX_QUERY} characters");
            is_short.then_some(spaced).ok_or_else(problem)
        };
        let named = |text: String, kinds: &[PID]| {
            let problem = || "it is not a well-formed identifier of a kind that this tool takes".to_string();
            words(text).and_then(|text| {
                let found = kinds.iter().find_map(|kind| {
                    let typed = Identifier {
                        kind: kind.clone(),
                        value: text.clone(),
                    };
                    typed.normalized().filter(|found| found.kind == *kind)
                });
                found.map(|found| found.value).ok_or_else(problem)
            })
        };
        match self {
            | Self::FindDoeSoftware { query } => words(query).map(|query| Self::FindDoeSoftware { query }),
            | Self::FindOrganization { organization } => words(organization).map(|organization| Self::FindOrganization { organization }),
            | Self::FindPerson(person) => {
                let [given, place] = [person.given_names, person.organization].map(|text| text.map(words).transpose());
                let checked = words(person.family_name).and_then(|family_name| {
                    given.and_then(|given_names| {
                        place.map(|organization| PersonQuery {
                            family_name,
                            given_names,
                            organization,
                        })
                    })
                });
                checked.map(Self::FindPerson)
            }
            | Self::FindWork { title } => words(title).map(|title| Self::FindWork { title }),
            | Self::GetCitation { doi } => named(doi, &[PID::DOI]).map(|doi| Self::GetCitation { doi }),
            | Self::ResolveIdentifier { identifier } => {
                named(identifier, &[PID::DOI, PID::SWHID, PID::Handle]).map(|identifier| Self::ResolveIdentifier { identifier })
            }
        }
    }
    /// Return the registry that answers.
    #[must_use]
    pub fn source(&self) -> &'static str {
        match self {
            | Self::FindDoeSoftware { .. } => "OSTI",
            | Self::FindOrganization { .. } => "ROR",
            | Self::FindPerson(_) => "ORCID",
            | Self::FindWork { .. } => "OpenAlex",
            | Self::GetCitation { .. } => "CiteAs",
            | Self::ResolveIdentifier { identifier } if identifier.starts_with("swh:") => "Software Heritage",
            | Self::ResolveIdentifier { .. } => "Handle System",
        }
    }
}
impl Record {
    /// Run one request and keep its result.
    async fn add(&mut self, call: &Value, request: &ChatRequest, lookups: Option<&dyn Lookups>) {
        let name = call.get("name").and_then(Value::as_str).unwrap_or_default();
        let input = ["input", "arguments"].into_iter().find_map(|field| call.get(field));
        let asked = json!({"name": name, "input": input});
        let is_large = asked.to_string().len() > MAX_INPUT;
        let (result, used) = if is_large {
            (Err(format!("the input is over {MAX_INPUT} bytes; name a document instead")), None)
        } else if self.entries.iter().any(|(earlier, _)| *earlier == asked) {
            (Err("you asked for this before; its result is in this list".into()), None)
        } else if Lookup::VARIANTS.contains(&name) {
            match Lookup::deserialize(&asked).map_err(|why| why.to_string()).and_then(Lookup::checked) {
                | Ok(lookup) => lookup.ask(lookups).await,
                | Err(why) => (Err(why), None),
            }
        } else {
            match Tool::read(&asked, request) {
                | Ok(tool) => {
                    let result = apart(move || tool.run()).await;
                    let used = ToolUse {
                        input: input.cloned().unwrap_or_default(),
                        name: name.into(),
                        output: None,
                        source: None,
                    };
                    (result.unwrap_or_else(|| Err("the tool stopped".into())), Some(used))
                }
                | Err(why) => (Err(why), None),
            }
        };
        let taken = self.entries.iter().filter_map(|(_, result)| result.as_ref().ok());
        let room = MAX_OUTPUTS
            .saturating_sub(taken.map(|output| output.to_string().len()).sum())
            .min(MAX_OUTPUT);
        let shown = result.and_then(|output| {
            let has_room = output.to_string().len() <= room;
            has_room.then_some(output).ok_or_else(|| "the result is too large to show".into())
        });
        self.uses.extend(used.map(|used| ToolUse {
            output: shown.as_ref().ok().cloned(),
            ..used
        }));
        self.entries.push((if is_large { json!({ "name": "too-large" }) } else { asked }, shown));
    }
    /// Write what the model is told about the tools it used, or that it can ask for them when it used none.
    pub(crate) fn describe(&self, may_ask: bool) -> String {
        let entries = self.entries.iter().map(|(asked, result)| match result {
            | Ok(output) => json!({"asked": asked, "result": output}),
            | Err(why) => json!({"asked": asked, "error": why}),
        });
        let used = format!("{RESULTS}\n{}", entries.collect::<Value>());
        match (self.entries.is_empty(), may_ask) {
            | (true, true) => TOOLS_FIRST.into(),
            | (true, false) => String::new(),
            | (false, true) => format!("{used}\n{TOOLS_LEFT}"),
            | (false, false) => format!("{used}\n{TOOLS_SPENT}"),
        }
    }
    /// Return what the app learns.
    pub(crate) fn into_uses(self) -> Vec<ToolUse> {
        self.uses
    }
    /// Whether the model can use another tool.
    pub(crate) fn is_open(&self) -> bool {
        self.entries.len() < MAX_CALLS
    }
    /// Run what the model asked for, in order, up to the most tools for one request.
    pub(crate) async fn run(&mut self, calls: &[Value], request: &ChatRequest, lookups: Option<&dyn Lookups>) {
        for call in calls {
            if self.is_open() {
                self.add(call, request, lookups).await;
            }
        }
    }
}
impl Step {
    /// Read a reply. One that lists tools asks for them, unless the list is inside a reply to the task.
    pub(crate) fn read(content: String) -> Self {
        let object = |text: &str| serde_json::from_str::<Value>(text).ok().filter(Value::is_object);
        let tools = |reply: &Value| reply.get("tools").and_then(Value::as_array).filter(|tools| !tools.is_empty()).cloned();
        let whole = object(&content).or_else(|| fenced(&content).and_then(object));
        let found = whole.or_else(|| embedded(&content, |value| tools(value).is_some()));
        found.as_ref().and_then(tools).map_or_else(|| Self::Reply(content), Self::Ask)
    }
}
impl From<Syntax> for MimeType {
    fn from(syntax: Syntax) -> Self {
        match syntax {
            | Syntax::Json => Self::Json,
            | Syntax::JsonLd => Self::LdJson,
            | Syntax::Markdown => Self::Markdown,
            | Syntax::RdfXml => Self::RdfXml,
            | Syntax::Toml => Self::Toml,
            | Syntax::Turtle => Self::Turtle,
            | Syntax::Yaml => Self::Yaml,
        }
    }
}
impl Tool {
    fn assess_fair(content: &str, format: Syntax, standard: Standard) -> Result<Value, String> {
        let record = decode_value(content, &format.into()).map_err(|why| why.to_string());
        record.map(|record| {
            let evidence = FairEvidence::from_value("record", standard.to_string(), &record);
            let findings = evidence.assess();
            let profile = FairProfile::from_findings("record", &findings);
            let is_open = |state: &FairState| matches!(state, FairState::Indeterminate | FairState::Unsupported);
            let open = findings.iter().filter(|finding| is_open(&finding.state)).map(|finding| {
                json!({
                    "indicator": finding.indicator.id,
                    "priority": finding.indicator.priority,
                    "remedy": finding.remediation,
                    "state": finding.state,
                })
            });
            json!({"counts": profile.total, "open": open.collect::<Vec<_>>()})
        })
    }
    fn check_readability(text: &str) -> Result<Value, String> {
        let metrics = [
            ReadabilityType::ARI,
            ReadabilityType::CLI,
            ReadabilityType::FKGL,
            ReadabilityType::FRES,
            ReadabilityType::GFI,
            ReadabilityType::Lix,
            ReadabilityType::SMOG,
        ];
        let scores = metrics.into_iter().map(|metric| {
            let request = CheckReadabilityRequest {
                metric,
                source_uri: None,
                text: text.into(),
                threshold: None,
            };
            let response = AcornService.check_readability(request).map_err(|why| why.to_string());
            response.map(|response| {
                let score = json!({"acceptable": response.acceptable, "threshold": response.threshold, "value": response.value});
                (response.metric.to_string(), score)
            })
        });
        scores.collect::<Result<Map<_, _>, _>>().map(Value::Object)
    }
    fn compare_texts(before: &str, after: &str) -> Result<Value, String> {
        let options = ComparisonOptions::init()
            .method(SimilarityMethod::SorensenDice)
            .preprocessing(SimilarityPreprocessing::CaseFold)
            .build();
        let similarity = compare(before, after, options).ok().map(|compared| compared.score.value());
        let written = UnifiedDiffOptions::new().with_max_lines(MAX_LINES).diff(before, after, "before", "after");
        written
            .map(|diff| json!({"diff": diff, "similarity": similarity}))
            .map_err(|why| why.to_string())
    }
    fn convert_metadata(content: &str, format: Syntax, from: Standard, to: Standard) -> Result<Value, String> {
        let mime = MimeType::from(format);
        match (from, to) {
            | (Standard::CitationFileFormat, Standard::CitationFileFormat) => normalize::<Cff>(content, &mime),
            | (Standard::Datacite, Standard::Datacite) => normalize::<datacite::Record>(content, &mime),
            | (Standard::Datacite, Standard::DublinCore) => convert::<datacite::Record, DublinCoreDocument>(content, &mime),
            | (Standard::DublinCore, Standard::Datacite) => convert::<DublinCoreDocument, datacite::Record>(content, &mime),
            | (Standard::DublinCore, Standard::DublinCore) => normalize::<DublinCoreDocument>(content, &mime),
            | (Standard::Invenio, Standard::Invenio) => normalize::<invenio::Record>(content, &mime),
            | (Standard::Raid, Standard::Raid) => normalize::<raid::Metadata>(content, &mime),
            | (Standard::ResearchActivityData, Standard::Datacite) => convert::<ResearchActivity, datacite::Record>(content, &mime),
            | (Standard::ResearchActivityData, Standard::DublinCore) => convert::<ResearchActivity, DublinCoreDocument>(content, &mime),
            | (Standard::ResearchActivityData, Standard::Raid) => convert::<ResearchActivity, raid::Metadata>(content, &mime),
            | (Standard::ResearchActivityData, Standard::ResearchActivityData) => normalize::<ResearchActivity>(content, &mime),
            | (from, to) => Err(format!("ACORN cannot convert {from} to {to}")),
        }
    }
    /// List the fields at the root of a standard. Whole schemas are too long for a prompt.
    fn describe_standard(standard: Standard) -> Result<Value, String> {
        let source = standard.to_string().parse::<SchemaSource>().map_err(|why| why.to_string());
        let schema = source.and_then(|source| source.schema(&MimeType::Json).map_err(|why| why.to_string()));
        let parsed = schema.and_then(|schema| serde_json::from_str::<Value>(&schema).map_err(|why| why.to_string()));
        parsed.map(|schema| {
            let empty = Map::new();
            let fields = schema
                .get("properties")
                .and_then(Value::as_object)
                .unwrap_or(&empty)
                .iter()
                .map(|(name, field)| {
                    let description = field.get("description").and_then(Value::as_str).unwrap_or_default();
                    (name.clone(), Value::from(description.lines().next().unwrap_or_default()))
                });
            json!({"fields": fields.collect::<Map<_, _>>(), "required": schema.get("required")})
        })
    }
    fn match_keywords(terms: Vec<String>) -> Result<Value, String> {
        if terms.len() > MAX_TERMS {
            Err(format!("at most {MAX_TERMS} terms"))
        } else {
            let matched = terms.into_iter().map(|term| {
                let known = VocabularyKind::Keywords.resolve([term.as_str()], VocabularyFuzzyMode::Strict);
                (term, json!(known.first()))
            });
            Ok(Value::Object(matched.collect()))
        }
    }
    /// Read a request. In place of any text, a model can name a document that the app sent, so that it need not copy it, or write a record
    /// as an object.
    fn read(asked: &Value, request: &ChatRequest) -> Result<Self, String> {
        let filled = |value: &Value| match value.get("document") {
            | Some(position) => {
                let index = position.as_u64().and_then(|number| usize::try_from(number).ok());
                let document = index.and_then(|place| request.documents().get(place));
                let problem = || format!("there is no document {position}");
                document.map(|document| Value::from(document.text.as_str())).ok_or_else(problem)
            }
            | None if value.is_object() => Ok(Value::from(value.to_string())),
            | None => Ok(value.clone()),
        };
        let empty = Map::new();
        let fields = asked.get("input").and_then(Value::as_object).unwrap_or(&empty);
        let input = fields.iter().map(|(name, value)| filled(value).map(|text| (name.clone(), text)));
        input.collect::<Result<Map<_, _>, _>>().and_then(|input| {
            let call = json!({"name": asked.get("name"), "input": input});
            Self::deserialize(call).map_err(|why| why.to_string())
        })
    }
    /// Do the work. It can take a while for a long document.
    fn run(self) -> Result<Value, String> {
        match self {
            | Self::AssessFair { content, format, standard } => Self::assess_fair(&content, format, standard),
            | Self::CheckReadability { text } => Self::check_readability(&text),
            | Self::CompareBigO { left, right } => {
                let input = ComparisonInput {
                    assumptions: BTreeMap::new(),
                    left,
                    right,
                };
                input.compare().map(|output| json!(output)).map_err(|why| why.to_string())
            }
            | Self::CompareTexts { after, before } => Self::compare_texts(&before, &after),
            | Self::ConvertMetadata { content, format, from, to } => Self::convert_metadata(&content, format, from, to),
            | Self::DescribeStandard { standard } => Self::describe_standard(standard),
            | Self::FindIdentifiers { text } => {
                let start = text.get(..text.floor_char_boundary(MAX_SCAN)).unwrap_or_default();
                let found = Check::identifiers(start).into_iter().take(MAX_FINDINGS).collect::<Vec<_>>();
                Ok(json!({"identifiers": found}))
            }
            | Self::MatchKeywords { terms } => Self::match_keywords(terms),
            | Self::ValidateMetadata { content, format, standard } => Self::validate_metadata(content, format, standard),
        }
    }
    fn validate_metadata(content: String, format: Syntax, standard: Standard) -> Result<Value, String> {
        let request = ValidateStandardRequest {
            content,
            format: format.into(),
            source_uri: None,
            standard,
        };
        let response = AcornService.validate_standard(request).map_err(|why| why.to_string());
        response.map(|response| {
            let problems = response.diagnostics.iter().take(MAX_DIAGNOSTICS);
            let listed = problems.map(|problem| json!({"message": problem.message, "path": problem.path, "severity": problem.severity}));
            let more = response.diagnostics.len().saturating_sub(MAX_DIAGNOSTICS);
            json!({"more": more, "problems": listed.collect::<Vec<_>>(), "valid": response.valid})
        })
    }
}
/// Convert a record to another standard, and list what was lost.
fn convert<S: DocumentCodec + Crosswalk<T>, T: DocumentCodec>(content: &str, format: &MimeType) -> Result<Value, String> {
    decode::<S>(content, format).and_then(|record| {
        let converted = record.crosswalk().map_err(|why| why.to_string());
        converted.and_then(|(record, warnings)| {
            let lost = warnings.iter().map(|warning| json!({"details": warning.details, "field": warning.field}));
            encode(&record).map(|metadata| json!({"lost": lost.collect::<Vec<_>>(), "metadata": metadata}))
        })
    })
}
fn decode<T: DocumentCodec>(content: &str, format: &MimeType) -> Result<T, String> {
    T::decode(content, format).map_err(|problems| {
        let listed = problems.iter().take(MAX_DIAGNOSTICS).map(ToString::to_string);
        listed.collect::<Vec<_>>().join("; ")
    })
}
fn encode<T: DocumentCodec>(record: &T) -> Result<Value, String> {
    let written = record.encode(&MimeType::Json).map_err(|why| why.to_string());
    written.and_then(|json| serde_json::from_str(&json).map_err(|why| why.to_string()))
}
/// Write a record in the standard form of its own standard.
fn normalize<T: DocumentCodec>(content: &str, format: &MimeType) -> Result<Value, String> {
    let written = decode::<T>(content, format).and_then(|record| encode(&record));
    written.map(|metadata| json!({"lost": [], "metadata": metadata}))
}

#[cfg(test)]
mod tests;
