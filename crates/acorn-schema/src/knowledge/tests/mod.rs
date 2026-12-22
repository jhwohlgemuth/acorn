#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::indexing_slicing,
    clippy::arithmetic_side_effects
)]

use crate::knowledge::{
    AssertedStatement, Concept, DerivedStatement, Evidence, GraphName, GraphRole, Iri, KnowledgeError, LanguageTag, Literal, Materialization,
    MaterializedStatement, OntologyRule, Pattern, ProofCompleteness, RuleId, RuleKind, Scope, Slot, SourceDigest, Statement, StatementId, Term,
    MAX_IRI_BYTES, MAX_LITERAL_BYTES,
};
use alloc::collections::BTreeSet;
use pretty_assertions::assert_eq;
use serde_json::{json, Value};
use sha2::{Digest, Sha256};

const ACTIVITY: &str = "urn:acorn:rads:7c00000000000000000000000000000000000000000000000000000000000000";
const RADS: &str = "https://acorn.ornl.gov/ontology/rads/";
const RDF_TYPE: &str = "http://www.w3.org/1999/02/22-rdf-syntax-ns#type";
const RDFS_LABEL: &str = "http://www.w3.org/2000/01/rdf-schema#label";
const XSD: &str = "http://www.w3.org/2001/XMLSchema#";

fn asserted(statement: &Statement, field: &str) -> AssertedStatement {
    AssertedStatement::new(statement.id().clone(), field_evidence(field)).unwrap()
}
fn chain_rule() -> OntologyRule {
    OntologyRule::new(
        RuleId::from(iri("https://acorn.ornl.gov/ontology/rads/rule/attributedToAward-chain")),
        RuleKind::PropertyChain,
        vec![
            pattern(Slot::Variable(0), rads("producedByActivity"), Slot::Variable(1)),
            pattern(Slot::Variable(1), rads("fundedBy"), Slot::Variable(2)),
        ],
        pattern(Slot::Variable(0), rads("attributedToAward"), Slot::Variable(2)),
        vec![],
    )
    .unwrap()
}
fn decode<T: for<'de> eserde::EDeserialize<'de>>(value: &Value) -> Result<T, String> {
    eserde::json::from_str::<T>(&value.to_string()).map_err(|errors| errors.to_string())
}
fn document_scope() -> Scope {
    Scope::new(iri("urn:acorn:dataset:cc"), GraphName::Default, GraphRole::Concept).unwrap()
}
fn field_evidence(field: &str) -> Evidence {
    Evidence::Field {
        source: "bucket-a".into(),
        path: "projects/alpha.json".into(),
        field: field.into(),
        revision: Some("4f2e9a1".into()),
        digest: None,
    }
}
fn inverse_rule() -> OntologyRule {
    OntologyRule::new(
        RuleId::from(iri("https://acorn.ornl.gov/ontology/rads/rule/produces-inverse")),
        RuleKind::InverseOf,
        vec![pattern(Slot::Variable(0), rads("produces"), Slot::Variable(1))],
        pattern(Slot::Variable(1), rads("producedByActivity"), Slot::Variable(0)),
        vec![],
    )
    .unwrap()
}
fn iri(value: &str) -> Iri {
    Iri::try_from(value).unwrap()
}
fn pattern(subject: Slot, predicate: Slot, object: Slot) -> Pattern {
    Pattern { subject, predicate, object }
}
fn rad_scope() -> Scope {
    Scope::new(iri("urn:acorn:dataset:rads"), GraphName::Default, GraphRole::Rad).unwrap()
}
fn rad_statement(subject: &str, predicate: &str, object: Term) -> Statement {
    Statement::new(rad_scope(), iri(subject), iri(predicate), object)
}
fn rads(name: &str) -> Slot {
    Slot::Iri(iri(&format!("{RADS}{name}")))
}
fn reference_hash(parts: &[&str]) -> String {
    let mut hash = Sha256::new();
    for part in parts {
        hash.update((part.len() as u64).to_be_bytes());
        hash.update(part.as_bytes());
    }
    data_encoding::HEXLOWER.encode(&hash.finalize())
}
fn single(statement: Statement, asserted: Vec<AssertedStatement>, derived: Vec<DerivedStatement>) -> MaterializedStatement {
    MaterializedStatement::new(
        statement,
        asserted.into_iter().collect(),
        derived.into_iter().collect(),
        ProofCompleteness::Complete,
    )
    .unwrap()
}
fn title_statement() -> Statement {
    rad_statement(
        ACTIVITY,
        &format!("{RADS}activity_title"),
        Term::Literal(Literal::string("Alpha").unwrap()),
    )
}
fn typed(lexical: &str, datatype: &str) -> Result<Literal, KnowledgeError> {
    Literal::new(lexical, iri(&format!("{XSD}{datatype}")), None)
}

#[test]
fn test_asserted_rejects_evidence_without_source() {
    let evidence = Evidence::Field {
        source: String::new(),
        path: "projects/alpha.json".into(),
        field: "title".into(),
        revision: None,
        digest: None,
    };
    let result = AssertedStatement::new(title_statement().id().clone(), evidence);
    assert_eq!(result, Err(KnowledgeError::IncompleteEvidence("source is empty")));
}
#[test]
fn test_check_rules_rejects_unknown_rule_and_stale_version() {
    let s1 = rad_statement(ACTIVITY, &format!("{RADS}produces"), Term::Iri(iri("ex:output")));
    let s2 = rad_statement("ex:output", &format!("{RADS}producedByActivity"), Term::Iri(iri(ACTIVITY)));
    let proof = DerivedStatement::new(s2.id().clone(), &inverse_rule(), vec![s1.id().clone()]).unwrap();
    let materialization = Materialization::new(vec![
        single(s1.clone(), vec![asserted(&s1, "meta.outputs[0]")], vec![]),
        single(s2, vec![], vec![proof]),
    ])
    .unwrap();
    assert_eq!(materialization.check_rules(&[inverse_rule()]), Ok(()));
    assert!(matches!(
        materialization.check_rules(&[chain_rule()]),
        Err(KnowledgeError::UnknownRule(_))
    ));
    let edited = OntologyRule::new(
        inverse_rule().id().clone(),
        RuleKind::InverseOf,
        vec![pattern(Slot::Variable(0), rads("produces"), Slot::Variable(1))],
        pattern(Slot::Variable(1), rads("producedByActivity"), Slot::Variable(0)),
        vec![title_statement().id().clone()],
    )
    .unwrap();
    assert!(matches!(materialization.check_rules(&[edited]), Err(KnowledgeError::RuleVersion(_))));
}
#[test]
fn test_concept_indexes_types_and_labels_in_scope() {
    let class = rad_statement(ACTIVITY, RDF_TYPE, Term::Iri(iri(&format!("{RADS}ResearchActivity"))));
    let unknown_class = rad_statement(ACTIVITY, RDF_TYPE, Term::Iri(iri("ex:Unmapped")));
    let label = rad_statement(ACTIVITY, RDFS_LABEL, Term::Literal(Literal::string("Alpha").unwrap()));
    let title = title_statement();
    let materialization = Materialization::new(
        [&class, &unknown_class, &label, &title]
            .into_iter()
            .map(|statement| single(statement.clone(), vec![asserted(statement, "title")], vec![]))
            .collect(),
    )
    .unwrap();
    let concept = Concept::index(&materialization, iri(ACTIVITY), rad_scope());
    let mut types = vec![class.id().clone(), unknown_class.id().clone()];
    types.sort();
    assert_eq!(concept.types(), types.as_slice());
    assert_eq!(concept.labels(), [label.id().clone()].as_slice());
    let other = Concept::index(&materialization, iri(ACTIVITY), document_scope());
    assert!(other.types().is_empty() && other.labels().is_empty());
    let round_trip: Concept = decode(&serde_json::to_value(&concept).unwrap()).unwrap();
    assert_eq!(round_trip, concept);
    let mut reversed = serde_json::to_value(&concept).unwrap();
    reversed["types"] = json!([types[1], types[0]]);
    assert!(decode::<Concept>(&reversed).is_err());
}
#[test]
fn test_datatype_checks_known_lexical_forms() {
    let accepted = [
        ("2026-03-04T15:00:00Z", "dateTime"),
        ("2026-03-04T15:00:00.25+05:30", "dateTime"),
        ("2026-03-04T24:00:00", "dateTime"),
        ("2024-02-29", "date"),
        ("-0044-03-15", "date"),
        ("2026", "gYear"),
        ("12026Z", "gYear"),
        ("true", "boolean"),
        ("0", "boolean"),
        ("-01", "integer"),
        ("+1.", "decimal"),
        (".5", "decimal"),
        ("1.5E-3", "double"),
        ("-INF", "double"),
        ("NaN", "double"),
        ("../relative#ref", "anyURI"),
        ("anything at all", "string"),
    ];
    let rejected = [
        ("soon", "dateTime"),
        ("next spring", "dateTime"),
        ("2026-03-04", "dateTime"),
        ("2026-13-01T00:00:00", "dateTime"),
        ("2026-03-04T25:00:00", "dateTime"),
        ("2023-02-29", "date"),
        ("2026-04-31", "date"),
        ("26", "gYear"),
        ("02026", "gYear"),
        ("yes", "boolean"),
        ("1.0", "integer"),
        ("", "integer"),
        (".", "decimal"),
        ("1e", "double"),
        ("inf", "double"),
        ("a b", "anyURI"),
    ];
    accepted
        .iter()
        .for_each(|(lexical, datatype)| assert!(typed(lexical, datatype).is_ok(), "{lexical:?}^^xsd:{datatype} should be accepted"));
    rejected.iter().for_each(|(lexical, datatype)| {
        assert!(
            matches!(typed(lexical, datatype), Err(KnowledgeError::IllTyped(_))),
            "{lexical:?}^^xsd:{datatype} should be rejected"
        );
    });
    assert_ne!(typed("01", "integer").unwrap(), typed("1", "integer").unwrap());
}
#[test]
fn test_decode_collapses_duplicate_proofs_and_evidence() {
    let statement = title_statement();
    let support = json!({ "statement": statement.id(), "evidence": field_evidence("title") });
    let value = json!({ "statement": statement, "asserted": [support, support] });
    let materialized: MaterializedStatement = decode(&value).unwrap();
    assert_eq!(materialized.asserted().len(), 1);
}
#[test]
fn test_decode_rejects_derived_support_that_rests_on_no_evidence() {
    let s1 = rad_statement(ACTIVITY, &format!("{RADS}produces"), Term::Iri(iri("ex:output")));
    let s2 = rad_statement("ex:output", &format!("{RADS}producedByActivity"), Term::Iri(iri(ACTIVITY)));
    let backward = DerivedStatement::new(s1.id().clone(), &inverse_rule(), vec![s2.id().clone()]).unwrap();
    let forward = DerivedStatement::new(s2.id().clone(), &inverse_rule(), vec![s1.id().clone()]).unwrap();
    let result = Materialization::new(vec![single(s1, vec![], vec![backward]), single(s2, vec![], vec![forward])]);
    assert!(matches!(result, Err(KnowledgeError::Ungrounded(_))));
}
#[test]
fn test_decode_rejects_document_evidence_outside_scope() {
    let statement = Statement::new(document_scope(), iri("ex:ds1"), iri(RDF_TYPE), Term::Iri(iri("ex:Dataset")));
    let evidence = Evidence::Document {
        source: "bucket-b".into(),
        path: "knowledge/concepts.ttl".into(),
        digest: SourceDigest::try_from(format!("sha256:{}", "c".repeat(64))).unwrap(),
        graph: GraphName::Default,
        role: GraphRole::Ontology,
    };
    let support = AssertedStatement::new(statement.id().clone(), evidence).unwrap();
    let result = MaterializedStatement::new(statement, [support].into(), BTreeSet::new(), ProofCompleteness::Complete);
    assert!(matches!(result, Err(KnowledgeError::EvidenceScope(_))));
    let field_outside_rad = Statement::new(document_scope(), iri("ex:ds1"), iri(RDF_TYPE), Term::Iri(iri("ex:Dataset")));
    let support = AssertedStatement::new(field_outside_rad.id().clone(), field_evidence("title")).unwrap();
    let result = MaterializedStatement::new(field_outside_rad, [support].into(), BTreeSet::new(), ProofCompleteness::Complete);
    assert!(matches!(result, Err(KnowledgeError::EvidenceScope(_))));
}
#[test]
fn test_decode_rejects_duplicate_statement() {
    let statement = title_statement();
    let first = single(statement.clone(), vec![asserted(&statement, "title")], vec![]);
    let second = single(statement.clone(), vec![asserted(&statement, "meta.title")], vec![]);
    assert!(matches!(
        Materialization::new(vec![first.clone(), second.clone()]),
        Err(KnowledgeError::DuplicateStatement(_))
    ));
    let value = json!({ "version": 1, "statements": [first, second] });
    assert!(decode::<Materialization>(&value).unwrap_err().contains("Duplicate statement"));
}
#[test]
fn test_decode_rejects_missing_premise() {
    let s1 = rad_statement(ACTIVITY, &format!("{RADS}produces"), Term::Iri(iri("ex:output")));
    let s2 = rad_statement("ex:output", &format!("{RADS}producedByActivity"), Term::Iri(iri(ACTIVITY)));
    let proof = DerivedStatement::new(s2.id().clone(), &inverse_rule(), vec![s1.id().clone()]).unwrap();
    let result = Materialization::new(vec![single(s2, vec![], vec![proof])]);
    assert_eq!(result, Err(KnowledgeError::MissingPremise(s1.id().to_string())));
}
#[test]
fn test_decode_rejects_missing_source_evidence() {
    let statement = title_statement();
    let missing = json!({ "statement": statement, "asserted": [{ "statement": statement.id() }] });
    assert!(decode::<MaterializedStatement>(&missing).unwrap_err().contains("evidence"));
    let unsupported = json!({ "statement": statement });
    assert!(decode::<MaterializedStatement>(&unsupported).unwrap_err().contains("has no support"));
    let empty_source = json!({ "kind": "field", "source": "", "path": "projects/alpha.json", "field": "title" });
    let support = json!({ "statement": statement.id(), "evidence": empty_source });
    assert!(decode::<AssertedStatement>(&support).unwrap_err().contains("source is empty"));
    let no_digest = json!({ "kind": "document", "source": "b", "path": "c.ttl", "graph": { "kind": "default" }, "role": "concept" });
    assert!(decode::<Evidence>(&no_digest).unwrap_err().contains("digest"));
}
#[test]
fn test_decode_rejects_proofs_without_rule_or_premises() {
    let statement = title_statement();
    let rule = chain_rule();
    let premise = rad_statement(ACTIVITY, &format!("{RADS}fundedBy"), Term::Iri(iri("ex:award")))
        .id()
        .clone();
    let base = json!({ "statement": statement.id(), "rule": rule.id(), "version": rule.version(), "premises": [premise] });
    assert!(decode::<DerivedStatement>(&base).is_ok());
    let without = |key: &str| {
        let mut value = base.clone();
        value.as_object_mut().unwrap().remove(key);
        value
    };
    assert!(decode::<DerivedStatement>(&without("rule")).unwrap_err().contains("rule"));
    assert!(decode::<DerivedStatement>(&without("version")).unwrap_err().contains("version"));
    assert!(decode::<DerivedStatement>(&without("premises")).unwrap_err().contains("premises"));
    let mut empty = base.clone();
    empty["premises"] = json!([]);
    assert!(decode::<DerivedStatement>(&empty).unwrap_err().contains("no premises"));
    let mut blank_version = base.clone();
    blank_version["version"] = json!("");
    assert!(decode::<DerivedStatement>(&blank_version).is_err());
    let mut own = base;
    own["premises"] = json!([statement.id()]);
    assert!(decode::<DerivedStatement>(&own).unwrap_err().contains("own premise"));
}
#[test]
fn test_decode_rejects_statement_id_mismatch() {
    let mut value = serde_json::to_value(title_statement()).unwrap();
    value["object"]["lexical"] = json!("Beta");
    assert!(decode::<Statement>(&value).unwrap_err().contains("recomputed"));
}
#[test]
fn test_decode_rejects_unknown_fields_kinds_and_versions() {
    let statement = title_statement();
    let mut extra = serde_json::to_value(&statement).unwrap();
    extra["review"] = json!("approved");
    assert!(decode::<Statement>(&extra).is_err());
    let mut literal_extra = serde_json::to_value(&statement).unwrap();
    literal_extra["object"]["unexpected"] = json!(true);
    assert!(decode::<Statement>(&literal_extra).is_err());
    let unknown_kind = json!({ "kind": "agent", "source": "a", "path": "b" });
    assert!(decode::<Evidence>(&unknown_kind).is_err());
    let materialization = Materialization::new(vec![single(statement.clone(), vec![asserted(&statement, "title")], vec![])]).unwrap();
    let mut future = serde_json::to_value(&materialization).unwrap();
    future["version"] = json!(2);
    assert!(decode::<Materialization>(&future).unwrap_err().contains("version 2"));
}
#[test]
fn test_derived_rejects_premise_count_and_self_premise() {
    let statement = title_statement();
    let premise = rad_statement(ACTIVITY, &format!("{RADS}fundedBy"), Term::Iri(iri("ex:award")))
        .id()
        .clone();
    let short = DerivedStatement::new(statement.id().clone(), &chain_rule(), vec![premise.clone()]);
    assert_eq!(short, Err(KnowledgeError::PremiseCount { actual: 1, expected: 2 }));
    let own = DerivedStatement::new(statement.id().clone(), &chain_rule(), vec![premise, statement.id().clone()]);
    assert!(matches!(own, Err(KnowledgeError::SelfPremise(_))));
}
#[test]
fn test_iri_keeps_exact_code_points() {
    assert_ne!(iri("https://example.org/a"), iri("https://example.org/A"));
    assert_ne!(iri("https://example.org/a"), iri("https://example.org/a#"));
    assert_ne!(iri("https://example.org/%7E"), iri("https://example.org/~"));
    assert_eq!(iri("https://example.org/caf\u{e9}").as_str(), "https://example.org/caf\u{e9}");
    let value: Iri = decode(&json!("urn:acorn:dataset:rads")).unwrap();
    assert_eq!(serde_json::to_value(&value).unwrap(), json!("urn:acorn:dataset:rads"));
}
#[test]
fn test_iri_rejects_malformed_values() {
    let malformed = [
        "",
        " ",
        "https://example.org/a b",
        "https://example.org/<a>",
        "https://example.org/\"a\"",
        "https://example.org/{a}",
        "https://example.org/a|b",
        "https://example.org/a^b",
        "https://example.org/a`b",
        "https://example.org/a\\b",
        "https://example.org/\u{7}",
        "https://example.org/a\nb",
        "1http://example.org/",
        "_:b0",
    ];
    malformed
        .iter()
        .for_each(|value| assert!(Iri::try_from(*value).is_err(), "{value:?} should be rejected"));
    assert!(decode::<Iri>(&json!("https://example.org/a b")).is_err());
}
#[test]
fn test_iri_rejects_oversized_values() {
    let prefix = "https://example.org/";
    let at_bound = format!("{prefix}{}", "a".repeat(MAX_IRI_BYTES - prefix.len()));
    assert!(Iri::try_from(at_bound.as_str()).is_ok());
    let over = format!("{at_bound}a");
    assert_eq!(
        Iri::try_from(over.as_str()),
        Err(KnowledgeError::TooLong {
            kind: "IRI",
            limit: MAX_IRI_BYTES
        })
    );
}
#[test]
fn test_iri_rejects_relative_references() {
    ["a/b", "#fragment", "//example.org/a", "../a", "?query", "example.org/a"]
        .iter()
        .for_each(|value| {
            assert!(
                matches!(Iri::try_from(*value), Err(KnowledgeError::InvalidIri(_))),
                "{value:?} should be rejected"
            )
        });
}
#[test]
fn test_json_schema_describes_public_values() {
    let schema = serde_json::to_value(schemars::schema_for!(Materialization)).unwrap();
    assert_eq!(schema["required"], json!(["version", "statements"]));
    assert_eq!(schema["additionalProperties"], json!(false));
    let rule = serde_json::to_value(schemars::schema_for!(OntologyRule)).unwrap();
    assert_eq!(rule["required"], json!(["id", "version", "kind", "body", "head", "axioms"]));
    let text = schema.to_string();
    ["Evidence", "DerivedStatement", "Scope", "Term"]
        .iter()
        .for_each(|name| assert!(text.contains(name), "schema should define {name}"));
    ["review", "approved", "typestate", "capability"]
        .iter()
        .for_each(|name| assert!(!text.contains(name), "schema should not mention {name}"));
}
#[test]
fn test_language_tag_lowercases_and_rejects_direction() {
    let tag = LanguageTag::try_from("en-US".to_string()).unwrap();
    assert_eq!(tag.as_str(), "en-us");
    let literal = Literal::language_tagged("colour", tag).unwrap();
    assert_eq!(literal.to_ntriples(), "\"colour\"@en-us");
    ["", "en--ltr", "en-", "-en", "e", "x", "en_US", "toolongtag"]
        .iter()
        .for_each(|value| assert!(LanguageTag::try_from((*value).to_string()).is_err(), "{value:?} should be rejected"));
    assert!(LanguageTag::try_from("x-private".to_string()).is_ok());
}
#[test]
fn test_literal_checks_language_and_datatype() {
    let tag = LanguageTag::try_from("en".to_string()).unwrap();
    assert!(matches!(
        Literal::new("a", iri(&format!("{XSD}string")), Some(tag)),
        Err(KnowledgeError::LanguageDatatype(_))
    ));
    let lang_string = iri("http://www.w3.org/1999/02/22-rdf-syntax-ns#langString");
    assert!(matches!(Literal::new("a", lang_string, None), Err(KnowledgeError::LanguageDatatype(_))));
    let plain: Literal = decode(&json!({ "lexical": "Alpha", "datatype": format!("{XSD}string") })).unwrap();
    assert_eq!(plain, Literal::string("Alpha").unwrap());
    assert!(decode::<Literal>(&json!({ "lexical": "Alpha" })).is_err());
}
#[test]
fn test_literal_rejects_oversized_lexical_form() {
    assert!(Literal::string("a".repeat(MAX_LITERAL_BYTES)).is_ok());
    let over = Literal::string("a".repeat(MAX_LITERAL_BYTES + 1));
    assert_eq!(
        over,
        Err(KnowledgeError::TooLong {
            kind: "literal",
            limit: MAX_LITERAL_BYTES
        })
    );
}
#[test]
fn test_literal_retains_unknown_datatype() {
    let literal = Literal::new("5 mg", iri("https://example.org/quantity"), None).unwrap();
    assert!(!literal.is_known_datatype());
    assert_eq!(literal.lexical(), "5 mg");
    assert_eq!(literal.to_ntriples(), "\"5 mg\"^^<https://example.org/quantity>");
}
#[test]
fn test_materialized_round_trips_both_supports_under_one_id() {
    let s1 = rad_statement(ACTIVITY, &format!("{RADS}produces"), Term::Iri(iri("ex:output")));
    let s2 = rad_statement("ex:output", &format!("{RADS}producedByActivity"), Term::Iri(iri(ACTIVITY)));
    let s3 = rad_statement(ACTIVITY, &format!("{RADS}fundedBy"), Term::Iri(iri("ex:award")));
    let s4 = rad_statement("ex:output", &format!("{RADS}attributedToAward"), Term::Iri(iri("ex:award")));
    let inverse = DerivedStatement::new(s2.id().clone(), &inverse_rule(), vec![s1.id().clone()]).unwrap();
    let chain = DerivedStatement::new(s4.id().clone(), &chain_rule(), vec![s2.id().clone(), s3.id().clone()]).unwrap();
    let both = single(s4.clone(), vec![asserted(&s4, "meta.outputs[0].awards[0]")], vec![chain.clone()]);
    assert!(both.is_asserted() && both.is_derived());
    let materialization = Materialization::new(vec![
        single(s1.clone(), vec![asserted(&s1, "meta.outputs[0]")], vec![]),
        single(s2, vec![], vec![inverse]),
        single(s3.clone(), vec![asserted(&s3, "meta.funders[0].awards[0]")], vec![]),
        both.clone(),
    ])
    .unwrap();
    assert_eq!(materialization.check_rules(&[inverse_rule(), chain_rule()]), Ok(()));
    let encoded = serde_json::to_string(&materialization).unwrap();
    let decoded: Materialization = eserde::json::from_str(&encoded).unwrap();
    assert_eq!(decoded, materialization);
    let restored = decoded.get(s4.id()).unwrap();
    assert_eq!(restored, &both);
    assert_eq!(restored.derived().iter().next().unwrap().premises(), chain.premises());
    let value: Value = serde_json::from_str(&encoded).unwrap();
    let entry = value["statements"]
        .as_array()
        .unwrap()
        .iter()
        .find(|entry| entry["statement"]["id"] == json!(s4.id()))
        .unwrap();
    assert_eq!(entry["asserted"][0]["statement"], entry["derived"][0]["statement"]);
    assert_eq!(entry["statement"]["object"], json!({ "kind": "iri", "iri": "ex:award" }));
    assert_eq!(entry["asserted"][0]["evidence"]["kind"], json!("field"));
    assert_eq!(entry["proofs"], json!({ "kind": "complete" }));
}
#[test]
fn test_rule_checks_body_head_and_version() {
    let rule = chain_rule();
    let round_trip: OntologyRule = decode(&serde_json::to_value(&rule).unwrap()).unwrap();
    assert_eq!(round_trip, rule);
    let mut tampered = serde_json::to_value(&rule).unwrap();
    tampered["version"] = json!(format!("sha256:{}", "0".repeat(64)));
    assert!(decode::<OntologyRule>(&tampered).unwrap_err().contains("version mismatch"));
    let short_chain = OntologyRule::new(
        rule.id().clone(),
        RuleKind::PropertyChain,
        vec![pattern(Slot::Variable(0), rads("fundedBy"), Slot::Variable(1))],
        pattern(Slot::Variable(0), rads("attributedToAward"), Slot::Variable(1)),
        vec![],
    );
    assert!(matches!(short_chain, Err(KnowledgeError::InvalidRule(_))));
    let unbound = OntologyRule::new(
        rule.id().clone(),
        RuleKind::SubClassOf,
        vec![pattern(Slot::Variable(0), Slot::Iri(iri(RDF_TYPE)), Slot::Iri(iri("ex:Dataset")))],
        pattern(Slot::Variable(3), Slot::Iri(iri(RDF_TYPE)), rads("ResearchOutput")),
        vec![],
    );
    assert!(matches!(unbound, Err(KnowledgeError::InvalidRule(_))));
    let axiom = title_statement().id().clone();
    let imported = RuleId::imported(RuleKind::SubClassOf, core::slice::from_ref(&axiom));
    assert!(imported.as_iri().as_str().starts_with("urn:acorn:rule:"));
    let justified = OntologyRule::new(
        imported,
        RuleKind::SubClassOf,
        vec![pattern(Slot::Variable(0), Slot::Iri(iri(RDF_TYPE)), Slot::Iri(iri("ex:Dataset")))],
        pattern(Slot::Variable(0), Slot::Iri(iri(RDF_TYPE)), rads("ResearchOutput")),
        vec![axiom.clone(), axiom],
    )
    .unwrap();
    assert_eq!(justified.axioms().len(), 1);
    assert_ne!(justified.version(), rule.version());
}
#[test]
fn test_scope_requires_role_to_fit_graph() {
    let named = GraphName::Named(iri("https://example.org/np1#assertion"));
    assert!(Scope::new(iri("urn:acorn:dataset:rads"), named.clone(), GraphRole::Rad).is_err());
    assert!(Scope::new(iri("urn:acorn:dataset:d"), GraphName::Default, GraphRole::NanopublicationAssertion).is_err());
    let scope = Scope::new(iri("urn:acorn:dataset:d"), named, GraphRole::NanopublicationAssertion).unwrap();
    let encoded = serde_json::to_value(&scope).unwrap();
    assert_eq!(encoded["graph"], json!({ "kind": "named", "iri": "https://example.org/np1#assertion" }));
    assert_eq!(encoded["role"], json!("nanopublication_assertion"));
    assert_eq!(decode::<Scope>(&encoded).unwrap(), scope);
    let rad_named = json!({ "dataset": "urn:acorn:dataset:rads", "graph": { "kind": "named", "iri": "ex:g" }, "role": "rad" });
    assert!(decode::<Scope>(&rad_named).is_err());
    let left = single(title_statement(), vec![asserted(&title_statement(), "title")], vec![]);
    let concept = Statement::new(document_scope(), iri("ex:ds1"), iri(RDF_TYPE), Term::Iri(iri("ex:Dataset")));
    let conflicting = Statement::new(
        Scope::new(iri("urn:acorn:dataset:cc"), GraphName::Default, GraphRole::Ontology).unwrap(),
        iri("ex:ds1"),
        iri(RDFS_LABEL),
        Term::Literal(Literal::string("ds1").unwrap()),
    );
    let evidence = |statement: &Statement, role: GraphRole| {
        let document = Evidence::Document {
            source: "bucket-b".into(),
            path: "knowledge/concepts.ttl".into(),
            digest: SourceDigest::try_from(format!("sha256:{}", "c".repeat(64))).unwrap(),
            graph: GraphName::Default,
            role,
        };
        AssertedStatement::new(statement.id().clone(), document).unwrap()
    };
    let concept = single(concept.clone(), vec![evidence(&concept, GraphRole::Concept)], vec![]);
    let conflicting = single(conflicting.clone(), vec![evidence(&conflicting, GraphRole::Ontology)], vec![]);
    assert!(matches!(
        Materialization::new(vec![left, concept, conflicting]),
        Err(KnowledgeError::ConflictingRole(_))
    ));
}
#[test]
fn test_source_digest_requires_lowercase_sha256() {
    let hex = "a".repeat(64);
    assert!(SourceDigest::try_from(format!("sha256:{hex}")).is_ok());
    [
        "",
        "sha256:",
        "sha256:ABC",
        "md5:00",
        &format!("sha256:{}", "A".repeat(64)),
        &format!("sha256:{hex}0"),
    ]
    .iter()
    .for_each(|value| assert!(SourceDigest::try_from((*value).to_string()).is_err(), "{value:?} should be rejected"));
}
#[test]
fn test_statement_identity_is_scoped_and_stable() {
    let statement = title_statement();
    let expected = reference_hash(&[
        "statement/1",
        "urn:acorn:dataset:rads",
        "",
        ACTIVITY,
        &format!("{RADS}activity_title"),
        &format!("\"Alpha\"^^<{XSD}string>"),
    ]);
    assert_eq!(statement.id().as_str(), format!("urn:acorn:statement:{expected}"));
    assert_eq!(title_statement().id(), statement.id());
    let elsewhere = Statement::new(document_scope(), iri(ACTIVITY), statement.predicate().clone(), statement.object().clone());
    assert_ne!(elsewhere.id(), statement.id());
    let named = Scope::new(iri("urn:acorn:dataset:rads"), GraphName::Named(iri("ex:g")), GraphRole::Concept).unwrap();
    let in_graph = Statement::new(named, iri(ACTIVITY), statement.predicate().clone(), statement.object().clone());
    assert_ne!(in_graph.id(), statement.id());
    assert!(StatementId::try_from("urn:acorn:statement:31".to_string()).is_err());
    let escaped = Literal::string("a \"quoted\"\nline").unwrap();
    assert_eq!(escaped.to_ntriples(), format!("\"a \\\"quoted\\\"\\nline\"^^<{XSD}string>"));
}
#[test]
fn test_truncated_proofs_respect_limit() {
    let s1 = rad_statement(ACTIVITY, &format!("{RADS}produces"), Term::Iri(iri("ex:output")));
    let s2 = rad_statement("ex:output", &format!("{RADS}producedByActivity"), Term::Iri(iri(ACTIVITY)));
    let proof = DerivedStatement::new(s2.id().clone(), &inverse_rule(), vec![s1.id().clone()]).unwrap();
    let kept = MaterializedStatement::new(
        s2.clone(),
        BTreeSet::new(),
        [proof.clone()].into(),
        ProofCompleteness::Truncated { limit: 1 },
    );
    assert_eq!(kept.unwrap().proofs(), ProofCompleteness::Truncated { limit: 1 });
    let zero = MaterializedStatement::new(s2, BTreeSet::new(), [proof].into(), ProofCompleteness::Truncated { limit: 0 });
    assert!(matches!(zero, Err(KnowledgeError::Truncation(_))));
}
