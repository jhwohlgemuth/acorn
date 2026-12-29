//! # Research activity schema
//!
//! Module that defines the research activity schema
//!
//! ```
//! use acorn_schema::standard::rads::ResearchActivity;
//! let _: Option<ResearchActivity> = None;
//! ```
//!
//! ```compile_fail
//! use acorn_schema::research_activity::ResearchActivity;
//! ```
//!
use crate::codec::{decode_value, DocumentCodec};
use crate::enrichment::Provider;
use crate::hardware::{Resource, UnknownHardware};
use crate::infrastructure::{ComputeEnvironment, Infrastructure};
use crate::namespaces::{activity_streams, codemeta, dcat, dcterms, schema_org, DEFAULT_RAID_SCHEMA_URI, DEFAULT_ROR_SCHEMA_URI};
use crate::pid::raid::{self, Language, SpatialCoverage};
use crate::pid::{self, PersistentIdentifierParse, PID, ROR};
use crate::standard::cff::{Agent, Cff, Identifier, IdentifierType, Person};
use crate::standard::rads::output::Funding;
use crate::standard::text::Text;
#[cfg(feature = "std")]
use crate::standard::zon;
use crate::types::{deserialize_one_or_many_strings, deserialize_optional_one_or_many, deserialize_optional_one_or_many_strings};
use crate::util::constants::{DEFAULT_GRAPHIC_CAPTION, DEFAULT_GRAPHIC_HREF, MAX_LENGTH_SUBTITLE, MAX_LENGTH_TITLE};
use crate::util::constants::{
    MAX_COUNT_APPROACH, MAX_COUNT_CAPABILITIES, MAX_COUNT_IMPACT, MAX_COUNT_RESEARCH_AREAS, MAX_LENGTH_RESEARCH_FOCUS, MAX_LENGTH_SECTION_CHALLENGE,
    MAX_LENGTH_SECTION_MISSION,
};
use crate::util::constants::{MAX_LENGTH_APPROACH, MAX_LENGTH_CAPABILIY, MAX_LENGTH_IMPACT, MAX_LENGTH_RESEARCH_AREA};
use crate::validation::{Validate, ValidationReport};
#[cfg(feature = "alloc")]
use crate::vocabulary::{
    VocabularyError, VocabularyFormat, VocabularyFuzzyMode, VocabularyKind, VocabularyOptions, VocabularyReport, VocabularyResolution,
    VocabularyResolver,
};
use crate::{ClassificationLevel, ContactPoint, ImageObject, MediaObject, OneOrMany, Other, Status, Website};
use acorn_core::prelude::alloc::{format, vec, String, ToString, Vec};
use acorn_core::util::{frontmatter_and_body, LinkedData, MarkdownDecode, MarkdownSupport, MimeType, ToProse, Unstructured};
use acorn_core::validation::ValidationError;
use acorn_core::AcornResult;
use acorn_core::Diagnostic;
use acorn_macros::With;
use aspect::AspectFramework;
use bon::Builder;
pub use common::{
    ActivityContributor, ActivityDateType, ActivityOrganization, ActivityRaid, AgentIdentifier, ControlledSubject, DatedAgentRole,
    DatedOrganizationRole, RelatedResourceCategory, RightsAccess, StructuredRights, TypedActivityDate, TypedIdentifier, TypedRelatedResource,
};
use convert_case::{Case, Casing};
use core::hash::{Hash, Hasher};
use derive_more::Display;
use entry::{
    deserialize_entries, deserialize_string_or_structured, deserialize_string_or_structured_vec, serialize_entries, serialize_optional_entries,
    StringOrStructured,
};
pub use logbook::{
    ActivityEntry, GraduationCandidate, GraduationCandidates, GraduationTarget, Logbook, LogbookCategory, LogbookDiscovery, LogbookEntry,
    LogbookEntryOrigin, LogbookError, LogbookEventType, LogbookState, LogbookUpdates, ProjectHealth, ProjectRisk, ReportingWindow,
    RiskDependencyType, StatusUpdateEntry,
};
use markdown::Document;
pub use output::ResearchOutput;
#[cfg(feature = "std")]
use schemars::schema_for;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_trim::{option_string_trim, string_trim, vec_string_trim};
use serde_with::skip_serializing_none;

pub mod aspect;
pub mod common;
pub(crate) mod entry;
pub mod graph;
mod graph_rdf;
pub mod logbook;
mod markdown;
pub mod ontology;
pub mod output;
pub mod s3a;
type ValidationResult = core::result::Result<(), ValidationError>;
#[cfg(feature = "alloc")]
#[derive(Clone, Copy, Debug, Display)]
enum Vocabulary {
    #[display("keywords")]
    Keywords,
    #[display("partners")]
    Partners,
    #[display("sponsors")]
    Sponsors,
    #[display("technology")]
    Technology,
}
/// Provenance for fields contributed by one enrichment provider.
#[skip_serializing_none]
#[derive(Builder, Clone, Debug, Deserialize, JsonSchema, Serialize)]
#[builder(start_fn = init, on(String, into))]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct EnrichmentProvenance {
    /// Provider that supplied the values.
    pub provider: Provider,
    /// Provider lookup value used to obtain the values.
    pub source: Option<String>,
    /// RAD field paths populated by the provider.
    #[builder(default)]
    pub fields: Vec<String>,
}
/// Overview of research focus and areas
#[derive(Builder, Clone, Debug, Serialize, Deserialize, JsonSchema, Validate, With)]
#[builder(start_fn = init)]
#[serde(deny_unknown_fields)]
pub struct Research {
    /// Brief overview of the project or organization's research
    #[validate(length(
        min = 10,
        max = "MAX_LENGTH_RESEARCH_FOCUS",
        message = "Focus must contain between 10 and 150 characters."
    ))]
    #[builder(default = "Focus of the research".to_string())]
    #[serde(deserialize_with = "string_trim")]
    pub focus: String,
    /// Topics related to and encapsulated within the project or organization
    #[validate(
        length(min = 1, max = "MAX_COUNT_RESEARCH_AREAS"),
        each(nonempty),
        custom(function = "is_attribute_areas")
    )]
    #[builder(default = vec!["Areas of research".to_string()])]
    #[serde(deserialize_with = "vec_string_trim")]
    pub areas: Vec<String>,
}
/// # Research Activity
/// Organized, systematic research with a name and an identifier, such as a project or program
///
/// `meta`, `title` and `contact` are required. `sections` is also required once `meta.draft` is `false`.
///
/// ### Example
/// ```
/// use acorn_schema::standard::rads::ResearchActivity;
/// use acorn_schema::validation::Validate;
///
/// let record = r#"{
///     "meta": {
///         "identifier": "river-crossing-survey",
///         "keywords": ["geospatial"],
///         "rights": ["open", "CC-BY-4.0"]
///     },
///     "title": "River Crossing Survey",
///     "contact": {
///         "jobTitle": "Principal Investigator",
///         "givenName": "Jane",
///         "familyName": "Doe",
///         "email": "jane.doe@example.org",
///         "telephone": "202-555-0101",
///         "url": "https://example.org/jane-doe",
///         "organization": "Example Laboratory"
///     }
/// }"#;
/// let activity: ResearchActivity = eserde::json::from_str(record).expect("research activity");
/// assert!(activity.validate().is_ok());
/// assert!(activity.meta.draft, "records are drafts unless they say otherwise");
/// ```
#[skip_serializing_none]
#[derive(Builder, Clone, Debug, Display, eserde::Deserialize, Serialize, JsonSchema, Validate, With)]
#[builder(start_fn = init)]
#[display("Research Activity ({title})")]
#[serde(deny_unknown_fields)]
#[validate(schema(function = "ResearchActivity::is_valid", skip_on_field_errors = false))]
pub struct ResearchActivity {
    /// JSON-LD context that maps each field to a published vocabulary term
    ///
    /// ACORN adds this when it exports linked data. You can leave it out. See <https://www.w3.org/TR/json-ld11/#the-context>.
    #[serde(rename = "@context", default)]
    #[eserde(compat)]
    #[with(skip)]
    pub context: Option<ResearchActivityContext>,
    /// JSON-LD type of the record
    ///
    /// You can leave this out. ACORN drops it when it adds a `@context`. See <https://www.w3.org/TR/json-ld11/#specifying-the-type>.
    #[serde(rename = "@type", default)]
    pub research_activity_type: Option<String>,
    /// Identifiers, dates, people, rights and other facts about the activity
    ///
    /// ### Example
    /// `"meta": {"identifier": "river-crossing-survey", "status": "active", "keywords": ["geospatial"]}`
    #[validate(nested)]
    #[builder(default)]
    pub meta: ResearchActivityMetadata,
    /// Technology profile (ASPECT): the data, computation and algorithms that the activity uses, and how mature, portable and autonomous they are
    ///
    /// ### Example
    /// ```json
    /// "aspect": {
    ///     "data": [{"Real": {"modality": "text", "license": "CC-BY-4.0", "availability": 1, "quality": "Bronze"}}],
    ///     "portability": "Source",
    ///     "motivity": "Perceptive",
    ///     "autonomy": "Manual",
    ///     "maturity": 3
    /// }
    /// ```
    #[eserde(compat)]
    #[validate(nested)]
    #[serde(default)]
    pub aspect: Option<AspectFramework>,
    /// Name of the activity, from 4 to 45 characters
    ///
    /// ### Example
    /// `"title": "River Crossing Survey"`
    #[validate(length(min = 4, max = "MAX_LENGTH_TITLE"))]
    #[builder(default = "Research Activity Title".to_string())]
    #[serde(deserialize_with = "string_trim")]
    pub title: String,
    /// Short phrase that adds to the title, up to 75 characters
    ///
    /// ### Example
    /// `"subtitle": "Mapping safe routes through a flood plain"`
    #[validate(length(max = "MAX_LENGTH_SUBTITLE", message = "Subtitle is too long, reduce the length below 75 characters."))]
    #[serde(default, deserialize_with = "option_string_trim")]
    pub subtitle: Option<String>,
    /// Prose that explains the activity: its mission, challenge, approach, impact and research focus
    ///
    /// Required unless `meta.draft` is `true`.
    ///
    /// ### Example
    /// ```json
    /// "sections": {
    ///     "mission": "Map safe river crossings for field crews.",
    ///     "challenge": "Seasonal floods move the river bed, so older maps are unreliable.",
    ///     "approach": ["Measure river depth at five candidate crossings"],
    ///     "impact": ["Field crews choose a safe route before they travel"],
    ///     "research": {"focus": "River hydrology and routing", "areas": ["Hydrology"]}
    /// }
    /// ```
    #[validate(nested)]
    #[eserde(compat)]
    #[serde(default)]
    pub sections: Option<Sections>,
    /// Person to ask about the activity
    ///
    /// List everyone who worked on it in `meta.contributors`.
    ///
    /// ### Example
    /// ```json
    /// "contact": {
    ///     "jobTitle": "Principal Investigator",
    ///     "givenName": "Jane",
    ///     "familyName": "Doe",
    ///     "identifier": "https://orcid.org/0000-0002-1825-0097",
    ///     "email": "jane.doe@example.org",
    ///     "telephone": "202-555-0101",
    ///     "url": "https://example.org/jane-doe",
    ///     "organization": "Example Laboratory"
    /// }
    /// ```
    #[validate(nested)]
    #[builder(default)]
    #[eserde(compat)]
    pub contact: ContactPoint,
    /// Information that has no field of its own, as text or grouped into managers, programs and presentation notes
    ///
    /// ### Examples
    /// - Simple: `"notes": "Field work pauses during the spring floods."`
    /// - Detailed: `"notes": {"managers": ["Jane Doe"], "programs": ["Example Program"], "presentation": "Mention the flood season."}`
    #[eserde(compat)]
    #[serde(default)]
    pub notes: Option<Other>,
    /// Dated developments and status updates, in the order in which they were written
    ///
    /// Each entry's `projectId` must match `meta.identifier`. Adding an entry leaves the activity's own dates (`meta.typedDates`) and `meta.status` as they are.
    ///
    /// ### Example
    /// ```json
    /// "logbook": {
    ///     "entries": [
    ///         {
    ///             "identifier": "river-crossing-survey-1",
    ///             "projectId": "river-crossing-survey",
    ///             "timestamp": "2025-09-17T15:00:00Z",
    ///             "category": "research",
    ///             "state": "completed",
    ///             "summary": "Measured river depth at the five candidate crossings."
    ///         }
    ///     ]
    /// }
    /// ```
    #[validate(nested)]
    #[eserde(compat)]
    #[serde(default)]
    pub logbook: Option<Logbook>,
}
/// Linked data (e.g., JSON-LD) context for research activity
///
/// See <https://www.w3.org/TR/json-ld11/#the-context> for more information
#[derive(Builder, Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[builder(start_fn = init, on(String, into))]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct ResearchActivityContext {
    /// Associated metadata
    pub meta: String,
    /// Research activity title
    pub title: String,
    /// Research activity subtitle
    pub subtitle: String,
    /// Research activity sections of prose
    pub sections: String,
    /// Research activity contact point
    pub contact: String,
    /// Research activity notes
    pub notes: String,
    /// Time-coded research developments represented as an ActivityStreams ordered collection.
    #[serde(default = "default_logbook_context")]
    pub logbook: String,
}
/// ## Research Activity Metadata
/// Identifiers, dates, people, rights and other facts about a research activity
///
/// Only `identifier` is required. Most fields that hold a list also accept a single value. Where the examples show a simple and a detailed form, either one works, and most lists can mix them.
///
/// ### Example
/// ```
/// use acorn_schema::standard::rads::ResearchActivityMetadata;
///
/// let metadata: ResearchActivityMetadata = eserde::json::from_str(
///     r#"{
///         "identifier": "river-crossing-survey",
///         "draft": false,
///         "pid": "10.5281/zenodo.1234",
///         "keywords": ["geospatial", {"subject": "hydrology", "subjectScheme": "ANZSRC"}],
///         "infrastructure": ["CPU"]
///     }"#,
/// )
/// .expect("metadata");
/// assert_eq!(metadata.pid.len(), 1);
/// assert_eq!(metadata.keywords.len(), 2);
/// ```
#[skip_serializing_none]
#[derive(Builder, Clone, Debug, Serialize, eserde::Deserialize, JsonSchema, Validate, With)]
#[builder(start_fn = init)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct ResearchActivityMetadata {
    /// JSON-LD context that maps each metadata field to a published vocabulary term
    ///
    /// ACORN adds this when it exports linked data. You can leave it out. See <https://www.w3.org/TR/json-ld11/#the-context>.
    #[serde(rename = "@context", default)]
    #[eserde(compat)]
    #[with(skip)]
    pub context: Option<ResearchActivityMetadataContext>,
    /// JSON-LD type of the metadata
    ///
    /// You can leave this out. ACORN drops it when it adds a `@context`. See <https://www.w3.org/TR/json-ld11/#specifying-the-type>.
    #[serde(rename = "@type", default)]
    pub metadata_type: Option<String>,
    /// Highest U.S. national security classification of the information in the record: `unclassified`, `confidential`, `secret` or `topsecret`
    ///
    /// A record without it is treated as unclassified. No logbook entry may have a higher level.
    ///
    /// ### Example
    /// `"classification": "unclassified"`
    #[eserde(compat)]
    #[serde(default)]
    pub classification: Option<ClassificationLevel>,
    /// Whether the record is kept for reference only (default: `false`)
    ///
    /// <div class="warning">Public artifacts, such as <a href="https://research.ornl.gov">the ORNL research activity index</a>, typically leave out archived records</div>
    ///
    /// ### Example
    /// `"archive": true`
    #[builder(default = false)]
    #[serde(default)]
    #[schemars(default)]
    pub archive: bool,
    /// Whether the record is still being written (default: `true`)
    ///
    /// To publish the record, set this to `false` and fill in `sections`.
    ///
    /// <div class="warning">Public artifacts, such as <a href="https://research.ornl.gov">the ORNL research activity index</a>, typically leave out drafts</div>
    ///
    /// ### Example
    /// `"draft": false`
    #[builder(default = true)]
    #[serde(default = "default_draft")]
    #[schemars(default = "default_draft")]
    pub draft: bool,
    /// Stage of the activity: `active` (default), `paused`, `completed` or `canceled`
    ///
    /// Use `draft` and `archive` to describe the record itself.
    ///
    /// ### Example
    /// `"status": "paused"`
    #[builder(default = Status::Active)]
    #[serde(default)]
    #[eserde(compat)]
    pub status: Status,
    /// Short name that identifies the activity within ACORN, written in [kebab-case](https://developer.mozilla.org/en-US/docs/Glossary/Kebab_case)
    ///
    /// Logbook entries use it to name the activity they belong to. Put registered identifiers, such as a [DOI](https://www.doi.org/), in [`pid`](#structfield-pid).
    ///
    /// ### Example
    /// `"identifier": "river-crossing-survey"`
    #[validate(kebabcase)]
    #[builder(default = "some-research-project".to_string())]
    #[serde(alias = "id", rename = "identifier", deserialize_with = "string_trim")]
    pub identifier: String,
    /// Persistent identifiers of the activity itself, such as a DOI or Handle
    ///
    /// ACORN recognizes common types from the value alone: `ARK`, `arXiv`, `DOI`, `Handle`, `ISBN`, `ISNI`, `ORCID`, `Patent`, `PIDINST`, `RAiD`, `ROR`, `RRID`, `SWHID`, `URN`, and `URL`.
    /// For an unrecognized identifier type, use the structured form and set `scheme` to name the identifier system explicitly (for example, `{"value": "example:123", "scheme": "Example"}`).
    /// This prevents ACORN from guessing the identifier's type.
    /// The activity's RAiD goes in `raid`, and the works it produced go in `outputs`.
    ///
    /// ### Examples
    /// - Simple: `"pid": ["10.5281/zenodo.1234"]`
    /// - Detailed: `"pid": [{"value": "10013/epic.10033", "scheme": "Handle"}]`
    #[builder(default, with = FromIterator::from_iter)]
    #[validate(nested, custom(function = "is_attribute_pid_list"))]
    #[serde(
        default,
        deserialize_with = "deserialize_entries",
        serialize_with = "serialize_entries",
        skip_serializing_if = "Vec::is_empty"
    )]
    #[schemars(with = "Option<OneOrMany<StringOrStructured<TypedIdentifier>>>")]
    pub pid: Vec<TypedIdentifier>,
    /// Research Activity Identifier (RAiD) of this activity
    ///
    /// The identifier alone is enough unless you export to RAiD, which also needs the owner, agency, license and version. Put the RAiDs of other activities in `related`.
    ///
    /// ### Examples
    /// - Simple: `"raid": "https://raid.org/10.83962/fb5be317"`
    /// - Detailed:
    ///   ```json
    ///   "raid": {
    ///       "id": "https://raid.org/10.83962/fb5be317",
    ///       "owner": {"id": "https://ror.org/01qz5mb56", "servicePoint": 20000003},
    ///       "registrationAgency": {"id": "https://ror.org/038sjwq14"},
    ///       "raidAgencyUrl": "https://raid.org/",
    ///       "license": "CC0-1.0",
    ///       "version": 1
    ///   }
    ///   ```
    #[builder(into)]
    #[validate(nested)]
    #[serde(default, deserialize_with = "deserialize_string_or_structured")]
    #[schemars(with = "Option<StringOrStructured<raid::MetadataIdentifier>>")]
    pub raid: Option<ActivityRaid>,
    /// Publications, datasets, software and other products of the activity
    ///
    /// Each one needs a `title` and a `keywords` list, which may be empty.
    ///
    /// ### Examples
    /// - Simple: `"outputs": [{"title": "River Depth Measurements", "keywords": []}]`
    /// - Detailed: `"outputs": [{"title": "River Depth Measurements", "type": "dataset", "doi": "10.5281/zenodo.1234", "publicationYear": 2026, "keywords": ["hydrology"]}]`
    #[builder(into)]
    #[validate(nested)]
    #[serde(default, deserialize_with = "deserialize_optional_one_or_many")]
    pub outputs: Option<OneOrMany<ResearchOutput>>,
    /// Images and videos that illustrate the activity
    ///
    /// Exports such as slides and web pages show the first image. An image needs a `caption` of up to 100 characters, and a video needs a `description`.
    ///
    /// ### Examples
    /// - Image: `"media": [{"caption": "Survey crew at the river", "contentUrl": "./crew.png"}]`
    /// - Video: `"media": [{"description": "Flight over the river", "contentUrl": "https://example.org/flight.mp4"}]`
    #[builder(into)]
    #[validate(nested)]
    #[serde(alias = "graphics")]
    #[serde(default, deserialize_with = "deserialize_optional_one_or_many")]
    pub media: Option<OneOrMany<MediaObject>>,
    /// Web pages about the activity, each with a `description` that can serve as link text
    ///
    /// ### Example
    /// `"websites": [{"description": "Project home page", "url": "https://example.org"}]`
    #[builder(into)]
    #[validate(nested)]
    #[serde(default, deserialize_with = "deserialize_optional_one_or_many")]
    pub websites: Option<OneOrMany<Website>>,
    /// Topics of the activity, as text or with the scheme and URIs that identify each term
    ///
    /// Use keywords for subject topics.
    /// Use `technology` for software and `infrastructure` for hardware and compute environments.
    /// Keywords map to RAiD subjects and DataCite subjects when the activity is exported.
    ///
    /// ### Examples
    /// - Simple: `"keywords": ["machine learning"]`
    /// - Detailed: `"keywords": [{"subject": "machine learning", "subjectScheme": "ANZSRC", "valueUri": "https://linked.data.gov.au/def/anzsrc-for/2020/4611"}]`
    #[builder(default)]
    #[validate(nested)]
    #[serde(
        default,
        deserialize_with = "deserialize_entries",
        serialize_with = "serialize_entries",
        skip_serializing_if = "Vec::is_empty"
    )]
    #[schemars(with = "Option<OneOrMany<StringOrStructured<ControlledSubject>>>")]
    pub keywords: Vec<ControlledSubject>,
    /// Programming languages, software and other digital tools that the activity uses
    ///
    /// Prefer names from the [full list of technologies](https://code.ornl.gov/research-enablement/acorn/-/blob/main/crates/acorn-schema/assets/constants/technology.csv). Use `keywords` for subject topics and `infrastructure` for hardware and compute environments.
    ///
    /// ### Example
    /// `"technology": ["Rust", "Polars", "GDAL"]`
    #[builder(default = Vec::<String>::new())]
    #[serde(default, deserialize_with = "deserialize_one_or_many_strings", skip_serializing_if = "Vec::is_empty")]
    #[schemars(with = "Option<OneOrMany<String>>")]
    pub technology: Vec<String>,
    /// Hardware that the activity needs, and the compute environments where it ran
    ///
    /// Use `keywords` for subject topics and `technology` for software. Reserve infrastructure for hardware and compute environments.
    ///
    /// List the minimum. If training cannot run on a CPU alone, for example, list the GPU and leave out the CPU.
    ///
    /// ### Examples
    /// - Simple: `"infrastructure": ["GPU"]`
    /// - Detailed: `"infrastructure": [{"GPU": {"architecture": "Ampere", "backend": "Cuda", "count": 4}}, {"CPU": {"cores": 16, "memory": "64GB"}}]`
    /// - With environments:
    ///   ```json
    ///   "infrastructure": {
    ///       "requires": ["CPU"],
    ///       "environments": [
    ///           {
    ///               "identifier": "river-model-environment",
    ///               "name": "River modeling cluster",
    ///               "platforms": [
    ///                   {
    ///                       "identifier": "river-model-platform",
    ///                       "name": "River modeling cluster",
    ///                       "resources": [{"CPU": {"cores": 64, "memory": "1TB"}}]
    ///                   }
    ///               ]
    ///           }
    ///       ]
    ///   }
    ///   ```
    #[builder(into)]
    #[validate(nested)]
    #[eserde(compat)]
    #[serde(default)]
    pub infrastructure: Option<Infrastructure>,
    /// People who worked on the activity, with their identifiers, affiliations and dated roles
    ///
    /// `contact` names the one person to ask about the activity. RAiD exports include only the people who have an ORCID or ISNI.
    ///
    /// ### Examples
    /// - Simple: `"contributors": ["Doe, Jane"]`
    /// - Detailed:
    ///   ```json
    ///   "contributors": [
    ///       {
    ///           "name": "Doe, Jane",
    ///           "identifiers": [{"value": "https://orcid.org/0000-0002-1825-0097", "scheme": "ORCID"}],
    ///           "affiliations": [{"value": "https://ror.org/01qz5mb56", "scheme": "ROR"}],
    ///           "roles": [
    ///               {
    ///                   "agent": {"value": "https://orcid.org/0000-0002-1825-0097", "scheme": "ORCID"},
    ///                   "role": "Principal Investigator",
    ///                   "startDate": "2024-01-15T10:00:00Z",
    ///                   "leader": true
    ///               }
    ///           ]
    ///       }
    ///   ]
    ///   ```
    #[builder(into)]
    #[validate(nested)]
    #[serde(default, deserialize_with = "deserialize_string_or_structured_vec")]
    #[schemars(with = "Option<OneOrMany<StringOrStructured<ActivityContributor>>>")]
    pub contributors: Option<OneOrMany<ActivityContributor>>,
    /// Organizations that pay for the activity, with their awards
    ///
    /// `sponsors` is an older name for this field.
    ///
    /// ### Examples
    /// - Simple: `"funders": ["U.S. Department of Energy"]`
    /// - Detailed: `"funders": [{"name": "U.S. Department of Energy", "ror": "https://ror.org/01bj3aw27", "awards": [{"identifier": "AWARD-1"}]}]`
    #[builder(into)]
    #[validate(nested)]
    #[serde(alias = "sponsors", default, deserialize_with = "deserialize_string_or_structured_vec")]
    #[schemars(with = "Option<OneOrMany<StringOrStructured<Funding>>>")]
    pub funders: Option<OneOrMany<Funding>>,
    /// Names of organizations that work with the activity
    ///
    /// Prefer names from the [full list of partners](https://code.ornl.gov/research-enablement/acorn/-/blob/main/crates/acorn-schema/assets/constants/partners.csv). Use `organizations` to add identifiers or roles, and `funders` for those that pay for the work.
    ///
    /// ### Example
    /// `"partners": ["Los Alamos National Laboratory", "University of Tennessee"]`
    #[builder(into)]
    #[serde(default, deserialize_with = "deserialize_optional_one_or_many_strings")]
    pub partners: Option<OneOrMany<String>>,
    /// Organizations that take part in the activity, with their type, identifiers and dated roles
    ///
    /// A ROR address on its own also works and is kept as the identifier. Use `partners` when only a name matters, and `funders` for those that pay for the work.
    ///
    /// ### Examples
    /// - Simple: `"organizations": ["Oak Ridge National Laboratory"]`
    /// - Detailed:
    ///   ```json
    ///   "organizations": [
    ///       {
    ///           "name": "Oak Ridge National Laboratory",
    ///           "type": "ffrdc",
    ///           "identifiers": [{"value": "https://ror.org/01qz5mb56", "scheme": "ROR"}]
    ///       }
    ///   ]
    ///   ```
    #[builder(into)]
    #[validate(nested)]
    #[serde(
        default,
        deserialize_with = "deserialize_string_or_structured_vec",
        serialize_with = "serialize_optional_entries"
    )]
    #[schemars(with = "Option<OneOrMany<StringOrStructured<ActivityOrganization>>>")]
    pub organizations: Option<OneOrMany<ActivityOrganization>>,
    /// Places that the activity studies, one entry for each
    ///
    /// Leave out where its organizations are based.
    ///
    /// ### Examples
    /// - Simple: `"spatial": ["US-TN"]`
    /// - Detailed: `"spatial": [{"id": "US-TN", "place": [{"text": "Oak Ridge"}]}]`
    #[builder(into)]
    #[validate(nested)]
    #[serde(
        default,
        deserialize_with = "deserialize_string_or_structured_vec",
        serialize_with = "serialize_optional_entries"
    )]
    #[schemars(with = "Option<OneOrMany<StringOrStructured<SpatialCoverage>>>")]
    pub spatial: Option<OneOrMany<SpatialCoverage>>,
    /// Dates of the activity, each with a type such as `StartDate`, `EndDate` or `Issued`
    ///
    /// `dates` is a shorter name for this field. Each `date` is a timestamp with a time zone. Use `logbook` for developments along the way.
    ///
    /// ### Example
    /// `"dates": [{"dateType": "StartDate", "date": "2024-01-15T10:00:00Z"}]`
    #[builder(into)]
    #[validate(nested)]
    #[serde(alias = "dates")]
    #[serde(default, deserialize_with = "deserialize_optional_one_or_many")]
    pub typed_dates: Option<OneOrMany<TypedActivityDate>>,
    /// Other activities and works that this one builds on, cites or otherwise relates to
    ///
    /// Use the detailed form to say how it relates, because plain text only names it. The activity's own products go in `outputs`.
    ///
    /// ### Examples
    /// - Simple: `"related": ["river-flood-forecast"]`
    /// - Detailed: `"related": [{"identifier": {"value": "10.1038/nature12373", "scheme": "DOI"}, "relationType": "References"}]`
    #[builder(into)]
    #[validate(nested)]
    #[serde(
        default,
        deserialize_with = "deserialize_string_or_structured_vec",
        serialize_with = "serialize_optional_entries"
    )]
    #[schemars(with = "Option<OneOrMany<StringOrStructured<TypedRelatedResource>>>")]
    pub related: Option<OneOrMany<TypedRelatedResource>>,
    /// Languages of the activity, as three-letter ISO 639-3 codes
    ///
    /// ### Examples
    /// - Simple: `"languages": ["eng"]`
    /// - Detailed: `"languages": [{"id": "eng", "schemaUri": "https://iso639-3.sil.org/code/eng"}]`
    #[builder(into)]
    #[validate(nested)]
    #[serde(default, deserialize_with = "deserialize_string_or_structured_vec")]
    #[schemars(with = "Option<OneOrMany<StringOrStructured<Language>>>")]
    pub languages: Option<OneOrMany<Language>>,
    /// Licenses, rights statements and at most one access condition
    ///
    /// ACORN reads text as an access condition when it is `open` or `embargoed`, as a license ID when it is any other single word, and as a rights statement otherwise. An embargo must say when it ends, so it needs the detailed form.
    ///
    /// ### Examples
    /// - Simple: `"rights": ["open", "CC-BY-4.0", "Copyright Example Organization"]`
    /// - Detailed: `"rights": [{"rightsIdentifier": "MIT OR Apache-2.0"}, {"rights": "Under review", "access": "embargoed", "embargoExpiry": "2027-06-30"}]`
    #[builder(into)]
    #[validate(nested)]
    #[serde(
        default,
        deserialize_with = "deserialize_string_or_structured_vec",
        serialize_with = "serialize_optional_entries"
    )]
    #[schemars(with = "Option<OneOrMany<StringOrStructured<StructuredRights>>>")]
    pub rights: Option<OneOrMany<StructuredRights>>,
    /// Fields that outside services filled in, and the service that supplied each one
    ///
    /// ACORN adds this when it looks up metadata, so you can tell looked-up values from your own.
    ///
    /// ### Example
    /// `"enrichment": [{"provider": "orcid", "source": "0000-0002-1825-0097", "fields": ["meta.contributors"]}]`
    #[builder(into)]
    #[serde(default, deserialize_with = "deserialize_optional_one_or_many")]
    pub enrichment: Option<OneOrMany<EnrichmentProvenance>>,
}
/// Linked data (e.g., JSON-LD) context for metadata.
///
/// See <https://www.w3.org/TR/json-ld11/#the-context> for more information
#[derive(Builder, Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[builder(start_fn = init, on(String, into))]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct ResearchActivityMetadataContext {
    /// Classification level
    pub classification: String,
    /// Archive status
    pub archive: String,
    /// Draft status
    pub draft: String,
    /// Research activity status
    pub status: String,
    /// Local CURIE research activity identifier
    pub identifier: String,
    /// Persistent identifiers of the activity
    #[serde(default = "default_pid_context")]
    pub pid: String,
    /// Structured research outputs.
    #[serde(default = "default_outputs_context")]
    pub outputs: String,
    /// Research Activity Identifier
    pub raid: String,
    /// Images, videos, and other media
    pub media: String,
    /// Websites
    pub websites: String,
    /// Keywords
    pub keywords: String,
    /// Software, programmings languages, and digital resources used by research activity
    pub technology: String,
    /// Partners
    pub partners: String,
    /// Hardware requirements and compute environments
    #[serde(default = "default_infrastructure_context")]
    pub infrastructure: String,
    /// Structured activity dates
    #[serde(default = "default_typed_dates_context")]
    pub typed_dates: String,
    /// Structured contributors
    #[serde(default = "default_contributors_context")]
    pub contributors: String,
    /// Structured organizations
    #[serde(default = "default_organizations_context")]
    pub organizations: String,
    /// Activity-level funders
    #[serde(alias = "sponsors", default = "default_funders_context")]
    pub funders: String,
    /// Typed related resources
    #[serde(default = "default_related_context")]
    pub related: String,
    /// Languages (`raid:Language`)
    #[serde(default = "default_languages_context")]
    pub languages: String,
    /// Spatial coverage
    #[serde(default = "default_spatial_context")]
    pub spatial: String,
    /// Structured rights
    #[serde(default = "default_rights_context")]
    pub rights: String,
}
/// Research activity prose components that describe the activity using natural language
#[skip_serializing_none]
#[derive(Builder, Clone, Debug, Serialize, Deserialize, JsonSchema, Validate, With)]
#[builder(start_fn = init)]
#[serde(deny_unknown_fields)]
pub struct Sections {
    /// The reason for the research or research organization to exist
    /// ### Example
    /// > "Develop the first atomic bombs in the world to assist the Allied forces and bring an end to WWII"
    #[validate(length(
        min = 10,
        max = "MAX_LENGTH_SECTION_MISSION",
        message = "Mission must contain between 10 and 250 characters."
    ))]
    #[builder(default = "Purpose of the research".to_string())]
    #[serde(alias = "introduction", deserialize_with = "string_trim")]
    pub mission: String,
    /// A problem or situation within a research field requiring scientific effort, resources, and/or innovation to overcome
    /// ### Example
    /// > "During WWII, there was a fear that Germany was researching and developing nuclear weapons, giving them a decisive advantage over Allied forces, including the United States, Great Britain, and Canada."
    #[validate(length(
        min = 10,
        max = "MAX_LENGTH_SECTION_CHALLENGE",
        message = "Challenge must contain between 10 and 500 characters."
    ))]
    #[builder(default = "Reason for the research".to_string())]
    #[serde(deserialize_with = "string_trim")]
    pub challenge: String,
    /// The plan, resources and actions taken to perform the research in a given project or organization
    /// ### Examples
    /// - "Production across four different sites in the United States, each with a different focus, for security and safety purposes"
    /// - "Research into new fields including nuclear fission, isotope separation methods, uranium enrichment, plutonium development, and weapons design"
    /// - "Military coordination for project construction and security management as well as defense communications to national leaders"
    #[validate(
        length(min = 1, max = "MAX_COUNT_APPROACH", message = "Provide between 1 and 6 approach statements"),
        each(nonempty),
        custom(function = "is_attribute_approach")
    )]
    #[builder(default = vec!["List of actions taken to perform the research".to_string()])]
    #[serde(deserialize_with = "vec_string_trim")]
    pub approach: Vec<String>,
    /// Tangible effects the research approach has on areas outside academia, such as industry, society, the surrounding environment, or culture
    /// ### Examples
    /// - "Development of the world's first atomic weapons"
    /// - "Introduction of the nuclear age, including advancements in nuclear science, engineering and a new source of energy"
    /// - "The end of WWII, along with many ethical and moral considerations related to use of atomic weapons"
    #[validate(length(min = 1, max = "MAX_COUNT_IMPACT"), each(nonempty), custom(function = "is_attribute_impact"))]
    #[builder(default = vec!["List of tangible proof that validates the research approach".to_string()])]
    #[serde(alias = "outcomes", deserialize_with = "vec_string_trim")]
    pub impact: Vec<String>,
    /// Notable recognition or awards given to the research team, organization, or research products
    /// ### Examples
    /// - "At least six Nobel Prizes awarded to Manhattan Project researchers in the years following the end of the project"
    /// - "Creation of the Atomic Energy Commission in 1946, later becoming the Department of Energy and Nuclear Regulatory Commission"
    #[validate(length(min = 1, max = 4, message = "Provide between 1 and 4 achievements"), each(nonempty))]
    pub achievement: Option<Vec<String>>,
    /// Expertise as applied to technology in a given mission space
    /// ### Examples
    /// - "Gaseous diffusion and electromagnetic separation to create fissionable materials"
    /// - "Mechanisms for achieving supercritical mass for nuclear detonation"
    /// - "Nuclear reactor development, which paved the way for nuclear power"
    /// - "Radiochemistry for nuclear detonation analysis and advanced medical research with radioisotopes"
    /// - "Large-scale multidisciplinary scientific collaboration"
    #[validate(
        length(min = 1, max = "MAX_COUNT_CAPABILITIES"),
        each(nonempty),
        custom(function = "is_attribute_capabilities")
    )]
    pub capabilities: Option<Vec<String>>,
    /// Overview of research focus and areas
    /// ### Example Focus
    /// > "Developing fissionable materials for nuclear reactions to develop the world's first atomic weapons"
    /// ### Example Areas
    /// - "Nuclear fission"
    /// - "Radiochemistry"
    /// - "Uranium enrichment"
    /// - "Electromagnetic separation"
    /// - "Weapon design"
    #[validate(nested)]
    #[builder(default = Research::init().build())]
    pub research: Research,
}
impl From<String> for ActivityContributor {
    fn from(value: String) -> Self {
        Self::init().name(value.trim().to_string()).build()
    }
}
impl From<String> for ActivityOrganization {
    fn from(value: String) -> Self {
        let name = value.trim().to_string();
        let ror = name.starts_with(DEFAULT_ROR_SCHEMA_URI) && ROR::is_valid(&name);
        let ror = ror.then(|| TypedIdentifier::init().value(name.clone()).scheme("ROR").build());
        Self::init().name(name).identifiers(ror.into_iter().collect()).build()
    }
}
impl From<&ResearchActivity> for Cff {
    fn from(rad: &ResearchActivity) -> Self {
        let sections = rad.sections.clone();
        let contact = rad.contact.clone();
        let meta = rad.meta.clone();
        let title = rad.title.clone();
        let ContactPoint {
            given_name,
            family_name,
            identifier: orcid,
            email,
            organization,
            affiliation,
            ..
        } = contact;
        let person_affiliation = affiliation.or(if organization.is_empty() { None } else { Some(organization) });
        let person = Agent::Person(Person {
            given_names: Some(given_name),
            family_names: Some(family_name),
            orcid,
            email: Some(email),
            affiliation: person_affiliation,
            address: None,
            alias: None,
            city: None,
            country: None,
            fax: None,
            name_particle: None,
            name_suffix: None,
            postal_code: None,
            region: None,
            tel: None,
            website: None,
        });
        let topics = meta.topics();
        let keywords = (!topics.is_empty()).then_some(topics);
        let pids = meta.identifiers();
        let dois = pids.iter().filter(|(_, pid, _)| pid.kind.is_doi()).collect::<Vec<_>>();
        let doi = if let [(_, doi, _)] = dois.as_slice() {
            Some(doi.value.clone())
        } else {
            None
        };
        let identifiers = pids.iter().filter(|(_, pid, _)| doi.is_none() || !pid.kind.is_doi());
        let identifiers = identifiers
            .map(|(index, pid, _)| {
                let scheme = meta.pid.get(*index).and_then(|authored| authored.scheme.as_deref());
                let (kind, description) = match pid.kind {
                    | PID::DOI => (IdentifierType::Doi, None),
                    | PID::SWHID => (IdentifierType::Swh, None),
                    | PID::URL => (IdentifierType::Url, None),
                    | PID::Unknown => (IdentifierType::Other, scheme.map(|scheme| format!("{scheme} identifier"))),
                    | _ => (IdentifierType::Other, Some(format!("{} identifier", pid.kind.label()))),
                };
                let value = pid.value.clone();
                Identifier { description, kind, value }
            })
            .collect::<Vec<_>>();
        let identifiers = (!identifiers.is_empty()).then_some(identifiers);
        Cff {
            abstract_text: sections.map(|sections| sections.mission),
            authors: vec![person.clone()],
            contact: Some(vec![person]),
            keywords,
            doi,
            identifiers,
            title,
            ..Cff::default()
        }
    }
}
impl From<ResearchActivity> for Cff {
    fn from(rad: ResearchActivity) -> Self {
        Cff::from(&rad)
    }
}
impl From<String> for ControlledSubject {
    fn from(value: String) -> Self {
        Self::init().subject(value.trim().to_string()).build()
    }
}
impl From<String> for Funding {
    fn from(value: String) -> Self {
        Self::init().name(value.trim().to_string()).build()
    }
}
impl From<String> for Language {
    fn from(value: String) -> Self {
        Self::init().id(value.trim().to_string()).build()
    }
}
impl MarkdownSupport for Research {
    fn to_markdown(&self) -> String {
        let Research { focus, areas } = self;
        let focus = focus.to_markdown_text();
        let areas = areas.iter().map(MarkdownSupport::to_markdown_text).collect::<Vec<_>>();
        format!(
            r#"
## Focus
{focus}

## Areas{}"#,
            areas.to_markdown(),
        )
    }
}
impl Default for ResearchActivity {
    fn default() -> Self {
        ResearchActivity::init().build()
    }
}
impl Hash for ResearchActivity {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.meta.identifier.hash(state);
    }
}
impl LinkedData for ResearchActivity {
    fn with_context(&self) -> Self {
        Self {
            context: Some(ResearchActivityContext::default()),
            research_activity_type: None,
            meta: self.meta.with_context(),
            contact: self.contact.with_context(),
            ..self.clone().copy()
        }
    }
}
impl MarkdownDecode for ResearchActivity {
    fn from_markdown(content: &str) -> Result<Self, String> {
        Document::try_from(content).and_then(Self::try_from).map_err(|why| why.to_string())
    }
}
impl MarkdownSupport for ResearchActivity {
    fn to_markdown(&self) -> String {
        Document::from(self).to_markdown()
    }
}
impl ResearchActivity {
    /// Return the first non-empty authored image URL, passing over [saved diagram drawings](ImageObject::is_saved_drawing).
    pub fn authored_image_url(&self) -> Option<String> {
        self.meta.media.as_ref().and_then(|values| {
            let images = values.iter().filter_map(|value| match value {
                | MediaObject::Image(image) if !image.is_saved_drawing() => image.content_url.as_deref(),
                | _ => None,
            });
            images.map(str::trim).find(|url| !url.is_empty()).map(ToString::to_string)
        })
    }
    /// Paths of organization types that say more than the default, which RAiD and DataCite have no field for.
    pub(crate) fn specific_organization_types(&self) -> impl Iterator<Item = String> + '_ {
        let organizations = self.meta.organizations.iter().flat_map(OneOrMany::iter).enumerate();
        organizations
            .filter(|(_, organization)| !organization.organization_type.is_organization())
            .map(|(index, _)| format!("meta.organizations[{index}].type"))
    }
    /// Paths of licenses and statements in `rights` that RAiD, which stores only the access condition, has no field for.
    pub(crate) fn unrepresented_rights(&self) -> impl Iterator<Item = String> + '_ {
        let access = self.meta.access().map(|(index, _)| index);
        let rights = self.meta.rights.iter().flat_map(OneOrMany::iter).enumerate();
        rights.flat_map(move |(index, rights)| {
            let fields = [
                rights.rights.as_ref().filter(|_| access != Some(index)).map(|_| "rights"),
                rights.rights_uri.as_ref().map(|_| "rightsUri"),
                rights.rights_identifier.as_ref().map(|_| "rightsIdentifier"),
                rights.rights_identifier_scheme.as_ref().map(|_| "rightsIdentifierScheme"),
                rights.scheme_uri.as_ref().map(|_| "schemeUri"),
            ];
            fields.into_iter().flatten().map(move |field| format!("meta.rights[{index}].{field}"))
        })
    }
    fn is_valid(&self, _context: &()) -> Result<(), ValidationReport> {
        let activity_classification = self.meta.classification.clone().unwrap_or_default();
        let classification_error = self
            .logbook
            .as_ref()
            .into_iter()
            .flat_map(|logbook| &logbook.entries)
            .enumerate()
            .find(|(_, entry)| {
                entry
                    .activity()
                    .and_then(|entry| entry.classification.as_ref())
                    .is_some_and(|classification| classification > &activity_classification)
            })
            .map(|(index, entry)| {
                let mut error = ValidationError::new("logbook_classification")
                    .with_message("Research activity classification must equal or exceed every logbook entry classification");
                error.add_param("activityClassification".into(), &activity_classification);
                error.add_param(
                    "entryClassification".into(),
                    &entry.activity().and_then(|activity| activity.classification.as_ref()),
                );
                ValidationReport::from_error(format!("logbook.entries[{index}].classification"), error)
            })
            .map(Err)
            .unwrap_or(Ok(()));
        let base = match (!self.meta.draft && self.sections.is_none(), classification_error) {
            | (false, result) => result,
            | (true, Ok(())) => Err(ValidationReport::from_error(
                "sections",
                ValidationError::new("required").with_message("Non-draft research activity data requires sections"),
            )),
            | (true, Err(mut report)) => {
                report.add(
                    "sections",
                    ValidationError::new("required").with_message("Non-draft research activity data requires sections"),
                );
                Err(report)
            }
        };
        let mut report = base
            .err()
            .unwrap_or_default()
            .unique_identifiers(
                "meta.infrastructure.environments",
                self.meta.environments().iter().map(|environment| environment.identifier.as_str()),
            )
            .unique_identifiers(
                "aspect.computation",
                self.aspect
                    .iter()
                    .flat_map(|aspect| aspect.computation.iter())
                    .flat_map(OneOrMany::iter)
                    .map(|computation| computation.identifier.as_str()),
            );
        let rights = self.meta.rights.iter().flat_map(OneOrMany::iter).enumerate();
        for (index, _) in rights.filter(|(_, rights)| rights.access.is_some()).skip(1) {
            report.add(
                format!("meta.rights[{index}].access"),
                ValidationError::new("unique").with_message("Research activity data has at most one access condition"),
            );
        }
        for (index, entry) in self.logbook.iter().flat_map(|logbook| &logbook.entries).enumerate() {
            if entry.project_id() != self.meta.identifier {
                report.add(
                    format!("logbook.entries[{index}].projectId"),
                    ValidationError::new("reference").with_message("Logbook entry must name the containing research activity"),
                );
            }
        }
        let computations = self
            .aspect
            .as_ref()
            .and_then(|aspect| aspect.computation.as_ref())
            .into_iter()
            .flat_map(OneOrMany::iter)
            .enumerate();
        for (computation_index, computation) in computations {
            for (profile_index, profile) in computation.profiles.iter().flat_map(OneOrMany::iter).enumerate() {
                let mut environments = self.meta.environments().iter();
                let environment = environments.find(|environment| environment.identifier == profile.environment);
                match environment {
                    | None => report.add(
                        format!("aspect.computation[{computation_index}].profiles[{profile_index}].environment"),
                        ValidationError::new("reference").with_message("Execution profile must name a research activity compute environment"),
                    ),
                    | Some(environment) => {
                        for (stage_index, stage) in profile.stages.iter().enumerate() {
                            let platform = environment.platforms.iter().find(|platform| platform.identifier == stage.platform);
                            let unsupported_circuit = platform.as_ref().is_some_and(|platform| {
                                stage.compiled_circuit.is_some()
                                    && !platform.resources.iter().any(|resource| matches!(resource, Resource::Quantum(_)))
                            });
                            match platform {
                                | None => report.add(
                                    format!("aspect.computation[{computation_index}].profiles[{profile_index}].stages[{stage_index}].platform"),
                                    ValidationError::new("reference").with_message("Stage execution must name a platform in its environment"),
                                ),
                                | Some(_) if unsupported_circuit => report.add(
                                    format!(
                                        "aspect.computation[{computation_index}].profiles[{profile_index}].stages[{stage_index}].compiledCircuit"
                                    ),
                                    ValidationError::new("resource")
                                        .with_message("Compiled circuit requires a quantum resource on the selected platform"),
                                ),
                                | Some(_) => {}
                            }
                        }
                    }
                }
            }
        }
        report.finish()
    }
    /// Encode in `format`, keeping the front matter format of the `source` Markdown text.
    ///
    /// A Markdown research activity whose source uses `+++` TOML front matter is written with TOML
    /// front matter; every other source and format matches [`DocumentCodec::encode`].
    pub fn encode_preserving_front_matter(&self, format: &MimeType, source: &str) -> Result<String, Diagnostic> {
        let front_matter = frontmatter_and_body(source).0.map(|(front_matter, _)| front_matter);
        match (format, front_matter) {
            | (MimeType::Markdown, Some(MimeType::Toml)) => self.to_markdown_as(&MimeType::Toml),
            | _ => self.encode(format),
        }
    }
    /// Unknown hardware names and properties in the source text of a record. Text that cannot be read has none.
    pub fn unknown_hardware(source: &str, format: &MimeType) -> Vec<UnknownHardware> {
        let value = match (format, frontmatter_and_body(source).0) {
            | (MimeType::Markdown, Some((format, front_matter))) => decode_value(&front_matter, &format),
            | _ => decode_value(source, format),
        };
        let infrastructure = value
            .ok()
            .and_then(|mut value| value.pointer_mut("/meta/infrastructure").map(serde_json::Value::take));
        infrastructure.map(|value| Infrastructure::unknown_hardware(&value)).unwrap_or_default()
    }
    /// Creates a new `ResearchActivity`
    pub fn new() -> Self {
        ResearchActivity::default()
    }
    /// Serializes a research activity into a string for a supported mime type
    #[cfg(feature = "std")]
    pub fn serialize_as(&self, mime: &MimeType) -> AcornResult<String> {
        match mime {
            | MimeType::Json | MimeType::Jsonc => {
                serde_json::to_string_pretty(self).map_err(|why| schema_error!("Failed to serialize JSON RAD — {why}"))
            }
            | MimeType::Markdown => Ok(self.to_markdown()),
            | MimeType::Toml => <Self as DocumentCodec>::encode(self, mime).map_err(|why| schema_error!("Failed to serialize TOML RAD — {why}")),
            | MimeType::Yaml => <Self as DocumentCodec>::encode(self, mime).map_err(|why| schema_error!("Failed to serialize YAML RAD — {why}")),
            | MimeType::Zon => zon::encode(self).map_err(|why| schema_error!("Failed to serialize ZON RAD — {why}")),
            | _ => Err(schema_error!("Unsupported mime type for research activity serialization: {mime:?}")),
        }
    }
    /// Return the lookup source used by an enrichment provider.
    pub fn source_from(&self, provider: Provider) -> Option<String> {
        match provider {
            | Provider::CiteAs | Provider::OpenAlex => self.meta.dois().into_iter().next(),
            | Provider::Orcid => self
                .contact
                .identifier
                .clone()
                .filter(|value| !value.trim().is_empty())
                .or_else(|| Some(format!("{} {}", self.contact.given_name, self.contact.family_name))),
            | Provider::Osti => Some(self.meta.identifier.clone()),
            | Provider::Ror => self
                .contact
                .affiliation
                .clone()
                .filter(|value| !value.trim().is_empty())
                .or_else(|| Some(self.contact.organization.clone())),
        }
        .filter(|value| !value.trim().is_empty())
    }
    /// Render a Markdown research activity with front matter in `format`.
    ///
    /// [`MimeType::Toml`] writes `+++` front matter and drops null keys; [`MimeType::Yaml`] matches
    /// [`MarkdownSupport::to_markdown`]. Other formats are rejected.
    pub fn to_markdown_as(&self, format: &MimeType) -> Result<String, Diagnostic> {
        Document::from(self).to_markdown_as(format).map_err(Diagnostic::encode)
    }
    /// Return whether Markdown content has an ACORN research activity shape.
    pub fn is_markdown<T>(source: T) -> bool
    where
        Text: TryFrom<T>,
    {
        Text::try_from(source).ok().is_some_and(|text| Document::recognizes(text.content()))
    }
    /// Return whether content has a TOML research activity shape.
    pub fn is_toml(content: &str) -> bool {
        MimeType::infer_from(content).is_toml()
    }
    /// Return whether content has a YAML research activity shape.
    pub fn is_yaml(content: &str) -> bool {
        serde_norway::from_str::<serde_json::Value>(content)
            .ok()
            .is_some_and(|value| match value {
                | serde_json::Value::Object(fields) => {
                    ["contact", "meta", "sections", "title"]
                        .iter()
                        .filter(|field| fields.contains_key(**field))
                        .count()
                        >= 2
                }
                | _ => false,
            })
    }
    /// Print research activity schema as JSON or YAML schema
    #[cfg(feature = "std")]
    pub fn to_schema(format: &str) {
        let schema = schema_for!(ResearchActivity);
        let output = match format.to_lowercase().as_str() {
            | "yaml" | "yml" => serde_norway::to_string(&schema).unwrap_or_default(),
            | _ => serde_json::to_string_pretty(&schema).unwrap_or_default(),
        };
        println!("{output}");
    }
    /// Creates a copy of a `ResearchActivity`
    pub fn copy(&self) -> ResearchActivity {
        let ResearchActivity {
            meta,
            title,
            subtitle,
            sections,
            logbook,
            contact,
            notes,
            ..
        } = self.clone();
        ResearchActivity::init()
            .meta(meta)
            .title(title)
            .maybe_subtitle(subtitle)
            .maybe_sections(sections)
            .maybe_logbook(logbook)
            .contact(contact)
            .maybe_notes(notes)
            .build()
    }
    /// Formats research activity data
    /// ### Actions
    /// - Resolves keywords, technology, organization, partners, sponsors, and affiliation using fuzzy matching against controlled vocabularies
    /// - Formats contact telephone number
    pub fn format(self) -> ResearchActivity {
        #[cfg(feature = "alloc")]
        {
            self.clone()
                .format_with_vocabulary_report(VocabularyFuzzyMode::Strict)
                .map(|formatted| formatted.value)
                .unwrap_or(self)
        }
        #[cfg(not(feature = "alloc"))]
        {
            let Self { meta, contact, .. } = self.clone();
            Self {
                meta: meta.format(),
                contact: contact.format(),
                ..self
            }
        }
    }
    /// Format research activity data with the selected fuzzy policy and retain resolution reports.
    #[cfg(feature = "alloc")]
    pub fn format_with_vocabulary_report(self, fuzzy: VocabularyFuzzyMode) -> Result<VocabularyFormat<Self>, VocabularyError> {
        let Self { meta, contact, .. } = self.clone();
        meta.format_with_vocabulary_report(fuzzy).and_then(|formatted_meta| {
            contact.format_with_vocabulary_report(fuzzy).map(|formatted_contact| VocabularyFormat {
                reports: formatted_meta.reports.into_iter().chain(formatted_contact.reports).collect(),
                value: Self {
                    meta: formatted_meta.value,
                    contact: formatted_contact.value,
                    ..self
                },
            })
        })
    }
}
impl ToProse for ResearchActivity {
    fn to_prose(&self) -> String {
        let websites = self
            .meta
            .websites
            .clone()
            .unwrap_or_default()
            .into_iter()
            .map(|website| website.to_markdown())
            .collect::<Vec<String>>()
            .join("\n");
        let sections = self.sections.as_ref().map(MarkdownSupport::to_markdown).unwrap_or_default();
        match &self.subtitle {
            | Some(subtitle) => format!(
                r#"{title}
{subtitle}
{sections}
{websites}"#,
                title = self.title
            ),
            | None => format!(
                r#"{title}
{sections}
{websites}"#,
                title = self.title
            ),
        }
    }
}
impl Default for ResearchActivityContext {
    fn default() -> Self {
        ResearchActivityContext::init()
            .meta(schema_org("CreativeWork"))
            .title(dcterms("title"))
            .subtitle(schema_org("alternativeHeadline"))
            .sections(schema_org("CreativeWork"))
            .logbook(default_logbook_context())
            .contact(dcat("contactPoint"))
            .notes(schema_org("Text"))
            .build()
    }
}
impl Default for ResearchActivityMetadata {
    fn default() -> Self {
        ResearchActivityMetadata::init().build()
    }
}
impl LinkedData for ResearchActivityMetadata {
    fn with_context(&self) -> Self {
        Self {
            context: Some(ResearchActivityMetadataContext::default()),
            metadata_type: None,
            ..self.clone()
        }
    }
}
impl ResearchActivityMetadata {
    /// The first image, passing over [saved diagram drawings](ImageObject::is_saved_drawing).
    pub(crate) fn first_image(self) -> Option<MediaObject> {
        let mut media = self.media.into_iter().flat_map(|values| values.into_iter());
        media.find(|media| matches!(media, MediaObject::Image(image) if !image.is_saved_drawing()))
    }
    /// Returns the content URL of the first image in the list of media objects, or a default value if none are present.
    pub fn first_image_content_url(self) -> String {
        match self.first_image() {
            | Some(media) => match media {
                | MediaObject::Image(ImageObject { content_url, .. }) => match content_url {
                    | Some(value) if !value.is_empty() => value.clone().trim().to_string(),
                    | Some(_) | None => DEFAULT_GRAPHIC_HREF.to_string(),
                },
                | _ => DEFAULT_GRAPHIC_HREF.to_string(),
            },
            | None => DEFAULT_GRAPHIC_HREF.to_string(),
        }
    }
    /// Returns the caption of the first image in the list of media objects, or a default value if none are present.
    pub fn first_image_caption(self) -> String {
        match self.first_image() {
            | Some(MediaObject::Image(ImageObject { caption, .. })) => match caption.clone() {
                | value if !value.is_empty() => value.clone(),
                | _ => DEFAULT_GRAPHIC_CAPTION.to_string(),
            },
            | Some(_) | None => DEFAULT_GRAPHIC_CAPTION.to_string(),
        }
    }
    /// Fix, resolve, and augment research activity metadata
    pub fn format(self) -> Self {
        #[cfg(feature = "alloc")]
        {
            self.clone()
                .format_with_vocabulary_report(VocabularyFuzzyMode::Strict)
                .map(|formatted| formatted.value)
                .unwrap_or(self)
        }
        #[cfg(not(feature = "alloc"))]
        self
    }
    /// DOIs of the activity itself, from `pid`.
    pub fn dois(&self) -> Vec<String> {
        let identifiers = self.identifiers().into_iter();
        identifiers.filter(|(_, pid, _)| pid.kind.is_doi()).map(|(_, pid, _)| pid.value).collect()
    }
    /// Return each keyword once, with its position in `keywords`.
    ///
    /// Text is left out when an entry with more detail has the same text.
    pub fn distinct_keywords(&self) -> Vec<(usize, &ControlledSubject)> {
        let keywords = &self.keywords;
        let entries = keywords.iter().enumerate();
        entries
            .filter(|(index, keyword)| {
                let repeated = keywords.iter().take(*index).any(|other| other == *keyword);
                let detailed = keyword.is_plain() && keywords.iter().any(|other| !other.is_plain() && other.subject == keyword.subject);
                !repeated && !detailed
            })
            .collect()
    }
    /// Return each identifier in `pid` once, with its position, its type and a key that all its spellings share.
    ///
    /// Bare text that could be a RAiD or a DOI is a DOI, unless it is the `raid` of the activity.
    pub fn identifiers(&self) -> Vec<(usize, pid::Identifier, String)> {
        let raid = self.raid.as_ref();
        let authored = self.pid.iter().enumerate();
        let identifiers = authored.map(|(index, authored)| (index, authored.identify(raid), authored.identity_key(raid)));
        identifiers.fold(Vec::new(), |mut distinct, (index, identifier, key)| {
            if !distinct.iter().any(|(_, other, known)| other == &identifier && known == &key) {
                distinct.push((index, identifier, key));
            }
            distinct
        })
    }
    /// DOIs and arXiv identifiers of the activity itself, then of the works in `related` that it does more than cite.
    ///
    /// Each entry has its path in the metadata, such as `pid[0]` or `related[2].identifier`.
    pub fn publications(&self) -> Vec<(String, pid::Identifier)> {
        let own = self
            .identifiers()
            .into_iter()
            .map(|(index, identifier, _)| (format!("pid[{index}]"), identifier));
        let related = self.related.iter().flat_map(|values| values.iter()).enumerate();
        let related = related.filter(|(_, related)| !matches!(related.relation_type.as_str(), "Cites" | "References"));
        let related = related.map(|(index, related)| (format!("related[{index}].identifier"), related.identifier.identify(None)));
        let works = own
            .chain(related)
            .filter(|(_, identifier)| matches!(identifier.kind, PID::Arxiv | PID::DOI));
        works.fold(Vec::<(String, pid::Identifier)>::new(), |mut distinct, work| {
            let key = work.1.identity_key();
            if !distinct.iter().any(|(_, known)| known.identity_key() == key) {
                distinct.push(work);
            }
            distinct
        })
    }
    /// Format controlled metadata fields and retain per-input resolution reports.
    #[cfg(feature = "alloc")]
    pub fn format_with_vocabulary_report(self, fuzzy: VocabularyFuzzyMode) -> Result<VocabularyFormat<Self>, VocabularyError> {
        let keyword_values = self
            .keywords
            .iter()
            .map(|keyword| keyword.is_acorn_term().then(|| keyword.subject.clone()));
        let keyword_values = keyword_values.enumerate().filter_map(|(index, value)| value.map(|value| (index, value)));
        let technology_values = self.technology.clone();
        let partner_values = self.partners.clone().map(OneOrMany::into_vec).unwrap_or_default();
        let sponsor_values: Vec<String> = self
            .funders
            .as_ref()
            .map(|funders| funders.iter().map(|funder| funder.name.clone()).collect())
            .unwrap_or_default();
        Vocabulary::Keywords.resolve(keyword_values, fuzzy).and_then(|keywords| {
            Vocabulary::Technology
                .resolve(technology_values.into_iter().enumerate(), fuzzy)
                .and_then(|technology| {
                    Vocabulary::Partners
                        .resolve(partner_values.into_iter().enumerate(), fuzzy)
                        .and_then(|partners| {
                            Vocabulary::Sponsors
                                .resolve(sponsor_values.into_iter().enumerate(), fuzzy)
                                .map(|sponsors| {
                                    let funders = self.funders.clone().map(|funders| {
                                        funders
                                            .into_iter()
                                            .zip(sponsors.lossless_values())
                                            .map(|(funder, name)| Funding { name, ..funder })
                                            .collect::<Vec<_>>()
                                            .into()
                                    });
                                    let partner_values = partners.lossless_values();
                                    VocabularyFormat {
                                        reports: vec![keywords.clone(), technology.clone(), partners, sponsors],
                                        value: Self {
                                            funders,
                                            keywords: self.formatted_keywords(&keywords),
                                            partners: (!partner_values.is_empty()).then(|| partner_values.into()),
                                            technology: technology.lossless_values(),
                                            ..self
                                        },
                                    }
                                })
                        })
                })
        })
    }
    /// Return the entry of `rights` that holds the access condition, with its position.
    pub fn access(&self) -> Option<(usize, &StructuredRights)> {
        let rights = self.rights.iter().flat_map(OneOrMany::iter).enumerate();
        rights.into_iter().find(|(_, rights)| rights.access.is_some())
    }
    /// Return the compute environments that the research activity uses.
    pub fn environments(&self) -> &[ComputeEnvironment] {
        self.infrastructure.as_ref().map_or(&[], |infrastructure| &infrastructure.environments)
    }
    /// Return the hardware that the research activity requires.
    pub fn requirements(&self) -> &[Resource] {
        self.infrastructure.as_ref().map_or(&[], |infrastructure| &infrastructure.requires)
    }
    /// Return the text of each keyword once, leaving out models from the ACORN catalog.
    pub fn topics(&self) -> Vec<String> {
        let keywords = self.distinct_keywords().into_iter().map(|(_, keyword)| keyword);
        let topics = keywords
            .filter(|keyword| !keyword.is_catalog_model())
            .map(|keyword| keyword.subject.clone());
        topics.collect()
    }
    /// Apply the resolved text of ACORN terms, leave other keywords as they are and drop repeats.
    #[cfg(feature = "alloc")]
    fn formatted_keywords(&self, report: &VocabularyReport) -> Vec<ControlledSubject> {
        let mut resolved = report.resolutions.iter().map(VocabularyResolution::lossless_value);
        let keywords = self.keywords.iter().cloned().filter_map(|keyword| match keyword.is_acorn_term() {
            | true => resolved.next().flatten().map(|subject| ControlledSubject { subject, ..keyword }),
            | false => Some(keyword),
        });
        let formatted = Self {
            keywords: keywords.collect(),
            ..Self::default()
        };
        formatted.distinct_keywords().into_iter().map(|(_, keyword)| keyword.clone()).collect()
    }
}
impl Default for ResearchActivityMetadataContext {
    fn default() -> Self {
        ResearchActivityMetadataContext::init()
            .classification(schema_org("DefinedTerm"))
            .archive(schema_org("Boolean"))
            .draft(schema_org("Boolean"))
            .status(schema_org("DefinedTerm"))
            .identifier(codemeta("identifier"))
            .pid(default_pid_context())
            .outputs(schema_org("CreativeWork"))
            .raid(DEFAULT_RAID_SCHEMA_URI)
            .media(schema_org("MediaObject"))
            .websites(schema_org("WebSite"))
            .keywords(dcat("keyword"))
            .technology(schema_org("DefinedTerm"))
            .partners(schema_org("Text"))
            .infrastructure(default_infrastructure_context())
            .typed_dates(dcterms("date"))
            .contributors(schema_org("contributor"))
            .organizations(schema_org("Organization"))
            .funders(codemeta("sponsor"))
            .related(dcterms("relation"))
            .languages(dcterms("language"))
            .spatial(dcterms("spatial"))
            .rights(dcterms("rights"))
            .build()
    }
}
impl Default for Sections {
    fn default() -> Self {
        Sections::init().build()
    }
}
impl MarkdownSupport for Sections {
    fn to_markdown(&self) -> String {
        let Sections {
            mission,
            challenge,
            approach,
            impact,
            achievement,
            capabilities,
            research,
        } = self;
        let mission = mission.to_markdown_text();
        let challenge = challenge.to_markdown_text();
        let approach = approach.iter().map(MarkdownSupport::to_markdown_text).collect::<Vec<_>>();
        let impact = impact.iter().map(MarkdownSupport::to_markdown_text).collect::<Vec<_>>();
        let achievement = achievement
            .as_ref()
            .map(|values| values.iter().map(MarkdownSupport::to_markdown_text).collect::<Vec<_>>())
            .map(|values| format!("\n\n## Achievement{}", values.to_markdown()))
            .unwrap_or_default();
        let capabilities = capabilities
            .as_ref()
            .map(|values| values.iter().map(MarkdownSupport::to_markdown_text).collect::<Vec<_>>())
            .map(|values| format!("\n\n## Capabilities{}", values.to_markdown()))
            .unwrap_or_default();
        format!(
            r#"
## Mission
{}

## Challenge
{}

## Approach{}

## Impact{}{}{}
{}"#,
            mission,
            challenge,
            approach.to_markdown(),
            impact.to_markdown(),
            achievement,
            capabilities,
            research.to_markdown(),
        )
    }
}
impl From<String> for SpatialCoverage {
    fn from(value: String) -> Self {
        Self {
            id: value.trim().to_string(),
            schema_uri: None,
            place: Vec::new(),
        }
    }
}
impl From<String> for StructuredRights {
    fn from(value: String) -> Self {
        match value.trim() {
            | "open" => Self::init().access(RightsAccess::Open).build(),
            | "embargoed" => Self::init().access(RightsAccess::Embargoed).build(),
            | value if value.is_empty() || value.contains(char::is_whitespace) => Self::init().rights(value.to_string()).build(),
            | value => Self::init().rights_identifier(value.to_string()).build(),
        }
    }
}
impl From<String> for TypedRelatedResource {
    fn from(value: String) -> Self {
        Self::init()
            .identifier(TypedIdentifier::init().value(value.trim().to_string()).build())
            .relation_type("Related")
            .category(RelatedResourceCategory::Related)
            .build()
    }
}
#[cfg(feature = "alloc")]
impl Vocabulary {
    fn field(self) -> &'static str {
        match self {
            | Self::Keywords => "meta.keywords",
            | Self::Partners => "meta.partners",
            | Self::Sponsors => "meta.funders",
            | Self::Technology => "meta.technology",
        }
    }
    /// Resolve values, each with its position in the field, according to the associated controlled vocabulary.
    fn resolve(self, values: impl IntoIterator<Item = (usize, String)>, fuzzy: VocabularyFuzzyMode) -> Result<VocabularyReport, VocabularyError> {
        let field = self.field();
        let located = values.into_iter().map(|(index, value)| (format!("{field}[{index}]"), value));
        VocabularyResolver::embedded(self.into())
            .and_then(|resolver| resolver.resolve_located(located, VocabularyOptions { fuzzy, ..Default::default() }))
    }
}
#[cfg(feature = "alloc")]
impl From<Vocabulary> for VocabularyKind {
    fn from(value: Vocabulary) -> Self {
        match value {
            | Vocabulary::Keywords => Self::Keywords,
            | Vocabulary::Partners => Self::Partners,
            | Vocabulary::Sponsors => Self::Sponsors,
            | Vocabulary::Technology => Self::Technology,
        }
    }
}
fn default_contributors_context() -> String {
    schema_org("contributor")
}
fn default_draft() -> bool {
    true
}
fn default_funders_context() -> String {
    codemeta("sponsor")
}
fn default_infrastructure_context() -> String {
    dcterms("relation")
}
fn default_languages_context() -> String {
    dcterms("language")
}
fn default_logbook_context() -> String {
    activity_streams("OrderedCollection")
}
fn default_organizations_context() -> String {
    schema_org("Organization")
}
fn default_outputs_context() -> String {
    schema_org("CreativeWork")
}
fn default_pid_context() -> String {
    codemeta("identifier")
}
fn default_related_context() -> String {
    dcterms("relation")
}
fn default_rights_context() -> String {
    dcterms("rights")
}
fn default_spatial_context() -> String {
    dcterms("spatial")
}
fn default_typed_dates_context() -> String {
    dcterms("date")
}
/// Custom validator function for [approach](Sections::approach)
pub(crate) fn is_attribute_approach(value: &[String]) -> ValidationResult {
    const CODE: &str = "sections.approach";
    const MAX_LENGTH: usize = MAX_LENGTH_APPROACH;
    value
        .iter()
        .enumerate()
        .find(|(_, x)| x.chars().count() > MAX_LENGTH)
        .map(|(index, x)| {
            let length = x.chars().count();
            validation_error_with_index_and_length(
                CODE,
                format!("Each approach statement must contain at most {MAX_LENGTH} characters"),
                index,
                length,
            )
        })
        .map_or(Ok(()), Err)
}
/// Custom validator function for [research areas](Research::areas)
pub(crate) fn is_attribute_areas(value: &[String]) -> ValidationResult {
    const CODE: &str = "sections.areas";
    const MAX_LENGTH: usize = MAX_LENGTH_RESEARCH_AREA;
    value
        .iter()
        .enumerate()
        .find(|(_, x)| x.chars().count() > MAX_LENGTH)
        .map(|(index, x)| {
            let length = x.chars().count();
            validation_error_with_index_and_length(CODE, format!("Each area must contain at most {MAX_LENGTH} characters"), index, length)
        })
        .map_or(Ok(()), Err)
}
/// Custom validator function for [`ResearchActivity`] [capabilities](Sections::capabilities)
pub(crate) fn is_attribute_capabilities(value: &[String]) -> ValidationResult {
    const CODE: &str = "sections.capabilities";
    const MAX_LENGTH: usize = MAX_LENGTH_CAPABILIY;
    value
        .iter()
        .enumerate()
        .find(|(_, x)| x.chars().count() > MAX_LENGTH)
        .map(|(index, x)| {
            let length = x.chars().count();
            validation_error_with_index_and_length(
                CODE,
                format!("Each capability must contain at most {MAX_LENGTH} characters"),
                index,
                length,
            )
        })
        .map_or(Ok(()), Err)
}
/// Custom validator function for [`ResearchActivity`] [impact](Sections::impact)
pub(crate) fn is_attribute_impact(value: &[String]) -> ValidationResult {
    const CODE: &str = "sections.impact";
    const MAX_LENGTH: usize = MAX_LENGTH_IMPACT;
    value
        .iter()
        .enumerate()
        .find(|(_, x)| x.chars().count() > MAX_LENGTH)
        .map(|(index, x)| {
            let length = x.chars().count();
            validation_error_with_index_and_length(
                CODE,
                format!("Each impact statement must contain at most {MAX_LENGTH} characters"),
                index,
                length,
            )
        })
        .or_else(|| {
            value
                .first()
                .and_then(|first| {
                    let ends_with_period = first.trim().ends_with(".");
                    value.iter().position(|x| x.trim().ends_with(".") != ends_with_period)
                })
                .map(|index| {
                    validation_error_with_index(
                        CODE,
                        "Impact statements should be all sentences with periods or all phrases without periods".to_string(),
                        index,
                    )
                })
        })
        .or_else(|| {
            value
                .iter()
                .position(|x| {
                    x.trim().chars().find(|c| c.is_alphabetic()).is_none_or(|letter| {
                        let actual = letter.to_string();
                        actual != actual.to_case(Case::Upper)
                    })
                })
                .map(|index| validation_error_with_index(CODE, "Impact statements should begin with a capital letter".to_string(), index))
        })
        .map_or(Ok(()), Err)
}
/// Custom validator for identifiers in [`ResearchActivityMetadata::pid`]. Text without a scheme must be a known identifier.
pub(crate) fn is_attribute_pid_list(value: &[TypedIdentifier]) -> ValidationResult {
    const CODE: &str = "meta.pid";
    value
        .iter()
        .position(|identifier| identifier.scheme.is_none() && identifier.scheme_uri.is_none() && identifier.identify(None).kind.is_unknown())
        .map(|index| {
            let message = "Every identifier without a scheme should be one that ACORN recognizes, such as a DOI";
            validation_error_with_index(CODE, message.to_string(), index)
        })
        .map_or(Ok(()), Err)
}
fn validation_error_with_index(code: &'static str, message: String, index: usize) -> ValidationError {
    let mut err = ValidationError::new(code).with_message(message);
    err.add_param("index".into(), &index);
    err
}
fn validation_error_with_index_and_length(code: &'static str, message: String, index: usize, length: usize) -> ValidationError {
    let mut err = validation_error_with_index(code, message, index);
    err.add_param("length".into(), &length);
    err
}

#[cfg(test)]
mod tests;
