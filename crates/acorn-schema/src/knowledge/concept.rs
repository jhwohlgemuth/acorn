//! Read-only concept index over materialized statements.
use super::{Iri, KnowledgeError, Materialization, Scope, StatementId, RDFS_LABEL, RDF_TYPE};
use acorn_core::prelude::alloc::{ToString, Vec};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

/// One subject in one scope, indexed by its `rdf:type` and `rdfs:label` statements.
///
/// A concept is never authored separately: build it with [`Concept::index`].
/// Its lists include derived statements, so a class can be explained by its
/// proof, and an unknown class is kept as an opaque IRI (U2).
#[derive(Clone, Debug, Deserialize, Eq, Hash, JsonSchema, Ord, PartialEq, PartialOrd, Serialize)]
#[serde(try_from = "ConceptRecord")]
pub struct Concept {
    iri: Iri,
    scope: Scope,
    types: Vec<StatementId>,
    labels: Vec<StatementId>,
}
#[derive(Clone, Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
struct ConceptRecord {
    iri: Iri,
    scope: Scope,
    types: Vec<StatementId>,
    labels: Vec<StatementId>,
}
impl Concept {
    /// Index the `rdf:type` and `rdfs:label` statements about `iri` in `scope`, sorted by statement ID.
    pub fn index(materialization: &Materialization, iri: Iri, scope: Scope) -> Self {
        let about = materialization
            .statements()
            .iter()
            .map(|materialized| materialized.statement())
            .filter(|statement| *statement.subject() == iri && *statement.scope() == scope)
            .collect::<Vec<_>>();
        let with_predicate = |predicate: &str| {
            about
                .iter()
                .filter(|statement| statement.predicate().as_str() == predicate)
                .map(|statement| statement.id().clone())
                .collect::<Vec<_>>()
        };
        let types = with_predicate(RDF_TYPE);
        let labels = with_predicate(RDFS_LABEL);
        Self { iri, scope, types, labels }
    }
    /// Subject IRI.
    pub fn iri(&self) -> &Iri {
        &self.iri
    }
    /// `rdfs:label` statements, sorted by statement ID.
    pub fn labels(&self) -> &[StatementId] {
        &self.labels
    }
    /// Scope the concept is indexed in.
    pub fn scope(&self) -> &Scope {
        &self.scope
    }
    /// `rdf:type` statements, sorted by statement ID.
    pub fn types(&self) -> &[StatementId] {
        &self.types
    }
}
impl TryFrom<ConceptRecord> for Concept {
    type Error = KnowledgeError;
    fn try_from(record: ConceptRecord) -> Result<Self, Self::Error> {
        let ordered = |ids: &[StatementId]| ids.windows(2).all(|pair| matches!(pair, [left, right] if left < right));
        if ordered(&record.types) && ordered(&record.labels) {
            Ok(Self {
                iri: record.iri,
                scope: record.scope,
                types: record.types,
                labels: record.labels,
            })
        } else {
            Err(KnowledgeError::ConceptOrder(record.iri.to_string()))
        }
    }
}
eserde::impl_edeserialize_compat!(Concept);
