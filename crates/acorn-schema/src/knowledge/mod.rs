//! Portable ACORN knowledge values: terms, scoped statements, supports and rules.
//!
//! These values implement the frozen [knowledge graph public contract](https://code.ornl.gov/research-enablement/acorn/-/blob/main/crates/acorn-schema/src/knowledge/contract.md)
//! (contract version 1). They build with `alloc` and without `std`, hold no I/O,
//! clock, network or review capability, and name no third-party RDF type.
//!
//! Every value is checked when it is built or decoded: IRIs are absolute,
//! literals are well typed, scopes agree with their graph, statement IDs are
//! recomputed and every materialized statement carries at least one support.
//! Decode JSON with [`eserde::json::from_str`]; each type delegates to its
//! checked constructor. Review state, typestate markers and write capabilities
//! are deliberately absent from every serializable value.
mod concept;
mod rule;

pub use concept::Concept;
pub use rule::{OntologyRule, Pattern, RuleId, RuleKind, RuleVersion, Slot};

use acorn_core::prelude::alloc::{format, String, ToString, Vec};
use alloc::collections::{BTreeMap, BTreeSet};
use core::fmt;
use core::str::FromStr;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

/// Knowledge contract version carried by a serialized [`Materialization`].
pub const CONTRACT_VERSION: u32 = 1;
const DIGEST_PREFIX: &str = "sha256:";
/// Maximum length of an [`Iri`] in bytes of UTF-8 (contract U16).
pub const MAX_IRI_BYTES: usize = 4_096;
/// Maximum length of a [`Literal`] lexical form in bytes of UTF-8 (contract U16).
pub const MAX_LITERAL_BYTES: usize = 65_536;
const RDF_LANG_STRING: &str = "http://www.w3.org/1999/02/22-rdf-syntax-ns#langString";
const RDF_TYPE: &str = "http://www.w3.org/1999/02/22-rdf-syntax-ns#type";
const RDFS_LABEL: &str = "http://www.w3.org/2000/01/rdf-schema#label";
const STATEMENT_PREFIX: &str = "urn:acorn:statement:";
const STATEMENT_TAG: &str = "statement/1";
const XSD_ANY_URI: &str = "http://www.w3.org/2001/XMLSchema#anyURI";
const XSD_BOOLEAN: &str = "http://www.w3.org/2001/XMLSchema#boolean";
const XSD_DATE: &str = "http://www.w3.org/2001/XMLSchema#date";
const XSD_DATE_TIME: &str = "http://www.w3.org/2001/XMLSchema#dateTime";
const XSD_DECIMAL: &str = "http://www.w3.org/2001/XMLSchema#decimal";
const XSD_DOUBLE: &str = "http://www.w3.org/2001/XMLSchema#double";
const XSD_G_YEAR: &str = "http://www.w3.org/2001/XMLSchema#gYear";
const XSD_INTEGER: &str = "http://www.w3.org/2001/XMLSchema#integer";
const XSD_STRING: &str = "http://www.w3.org/2001/XMLSchema#string";
/// Source material behind one asserted support.
///
/// Ordering is total and derived, so evidence sets sort and deduplicate
/// deterministically. Agent output and fix proposals are never evidence.
#[derive(Clone, Debug, Deserialize, Eq, Hash, JsonSchema, Ord, PartialEq, PartialOrd, Serialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum Evidence {
    /// An imported concept document, ontology or nanopublication graph.
    Document {
        /// Stable source identity.
        source: String,
        /// Relative path within the source.
        path: String,
        /// Digest of the exact bytes the adapter read.
        digest: SourceDigest,
        /// Graph the statement was read from; equals the statement scope's graph.
        graph: GraphName,
        /// Role of that graph; equals the statement scope's role.
        role: GraphRole,
    },
    /// A saved RAD field.
    Field {
        /// Workspace source identity, such as a bucket.
        source: String,
        /// Normalized relative RAD path.
        path: String,
        /// Field pointer with zero-based list indexes.
        field: String,
        /// Revision of the RAD file, such as a commit, when known.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        revision: Option<String>,
        /// Digest of the RAD file bytes when the host read them.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        digest: Option<SourceDigest>,
    },
}
/// Graph a statement belongs to within its dataset.
#[derive(Clone, Debug, Deserialize, Eq, Hash, JsonSchema, Ord, PartialEq, PartialOrd, Serialize)]
#[serde(into = "GraphNameRecord", try_from = "GraphNameRecord")]
pub enum GraphName {
    /// The dataset's default graph.
    Default,
    /// A named graph.
    Named(Iri),
}
#[derive(Clone, Debug, Deserialize, JsonSchema, Serialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
enum GraphNameRecord {
    Default,
    Named { iri: Iri },
}
/// Role of one `(dataset, graph)` pair.
///
/// The role is determined by the pair and is not part of statement identity.
#[derive(Clone, Copy, Debug, Deserialize, Eq, Hash, JsonSchema, Ord, PartialEq, PartialOrd, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum GraphRole {
    /// The default graph of an imported concept document.
    Concept,
    /// The assertion graph of a nanopublication.
    NanopublicationAssertion,
    /// The head graph of a nanopublication.
    NanopublicationHead,
    /// The provenance graph of a nanopublication.
    NanopublicationProvenance,
    /// The publication-information graph of a nanopublication.
    NanopublicationPublicationInfo,
    /// A read-only ontology graph.
    Ontology,
    /// The default graph of a RAD workspace snapshot.
    Rad,
}
/// Reason a knowledge value was rejected.
#[derive(Clone, Debug, Eq, PartialEq, thiserror::Error)]
pub enum KnowledgeError {
    /// Two scopes share a `(dataset, graph)` pair but name different roles.
    #[error("Conflicting graph roles for {0}")]
    ConflictingRole(String),
    /// A concept index is not sorted by statement ID or repeats an ID.
    #[error("Concept {0} lists statements out of order or more than once")]
    ConceptOrder(String),
    /// Two materialized statements share one statement ID.
    #[error("Duplicate statement {0}")]
    DuplicateStatement(String),
    /// A derived support has no premises.
    #[error("Derived support for {0} has no premises")]
    EmptyPremises(String),
    /// Evidence does not agree with the scope of the statement it supports.
    #[error("Evidence for {0} does not match the statement scope")]
    EvidenceScope(String),
    /// A literal's lexical form is ill typed for its known datatype (U4).
    #[error("Ill-typed literal {0}")]
    IllTyped(String),
    /// Evidence lacks a required source identity.
    #[error("Incomplete evidence: {0}")]
    IncompleteEvidence(&'static str),
    /// A digest is not `sha256:` followed by 64 lowercase hex digits.
    #[error("Invalid digest {0:?}")]
    InvalidDigest(String),
    /// A value is not an absolute IRI (U6).
    #[error("Invalid IRI {0}")]
    InvalidIri(String),
    /// A language tag is malformed or carries a base direction (U5).
    #[error("Invalid language tag {0:?}")]
    InvalidLanguageTag(String),
    /// An ontology rule is malformed or its stored version differs from its definition.
    #[error("Invalid rule: {0}")]
    InvalidRule(String),
    /// A scope's role does not fit its graph name.
    #[error("Invalid scope: {0}")]
    InvalidScope(&'static str),
    /// A statement ID is not `urn:acorn:statement:` followed by 64 lowercase hex digits.
    #[error("Invalid statement identifier {0:?}")]
    InvalidStatementId(String),
    /// A literal's language and datatype disagree.
    #[error("Language tag and datatype disagree: {0}")]
    LanguageDatatype(String),
    /// A derived support names a premise absent from the materialization (U12).
    #[error("Missing premise {0}")]
    MissingPremise(String),
    /// A materialized statement has neither asserted nor derived support.
    #[error("Statement {0} has no support")]
    NoSupport(String),
    /// A derived support's premise count differs from its rule's body length.
    #[error("Premise count {actual} differs from rule body length {expected}")]
    PremiseCount {
        /// Number of premises supplied.
        actual: usize,
        /// Number of body patterns in the rule.
        expected: usize,
    },
    /// A derived support cites a rule version other than the rule's current version (U12).
    #[error("Rule version mismatch for {0}")]
    RuleVersion(String),
    /// A derived support names its own statement as a premise.
    #[error("Statement {0} is its own premise")]
    SelfPremise(String),
    /// A stored statement ID differs from the recomputed ID.
    #[error("Statement identifier {0} differs from its recomputed value")]
    StatementIdMismatch(String),
    /// A support names a different statement than the one it is attached to.
    #[error("Support for {0} is attached to another statement")]
    SupportMismatch(String),
    /// A value exceeds its byte bound (U16).
    #[error("{kind} exceeds {limit} bytes")]
    TooLong {
        /// Bounded value kind.
        kind: &'static str,
        /// Maximum length in bytes.
        limit: usize,
    },
    /// A truncated proof record is inconsistent with the kept proofs.
    #[error("Inconsistent proof truncation for {0}")]
    Truncation(String),
    /// A derived support does not rest on asserted evidence.
    #[error("Derived support for {0} does not rest on asserted evidence")]
    Ungrounded(String),
    /// A derived support names an unknown rule (U12).
    #[error("Unknown rule {0}")]
    UnknownRule(String),
    /// A serialized materialization carries an unsupported contract version (U13).
    #[error("Unsupported materialization version {0}")]
    UnsupportedVersion(u32),
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum KnownDatatype {
    AnyUri,
    Boolean,
    Date,
    DateTime,
    Decimal,
    Double,
    GYear,
    Integer,
    LangString,
    String,
}
/// Whether every derived proof of a statement was kept.
#[derive(Clone, Copy, Debug, Default, Deserialize, Eq, Hash, JsonSchema, Ord, PartialEq, PartialOrd, Serialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum ProofCompleteness {
    /// Every derived proof was kept.
    #[default]
    Complete,
    /// The evaluator dropped derived proofs beyond `limit`.
    Truncated {
        /// Maximum number of derived proofs kept per statement.
        limit: u32,
    },
}
/// Object of a [`Statement`]: an IRI or a literal.
///
/// Blank nodes, variables and quoted triples never reach a `Term`.
#[derive(Clone, Debug, Deserialize, Eq, Hash, JsonSchema, Ord, PartialEq, PartialOrd, Serialize)]
#[serde(into = "TermRecord", try_from = "TermRecord")]
pub enum Term {
    /// An IRI object.
    Iri(Iri),
    /// A literal object.
    Literal(Literal),
}
#[derive(Clone, Debug, Deserialize, JsonSchema, Serialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
enum TermRecord {
    Iri { iri: Iri },
    Literal(Literal),
}
#[derive(Clone, Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
struct AssertedRecord {
    statement: StatementId,
    evidence: Evidence,
}
/// One reason a statement holds: exactly one item of source evidence.
#[derive(Clone, Debug, Deserialize, Eq, Hash, JsonSchema, Ord, PartialEq, PartialOrd, Serialize)]
#[serde(try_from = "AssertedRecord")]
pub struct AssertedStatement {
    statement: StatementId,
    evidence: Evidence,
}
#[derive(Clone, Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
struct DerivedRecord {
    statement: StatementId,
    rule: RuleId,
    version: RuleVersion,
    premises: Vec<StatementId>,
}
/// One rule proof of a statement: the rule, its version and the premises in rule-body order.
#[derive(Clone, Debug, Deserialize, Eq, Hash, JsonSchema, Ord, PartialEq, PartialOrd, Serialize)]
#[serde(try_from = "DerivedRecord")]
pub struct DerivedStatement {
    statement: StatementId,
    rule: RuleId,
    version: RuleVersion,
    premises: Vec<StatementId>,
}
/// An absolute IRI (RFC 3987), compared by its exact code points.
///
/// IRIs are never normalized, resolved against a base or dereferenced.
#[derive(Clone, Debug, Deserialize, Eq, Hash, JsonSchema, Ord, PartialEq, PartialOrd, Serialize)]
#[serde(into = "String", try_from = "String")]
pub struct Iri(String);
/// A well-formed BCP 47 language tag, stored lowercased.
#[derive(Clone, Debug, Deserialize, Eq, Hash, JsonSchema, Ord, PartialEq, PartialOrd, Serialize)]
#[serde(into = "String", try_from = "String")]
pub struct LanguageTag(String);
/// An RDF literal with an explicit datatype.
///
/// Equality is RDF term equality: lexical form, datatype and language. Known
/// datatypes are checked; unknown datatypes are retained as opaque (U3).
#[derive(Clone, Debug, Deserialize, Eq, Hash, JsonSchema, Ord, PartialEq, PartialOrd, Serialize)]
#[serde(try_from = "LiteralRecord")]
pub struct Literal {
    lexical: String,
    datatype: Iri,
    #[serde(skip_serializing_if = "Option::is_none")]
    language: Option<LanguageTag>,
}
#[derive(Clone, Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
struct LiteralRecord {
    lexical: String,
    datatype: Iri,
    #[serde(default)]
    language: Option<LanguageTag>,
}
/// Serialized set of materialized statements, sorted by statement ID.
///
/// Decoding rejects other contract versions, duplicate statement IDs,
/// conflicting graph roles, missing premises and derived supports that do not
/// rest on asserted evidence.
#[derive(Clone, Debug, Deserialize, Eq, JsonSchema, PartialEq, Serialize)]
#[serde(try_from = "MaterializationRecord")]
pub struct Materialization {
    version: u32,
    statements: Vec<MaterializedStatement>,
}
#[derive(Clone, Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
struct MaterializationRecord {
    version: u32,
    statements: Vec<MaterializedStatement>,
}
#[derive(Clone, Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
struct MaterializedRecord {
    statement: Statement,
    #[serde(default)]
    asserted: BTreeSet<AssertedStatement>,
    #[serde(default)]
    derived: BTreeSet<DerivedStatement>,
    #[serde(default)]
    proofs: ProofCompleteness,
}
/// A statement with every asserted and derived support that holds it.
///
/// Both support sets may be non-empty at once; at least one always is.
#[derive(Clone, Debug, Deserialize, Eq, JsonSchema, PartialEq, Serialize)]
#[serde(try_from = "MaterializedRecord")]
pub struct MaterializedStatement {
    statement: Statement,
    asserted: BTreeSet<AssertedStatement>,
    derived: BTreeSet<DerivedStatement>,
    proofs: ProofCompleteness,
}
/// The bounded input and graph a statement belongs to, with the graph's role.
#[derive(Clone, Debug, Deserialize, Eq, Hash, JsonSchema, Ord, PartialEq, PartialOrd, Serialize)]
#[serde(try_from = "ScopeRecord")]
pub struct Scope {
    dataset: Iri,
    graph: GraphName,
    role: GraphRole,
}
#[derive(Clone, Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
struct ScopeRecord {
    dataset: Iri,
    graph: GraphName,
    role: GraphRole,
}
/// SHA-256 of the exact bytes an adapter read: `sha256:` and 64 lowercase hex digits.
///
/// A digest never takes part in statement identity and is never verification.
#[derive(Clone, Debug, Deserialize, Eq, Hash, JsonSchema, Ord, PartialEq, PartialOrd, Serialize)]
#[serde(into = "String", try_from = "String")]
pub struct SourceDigest(String);
/// One fact in one scope, identified by a hash of its scope and triple.
#[derive(Clone, Debug, Deserialize, Eq, Hash, JsonSchema, Ord, PartialEq, PartialOrd, Serialize)]
#[serde(try_from = "StatementRecord")]
pub struct Statement {
    id: StatementId,
    scope: Scope,
    subject: Iri,
    predicate: Iri,
    object: Term,
}
/// Statement identity: `urn:acorn:statement:` and 64 lowercase hex digits.
#[derive(Clone, Debug, Deserialize, Eq, Hash, JsonSchema, Ord, PartialEq, PartialOrd, Serialize)]
#[serde(into = "String", try_from = "String")]
pub struct StatementId(Iri);
#[derive(Clone, Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
struct StatementRecord {
    id: StatementId,
    scope: Scope,
    subject: Iri,
    predicate: Iri,
    object: Term,
}
impl AssertedStatement {
    /// Build an asserted support, rejecting evidence without a source identity.
    pub fn new(statement: StatementId, evidence: Evidence) -> Result<Self, KnowledgeError> {
        evidence.check().map(|()| Self { statement, evidence })
    }
    /// Evidence behind this support.
    pub fn evidence(&self) -> &Evidence {
        &self.evidence
    }
    /// Statement this support holds.
    pub fn statement(&self) -> &StatementId {
        &self.statement
    }
}
impl TryFrom<AssertedRecord> for AssertedStatement {
    type Error = KnowledgeError;
    fn try_from(record: AssertedRecord) -> Result<Self, Self::Error> {
        Self::new(record.statement, record.evidence)
    }
}
impl DerivedStatement {
    /// Build a derived support for `statement` from `rule` and its premises in rule-body order.
    ///
    /// Rejects a premise count that differs from the rule body and a premise equal to `statement`.
    pub fn new(statement: StatementId, rule: &OntologyRule, premises: Vec<StatementId>) -> Result<Self, KnowledgeError> {
        let candidate = Self {
            statement,
            rule: rule.id().clone(),
            version: rule.version().clone(),
            premises,
        };
        candidate.check_rule(rule).and_then(|()| candidate.check()).map(|()| candidate)
    }
    /// Premise statement IDs in rule-body order.
    pub fn premises(&self) -> &[StatementId] {
        &self.premises
    }
    /// Rule that produced this proof.
    pub fn rule(&self) -> &RuleId {
        &self.rule
    }
    /// Statement this proof holds.
    pub fn statement(&self) -> &StatementId {
        &self.statement
    }
    /// Version of the rule definition that produced this proof.
    pub fn version(&self) -> &RuleVersion {
        &self.version
    }
    fn check(&self) -> Result<(), KnowledgeError> {
        let own_premise = self.premises.contains(&self.statement);
        match (self.premises.is_empty(), own_premise) {
            | (false, false) => Ok(()),
            | (true, _) => Err(KnowledgeError::EmptyPremises(self.statement.to_string())),
            | (false, true) => Err(KnowledgeError::SelfPremise(self.statement.to_string())),
        }
    }
    fn check_rule(&self, rule: &OntologyRule) -> Result<(), KnowledgeError> {
        let expected = rule.body().len();
        let actual = self.premises.len();
        match (self.rule == *rule.id(), self.version == *rule.version()) {
            | (true, true) if actual == expected => Ok(()),
            | (true, true) => Err(KnowledgeError::PremiseCount { actual, expected }),
            | (true, false) => Err(KnowledgeError::RuleVersion(self.rule.to_string())),
            | (false, _) => Err(KnowledgeError::UnknownRule(self.rule.to_string())),
        }
    }
}
impl TryFrom<DerivedRecord> for DerivedStatement {
    type Error = KnowledgeError;
    fn try_from(record: DerivedRecord) -> Result<Self, Self::Error> {
        let candidate = Self {
            statement: record.statement,
            rule: record.rule,
            version: record.version,
            premises: record.premises,
        };
        candidate.check().map(|()| candidate)
    }
}
impl Evidence {
    /// Stable source identity of this evidence.
    pub fn source(&self) -> &str {
        match self {
            | Self::Document { source, .. } | Self::Field { source, .. } => source,
        }
    }
    /// Relative path of this evidence within its source.
    pub fn path(&self) -> &str {
        match self {
            | Self::Document { path, .. } | Self::Field { path, .. } => path,
        }
    }
    /// Whether this evidence may support a statement in `scope`.
    ///
    /// Document evidence must name the scope's graph and role; field evidence supports RAD scopes only.
    pub fn fits(&self, scope: &Scope) -> bool {
        match self {
            | Self::Document { graph, role, .. } => *graph == scope.graph && *role == scope.role,
            | Self::Field { .. } => scope.role == GraphRole::Rad,
        }
    }
    fn check(&self) -> Result<(), KnowledgeError> {
        let empty_revision = matches!(self, Self::Field { revision: Some(revision), .. } if revision.is_empty());
        match (self.source().is_empty(), self.path().is_empty(), empty_revision) {
            | (false, false, false) => Ok(()),
            | (true, _, _) => Err(KnowledgeError::IncompleteEvidence("source is empty")),
            | (false, true, _) => Err(KnowledgeError::IncompleteEvidence("path is empty")),
            | (false, false, true) => Err(KnowledgeError::IncompleteEvidence("revision is empty")),
        }
    }
}
impl GraphName {
    fn as_hash_part(&self) -> &str {
        match self {
            | Self::Default => "",
            | Self::Named(iri) => iri.as_str(),
        }
    }
}
impl TryFrom<GraphNameRecord> for GraphName {
    type Error = KnowledgeError;
    fn try_from(record: GraphNameRecord) -> Result<Self, Self::Error> {
        Ok(match record {
            | GraphNameRecord::Default => Self::Default,
            | GraphNameRecord::Named { iri } => Self::Named(iri),
        })
    }
}
impl From<GraphName> for GraphNameRecord {
    fn from(graph: GraphName) -> Self {
        match graph {
            | GraphName::Default => Self::Default,
            | GraphName::Named(iri) => Self::Named { iri },
        }
    }
}
impl GraphRole {
    /// Whether a graph with this role may be named `graph`.
    ///
    /// RAD statements live in the default graph; nanopublication roles name graphs.
    pub fn fits(self, graph: &GraphName) -> bool {
        match self {
            | Self::Concept | Self::Ontology => true,
            | Self::Rad => *graph == GraphName::Default,
            | Self::NanopublicationAssertion | Self::NanopublicationHead | Self::NanopublicationProvenance | Self::NanopublicationPublicationInfo => {
                matches!(graph, GraphName::Named(_))
            }
        }
    }
}
impl AsRef<str> for Iri {
    fn as_ref(&self) -> &str {
        &self.0
    }
}
impl fmt::Display for Iri {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(&self.0)
    }
}
impl FromStr for Iri {
    type Err = KnowledgeError;
    fn from_str(value: &str) -> Result<Self, Self::Err> {
        Self::try_from(value.to_string())
    }
}
impl Iri {
    /// The IRI exactly as written.
    pub fn as_str(&self) -> &str {
        &self.0
    }
}
impl TryFrom<&str> for Iri {
    type Error = KnowledgeError;
    fn try_from(value: &str) -> Result<Self, Self::Error> {
        Self::try_from(value.to_string())
    }
}
impl TryFrom<String> for Iri {
    type Error = KnowledgeError;
    fn try_from(value: String) -> Result<Self, Self::Error> {
        let too_long = value.len() > MAX_IRI_BYTES;
        let parsed = fluent_uri::Iri::parse(value.as_str()).map(|_| ()).map_err(|error| error.to_string());
        if too_long {
            Err(KnowledgeError::TooLong {
                kind: "IRI",
                limit: MAX_IRI_BYTES,
            })
        } else {
            match parsed {
                | Ok(()) => Ok(Self(value)),
                | Err(reason) => Err(KnowledgeError::InvalidIri(format!("{value:?}: {reason}"))),
            }
        }
    }
}
impl KnownDatatype {
    fn accepts(self, lexical: &str) -> bool {
        match self {
            | Self::AnyUri => fluent_uri::IriRef::parse(lexical).is_ok(),
            | Self::Boolean => matches!(lexical, "true" | "false" | "1" | "0"),
            | Self::Date => is_date(strip_timezone(lexical)),
            | Self::DateTime => is_date_time(strip_timezone(lexical)),
            | Self::Decimal => is_decimal(lexical),
            | Self::Double => is_double(lexical),
            | Self::GYear => is_year(strip_sign(strip_timezone(lexical))),
            | Self::Integer => is_integer(lexical),
            | Self::LangString | Self::String => true,
        }
    }
    fn from_iri(datatype: &str) -> Option<Self> {
        match datatype {
            | XSD_ANY_URI => Some(Self::AnyUri),
            | XSD_BOOLEAN => Some(Self::Boolean),
            | XSD_DATE => Some(Self::Date),
            | XSD_DATE_TIME => Some(Self::DateTime),
            | XSD_DECIMAL => Some(Self::Decimal),
            | XSD_DOUBLE => Some(Self::Double),
            | XSD_G_YEAR => Some(Self::GYear),
            | XSD_INTEGER => Some(Self::Integer),
            | RDF_LANG_STRING => Some(Self::LangString),
            | XSD_STRING => Some(Self::String),
            | _ => None,
        }
    }
}
impl fmt::Display for LanguageTag {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(&self.0)
    }
}
impl FromStr for LanguageTag {
    type Err = KnowledgeError;
    fn from_str(value: &str) -> Result<Self, Self::Err> {
        Self::try_from(value.to_string())
    }
}
impl LanguageTag {
    /// The lowercased tag.
    pub fn as_str(&self) -> &str {
        &self.0
    }
}
impl TryFrom<String> for LanguageTag {
    type Error = KnowledgeError;
    fn try_from(value: String) -> Result<Self, Self::Error> {
        let subtags = value.split('-').collect::<Vec<_>>();
        let well_formed = subtags.split_first().is_some_and(|(primary, rest)| {
            let singleton = primary.eq_ignore_ascii_case("x") || primary.eq_ignore_ascii_case("i");
            let language = (2..=8).contains(&primary.len()) && primary.bytes().all(|byte| byte.is_ascii_alphabetic());
            let extensions = rest
                .iter()
                .all(|subtag| (1..=8).contains(&subtag.len()) && subtag.bytes().all(|byte| byte.is_ascii_alphanumeric()));
            (language || (singleton && !rest.is_empty())) && extensions
        });
        match well_formed {
            | true => Ok(Self(value.to_ascii_lowercase())),
            | false => Err(KnowledgeError::InvalidLanguageTag(value)),
        }
    }
}
impl Literal {
    /// Build a literal, checking its bound, its language against its datatype and known lexical forms.
    pub fn new(lexical: impl Into<String>, datatype: Iri, language: Option<LanguageTag>) -> Result<Self, KnowledgeError> {
        Self::try_from(LiteralRecord {
            lexical: lexical.into(),
            datatype,
            language,
        })
    }
    /// Build a language-tagged `rdf:langString` literal.
    pub fn language_tagged(lexical: impl Into<String>, language: LanguageTag) -> Result<Self, KnowledgeError> {
        Self::new(lexical, Iri(RDF_LANG_STRING.to_string()), Some(language))
    }
    /// Build a plain `xsd:string` literal.
    pub fn string(lexical: impl Into<String>) -> Result<Self, KnowledgeError> {
        Self::new(lexical, Iri(XSD_STRING.to_string()), None)
    }
    /// Explicit datatype IRI.
    pub fn datatype(&self) -> &Iri {
        &self.datatype
    }
    /// Whether the datatype is one the contract checks.
    pub fn is_known_datatype(&self) -> bool {
        KnownDatatype::from_iri(self.datatype.as_str()).is_some()
    }
    /// Lowercased language tag of an `rdf:langString` literal.
    pub fn language(&self) -> Option<&LanguageTag> {
        self.language.as_ref()
    }
    /// Lexical form exactly as decoded.
    pub fn lexical(&self) -> &str {
        &self.lexical
    }
    /// N-Triples term syntax with an explicit datatype, or a lowercased language tag.
    pub fn to_ntriples(&self) -> String {
        let escaped = escape_ntriples(&self.lexical);
        match &self.language {
            | Some(language) => format!("\"{escaped}\"@{language}"),
            | None => format!("\"{escaped}\"^^<{}>", self.datatype),
        }
    }
}
impl TryFrom<LiteralRecord> for Literal {
    type Error = KnowledgeError;
    fn try_from(record: LiteralRecord) -> Result<Self, Self::Error> {
        let too_long = record.lexical.len() > MAX_LITERAL_BYTES;
        let datatype = record.datatype.as_str();
        let language_string = datatype == RDF_LANG_STRING;
        let well_typed = KnownDatatype::from_iri(datatype).is_none_or(|known| known.accepts(&record.lexical));
        let language = match (record.language.is_some(), language_string) {
            | (true, false) => Err(KnowledgeError::LanguageDatatype(format!("language tag with datatype {datatype}"))),
            | (false, true) => Err(KnowledgeError::LanguageDatatype("rdf:langString without a language tag".to_string())),
            | _ if !well_typed => Err(KnowledgeError::IllTyped(format!("{:?}^^<{datatype}>", record.lexical))),
            | (true, true) | (false, false) => Ok(()),
        };
        if too_long {
            Err(KnowledgeError::TooLong {
                kind: "literal",
                limit: MAX_LITERAL_BYTES,
            })
        } else {
            language.map(|()| Self {
                lexical: record.lexical,
                datatype: record.datatype,
                language: record.language,
            })
        }
    }
}
impl Materialization {
    /// Collect materialized statements, sorted by statement ID, and check them together.
    pub fn new(statements: Vec<MaterializedStatement>) -> Result<Self, KnowledgeError> {
        Self::try_from(MaterializationRecord {
            version: CONTRACT_VERSION,
            statements,
        })
    }
    /// Check every derived support against the active rules (U12).
    ///
    /// Rejects an unknown rule ID, a stale rule version and a premise count that differs from the rule body.
    pub fn check_rules(&self, rules: &[OntologyRule]) -> Result<(), KnowledgeError> {
        self.statements
            .iter()
            .flat_map(|statement| statement.derived.iter())
            .try_for_each(|support| {
                rules.iter().find(|rule| rule.id() == support.rule()).map_or_else(
                    || Err(KnowledgeError::UnknownRule(support.rule.to_string())),
                    |rule| support.check_rule(rule),
                )
            })
    }
    /// Materialized statement with `id`, if present.
    pub fn get(&self, id: &StatementId) -> Option<&MaterializedStatement> {
        self.statements
            .binary_search_by(|statement| statement.statement.id.cmp(id))
            .ok()
            .and_then(|index| self.statements.get(index))
    }
    /// Materialized statements sorted by statement ID.
    pub fn statements(&self) -> &[MaterializedStatement] {
        &self.statements
    }
    /// Contract version of this materialization.
    pub fn version(&self) -> u32 {
        self.version
    }
    fn check(&self) -> Result<(), KnowledgeError> {
        let duplicate = self.statements.windows(2).find_map(|pair| match pair {
            | [left, right] if left.statement.id == right.statement.id => Some(right.statement.id.to_string()),
            | _ => None,
        });
        let roles = self
            .statements
            .iter()
            .map(|statement| {
                (
                    (&statement.statement.scope.dataset, &statement.statement.scope.graph),
                    statement.statement.scope.role,
                )
            })
            .collect::<BTreeMap<_, _>>();
        let conflict = self.statements.iter().map(|statement| &statement.statement.scope).find(|scope| {
            let role = roles.get(&(&scope.dataset, &scope.graph));
            role != Some(&scope.role)
        });
        let ids = self.statements.iter().map(|statement| &statement.statement.id).collect::<BTreeSet<_>>();
        let premises = || {
            self.statements
                .iter()
                .flat_map(|statement| statement.derived.iter())
                .flat_map(|support| support.premises.iter())
        };
        let missing = premises().find(|premise| !ids.contains(premise));
        let grounded = self.grounded();
        let ungrounded = self
            .statements
            .iter()
            .flat_map(|statement| statement.derived.iter())
            .find(|support| support.premises.iter().any(|premise| !grounded.contains(premise)));
        match (duplicate, conflict, missing, ungrounded) {
            | _ if self.version != CONTRACT_VERSION => Err(KnowledgeError::UnsupportedVersion(self.version)),
            | (None, None, None, None) => Ok(()),
            | (Some(id), _, _, _) => Err(KnowledgeError::DuplicateStatement(id)),
            | (None, Some(scope), _, _) => Err(KnowledgeError::ConflictingRole(format!("{:?} in {}", scope.graph, scope.dataset))),
            | (None, None, Some(premise), _) => Err(KnowledgeError::MissingPremise(premise.to_string())),
            | (None, None, None, Some(support)) => Err(KnowledgeError::Ungrounded(support.statement.to_string())),
        }
    }
    fn grounded(&self) -> BTreeSet<&StatementId> {
        let asserted = self
            .statements
            .iter()
            .filter(|statement| statement.is_asserted())
            .map(|statement| &statement.statement.id)
            .collect::<BTreeSet<_>>();
        core::iter::successors(Some(asserted), |grounded| {
            let next = self
                .statements
                .iter()
                .filter(|statement| {
                    statement
                        .derived
                        .iter()
                        .any(|support| support.premises.iter().all(|premise| grounded.contains(premise)))
                })
                .map(|statement| &statement.statement.id)
                .chain(grounded.iter().copied())
                .collect::<BTreeSet<_>>();
            (next.len() > grounded.len()).then_some(next)
        })
        .last()
        .unwrap_or_default()
    }
}
impl TryFrom<MaterializationRecord> for Materialization {
    type Error = KnowledgeError;
    fn try_from(record: MaterializationRecord) -> Result<Self, Self::Error> {
        let mut statements = record.statements;
        statements.sort_by(|left, right| left.statement.id.cmp(&right.statement.id));
        let candidate = Self {
            version: record.version,
            statements,
        };
        candidate.check().map(|()| candidate)
    }
}
impl MaterializedStatement {
    /// Collect the supports of `statement`, rejecting a statement with no support,
    /// a support for another statement and evidence outside the statement's scope.
    pub fn new(
        statement: Statement,
        asserted: BTreeSet<AssertedStatement>,
        derived: BTreeSet<DerivedStatement>,
        proofs: ProofCompleteness,
    ) -> Result<Self, KnowledgeError> {
        Self::try_from(MaterializedRecord {
            statement,
            asserted,
            derived,
            proofs,
        })
    }
    /// Asserted supports, ordered by evidence.
    pub fn asserted(&self) -> &BTreeSet<AssertedStatement> {
        &self.asserted
    }
    /// Derived supports, ordered by rule, version and premises.
    pub fn derived(&self) -> &BTreeSet<DerivedStatement> {
        &self.derived
    }
    /// Whether the statement has direct source evidence.
    pub fn is_asserted(&self) -> bool {
        !self.asserted.is_empty()
    }
    /// Whether the statement has at least one rule proof.
    pub fn is_derived(&self) -> bool {
        !self.derived.is_empty()
    }
    /// Whether every derived proof was kept.
    pub fn proofs(&self) -> ProofCompleteness {
        self.proofs
    }
    /// The supported statement.
    pub fn statement(&self) -> &Statement {
        &self.statement
    }
    fn check(&self) -> Result<(), KnowledgeError> {
        let id = &self.statement.id;
        let unsupported = !self.is_asserted() && !self.is_derived();
        let foreign = self
            .asserted
            .iter()
            .map(AssertedStatement::statement)
            .chain(self.derived.iter().map(DerivedStatement::statement))
            .find(|support| *support != id);
        let outside = self.asserted.iter().find(|support| !support.evidence.fits(&self.statement.scope));
        let truncation = match self.proofs {
            | ProofCompleteness::Complete => false,
            | ProofCompleteness::Truncated { limit } => limit == 0 || usize::try_from(limit).is_ok_and(|limit| self.derived.len() > limit),
        };
        match (unsupported, foreign, outside, truncation) {
            | (false, None, None, false) => Ok(()),
            | (true, _, _, _) => Err(KnowledgeError::NoSupport(id.to_string())),
            | (false, Some(_), _, _) => Err(KnowledgeError::SupportMismatch(id.to_string())),
            | (false, None, Some(_), _) => Err(KnowledgeError::EvidenceScope(id.to_string())),
            | (false, None, None, true) => Err(KnowledgeError::Truncation(id.to_string())),
        }
    }
}
impl TryFrom<MaterializedRecord> for MaterializedStatement {
    type Error = KnowledgeError;
    fn try_from(record: MaterializedRecord) -> Result<Self, Self::Error> {
        let candidate = Self {
            statement: record.statement,
            asserted: record.asserted,
            derived: record.derived,
            proofs: record.proofs,
        };
        candidate.check().map(|()| candidate)
    }
}
impl Scope {
    /// Build a scope, rejecting a role that does not fit the graph name.
    pub fn new(dataset: Iri, graph: GraphName, role: GraphRole) -> Result<Self, KnowledgeError> {
        Self::try_from(ScopeRecord { dataset, graph, role })
    }
    /// Bounded input this scope belongs to.
    pub fn dataset(&self) -> &Iri {
        &self.dataset
    }
    /// Graph within the dataset.
    pub fn graph(&self) -> &GraphName {
        &self.graph
    }
    /// Role of the graph.
    pub fn role(&self) -> GraphRole {
        self.role
    }
}
impl TryFrom<ScopeRecord> for Scope {
    type Error = KnowledgeError;
    fn try_from(record: ScopeRecord) -> Result<Self, Self::Error> {
        if record.role.fits(&record.graph) {
            Ok(Self {
                dataset: record.dataset,
                graph: record.graph,
                role: record.role,
            })
        } else {
            Err(KnowledgeError::InvalidScope("graph role does not fit the graph name"))
        }
    }
}
impl fmt::Display for SourceDigest {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(&self.0)
    }
}
impl FromStr for SourceDigest {
    type Err = KnowledgeError;
    fn from_str(value: &str) -> Result<Self, Self::Err> {
        Self::try_from(value.to_string())
    }
}
impl SourceDigest {
    /// The digest as `sha256:<hex>`.
    pub fn as_str(&self) -> &str {
        &self.0
    }
}
impl TryFrom<String> for SourceDigest {
    type Error = KnowledgeError;
    fn try_from(value: String) -> Result<Self, Self::Error> {
        match is_sha256(&value) {
            | true => Ok(Self(value)),
            | false => Err(KnowledgeError::InvalidDigest(value)),
        }
    }
}
impl Statement {
    /// Build a statement in `scope`, computing its identity from the scope and triple.
    pub fn new(scope: Scope, subject: Iri, predicate: Iri, object: Term) -> Self {
        let id = StatementId::compute(&scope, &subject, &predicate, &object);
        Self {
            id,
            scope,
            subject,
            predicate,
            object,
        }
    }
    /// Scoped statement identity.
    pub fn id(&self) -> &StatementId {
        &self.id
    }
    /// Object term.
    pub fn object(&self) -> &Term {
        &self.object
    }
    /// Predicate IRI.
    pub fn predicate(&self) -> &Iri {
        &self.predicate
    }
    /// Scope the fact holds in.
    pub fn scope(&self) -> &Scope {
        &self.scope
    }
    /// Subject IRI.
    pub fn subject(&self) -> &Iri {
        &self.subject
    }
}
impl TryFrom<StatementRecord> for Statement {
    type Error = KnowledgeError;
    fn try_from(record: StatementRecord) -> Result<Self, Self::Error> {
        let statement = Self::new(record.scope, record.subject, record.predicate, record.object);
        match statement.id == record.id {
            | true => Ok(statement),
            | false => Err(KnowledgeError::StatementIdMismatch(record.id.to_string())),
        }
    }
}
impl fmt::Display for StatementId {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.0.fmt(formatter)
    }
}
impl FromStr for StatementId {
    type Err = KnowledgeError;
    fn from_str(value: &str) -> Result<Self, Self::Err> {
        Self::try_from(value.to_string())
    }
}
impl StatementId {
    /// The identifier as an IRI.
    pub fn as_iri(&self) -> &Iri {
        &self.0
    }
    /// The identifier as written.
    pub fn as_str(&self) -> &str {
        self.0.as_str()
    }
    fn compute(scope: &Scope, subject: &Iri, predicate: &Iri, object: &Term) -> Self {
        let object = object.to_ntriples();
        let parts = [
            STATEMENT_TAG,
            scope.dataset.as_str(),
            scope.graph.as_hash_part(),
            subject.as_str(),
            predicate.as_str(),
            object.as_str(),
        ];
        Self(Iri(format!("{STATEMENT_PREFIX}{}", opaque_hex(&parts))))
    }
}
impl TryFrom<String> for StatementId {
    type Error = KnowledgeError;
    fn try_from(value: String) -> Result<Self, Self::Error> {
        let well_formed = value.strip_prefix(STATEMENT_PREFIX).is_some_and(is_lower_hex);
        match well_formed {
            | true => Ok(Self(Iri(value))),
            | false => Err(KnowledgeError::InvalidStatementId(value)),
        }
    }
}
impl From<Iri> for String {
    fn from(iri: Iri) -> Self {
        iri.0
    }
}
impl From<LanguageTag> for String {
    fn from(tag: LanguageTag) -> Self {
        tag.0
    }
}
impl From<SourceDigest> for String {
    fn from(digest: SourceDigest) -> Self {
        digest.0
    }
}
impl From<StatementId> for String {
    fn from(id: StatementId) -> Self {
        id.0 .0
    }
}
impl From<Iri> for Term {
    fn from(iri: Iri) -> Self {
        Self::Iri(iri)
    }
}
impl From<Literal> for Term {
    fn from(literal: Literal) -> Self {
        Self::Literal(literal)
    }
}
impl Term {
    /// N-Triples term syntax used in statement identity.
    pub fn to_ntriples(&self) -> String {
        match self {
            | Self::Iri(iri) => format!("<{iri}>"),
            | Self::Literal(literal) => literal.to_ntriples(),
        }
    }
}
impl TryFrom<TermRecord> for Term {
    type Error = KnowledgeError;
    fn try_from(record: TermRecord) -> Result<Self, Self::Error> {
        Ok(match record {
            | TermRecord::Iri { iri } => Self::Iri(iri),
            | TermRecord::Literal(literal) => Self::Literal(literal),
        })
    }
}
impl From<Term> for TermRecord {
    fn from(term: Term) -> Self {
        match term {
            | Term::Iri(iri) => Self::Iri { iri },
            | Term::Literal(literal) => Self::Literal(literal),
        }
    }
}
eserde::impl_edeserialize_compat!(
    AssertedStatement,
    DerivedStatement,
    Evidence,
    GraphName,
    GraphRole,
    Iri,
    LanguageTag,
    Literal,
    Materialization,
    MaterializedStatement,
    ProofCompleteness,
    Scope,
    SourceDigest,
    Statement,
    StatementId,
    Term
);
fn days_in_month(year: &str, month: u8) -> u8 {
    let tail = year
        .get(year.len().saturating_sub(4)..)
        .and_then(|digits| digits.parse::<u16>().ok())
        .unwrap_or(1);
    let leap = (tail % 4 == 0 && tail % 100 != 0) || tail % 400 == 0;
    match month {
        | 2 if leap => 29,
        | 2 => 28,
        | 4 | 6 | 9 | 11 => 30,
        | _ => 31,
    }
}
fn digits(value: &str) -> bool {
    !value.is_empty() && value.bytes().all(|byte| byte.is_ascii_digit())
}
fn escape_ntriples(value: &str) -> String {
    value
        .chars()
        .map(|character| match character {
            | '\\' => "\\\\".to_string(),
            | '"' => "\\\"".to_string(),
            | '\n' => "\\n".to_string(),
            | '\r' => "\\r".to_string(),
            | '\t' => "\\t".to_string(),
            | character if character.is_control() => format!("\\u{:04X}", u32::from(character)),
            | character => character.to_string(),
        })
        .collect()
}
fn is_date(value: &str) -> bool {
    match strip_sign(value).split('-').collect::<Vec<_>>().as_slice() {
        | [year, month, day] => {
            let month_number = number_at_most(month, 12).filter(|number| *number > 0);
            let day_number = month_number.and_then(|number| number_at_most(day, days_in_month(year, number)));
            is_year(year) && day_number.is_some_and(|number| number > 0)
        }
        | _ => false,
    }
}
fn is_date_time(value: &str) -> bool {
    value.split_once('T').is_some_and(|(date, time)| is_date(date) && is_time(time))
}
fn is_decimal(value: &str) -> bool {
    let unsigned = value.strip_prefix(['+', '-']).unwrap_or(value);
    match unsigned.split_once('.') {
        | Some((whole, fraction)) => {
            let present = !whole.is_empty() || !fraction.is_empty();
            present && (whole.is_empty() || digits(whole)) && (fraction.is_empty() || digits(fraction))
        }
        | None => digits(unsigned),
    }
}
fn is_double(value: &str) -> bool {
    let special = matches!(value, "INF" | "+INF" | "-INF" | "NaN");
    let finite = match value.split_once(['e', 'E']) {
        | Some((mantissa, exponent)) => is_decimal(mantissa) && is_integer(exponent),
        | None => is_decimal(value),
    };
    special || finite
}
fn is_integer(value: &str) -> bool {
    digits(value.strip_prefix(['+', '-']).unwrap_or(value))
}
fn is_lower_hex(value: &str) -> bool {
    value.len() == 64 && value.bytes().all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte))
}
fn is_offset(zone: &str) -> bool {
    let clock = zone.strip_prefix(['+', '-']).and_then(|rest| rest.split_once(':'));
    clock.is_some_and(|(hours, minutes)| {
        let hours = number_at_most(hours, 14);
        let minutes = number_at_most(minutes, 59);
        hours.zip(minutes).is_some_and(|(hours, minutes)| hours < 14 || minutes == 0)
    })
}
fn is_sha256(value: &str) -> bool {
    value.strip_prefix(DIGEST_PREFIX).is_some_and(is_lower_hex)
}
fn is_time(value: &str) -> bool {
    let (clock, fraction) = value.split_once('.').map_or((value, None), |(clock, fraction)| (clock, Some(fraction)));
    let fraction_ok = fraction.is_none_or(digits);
    match clock.split(':').collect::<Vec<_>>().as_slice() {
        | [hours, minutes, seconds] => {
            let zero_fraction = fraction.is_none_or(|fraction| fraction.bytes().all(|byte| byte == b'0'));
            let midnight = *hours == "24" && *minutes == "00" && *seconds == "00" && zero_fraction;
            let regular = number_at_most(hours, 23).is_some() && number_at_most(minutes, 59).is_some() && number_at_most(seconds, 59).is_some();
            fraction_ok && (midnight || regular)
        }
        | _ => false,
    }
}
fn is_year(value: &str) -> bool {
    digits(value) && (value.len() == 4 || (value.len() > 4 && !value.starts_with('0')))
}
fn number_at_most(value: &str, max: u8) -> Option<u8> {
    let two_digits = value.len() == 2 && digits(value);
    two_digits.then(|| value.parse::<u8>().ok()).flatten().filter(|number| *number <= max)
}
fn opaque_hex(parts: &[&str]) -> String {
    let hash = parts.iter().fold(Sha256::new(), |hash, part| {
        let length = u64::try_from(part.len()).unwrap_or(u64::MAX);
        hash.chain_update(length.to_be_bytes()).chain_update(part.as_bytes())
    });
    data_encoding::HEXLOWER.encode(&hash.finalize())
}
fn strip_sign(value: &str) -> &str {
    value.strip_prefix('-').unwrap_or(value)
}
fn strip_timezone(value: &str) -> &str {
    let zulu = value.strip_suffix('Z');
    let offset = value
        .len()
        .checked_sub(6)
        .and_then(|at| value.get(..at).zip(value.get(at..)))
        .filter(|(_, zone)| is_offset(zone))
        .map(|(body, _)| body);
    zulu.or(offset).unwrap_or(value)
}

#[cfg(test)]
mod tests;
