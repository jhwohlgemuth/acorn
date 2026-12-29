//! Shared metadata primitives for research activity alignment
//!
//! Portable, validated types reused across `ResearchActivity`, `ResearchOutput`, RAiD, DataCite, DCAT and discovery adapters.
//! All types are `alloc`-compatible and perform no I/O. Matrix: `.wiki/_assets/standards-field-matrix.md`.
use crate::namespaces::{
    DEFAULT_ARXIV_SCHEMA_URI, DEFAULT_DOI_SCHEMA_URI, DEFAULT_ISNI_SCHEMA_URI, DEFAULT_ORCID_SCHEMA_URI, DEFAULT_RAID_SCHEMA_URI,
    DEFAULT_ROR_SCHEMA_URI,
};
use crate::pid::{raid, Identifier, PersistentIdentifierParse, PID, RAID};
use crate::types::OrganizationType;
use crate::util::constants::app::{HANDLE_RESOLVER_URI, RRID_SCHEMA_URI, SWHID_SCHEMA_URI};
use crate::validation::{is_license, report_of, rules, validate_agent_identifier, IntoValidationReport, Validate, ValidationReport};
use crate::vocabulary::KeywordSubject;
use acorn_core::prelude::alloc::{format, String, ToString, Vec};
use acorn_core::util::StringConversion;
use acorn_core::validation::ValidationError;
use acorn_core::Location;
use bon::Builder;
use core::fmt;
use jiff::Timestamp;
use schemars::JsonSchema;
use serde::{Deserialize, Deserializer, Serialize, Serializer};
use serde_trim::{option_string_trim, string_trim};
use serde_with::skip_serializing_none;
use strum::{AsRefStr, Display, EnumIs, EnumIter, EnumMessage, IntoEnumIterator};

const ACORN_MODEL_SCHEME: &str = "ACORN model";
const ACORN_SCHEME: &str = "ACORN";

/// Type of date recorded for a research activity.
#[derive(Clone, Debug, Deserialize, EnumIs, Eq, JsonSchema, PartialEq, Serialize)]
pub enum ActivityDateType {
    /// Date on which the activity began.
    StartDate,
    /// Date on which the activity ended.
    EndDate,
    /// Date on which the activity was created.
    Created,
    /// Date on which the activity was last updated.
    Updated,
    /// Date on which the activity was issued.
    Issued,
    /// Date or interval covered by the activity.
    Coverage,
    /// Date the publisher accepted the output.
    Accepted,
    /// Date the output became publicly available.
    Available,
    /// Date or interval during which output content was collected.
    Collected,
    /// Date the output received copyrighted status.
    Copyrighted,
    /// Date the creator submitted the output.
    Submitted,
    /// Date or interval during which the output is accurate.
    Valid,
    /// Date the output was removed.
    Withdrawn,
    /// A date that does not fit another controlled type.
    Other,
}
/// Field of research activity `meta`, or of an entry in one of its lists.
///
/// This is the one list of these names. The text form is the name that RADS uses, and reading also accepts the older name of a renamed field. Text that names no field becomes [`MetadataField::Other`].
///
/// ### Example
/// ```rust
/// use acorn_schema::standard::rads::MetadataField;
///
/// assert_eq!(MetadataField::TypedDates.to_string(), "typedDates");
/// assert_eq!(MetadataField::from("sponsors"), MetadataField::Funders);
/// ```
#[derive(AsRefStr, Clone, Debug, Deserialize, Display, EnumIs, EnumIter, EnumMessage, Eq, JsonSchema, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
#[strum(serialize_all = "camelCase")]
pub enum MetadataField {
    /// Organizations with which a contributor is affiliated.
    Affiliations,
    /// Awards of a funder.
    Awards,
    /// Classification level.
    Classification,
    /// Credited people.
    Contributors,
    /// Funders with their awards, formerly `sponsors`.
    #[serde(alias = "sponsors")]
    #[strum(serialize = "sponsors", to_string = "funders")]
    Funders,
    /// Identifiers of a contributor or organization.
    Identifiers,
    /// Subject keywords.
    Keywords,
    /// Organizations with their roles.
    Organizations,
    /// Name that RADS does not define, kept as it was written. Never part of serialized data.
    #[serde(skip)]
    #[strum(transparent)]
    Other(String),
    /// Partner organizations.
    Partners,
    /// Persistent identifiers of the activity.
    Pid,
    /// RAiD of the activity.
    Raid,
    /// Related resources.
    Related,
    /// Licenses, rights statements and access conditions.
    Rights,
    /// Roles of a contributor or organization.
    Roles,
    /// Technologies.
    Technology,
    /// Dates with their type, formerly `dates`.
    #[serde(alias = "dates")]
    #[strum(serialize = "dates", to_string = "typedDates")]
    TypedDates,
    /// Websites.
    Websites,
}
/// Legacy research activity field represented by a related resource.
#[derive(Clone, Debug, Deserialize, Eq, JsonSchema, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum RelatedResourceCategory {
    /// Resource associated with a sponsor.
    Sponsors,
    /// Resource associated with a partner.
    Partners,
    /// Resource associated through the general related-activity field.
    Related,
}
/// Access condition associated with a rights statement.
#[derive(Clone, Debug, Deserialize, Eq, JsonSchema, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum RightsAccess {
    /// The resource is openly accessible.
    Open,
    /// The resource is inaccessible until an embargo expires.
    Embargoed,
}
/// Structured activity contributor (person) with identifiers, affiliations and roles.
#[skip_serializing_none]
#[derive(Builder, Clone, Debug, Deserialize, JsonSchema, Serialize, Validate)]
#[builder(start_fn = init, on(String, into))]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct ActivityContributor {
    /// Display name.
    #[validate(nonempty)]
    #[serde(deserialize_with = "string_trim")]
    pub name: String,
    /// Agent identifiers (ORCID, ISNI, etc.)
    #[validate(nested)]
    #[builder(default)]
    #[serde(default)]
    pub identifiers: Vec<AgentIdentifier>,
    /// Affiliations as typed organization identifiers
    #[validate(nested)]
    #[builder(default)]
    #[serde(default)]
    pub affiliations: Vec<TypedIdentifier>,
    /// Dated roles held during the activity
    #[validate(nested)]
    #[builder(default)]
    #[serde(default)]
    pub roles: Vec<DatedAgentRole>,
}
/// Structured activity organization with identifiers and roles.
#[skip_serializing_none]
#[derive(Builder, Clone, Debug, Deserialize, JsonSchema, Serialize, Validate)]
#[builder(start_fn = init, on(String, into))]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct ActivityOrganization {
    /// Organization display name
    #[validate(nonempty)]
    #[serde(deserialize_with = "string_trim")]
    pub name: String,
    /// Kind of organization, `organization` unless stated
    #[builder(default)]
    #[serde(default, rename = "type", skip_serializing_if = "OrganizationType::is_organization")]
    pub organization_type: OrganizationType,
    /// Organization identifiers (ROR, etc.)
    #[validate(nested)]
    #[builder(default)]
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub identifiers: Vec<TypedIdentifier>,
    /// Dated roles within the activity
    #[validate(nested)]
    #[builder(default)]
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub roles: Vec<DatedOrganizationRole>,
}
/// Research Activity Identifier (RAiD) of the activity itself.
///
/// Plain text holds the identifier. An object uses RAiD's own names and also holds the owner, agency, license and version
/// that a RAiD export needs.
#[derive(Clone, Debug)]
pub struct ActivityRaid {
    /// RAiD name, such as `https://raid.org/10.83962/fb5be317`.
    pub id: String,
    /// Registry data about the RAiD, when it is known.
    pub registry: Option<raid::MetadataIdentifier>,
}
/// Agent identifier supporting ORCID, ROR, ISNI and extensible schemes
///
/// Distinct from `TypedIdentifier` to preserve agent-specific validation and to reuse `output::Affiliation` semantics where appropriate.
#[skip_serializing_none]
#[derive(Builder, Clone, Debug, Deserialize, JsonSchema, Serialize, Validate)]
#[builder(start_fn = init, on(String, into))]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
#[validate(schema(function = "validate_agent_identifier", skip_on_field_errors = false))]
pub struct AgentIdentifier {
    /// Identifier value
    #[validate(nonempty)]
    #[serde(deserialize_with = "string_trim")]
    pub value: String,
    /// Identifier scheme (e.g. `ORCID`, `ROR`, `ISNI`)
    #[serde(default, deserialize_with = "option_string_trim")]
    pub scheme: Option<String>,
    /// Scheme URI
    #[validate(url)]
    #[serde(default, deserialize_with = "option_string_trim")]
    pub scheme_uri: Option<String>,
}
/// Keyword or subject term, with the scheme and URIs that identify it
///
/// Maps to DataCite `Subject` with `subjectScheme`/`valueURI` and RAiD `subject` keywords.
#[skip_serializing_none]
#[derive(Builder, Clone, Debug, Deserialize, Eq, JsonSchema, PartialEq, Serialize, Validate)]
#[builder(start_fn = init, on(String, into))]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct ControlledSubject {
    /// Subject term (keyword).
    #[validate(nonempty)]
    #[serde(deserialize_with = "string_trim")]
    pub subject: String,
    /// Subject scheme (e.g. `Field of Research`, `ANZSRC`, custom)
    #[serde(default, deserialize_with = "option_string_trim")]
    pub subject_scheme: Option<String>,
    /// Scheme URI
    #[validate(url)]
    #[serde(default, deserialize_with = "option_string_trim")]
    pub scheme_uri: Option<String>,
    /// Value URI for the controlled term
    #[validate(url)]
    #[serde(default, deserialize_with = "option_string_trim")]
    pub value_uri: Option<String>,
}
/// Dated agent role (contributor with role and active period)
///
/// Maps to RAiD `contributor[]` `role` + `position` date range and DataCite `creators`/`contributors` `contributorType` with `timestamp`
#[skip_serializing_none]
#[derive(Builder, Clone, Debug, Deserialize, JsonSchema, Serialize, Validate)]
#[builder(start_fn = init, on(String, into))]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
#[validate(schema(function = "DatedAgentRole::is_valid", skip_on_field_errors = false))]
pub struct DatedAgentRole {
    /// Agent identifier (ORCID/ISNI or name-based)
    #[validate(nested)]
    pub agent: AgentIdentifier,
    /// Role identifier (e.g. CRediT `Conceptualization`, DataCite `ContactPerson`, RAiD `Leader`)
    #[serde(default, deserialize_with = "option_string_trim")]
    pub role: Option<String>,
    /// Role scheme URI (e.g. `https://credit.niso.org/`)
    #[validate(url)]
    #[serde(default, deserialize_with = "option_string_trim")]
    pub role_scheme_uri: Option<String>,
    /// Active period start (RFC3339 `timestamp` with offset)
    #[validate(timestamp)]
    #[serde(default, deserialize_with = "option_string_trim")]
    pub start_date: Option<String>,
    /// Active period end (RFC3339 `timestamp` with offset)
    #[validate(timestamp)]
    #[serde(default, deserialize_with = "option_string_trim")]
    pub end_date: Option<String>,
    /// Whether the agent is the designated contact for the activity
    pub contact: Option<bool>,
    /// Whether the agent is the designated leader/PI
    pub leader: Option<bool>,
}
/// Dated organization role (organization with role and active period)
#[skip_serializing_none]
#[derive(Builder, Clone, Debug, Deserialize, JsonSchema, Serialize, Validate)]
#[builder(start_fn = init, on(String, into))]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
#[validate(schema(function = "DatedOrganizationRole::is_valid", skip_on_field_errors = false))]
pub struct DatedOrganizationRole {
    /// Organization identifier (typically ROR)
    #[validate(nested)]
    pub organization: TypedIdentifier,
    /// Role (e.g. `LeadResearchOrganisation`, `Funder`)
    #[serde(default, deserialize_with = "option_string_trim")]
    pub role: Option<String>,
    /// Role scheme URI
    #[validate(url)]
    #[serde(default, deserialize_with = "option_string_trim")]
    pub role_scheme_uri: Option<String>,
    /// Active period start
    #[validate(timestamp)]
    #[serde(default, deserialize_with = "option_string_trim")]
    pub start_date: Option<String>,
    /// Active period end
    #[validate(timestamp)]
    #[serde(default, deserialize_with = "option_string_trim")]
    pub end_date: Option<String>,
}
/// License, rights statement or access condition
///
/// Covers DataCite `rightsList` / `rights` (`rightsURI`, `rightsIdentifier` SPDX) and RAiD `access` / `license` with `validate_license` parity.
#[skip_serializing_none]
#[derive(Builder, Clone, Debug, Deserialize, JsonSchema, Serialize, Validate)]
#[builder(start_fn = init, on(String, into))]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
#[validate(schema(function = "StructuredRights::is_valid", skip_on_field_errors = false))]
pub struct StructuredRights {
    /// Rights statement text
    #[serde(default, deserialize_with = "option_string_trim")]
    pub rights: Option<String>,
    /// Rights URI
    #[validate(url)]
    #[serde(default, deserialize_with = "option_string_trim")]
    pub rights_uri: Option<String>,
    /// Rights identifier (e.g. SPDX `CC-BY-4.0`)
    #[validate(custom(function = "is_license"))]
    #[serde(default, deserialize_with = "option_string_trim")]
    pub rights_identifier: Option<String>,
    /// Rights identifier scheme (e.g. `SPDX`)
    #[serde(default, deserialize_with = "option_string_trim")]
    pub rights_identifier_scheme: Option<String>,
    /// Scheme URI
    #[validate(url)]
    #[serde(default, deserialize_with = "option_string_trim")]
    pub scheme_uri: Option<String>,
    /// Access condition (e.g. `open`, `embargoed`)
    pub access: Option<RightsAccess>,
    /// Date (`YYYY-MM-DD`) on which an embargo ends, required when access is `embargoed`
    #[validate(date)]
    #[serde(default, deserialize_with = "option_string_trim")]
    pub embargo_expiry: Option<String>,
}
/// Typed activity date with explicit `dateType` semantics.
#[skip_serializing_none]
#[derive(Builder, Clone, Debug, Deserialize, JsonSchema, Serialize, Validate)]
#[builder(start_fn = init, on(String, into))]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct TypedActivityDate {
    /// Date type (e.g. `StartDate`, `EndDate`, `Created`, `Updated`, `Issued`, `Coverage`).
    pub date_type: ActivityDateType,
    /// RFC3339 timestamp with offset (distinguishes instant vs interval).
    #[validate(timestamp)]
    #[serde(deserialize_with = "string_trim")]
    pub date: String,
    /// Optional free-text information about the date.
    #[serde(default, deserialize_with = "option_string_trim")]
    pub information: Option<String>,
}
/// Typed identifier with value, scheme and scheme URI
///
/// Covers DOI, Handle, RAiD, SWHID, ROR, ORCID, ISNI, ARK etc. without network resolution. See `.wiki/_assets/standards-field-matrix.md` identifiers.
#[skip_serializing_none]
#[derive(Builder, Clone, Debug, Deserialize, JsonSchema, Serialize, Validate)]
#[builder(start_fn = init, on(String, into))]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
#[validate(schema(function = "TypedIdentifier::is_valid", skip_on_field_errors = false))]
pub struct TypedIdentifier {
    /// Identifier value (e.g. `10.5072/example`, `swh:1:cnt:...`, `https://ror.org/...`).
    #[validate(nonempty)]
    #[serde(deserialize_with = "string_trim")]
    pub value: String,
    /// Identifier scheme (e.g. `DOI`, `RAiD`, `SWHID`, `ROR`, `ORCID`, `ISNI`).
    #[serde(default, deserialize_with = "option_string_trim")]
    pub scheme: Option<String>,
    /// Scheme URI (e.g. `https://doi.org`, `https://ror.org`).
    #[validate(url)]
    #[serde(default, deserialize_with = "option_string_trim")]
    pub scheme_uri: Option<String>,
}
/// Typed related resource with identifier, relation, resource type and category
///
/// Unifies DataCite `RelatedIdentifier`/`RelatedItem` for RAD. `relationType` includes `Other` with `relationTypeInformation`.
#[skip_serializing_none]
#[derive(Builder, Clone, Debug, Deserialize, JsonSchema, Serialize, Validate)]
#[builder(start_fn = init, on(String, into))]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct TypedRelatedResource {
    /// Related resource identifier.
    #[validate(nested)]
    pub identifier: TypedIdentifier,
    /// Relation type (e.g. `IsPartOf`, `References`, `Other`)
    #[validate(nonempty)]
    #[serde(deserialize_with = "string_trim")]
    pub relation_type: String,
    /// Relation type information for `Other` or extended semantics
    #[serde(default, deserialize_with = "option_string_trim")]
    pub relation_type_information: Option<String>,
    /// General resource type (e.g. `Dataset`, `JournalArticle`, `Poster`, `Project`)
    #[serde(default, deserialize_with = "option_string_trim")]
    pub resource_type_general: Option<String>,
    /// Activity category for related activities (e.g. `sponsors`, `partners`, `related`)
    pub category: Option<RelatedResourceCategory>,
}
impl ActivityContributor {
    /// Form in which two spellings of a personal name are equal, so that `Doe, Jane` matches `Jane Doe`.
    pub fn comparable_name(name: &str) -> String {
        match name.split(',').collect::<Vec<_>>().as_slice() {
            | [family, given] => format!("{given} {family}").normalized(),
            | _ => name.normalized(),
        }
    }
}
impl fmt::Display for ActivityDateType {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        let value = match self {
            | Self::Accepted => "dateAccepted",
            | Self::Available => "available",
            | Self::Copyrighted => "dateCopyrighted",
            | Self::Created => "created",
            | Self::Collected | Self::Coverage | Self::EndDate | Self::Other | Self::StartDate => "date",
            | Self::Issued => "issued",
            | Self::Submitted => "dateSubmitted",
            | Self::Updated => "modified",
            | Self::Valid | Self::Withdrawn => "valid",
        };
        formatter.write_str(value)
    }
}
impl ActivityOrganization {
    /// First ROR of the organization, named by its scheme or recognized from its text.
    pub fn ror(&self) -> Option<&TypedIdentifier> {
        self.identifiers.iter().find(|identifier| identifier.identify(None).kind.is_ror())
    }
}
impl ActivityRaid {
    /// Keep registry data only when it is complete, so that the result can be exported again.
    pub(crate) fn from_registry(identifier: &raid::MetadataIdentifier) -> Option<Self> {
        identifier.id.as_ref().map(|id| {
            let id = RAID::format(id);
            let registry = Self::complete(identifier.clone(), &id);
            let registry = registry.validate().is_ok().then_some(registry);
            Self { id, registry }
        })
    }
    fn is_plain(identifier: &raid::MetadataIdentifier) -> bool {
        let raid::MetadataIdentifier {
            owner, registration_agency, ..
        } = identifier;
        let raid::MetadataIdentifier {
            license,
            raid_agency_url,
            version,
            ..
        } = identifier;
        let is_unowned = owner.is_none() && registration_agency.is_none() && raid_agency_url.is_none();
        is_unowned && license.is_none() && version.is_none()
    }
    fn complete(identifier: raid::MetadataIdentifier, id: &str) -> raid::MetadataIdentifier {
        raid::MetadataIdentifier {
            id: Some(String::from(id)),
            schema_uri: identifier.schema_uri.or_else(|| Some(String::from(DEFAULT_RAID_SCHEMA_URI))),
            ..identifier
        }
    }
}
impl ControlledSubject {
    /// Return the ANZSRC subject that this keyword names or maps to, which RAiD accepts.
    pub(crate) fn anzsrc_subject(&self) -> Option<KeywordSubject> {
        let named = self.value_uri.as_deref().and_then(KeywordSubject::from_value_uri);
        named.or_else(|| self.is_acorn_term().then(|| KeywordSubject::from_keyword(&self.subject)).flatten())
    }
    /// Whether the term belongs to the ACORN keyword vocabulary, so that only its text is matched.
    ///
    /// That is a term with no scheme or URI, with the `ACORN` scheme, or with an `acorn:` URI and no scheme.
    pub fn is_acorn_term(&self) -> bool {
        match (&self.subject_scheme, &self.scheme_uri, &self.value_uri) {
            | (Some(scheme), _, _) => scheme.eq_ignore_ascii_case(ACORN_SCHEME),
            | (None, None, Some(uri)) => uri.starts_with("acorn:"),
            | (None, None, None) => true,
            | (None, Some(_), _) => false,
        }
    }
    /// Whether the keyword names a model from the ACORN catalog, such as an aircraft, and not a topic.
    pub fn is_catalog_model(&self) -> bool {
        self.subject_scheme.as_deref() == Some(ACORN_MODEL_SCHEME)
    }
    /// Whether the keyword holds only its text.
    pub fn is_plain(&self) -> bool {
        self.subject_scheme.is_none() && self.scheme_uri.is_none() && self.value_uri.is_none()
    }
}
impl DatedAgentRole {
    fn is_valid(&self, _context: &()) -> Result<(), ValidationReport> {
        validate_role_dates(self.start_date.as_deref(), self.end_date.as_deref())
    }
}
impl DatedOrganizationRole {
    fn is_valid(&self, _context: &()) -> Result<(), ValidationReport> {
        validate_role_dates(self.start_date.as_deref(), self.end_date.as_deref())
    }
}
impl From<&str> for MetadataField {
    fn from(value: &str) -> Self {
        Self::iter()
            .find(|field| !field.is_other() && field.get_serializations().contains(&value))
            .unwrap_or_else(|| Self::Other(value.to_string()))
    }
}
impl StructuredRights {
    /// Comparable license ID, read from the identifier or from an address in the SPDX license list. Other addresses name no known license.
    pub fn license_key(identifier: Option<&str>, uri: Option<&str>) -> Option<String> {
        let address = uri.map(|uri| Location::from(uri.trim())).filter(Location::is_http_or_https);
        let host = address.as_ref().and_then(Location::host).map(|name| name.to_ascii_lowercase());
        let is_spdx = host.is_some_and(|host| host.trim_start_matches("www.") == "spdx.org");
        let path = address
            .filter(|_| is_spdx)
            .and_then(|location| location.path())
            .map(|value| value.normalized());
        let listed = path.as_deref().and_then(|path| path.strip_prefix("/licenses/")).map(|license| {
            let page = license.trim_end_matches('/');
            page.trim_end_matches(".html").trim_end_matches(".json").to_string()
        });
        identifier
            .map(StringConversion::normalized)
            .or(listed)
            .filter(|license| !license.is_empty())
    }
    /// Return the entry without its access condition, unless nothing else is left.
    pub(crate) fn without_access(&self) -> Option<Self> {
        let rights = Self {
            access: None,
            embargo_expiry: None,
            ..self.clone()
        };
        let texts = [
            &rights.rights,
            &rights.rights_uri,
            &rights.rights_identifier,
            &rights.rights_identifier_scheme,
            &rights.scheme_uri,
        ];
        let empty = texts.into_iter().all(Option::is_none);
        (!empty).then_some(rights)
    }
    fn is_valid(&self, _context: &()) -> Result<(), ValidationReport> {
        let missing = ValidationError::new("required").with_message("Embargoed access requires the date on which the embargo ends");
        match (&self.access, &self.embargo_expiry) {
            | (Some(RightsAccess::Embargoed), None) => Err(ValidationReport::from_error("embargoExpiry", missing)),
            | _ => Ok(()),
        }
    }
}
impl From<String> for TypedIdentifier {
    fn from(value: String) -> Self {
        Self::init().value(value.trim().to_string()).build()
    }
}
impl TypedIdentifier {
    /// Lowercase scheme, or scheme URI, of an identifier whose authored type ACORN does not know.
    fn custom_scheme(&self) -> Option<String> {
        let named = self.scheme.as_deref().or(self.scheme_uri.as_deref());
        named.filter(|_| self.scheme().is_unknown()).map(|named| named.trim().to_lowercase())
    }
    /// Identifier with its type, normalized when ACORN recognizes it and as written otherwise.
    pub fn identify(&self, raid: Option<&ActivityRaid>) -> Identifier {
        self.recognize(raid).unwrap_or_else(|| Identifier {
            kind: self.scheme(),
            value: self.value.clone(),
        })
    }
    /// Key shared by every spelling of the identifier. A type that ACORN does not know keeps the name that the author gave it.
    pub(super) fn identity_key(&self, raid: Option<&ActivityRaid>) -> String {
        let identifier = self.identify(raid);
        self.custom_scheme()
            .map_or_else(|| identifier.identity_key(), |scheme| format!("{scheme}:{}", identifier.value.trim()))
    }
    pub(crate) fn is_valid(&self, _context: &()) -> Result<(), ValidationReport> {
        let named = self.scheme.as_deref().map(PID::from);
        let uri = self.scheme_uri.as_deref().and_then(Self::scheme_from_uri);
        let coherence = match (&named, &uri) {
            | (Some(named), Some(uri)) if named != uri => ValidationReport::from_error(
                "schemeUri",
                ValidationError::new("identifier_scheme").with_message("Identifier scheme and scheme URI do not agree"),
            ),
            | _ => ValidationReport::new(),
        };
        let validation = match named.or(uri) {
            | Some(PID::ARK) => rules::ark(&self.value),
            | Some(PID::Arxiv) => rules::arxiv(&self.value),
            | Some(PID::DOI) => rules::doi(&self.value),
            | Some(PID::Handle) => rules::handle(&self.value),
            | Some(PID::ISBN) => rules::isbn(&self.value),
            | Some(PID::ISNI) => rules::isni(&self.value),
            | Some(PID::ORCID) => rules::orcid(&self.value),
            | Some(PID::Patent) => rules::patent(&self.value),
            | Some(PID::RAID) => rules::raid(&self.value),
            | Some(PID::ROR) => rules::ror(&self.value),
            | Some(PID::RRID) => rules::rrid(&self.value),
            | Some(PID::SWHID) => rules::swhid(&self.value),
            | Some(PID::URN) => rules::urn(&self.value),
            | Some(PID::URL) => rules::uri(&self.value),
            | Some(PID::PIDINST | PID::Unknown) | None => Ok(()),
        };
        coherence
            .merge("", report_of(validation.map_err(|error| error.into_report("value"))))
            .finish()
    }
    /// Normalized identifier with its type, or `None` when it is malformed or of a type that ACORN does not know.
    ///
    /// The scheme decides the type, then the text does. Every RAiD is also a DOI, so bare text such as `10.83962/fb5be317` is a
    /// DOI unless it is the `raid` of the activity.
    pub fn recognize(&self, raid: Option<&ActivityRaid>) -> Option<Identifier> {
        let is_named = self.scheme.is_some() || self.scheme_uri.is_some();
        let is_raid = !is_named && raid.is_some_and(|raid| RAID::format(&raid.id) == RAID::format(&self.value));
        let kind = if is_raid { PID::RAID } else { self.scheme() };
        let is_custom = is_named && kind.is_unknown();
        let identifier = Identifier {
            kind,
            value: self.value.clone(),
        };
        identifier.normalized().filter(|_| !is_custom)
    }
    /// Type that the identifier names in its scheme or scheme URI.
    pub(crate) fn scheme(&self) -> PID {
        let uri = self.scheme_uri.as_deref().and_then(Self::scheme_from_uri);
        self.scheme.as_deref().map(PID::from).or(uri).unwrap_or_default()
    }
    pub(super) fn scheme_from_uri(value: &str) -> Option<PID> {
        let value = value.trim().trim_end_matches('/');
        [
            (DEFAULT_ARXIV_SCHEMA_URI, PID::Arxiv),
            (DEFAULT_DOI_SCHEMA_URI, PID::DOI),
            (HANDLE_RESOLVER_URI, PID::Handle),
            (DEFAULT_ISNI_SCHEMA_URI, PID::ISNI),
            (DEFAULT_ISNI_SCHEMA_URI.trim_end_matches("/isni"), PID::ISNI),
            (DEFAULT_ORCID_SCHEMA_URI, PID::ORCID),
            (DEFAULT_RAID_SCHEMA_URI, PID::RAID),
            (DEFAULT_ROR_SCHEMA_URI, PID::ROR),
            (RRID_SCHEMA_URI, PID::RRID),
            (SWHID_SCHEMA_URI, PID::SWHID),
        ]
        .into_iter()
        .find_map(|(uri, kind)| (value == uri.trim_end_matches('/')).then_some(kind))
    }
}
fn validate_role_dates(start: Option<&str>, end: Option<&str>) -> Result<(), ValidationReport> {
    let dates = start
        .and_then(|value| value.parse::<Timestamp>().ok())
        .zip(end.and_then(|value| value.parse::<Timestamp>().ok()));
    if dates.is_some_and(|(start, end)| end < start) {
        Err(ValidationReport::from_error(
            "endDate",
            ValidationError::new("date_order").with_message("Role end must be at or after its start"),
        ))
    } else {
        Ok(())
    }
}
impl<'de> Deserialize<'de> for ActivityRaid {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        raid::MetadataIdentifier::deserialize(deserializer).map(|identifier| {
            let id = identifier.id.as_deref().unwrap_or_default().trim().to_string();
            let registry = (!Self::is_plain(&identifier)).then(|| Self::complete(identifier, &id));
            Self { id, registry }
        })
    }
}
impl From<String> for ActivityRaid {
    fn from(value: String) -> Self {
        Self {
            id: value.trim().to_string(),
            registry: None,
        }
    }
}
impl Serialize for ActivityRaid {
    /// Write only the identifier when no registry data is known.
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match &self.registry {
            | Some(registry) => registry.serialize(serializer),
            | None => serializer.serialize_str(&self.id),
        }
    }
}
impl Validate for ActivityRaid {
    fn validate(&self) -> Result<(), ValidationReport> {
        match &self.registry {
            | Some(registry) => registry.validate(),
            | None => rules::raid(&self.id).map_err(|error| ValidationReport::from_error("", error)),
        }
    }
}
