//! One ordered path from page URLs to validated field values.
//!
//! [`Pipeline::run`] is deterministic: selectors compile before any request,
//! pages are fetched under the [`FetchPolicy`], and each page's values are
//! extracted and checked against the research activity schema. It never calls a
//! model.
//!
//! [`Assistant::resolve`] is the only route to a model. It accepts a page that
//! already passed the deterministic stage and asks only for required fields
//! that stage left empty. A page that failed is returned unchanged without a
//! provider call. Proposals stay separate until each one passes the same schema
//! check, and an extracted value is never replaced.
use super::extraction::{Cardinality, Extractor, Field, FieldValues, Requirement, SelectorRequest, ValueSource};
use super::fetch::{FetchPolicy, FetchedDocument, Fetcher};
use super::inference::{
    InferenceError, InferenceLimits, InferenceParameters, InferenceRequest, InferenceResponse, InferenceTransport, PromptRevision, Proposal,
    ProviderAdapter, ProviderIdentity, RequestedField, SourceProvenance, INFERENCE_CONTRACT_VERSION,
};
use crate::io::cache::Cache;
use crate::io::database::{schema::Table, CandidatePersistence, Database, Provenance, ResearchActivityCandidate};
use crate::io::fingerprint::Fingerprint;
use crate::io::{remove_fields, ApiResult};
use acorn_core::Untrusted;
use acorn_schema::standard::rads::{ResearchActivity, Sections};
use acorn_schema::validation::Validate;
use color_eyre::eyre::{eyre, Report};
use core::future::Future;
use data_encoding::HEXLOWER;
use jiff::Timestamp;
use ring::digest::{digest, SHA256};
use scraper::Html;
use serde::{Serialize, Serializer};
use serde_json::{Map, Value};

/// Answers kept by one [`Assistant`]; the cache is emptied when it is full.
pub const MAX_CACHED_ANSWERS: usize = 64;
/// Elements whose text is never shown to a reader.
const HIDDEN_ELEMENTS: [&str; 4] = ["noscript", "script", "style", "template"];
/// Source fields that can differ between fetches of identical content; stored evidence leaves them out so a repeated page is unchanged.
const VOLATILE_SOURCE_FIELDS: [&str; 3] = ["entity_tag", "last_modified", "retrieved_at"];
/// How one value was obtained.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "snake_case", tag = "method")]
pub enum Origin {
    /// Proposed by a model and accepted by schema validation.
    Inference(Box<Attribution>),
    /// Matched by the field's CSS selector.
    Selector {
        /// Zero-based position among the selector's matches.
        match_index: usize,
    },
}
/// Asks one provider about required fields that deterministic extraction left empty.
///
/// Answers are cached in memory for the life of this value. The cache key covers
/// every request input except the retrieval time, which cannot change an answer.
#[derive(Debug)]
pub struct Assistant<T> {
    adapter: ProviderAdapter<T>,
    cache: Cache<String, InferenceResponse>,
    limits: InferenceLimits,
    parameters: InferenceParameters,
    prompt: PromptRevision,
}
/// Everything needed to trace an accepted proposal to the request that produced it.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Attribution {
    /// Whether an earlier identical request supplied the answer.
    pub cached: bool,
    /// Version of the request and response schema.
    pub contract_version: u32,
    /// Response limits sent with the request.
    pub limits: InferenceLimits,
    /// Generation parameters sent with the request.
    pub parameters: InferenceParameters,
    /// Prompt template and its revision.
    pub prompt: PromptRevision,
    /// Provider and model that answered.
    pub provider: ProviderIdentity,
    /// Identity of the request that was answered.
    pub request_fingerprint: String,
    /// Digest of the accepted response.
    pub response_fingerprint: String,
}
/// One value with its origin.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct ExtractedText {
    origin: Origin,
    text: String,
}
/// One requested field, its selector, and any values found.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct ExtractedField {
    #[serde(skip_serializing_if = "Option::is_none")]
    attribute: Option<String>,
    #[serde(rename = "path", serialize_with = "serialize_path")]
    field: Field,
    required: bool,
    selector: String,
    values: Vec<ExtractedText>,
}
/// Schema-checked field values from one page, in selector order.
#[derive(Clone, Debug, PartialEq)]
pub struct Extraction {
    fields: Vec<ExtractedField>,
    inference: Option<InferenceOutcome>,
    source: PageSource,
}
/// What happened when a provider was asked; contains no model or page text.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct InferenceOutcome {
    /// Why no answer was accepted, when the request failed.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error: Option<String>,
    /// Provider and model that were asked.
    pub provider: ProviderIdentity,
    /// Proposals that failed validation.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub rejected: Vec<Rejection>,
}
/// One fetched document and its extraction, or the reason it was rejected.
#[derive(Debug)]
pub struct Page {
    document: FetchedDocument,
    extraction: Result<Extraction, Report>,
}
/// Where and when a page was retrieved.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct PageSource {
    /// Lowercase hexadecimal SHA-256 of the response body.
    pub content_sha256: String,
    /// `ETag` response header.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub entity_tag: Option<String>,
    /// URI that supplied the body.
    pub final_uri: String,
    /// `Last-Modified` response header.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub last_modified: Option<String>,
    /// Media type without parameters.
    pub media_type: String,
    /// Redirect destinations followed, in order.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub redirects: Vec<String>,
    /// Time the body was read.
    pub retrieved_at: Timestamp,
    /// URI the caller requested.
    pub uri: String,
}
/// Compiled selectors and a bounded fetcher.
#[derive(Clone, Debug)]
pub struct Pipeline {
    extractor: Extractor,
    fetcher: Fetcher,
}
/// A proposal that failed validation; its text is not retained.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Rejection {
    /// Field the proposal was for.
    pub path: String,
    /// Rule the proposal broke.
    pub reason: String,
}
#[derive(Serialize)]
struct ExtractionRecord<'a> {
    data: Value,
    fields: &'a [ExtractedField],
    #[serde(skip_serializing_if = "Option::is_none")]
    inference: &'a Option<InferenceOutcome>,
    source: &'a PageSource,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    unresolved: Vec<&'static str>,
}
impl<T: InferenceTransport> Assistant<T> {
    async fn answer(&self, request: &InferenceRequest, cancel: impl Future<Output = ()>) -> Result<(InferenceResponse, bool), InferenceError> {
        let key = request.cache_key();
        match self.cache.get(&key) {
            | Some(response) => Ok((response, true)),
            | None => {
                let answer = self.adapter.infer(request, cancel).await;
                answer.map(|response| (self.cache.insert(key, response), false))
            }
        }
    }
    /// Create an assistant that sends the current gather prompt through one adapter.
    pub fn new(adapter: ProviderAdapter<T>, parameters: InferenceParameters, limits: InferenceLimits) -> Self {
        Self {
            adapter,
            cache: Cache::new(MAX_CACHED_ANSWERS),
            limits,
            parameters,
            prompt: PromptRevision::current(),
        }
    }
    fn request(&self, extraction: &Extraction, unresolved: &[Field], html: &str) -> InferenceRequest {
        let source = &extraction.source;
        InferenceRequest {
            content: readable_text(html),
            fields: unresolved
                .iter()
                .map(|field| RequestedField {
                    path: field.path().to_owned(),
                })
                .collect(),
            limits: self.limits,
            parameters: self.parameters.clone(),
            prompt: self.prompt.clone(),
            provider: self.adapter.identity().clone(),
            source: SourceProvenance {
                content_sha256: source.content_sha256.clone(),
                final_uri: source.final_uri.clone(),
                retrieved_at: source.retrieved_at,
                uri: source.uri.clone(),
            },
            version: INFERENCE_CONTRACT_VERSION,
        }
    }
    /// Fill unresolved required fields with accepted proposals; finish early when `cancel` completes.
    ///
    /// The provider is not called when the page failed or has no unresolved
    /// required field. A failed request or a rejected proposal is recorded in
    /// the [`InferenceOutcome`] and leaves every extracted value unchanged.
    pub async fn resolve(&self, page: Page, cancel: impl Future<Output = ()>) -> Page {
        let Page { document, extraction } = page;
        let extraction = match extraction {
            | Ok(extraction) => {
                let unresolved = extraction.unresolved();
                if unresolved.is_empty() {
                    Ok(extraction)
                } else {
                    let request = self.request(&extraction, &unresolved, document.body());
                    let answer = self.answer(&request, cancel).await;
                    Ok(extraction.with_answer(&request, answer))
                }
            }
            | Err(why) => Err(why),
        };
        Page { document, extraction }
    }
}
impl From<&FieldValues> for ExtractedField {
    fn from(values: &FieldValues) -> Self {
        let request = values.request();
        Self {
            attribute: match request.source() {
                | ValueSource::Attribute(name) => Some(name.clone()),
                | ValueSource::Text => None,
            },
            field: request.field(),
            required: request.requirement() == Requirement::Required,
            selector: request.selector().to_owned(),
            values: values
                .values()
                .iter()
                .map(|value| ExtractedText {
                    origin: Origin::Selector {
                        match_index: value.match_index(),
                    },
                    text: value.text().to_owned(),
                })
                .collect(),
        }
    }
}
impl ExtractedField {
    /// Return the destination field.
    pub const fn field(&self) -> Field {
        self.field
    }
    fn fill(self, field: Field, texts: &[String], attribution: &Attribution) -> Self {
        if self.field == field && self.is_unresolved() {
            let accepted = texts.iter().map(|text| ExtractedText {
                origin: Origin::Inference(Box::new(attribution.clone())),
                text: text.clone(),
            });
            Self {
                values: accepted.collect(),
                ..self
            }
        } else {
            self
        }
    }
    fn is_unresolved(&self) -> bool {
        self.required && self.values.is_empty()
    }
    /// Return the accepted values in order.
    pub fn values(&self) -> &[ExtractedText] {
        &self.values
    }
}
impl ExtractedText {
    /// Return how this value was obtained.
    pub const fn origin(&self) -> &Origin {
        &self.origin
    }
    /// Return the normalized text.
    pub fn text(&self) -> &str {
        &self.text
    }
}
impl Extraction {
    /// Return accepted values as partial research activity JSON.
    pub fn data(&self) -> Value {
        let entries = self.fields.iter().filter(|field| !field.values.is_empty()).map(|field| {
            let mut texts = field.values.iter().map(|value| Value::from(value.text.as_str()));
            let value = match field.field.cardinality() {
                | Cardinality::Many => Value::Array(texts.collect()),
                | Cardinality::One => texts.next().unwrap_or_default(),
            };
            (field.field.path(), value)
        });
        let (sections, top): (Vec<_>, Vec<_>) = entries.partition(|(path, _)| path.starts_with("sections."));
        let sections = sections
            .into_iter()
            .map(|(path, value)| (path.trim_start_matches("sections.").to_owned(), value))
            .collect::<Map<_, _>>();
        let nested = (!sections.is_empty()).then(|| ("sections".to_owned(), Value::Object(sections)));
        Value::Object(top.into_iter().map(|(path, value)| (path.to_owned(), value)).chain(nested).collect())
    }
    /// Return the requested fields in selector order.
    pub fn fields(&self) -> &[ExtractedField] {
        &self.fields
    }
    /// Return what happened when a provider was asked, if one was.
    pub const fn inference(&self) -> Option<&InferenceOutcome> {
        self.inference.as_ref()
    }
    /// Render the values as a Markdown section.
    pub fn markdown(&self) -> String {
        let rows = self.rows().into_iter().filter_map(|row| match row.as_slice() {
            | [_, value, status, _] => Some(format!("- {value} ({status})\n")),
            | _ => None,
        });
        format!("## Extracted fields from {}\n\n{}\n", self.source.final_uri, rows.collect::<String>())
    }
    /// Create or enrich a stored candidate for this page.
    ///
    /// The page's final URI, without its fragment, is the exact identity. Only
    /// a complete, fully extracted page is stored: returns `None` when a
    /// required field is unresolved, any value came from a model, or no value
    /// was found.
    ///
    /// # Errors
    /// Fails when the database cannot be read or written.
    pub fn persist(&self, database: &Database<Table>) -> ApiResult<Option<CandidatePersistence>> {
        let mut values = self.fields.iter().flat_map(ExtractedField::values).peekable();
        let found = values.peek().is_some();
        let extracted = values.all(|value| matches!(value.origin, Origin::Selector { .. }));
        if found && extracted && self.unresolved().is_empty() {
            let provenance = Provenance::Page {
                fields: serde_json::to_value(&self.fields).unwrap_or_default(),
                observed_at: self.source.retrieved_at.to_string(),
                source: remove_fields(serde_json::to_value(&self.source).unwrap_or_default(), &VOLATILE_SOURCE_FIELDS),
            };
            let address = self.source.final_uri.split('#').next().unwrap_or_default();
            let evidence = vec![serde_json::to_value(provenance).unwrap_or_default()];
            let candidate = ResearchActivityCandidate::new(self.data(), vec![format!("page:{address}")], evidence);
            database.create_or_enrich(candidate).map(Some)
        } else {
            Ok(None)
        }
    }
    /// Return report table rows: type, value, status, and source.
    pub fn rows(&self) -> Vec<Vec<String>> {
        let row = |value: String, status: &str| vec!["field".to_owned(), value, status.to_owned(), self.source.final_uri.clone()];
        self.fields
            .iter()
            .flat_map(|field| {
                let path = field.field.path();
                let missing = field.is_unresolved().then(|| row(path.to_owned(), "unresolved"));
                let found = field.values.iter().map(move |value| {
                    let status = match value.origin {
                        | Origin::Inference(_) => "proposed",
                        | Origin::Selector { .. } => "extracted",
                    };
                    row(format!("{path}: {}", value.text), status)
                });
                found.chain(missing).collect::<Vec<_>>()
            })
            .collect()
    }
    /// Return where and when the page was retrieved.
    pub const fn source(&self) -> &PageSource {
        &self.source
    }
    /// Return required fields that still have no value, in selector order.
    pub fn unresolved(&self) -> Vec<Field> {
        self.fields
            .iter()
            .filter(|field| field.is_unresolved())
            .map(ExtractedField::field)
            .collect()
    }
    fn with_answer(self, request: &InferenceRequest, answer: Result<(InferenceResponse, bool), InferenceError>) -> Self {
        let provider = request.provider.clone();
        match answer {
            | Ok((response, cached)) => {
                let attribution = Attribution {
                    cached,
                    contract_version: response.version,
                    limits: request.limits,
                    parameters: request.parameters.clone(),
                    prompt: request.prompt.clone(),
                    provider: response.provider.clone(),
                    request_fingerprint: response.request_fingerprint.clone(),
                    response_fingerprint: Fingerprint::from_bytes(serde_json::to_vec(&response).unwrap_or_default()).to_string(),
                };
                let (fields, rejected) = response.proposals.into_iter().fold((self.fields, Vec::new()), |state, proposal| {
                    let (fields, mut rejected) = state;
                    let path = proposal.path.clone();
                    match proposal.accept() {
                        | Ok((field, texts)) => {
                            let filled = fields.into_iter().map(|entry| entry.fill(field, &texts, &attribution));
                            (filled.collect(), rejected)
                        }
                        | Err(why) => {
                            rejected.push(Rejection {
                                path,
                                reason: why.to_string(),
                            });
                            (fields, rejected)
                        }
                    }
                });
                Self {
                    fields,
                    inference: Some(InferenceOutcome {
                        error: None,
                        provider,
                        rejected,
                    }),
                    ..self
                }
            }
            | Err(why) => {
                let inference = Some(InferenceOutcome {
                    error: Some(why.to_string()),
                    provider,
                    rejected: Vec::new(),
                });
                Self { inference, ..self }
            }
        }
    }
}
impl Serialize for Extraction {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        let record = ExtractionRecord {
            data: self.data(),
            fields: &self.fields,
            inference: &self.inference,
            source: &self.source,
            unresolved: self.unresolved().into_iter().map(Field::path).collect(),
        };
        record.serialize(serializer)
    }
}
impl Field {
    /// Check values against this field's research activity schema rules.
    ///
    /// # Errors
    /// Reports the first broken rule. The message never quotes a value.
    pub fn check(self, values: &[String]) -> Result<(), Report> {
        let first = values.first().cloned().unwrap_or_default();
        let list = values.to_vec();
        let mut sections = Sections::init().build();
        let mut activity = ResearchActivity::init().build();
        match self {
            | Self::Achievement => sections.achievement = Some(list),
            | Self::Approach => sections.approach = list,
            | Self::Capabilities => sections.capabilities = Some(list),
            | Self::Challenge => sections.challenge = first,
            | Self::Impact => sections.impact = list,
            | Self::Mission => sections.mission = first,
            | Self::Subtitle => activity.subtitle = Some(first),
            | Self::Title => activity.title = first,
        }
        activity.sections = Some(sections);
        let path = self.path();
        let report = activity.validate().err().unwrap_or_default();
        let broken = report.iter().find(|issue| issue.path.starts_with(path));
        if values.iter().any(|value| value.chars().any(char::is_control)) {
            Err(eyre!("{path} contains control characters"))
        } else {
            broken.map_or(Ok(()), |issue| Err(eyre!("{path} is invalid — {}", issue.error)))
        }
    }
}
impl InferenceRequest {
    /// Identify an answer by every input that can change it.
    ///
    /// Unlike [`fingerprint`](Self::fingerprint), this ignores the retrieval
    /// time, so an unchanged page fetched again reuses its earlier answer.
    pub fn cache_key(&self) -> String {
        let source = SourceProvenance {
            retrieved_at: Timestamp::UNIX_EPOCH,
            ..self.source.clone()
        };
        Self { source, ..self.clone() }.fingerprint()
    }
}
impl Page {
    /// Return the fetched document.
    pub const fn document(&self) -> &FetchedDocument {
        &self.document
    }
    /// Return the extraction, or why the page was rejected.
    pub const fn extraction(&self) -> &Result<Extraction, Report> {
        &self.extraction
    }
    /// Split into the fetched document and its extraction.
    pub fn into_parts(self) -> (FetchedDocument, Result<Extraction, Report>) {
        (self.document, self.extraction)
    }
}
impl From<&FetchedDocument> for PageSource {
    fn from(document: &FetchedDocument) -> Self {
        Self {
            content_sha256: HEXLOWER.encode(digest(&SHA256, document.body().as_bytes()).as_ref()),
            entity_tag: document.entity_tag().map(str::to_owned),
            final_uri: document.final_uri().to_owned(),
            last_modified: document.last_modified().map(str::to_owned),
            media_type: document.media_type().to_owned(),
            redirects: document.redirects().to_vec(),
            retrieved_at: document.retrieved_at(),
            uri: document.source_uri().to_owned(),
        }
    }
}
impl Pipeline {
    fn extract(&self, document: FetchedDocument) -> Page {
        let extraction = self
            .extractor
            .extract(document.final_uri(), document.body())
            .and_then(|fields| {
                let checked = fields.iter().filter(|field| !field.values().is_empty()).try_for_each(|field| {
                    let texts = field.values().iter().map(|value| value.text().to_owned()).collect::<Vec<_>>();
                    field.request().field().check(&texts)
                });
                checked.map(|()| fields)
            })
            .map(|fields| Extraction {
                fields: fields.iter().map(ExtractedField::from).collect(),
                inference: None,
                source: PageSource::from(&document),
            })
            .map_err(|why| eyre!("{} — {why}", document.final_uri()));
        Page { document, extraction }
    }
    /// Compile every selector before any request can be made.
    ///
    /// # Errors
    /// As [`Extractor::compile`].
    pub fn new(requests: Vec<SelectorRequest>, policy: FetchPolicy) -> Result<Self, Report> {
        Extractor::compile(requests).map(|extractor| Self {
            extractor,
            fetcher: Fetcher::with_policy(policy),
        })
    }
    /// Fetch every source, then extract and check its fields, in source order.
    ///
    /// Ambiguous scalar matches and schema violations reject only their page.
    ///
    /// # Errors
    /// As [`Fetcher::fetch_all`]; a transport or policy failure rejects the whole run.
    pub async fn run(&self, sources: &[impl AsRef<str>], offline: bool) -> Result<Vec<Page>, Report> {
        self.fetcher
            .fetch_all(sources, offline)
            .await
            .map(|documents| documents.into_iter().map(|document| self.extract(document)).collect())
    }
}
impl Proposal {
    /// Release proposed text only when it passes the field's shape and schema checks.
    fn accept(self) -> Result<(Field, Vec<String>), Report> {
        let Self { path, values, .. } = self;
        path.parse::<Field>().and_then(|field| {
            values
                .into_iter()
                .map(|value: Untrusted| value.verify(|text| Ok::<_, Report>(text.split_whitespace().collect::<Vec<_>>().join(" "))))
                .collect::<Result<Vec<_>, _>>()
                .and_then(|texts| {
                    let distinct = texts.into_iter().filter(|text| !text.is_empty()).fold(Vec::new(), |mut kept, text| {
                        if !kept.contains(&text) {
                            kept.push(text);
                        }
                        kept
                    });
                    if distinct.is_empty() {
                        Err(eyre!("{path} proposal is empty"))
                    } else {
                        field.check(&distinct).map(|()| (field, distinct))
                    }
                })
        })
    }
}
/// Return a document's text without markup, scripts, or styles.
///
/// Whitespace collapses to single spaces. Nothing is executed or rendered.
fn readable_text(html: &str) -> String {
    let document = Html::parse_document(html);
    let text = document.root_element().descendants().filter_map(|node| {
        let parent = node.parent();
        let element = parent.as_ref().and_then(|parent| parent.value().as_element());
        let hidden = element.is_some_and(|element| HIDDEN_ELEMENTS.contains(&element.name()));
        node.value().as_text().filter(|_| !hidden).map(|text| text.to_string())
    });
    text.collect::<Vec<_>>().join(" ").split_whitespace().collect::<Vec<_>>().join(" ")
}
fn serialize_path<S: Serializer>(field: &Field, serializer: S) -> Result<S::Ok, S::Error> {
    serializer.serialize_str(field.path())
}

#[cfg(test)]
mod tests;
