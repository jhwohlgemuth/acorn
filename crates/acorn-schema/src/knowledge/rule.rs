//! Portable ontology rule values for the allowlisted rule kinds.
use super::{is_sha256, opaque_hex, Iri, KnowledgeError, StatementId, DIGEST_PREFIX};
use acorn_core::prelude::alloc::{format, String, ToString, Vec};
use alloc::collections::BTreeSet;
use core::fmt;
use core::str::FromStr;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

const RULE_PREFIX: &str = "urn:acorn:rule:";
const RULE_TAG: &str = "rule/1";
/// Closed allowlist of executable rule kinds, matching the RDO-06 evaluator.
///
/// Any other OWL construct stays an ordinary ontology statement and is never executed (U11).
#[derive(Clone, Copy, Debug, Deserialize, Eq, Hash, JsonSchema, Ord, PartialEq, PartialOrd, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum RuleKind {
    /// `rdfs:domain`.
    Domain,
    /// `owl:inverseOf`.
    InverseOf,
    /// `owl:propertyChainAxiom`, with a body of two or more patterns.
    PropertyChain,
    /// `rdfs:range`.
    Range,
    /// `rdfs:subClassOf`.
    SubClassOf,
    /// `rdfs:subPropertyOf`.
    SubPropertyOf,
}
/// One position of a rule [`Pattern`]: a numbered variable or a fixed IRI.
#[derive(Clone, Debug, Deserialize, Eq, Hash, JsonSchema, Ord, PartialEq, PartialOrd, Serialize)]
#[serde(into = "SlotRecord", try_from = "SlotRecord")]
pub enum Slot {
    /// A fixed IRI.
    Iri(Iri),
    /// A variable, numbered within its rule.
    Variable(u8),
}
#[derive(Clone, Debug, Deserialize, JsonSchema, Serialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
enum SlotRecord {
    Iri { iri: Iri },
    Variable { index: u8 },
}
/// A rule derived from ontology axioms: a body of patterns that entails a head pattern.
///
/// The version is `sha256:` over the normalized kind, body, head and axioms, so
/// editing an axiom changes the version and invalidates the proofs that cite it.
#[derive(Clone, Debug, Deserialize, Eq, Hash, JsonSchema, Ord, PartialEq, PartialOrd, Serialize)]
#[serde(try_from = "OntologyRuleRecord")]
pub struct OntologyRule {
    id: RuleId,
    version: RuleVersion,
    kind: RuleKind,
    body: Vec<Pattern>,
    head: Pattern,
    axioms: Vec<StatementId>,
}
#[derive(Clone, Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
struct OntologyRuleRecord {
    id: RuleId,
    version: RuleVersion,
    kind: RuleKind,
    body: Vec<Pattern>,
    head: Pattern,
    axioms: Vec<StatementId>,
}
/// A triple pattern over [`Slot`] values.
#[derive(Clone, Debug, Deserialize, Eq, Hash, JsonSchema, Ord, PartialEq, PartialOrd, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Pattern {
    /// Subject slot.
    pub subject: Slot,
    /// Predicate slot.
    pub predicate: Slot,
    /// Object slot.
    pub object: Slot,
}
/// Rule identity: an absolute IRI.
///
/// RADS profile rules use `https://acorn.ornl.gov/ontology/rads/rule/<name>`;
/// rules generated from an imported ontology use [`RuleId::imported`].
#[derive(Clone, Debug, Deserialize, Eq, Hash, JsonSchema, Ord, PartialEq, PartialOrd, Serialize)]
#[serde(transparent)]
pub struct RuleId(Iri);
/// Rule version: `sha256:` and 64 lowercase hex digits over the rule definition.
#[derive(Clone, Debug, Deserialize, Eq, Hash, JsonSchema, Ord, PartialEq, PartialOrd, Serialize)]
#[serde(into = "String", try_from = "String")]
pub struct RuleVersion(String);
impl OntologyRule {
    /// Build a rule and compute its version.
    ///
    /// Axioms are sorted and deduplicated. Rejects a `PropertyChain` body with
    /// fewer than two patterns, any other kind whose body is not exactly one
    /// pattern, and a head variable that the body does not bind.
    pub fn new(id: RuleId, kind: RuleKind, body: Vec<Pattern>, head: Pattern, axioms: Vec<StatementId>) -> Result<Self, KnowledgeError> {
        let axioms = axioms.into_iter().collect::<BTreeSet<_>>().into_iter().collect::<Vec<_>>();
        let version = RuleVersion::compute(kind, &body, &head, &axioms);
        let candidate = Self {
            id,
            version,
            kind,
            body,
            head,
            axioms,
        };
        candidate.check().map(|()| candidate)
    }
    /// Ontology statements that justify the rule; they are not premises.
    pub fn axioms(&self) -> &[StatementId] {
        &self.axioms
    }
    /// Body patterns in premise order.
    pub fn body(&self) -> &[Pattern] {
        &self.body
    }
    /// Head pattern.
    pub fn head(&self) -> &Pattern {
        &self.head
    }
    /// Rule identity.
    pub fn id(&self) -> &RuleId {
        &self.id
    }
    /// Rule kind.
    pub fn kind(&self) -> RuleKind {
        self.kind
    }
    /// Version computed from the rule definition.
    pub fn version(&self) -> &RuleVersion {
        &self.version
    }
    fn check(&self) -> Result<(), KnowledgeError> {
        let body_fits = match self.kind {
            | RuleKind::PropertyChain => self.body.len() >= 2,
            | RuleKind::Domain | RuleKind::InverseOf | RuleKind::Range | RuleKind::SubClassOf | RuleKind::SubPropertyOf => self.body.len() == 1,
        };
        let bound = self.body.iter().flat_map(Pattern::variables).collect::<BTreeSet<_>>();
        let unbound = self.head.variables().find(|variable| !bound.contains(variable));
        let id = &self.id;
        let count = self.body.len();
        let kind = self.kind;
        match (body_fits, unbound) {
            | (true, None) => Ok(()),
            | (false, _) => Err(KnowledgeError::InvalidRule(format!("{id} has {count} body patterns for {kind:?}"))),
            | (true, Some(variable)) => Err(KnowledgeError::InvalidRule(format!("{id} leaves head variable ?{variable} unbound"))),
        }
    }
}
impl TryFrom<OntologyRuleRecord> for OntologyRule {
    type Error = KnowledgeError;
    fn try_from(record: OntologyRuleRecord) -> Result<Self, Self::Error> {
        let stored = record.version;
        Self::new(record.id, record.kind, record.body, record.head, record.axioms).and_then(|rule| match rule.version == stored {
            | true => Ok(rule),
            | false => Err(KnowledgeError::RuleVersion(rule.id.to_string())),
        })
    }
}
impl Pattern {
    fn parts(&self) -> [String; 3] {
        [self.subject.canonical(), self.predicate.canonical(), self.object.canonical()]
    }
    fn variables(&self) -> impl Iterator<Item = u8> + '_ {
        [&self.subject, &self.predicate, &self.object].into_iter().filter_map(Slot::variable)
    }
}
impl fmt::Display for RuleId {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.0.fmt(formatter)
    }
}
impl From<Iri> for RuleId {
    fn from(iri: Iri) -> Self {
        Self(iri)
    }
}
impl RuleId {
    /// Identity of a rule generated from an imported ontology: `opaque_id("rule", [kind, axiom ids…])`.
    pub fn imported(kind: RuleKind, axioms: &[StatementId]) -> Self {
        let parts = core::iter::once(kind.as_str())
            .chain(axioms.iter().map(StatementId::as_str))
            .collect::<Vec<_>>();
        Self(Iri(format!("{RULE_PREFIX}{}", opaque_hex(&parts))))
    }
    /// The identity as an IRI.
    pub fn as_iri(&self) -> &Iri {
        &self.0
    }
}
impl RuleKind {
    /// Serialized `snake_case` name, also used in rule identity and version.
    pub fn as_str(self) -> &'static str {
        match self {
            | Self::Domain => "domain",
            | Self::InverseOf => "inverse_of",
            | Self::PropertyChain => "property_chain",
            | Self::Range => "range",
            | Self::SubClassOf => "sub_class_of",
            | Self::SubPropertyOf => "sub_property_of",
        }
    }
}
impl fmt::Display for RuleVersion {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(&self.0)
    }
}
impl FromStr for RuleVersion {
    type Err = KnowledgeError;
    fn from_str(value: &str) -> Result<Self, Self::Err> {
        Self::try_from(value.to_string())
    }
}
impl RuleVersion {
    /// The version as `sha256:<hex>`.
    pub fn as_str(&self) -> &str {
        &self.0
    }
    fn compute(kind: RuleKind, body: &[Pattern], head: &Pattern, axioms: &[StatementId]) -> Self {
        let count = body.len().to_string();
        let slots = body.iter().chain(core::iter::once(head)).flat_map(Pattern::parts).collect::<Vec<_>>();
        let parts = [RULE_TAG, kind.as_str(), count.as_str()]
            .into_iter()
            .chain(slots.iter().map(String::as_str))
            .chain(axioms.iter().map(StatementId::as_str))
            .collect::<Vec<_>>();
        Self(format!("{DIGEST_PREFIX}{}", opaque_hex(&parts)))
    }
}
impl TryFrom<String> for RuleVersion {
    type Error = KnowledgeError;
    fn try_from(value: String) -> Result<Self, Self::Error> {
        match is_sha256(&value) {
            | true => Ok(Self(value)),
            | false => Err(KnowledgeError::InvalidRule(format!("version {value:?} is not sha256:<64 lowercase hex>"))),
        }
    }
}
impl Slot {
    fn canonical(&self) -> String {
        match self {
            | Self::Iri(iri) => format!("<{iri}>"),
            | Self::Variable(index) => format!("?{index}"),
        }
    }
    fn variable(&self) -> Option<u8> {
        match self {
            | Self::Iri(_) => None,
            | Self::Variable(index) => Some(*index),
        }
    }
}
impl TryFrom<SlotRecord> for Slot {
    type Error = KnowledgeError;
    fn try_from(record: SlotRecord) -> Result<Self, Self::Error> {
        Ok(match record {
            | SlotRecord::Iri { iri } => Self::Iri(iri),
            | SlotRecord::Variable { index } => Self::Variable(index),
        })
    }
}
impl From<Slot> for SlotRecord {
    fn from(slot: Slot) -> Self {
        match slot {
            | Slot::Iri(iri) => Self::Iri { iri },
            | Slot::Variable(index) => Self::Variable { index },
        }
    }
}
impl From<RuleVersion> for String {
    fn from(version: RuleVersion) -> Self {
        version.0
    }
}
eserde::impl_edeserialize_compat!(OntologyRule, Pattern, RuleId, RuleKind, RuleVersion, Slot);
