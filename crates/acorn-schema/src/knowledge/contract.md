# Knowledge graph public contract

Status: frozen by ORN-01 (2026-12-21). Contract version `1`.

This document is the public contract for ACORN-owned knowledge values. ORN-02 implements these values in `acorn_schema::knowledge`, and RDO-04, RDO-06 and ORN-03 to ORN-06 consume them. Changing an identity rule, a required field or an unknown-term behaviour needs a new contract version and a plan update. It cannot be done as an implementation detail.

Examples abbreviate IRIs as CURIEs for readability (`rads:`, `rdf:`, `rdfs:`, `xsd:`, `np:`, `prov:`, `ex:`). A serialized value always carries the absolute IRI. Decoders never expand CURIEs, so CURIEs are never accepted as input. Hash values such as `urn:acorn:statement:9f…` are placeholders.

| Prefix | Namespace |
| --- | --- |
| `rads:` | `https://acorn.ornl.gov/ontology/rads/` |
| `rdf:` | `http://www.w3.org/1999/02/22-rdf-syntax-ns#` |
| `rdfs:` | `http://www.w3.org/2000/01/rdf-schema#` |
| `xsd:` | `http://www.w3.org/2001/XMLSchema#` |
| `np:` | `http://www.nanopub.org/nschema#` |
| `prov:` | `http://www.w3.org/ns/prov#` |
| `dcterms:` | `http://purl.org/dc/terms/` |
| `ex:` | `https://example.org/` (examples only) |

## Scope of the contract

The contract covers:

- the portable values `Concept`, `Statement`, `Evidence`, `OntologyRule` and `MaterializedStatement`, with their supporting term types;
- statement identity and scope;
- asserted and derived support, and how support is recomputed;
- IRI, literal, named graph, source digest and unknown-term behaviour;
- the adapter boundary that keeps third-party RDF types out of the public API.

It leaves these to their owners:

- proposal typestate and write authority (RDO-13, see the RADS plan's assertion lifecycle);
- evaluator limits, the rule profile allowlist and its execution (RDO-06, ORN-04);
- Trusty URI verification algorithms (ORN-05);
- presentation (ORN-06, RDO-18 to RDO-20).

## Placement and adapter

- The values live in `acorn_schema::knowledge`. They build with `alloc` and without `std`, so `make check-wasm` covers them. They hold no I/O, clock, network or review capability.
- Concrete-syntax decoding lives in a private adapter, `acorn_lib::io::knowledge` (ORN-03), behind the `std` feature.
- **Selected adapter: Sophia.** It is pinned at the workspace's `sophia = "0.9.0"` line. Its uses are Turtle, TriG, N-Triples and N-Quads parsing, in-memory graphs for test parity, and RDFC-1.0 canonicalization. RDF/XML keeps the `oxixml-rdfxml` parser that `crate::standard::rdf` already uses. ACORN's existing JSON-LD codec handles JSON-LD and RDF JSON, and only accepts inline contexts. The Sophia JSON-LD crate is not enabled. Moving to Sophia 0.10 is a separate, deliberate compatibility change.
- **No leak rule.** No public item in `acorn_schema::knowledge`, and no public item that the adapter exports, names a type from `sophia*`, `oxixml*`, `oxrdf*` or any other RDF crate. That covers signatures, trait impls, re-exports, error types and `From` conversions. The adapter converts each third-party term into an owned `Iri`, `Literal` or `Term` before it returns. Replacing Sophia with an equivalent toolkit must leave this contract and every value in it unchanged.

Reasons: Sophia is already a dependency. Parser tests in `standard::rads::ontology` and `standard::rads::graph_rdf` already use its Turtle parser and `FastGraph`. `standard::rdf` uses its parsers, serializers and `rdfc10`. The [RDF stack comparison](../../../../.wiki/_assets/linked-data-rdf-stack-comparison.md) recommends Sophia behind an ACORN-owned boundary. That comparison is now partly stale: its claim that Sophia is used only through `Namespace` was overtaken by the RDF codecs and the test parsers. Its recommendation still holds.

## Terms

### `Iri`

A newtype over an absolute IRI, built only through a fallible constructor (`TryFrom<&str>` / `FromStr`).

- Must be an absolute IRI under RFC 3987: a scheme followed by `:`. Relative references, fragment-only references, empty strings, whitespace, control characters, `<`, `>`, `"`, `{`, `}`, `|`, `^`, a backtick and `\` are rejected.
- Must be at most 4,096 bytes of UTF-8.
- No normalization. Equality, ordering and hashing use the exact code points as written. Case, percent-encoding and a trailing `#` are significant. `ex:a` and `ex:A` are different IRIs.
- No base resolution in the portable value. The adapter resolves a document's own `@base`/`BASE` only when the base is itself absolute and local to the input. A relative reference with no absolute base is an error.
- An IRI is never dereferenced. Holding an `http(s)` IRI implies no fetch, trust or verification.

### `Literal`

```text
Literal { lexical: String, datatype: Iri, language: Option<LanguageTag> }
```

- `datatype` is always explicit. A plain literal decodes as `xsd:string`. A language-tagged literal has datatype `rdf:langString` and a `language`. A `language` is only allowed with `rdf:langString`.
- `LanguageTag` must be well formed under BCP 47 and is stored lowercased, because RDF compares tags case-insensitively. RDF 1.2 base direction (`@en--ltr`, `rdf:dirLangString`) is rejected.
- `lexical` is at most 65,536 bytes. It is stored exactly as decoded, with no whitespace collapsing and no value canonicalization. Equality is RDF term equality: lexical form, datatype and language. So `"01"^^xsd:integer` and `"1"^^xsd:integer` are different literals.
- **Known datatypes** are checked when the literal is decoded: `xsd:string`, `rdf:langString`, `xsd:boolean`, `xsd:integer`, `xsd:decimal`, `xsd:double`, `xsd:date`, `xsd:dateTime`, `xsd:gYear` and `xsd:anyURI`. An ill-typed lexical form fails the decode. For example, `"soon"^^xsd:dateTime` is rejected.
- **Unknown datatypes** are covered under unknown-term behaviour, U3.

### `Term`

```text
Term = Iri(Iri) | Literal(Literal)
```

A subject is always an `Iri`. A predicate is always an `Iri`. An object is a `Term`. Blank nodes never reach a `Term`, because the adapter skolemizes them (U9). Variables, quoted triples (RDF-star) and generalized RDF (a literal subject or a literal predicate) are rejected (U10).

### `GraphName`, `GraphRole` and `Scope`

```text
GraphName = Default | Named(Iri)
GraphRole = Rad | Concept | Ontology
          | NanopublicationHead | NanopublicationAssertion
          | NanopublicationProvenance | NanopublicationPublicationInfo
Scope     { dataset: Iri, graph: GraphName, role: GraphRole }
```

- `dataset` names one bounded input:
  - **RAD workspace snapshot.** `urn:acorn:dataset:rads`. All validated RAD records of one snapshot share this one dataset. Their subjects are already scoped to their source by the projection's opaque IDs (`opaque_id("rads", [source, path, class, field])`). Shared PID nodes (`opaque_id("pid", [scheme, value])`) therefore join across records on purpose.
  - **Imported document or nanopublication.** `opaque_id("dataset", [source, path])`, which gives `urn:acorn:dataset:<sha256>`. `source` and `path` are the stable source identity and the relative path. They are not the digest, so replacing a document's bytes keeps the dataset and the statement IDs.
  - **Ontology.** The ontology's version IRI. For RADS v1 that is `https://acorn.ornl.gov/ontology/rads/1`. An imported ontology without a version IRI uses the imported-document rule above.
- `(dataset, graph)` determines `role`. A decoder rejects two scopes with the same `(dataset, graph)` and different roles. `role` is not part of statement identity.
- RAD statements use `GraphName::Default` and role `Rad`. An imported concept document maps its default graph to `Concept`. A named graph in a concept document is accepted only when the import profile assigns it a role. Otherwise the document is rejected (U8).
- Graph boundaries hold during reasoning. A rule joins statements within one non-ontology scope, plus read-only `Ontology` scopes that the active profile allows. A join across two non-ontology scopes is rejected unless a later contract version defines its conclusion scope (see the open questions at the end).

### `SourceDigest`

`sha256:` followed by 64 lowercase hex digits. It is the SHA-256 of the exact bytes the adapter read, taken before BOM stripping, newline handling or decoding.

- Each imported document carries one digest, and every `Evidence::Document` from that document repeats it.
- RAD field evidence carries the digest of the RAD file bytes when the host read them. It is `None` when only typed records were supplied. A `revision` (for example a repository commit) is recorded separately when known.
- A digest is used to detect replacement, to key replay and caches, and to show which bytes supported a fact. It never takes part in statement identity. It is never a Trusty URI, a signature or proof of publication. A nanopublication is verified only by the explicit ORN-05 check, never because a digest matches.

## Values

### `Statement`

```text
Statement { id: StatementId, scope: Scope, subject: Iri, predicate: Iri, object: Term }
```

**Identity.** A statement is one fact in one scope. `StatementId` is an `Iri` of the form `urn:acorn:statement:<hex>`. The hex is computed with the length-delimited SHA-256 construction already used by `graph_rdf::opaque_id`, over these parts in this order:

```text
["statement/1", dataset, graph_or_empty, subject, predicate, object_ntriples]
```

`graph_or_empty` is the named-graph IRI, or the empty string for the default graph. `object_ntriples` is the object in N-Triples term syntax, with the datatype always explicit and the language tag lowercased. The `statement/1` tag carries the contract version.

- The same triple in the same scope always has the same ID, however many sources, fields or proofs support it, and in whatever order inputs arrive.
- The same triple in two scopes has two IDs. Presentation may group them by the scope-free `FactKey { subject, predicate, object }`. A `FactKey` never merges supports and never identifies a statement.
- A decoder recomputes the ID and rejects a value whose stored `id` differs.

### `Evidence`

Evidence is the source material behind an asserted support. It is a closed, tagged enum.

```text
Evidence = Field {
               source: String,          // workspace source identity, e.g. a bucket
               path: String,            // normalized relative RAD path
               field: String,           // field pointer, zero-based list indexes
               revision: Option<String>,
               digest: Option<SourceDigest>,
           }
         | Document {
               source: String,
               path: String,
               digest: SourceDigest,     // required
               graph: GraphName,
               role: GraphRole,
           }
```

- `Field` is the portable form of today's `standard::rads::ontology::Evidence<'a>`, plus revision and digest. RDO-04 converts one into the other.
- `Document` covers an imported concept document, an ontology or a nanopublication graph. Its `graph` and `role` must equal the statement's scope.
- Ordering is total and derived, so evidence sets sort and deduplicate deterministically.
- Agent output and fix proposals are never evidence. A suggested concept mapping stays `Untrusted` until a reviewer saves it. Only the saved RAD field then yields `Evidence::Field`. Evidence, validation and verification grant no permission to edit RAD.

### Supports: `AssertedStatement` and `DerivedStatement`

A support is one reason a statement holds.

```text
AssertedStatement { statement: StatementId, evidence: Evidence }
DerivedStatement  { statement: StatementId, rule: RuleId, version: RuleVersion,
                    premises: Vec<StatementId> }
```

- An `AssertedStatement` carries exactly one evidence item. Several fields supporting one fact give several `AssertedStatement` values under the same `statement`.
- A `DerivedStatement` carries the rule ID, the rule version and the premise statement IDs, ordered by the rule's body pattern order. The list is not sorted. Its length equals the rule's body length, and no premise may equal `statement` itself. The proof key is `(rule, version, premises)`, and duplicate proofs collapse.
- Checked constructors (ORN-02) reject an asserted support without evidence, and a derived support with no rule, an empty version or a premise count that differs from the rule body.
- Premises may themselves be derived. A derived support is valid only when every premise is supported in the same materialization by at least one support that eventually rests on asserted evidence. That keeps the proof well-founded and acyclic.

### `MaterializedStatement`

```text
MaterializedStatement {
    statement: Statement,
    asserted: BTreeSet<AssertedStatement>,   // ordered by evidence
    derived: BTreeSet<DerivedStatement>,     // ordered by (rule, version, premises)
    proofs: ProofCompleteness,               // Complete | Truncated { limit }
}
```

- At least one of `asserted` or `derived` is non-empty. Both can be non-empty at once: a fact can have direct evidence and one or more rule proofs simultaneously, and all of them are kept.
- `is_asserted()` means `asserted` is non-empty, and `is_derived()` means `derived` is non-empty. Neither excludes the other. The asserted graph view contains exactly the statements where `is_asserted()` is true, so a reviewer who hides inferred links still sees every asserted fact.
- The evaluator caps the number of derived proofs it keeps per statement and records `Truncated { limit }` when it drops any. Asserted supports are never truncated.
- **Recomputation on source replacement.** When a source `(source, path)` gets new bytes or a new revision, or is removed:
  1. Remove every `AssertedStatement` whose evidence names that source and path.
  2. Add the asserted supports from the new projection or import.
  3. Discard every `DerivedStatement` and re-evaluate to a fixed point from the asserted supports and the active rules. Incremental reuse is allowed only when it gives the same result. It is keyed by input fingerprint, revision, rule version and profile digest.
  4. Drop any statement left with no supports.

  Statement IDs stay the same throughout. Only supports change. The same applies when a rule version changes: its derived supports are recomputed.

### `Concept`

A `Concept` is a read-only index over materialized statements for one subject in one scope. It is never authored separately.

```text
Concept { iri: Iri, scope: Scope, types: Vec<StatementId>, labels: Vec<StatementId> }
```

- `types` lists the `rdf:type` statements for `iri` in `scope`, and `labels` lists the `rdfs:label` statements. Both are sorted by statement ID. They include derived statements, so a concept's class can be explained by its proof.
- A concept with an unknown class is still a concept (U2). A RAD activity, an organization, an event, an imported dataset and a nanopublication are all concepts. ACORN does not force them into a Research Activity.

### `OntologyRule`

```text
OntologyRule { id: RuleId, version: RuleVersion, kind: RuleKind,
               body: Vec<Pattern>, head: Pattern, axioms: Vec<StatementId> }
RuleKind = SubClassOf | SubPropertyOf | Domain | Range | InverseOf | PropertyChain
Pattern  { subject: Slot, predicate: Slot, object: Slot }   // Slot = Variable(u8) | Iri(Iri)
```

- The rule kinds form a closed allowlist matching the RDO-06 evaluator. `PropertyChain` has a body of two or more patterns. Any other OWL construct stays an ordinary `Ontology` statement and is never executed (U11).
- `id`:
  - A RADS profile rule uses `https://acorn.ornl.gov/ontology/rads/rule/<name>`. For example, `rads:rule/attributedToAward-chain` is generated from `owl:propertyChainAxiom (rads:producedByActivity rads:fundedBy)`.
  - A rule generated from an imported ontology uses `opaque_id("rule", [kind, axiom ids…])`.
- `version` is `sha256:` over the normalized `(kind, body, head, axioms)`. Editing an axiom therefore changes the version and invalidates the derived supports that cite it.
- `axioms` lists the `Ontology`-scope statements that justify the rule. They explain the rule, and they are not premises. Premises are always the matched body statements, in body order.
- Loading a document or ontology never adds a rule to the default RADS profile. Only an explicit per-input profile allowlist (RDO-06, ORN-04) enables rules.

## Serialization

- Values serialize as JSON through serde. Every struct uses `#[serde(deny_unknown_fields)]`. Enums are internally tagged with `kind` in `snake_case`. IRIs and digests are strings. A `Literal` serializes as `{ "lexical", "datatype", "language"? }`.
- Decoding goes through `eserde::json::from_str` and the checked constructors. IDs are recomputed, versions checked and supports validated.
- A serialized materialization carries `"version": 1`, and a decoder rejects any other version.
- Neither the schema nor the RDF ever carries review state, typestate markers or write capabilities.

## Unknown-term behaviour

Every input that ACORN does not recognize falls under exactly one of these rows. "Retain" means the statement is kept as an asserted fact with its evidence and is visible in presentation. "Reject" means the whole bounded input fails with a diagnostic: imports are all-or-nothing, so a partial graph never looks complete.

| ID | Input | Behaviour |
| --- | --- | --- |
| U1 | Predicate IRI that no loaded vocabulary declares, such as `dcterms:isPartOf` in a concept document | Retain. No rule matches it unless an allowed rule names it. Presentation marks it "unmapped". |
| U2 | Class IRI that no loaded vocabulary declares, used as an `rdf:type` object | Retain. The concept keeps the class as an opaque `Iri`. No subclass inference is drawn from it. |
| U3 | Literal with an unknown datatype IRI, such as `"5 mg"^^ex:quantity` | Retain the exact lexical form and datatype. Compare by term identity only. It is never used in value comparisons, ranges or constraint checks. Report an info diagnostic. |
| U4 | Literal with a known datatype and an ill-typed lexical form | Reject. |
| U5 | Malformed language tag, or RDF 1.2 base direction | Reject. |
| U6 | Relative IRI reference with no absolute local base, an undefined prefix, or an IRI that fails `Iri` validation | Reject. |
| U7 | Remote JSON-LD `@context` or `@import`, a context URL, or a vocabulary that would need fetching | Reject. Only inline contexts and ACORN-bundled contexts are allowed. `owl:imports` is retained as an ordinary statement and never followed. |
| U8 | Named graph with no role from the import profile, or a graph role outside `GraphRole` | Reject. |
| U9 | Blank node | Skolemize to `opaque_id("blank", [dataset, label])`, which gives `urn:acorn:blank:<hex>`. That needs a document-scoped label that is stable across parses. Reject a blank node used as a graph name, and reject any blank node whose label the adapter cannot make deterministic. |
| U10 | Quoted triple (RDF-star), variable, literal subject or literal predicate | Reject. |
| U11 | OWL or RDFS axiom outside the `RuleKind` allowlist, such as `owl:sameAs`, cardinality or `owl:unionOf` | Retain as an `Ontology` statement. Never execute it. Report it as "unsupported axiom". Rules never generate `owl:sameAs`. |
| U12 | `DerivedStatement` naming an unknown rule ID or version, or a premise that is missing from the materialization | Reject on decode. During recomputation, drop that support. |
| U13 | Unknown JSON field, unknown enum `kind`, or unknown materialization `version` | Reject (`deny_unknown_fields` plus checked decode). |
| U14 | Nanopublication with a missing role graph, an extra named graph, or a head that does not link the three graphs | Reject. ORN-05 refines the diagnostics. |
| U15 | Unsupported Trusty URI module or signature algorithm | Import the graphs. Verification status is `Unavailable` with the reason, and never verified. |
| U16 | Input over a bound: 8 MiB of bytes, 100,000 statements, 64 named graphs, IRI over 4 KiB, literal over 64 KiB | Reject. These are initial ceilings. ORN-03 and RDO-06 may lower them after measurement. Raising one needs a contract update. |
| U17 | Duplicate triple within one graph of one input | Collapse to one statement. RDF uses set semantics. Its evidence is the one `Document` support for that graph. |
| U18 | RAD field that the projection does not map | Not projected. RDO-05 records it in the crosswalk as an omission. It is never invented as a literal. |

## Examples

The JSON is abbreviated: CURIEs and `…` hashes, as noted at the top.

### E1 — RAD activity

A RAD at `bucket-a:projects/alpha.json` with a title.

```json
{
  "statement": {
    "id": "urn:acorn:statement:31…",
    "scope": { "dataset": "urn:acorn:dataset:rads", "graph": { "kind": "default" }, "role": "rad" },
    "subject": "urn:acorn:rads:7c…",
    "predicate": "rads:activity_title",
    "object": { "kind": "literal", "lexical": "Alpha", "datatype": "xsd:string" }
  },
  "asserted": [
    { "statement": "urn:acorn:statement:31…",
      "evidence": { "kind": "field", "source": "bucket-a", "path": "projects/alpha.json",
                    "field": "title", "revision": "4f2e9a1", "digest": "sha256:aa…" } }
  ],
  "derived": [],
  "proofs": { "kind": "complete" }
}
```

`urn:acorn:rads:7c…` is today's `opaque_id("rads", ["bucket-a", "projects/alpha.json", "ResearchActivity", ""])`. If a second bucket holds the same path, it gets a different subject and a different statement.

### E2 — Organization, with direct evidence and a rule at once

The funder entry `meta.funders[0]` projects an organization node `O` with `O rdf:type rads:Organization`, evidenced by field `meta.funders[0]`. Its award `W` projects `W rads:awardedBy O`, evidenced by field `meta.funders[0].awards[0]`. The RADS rule `rads:rule/awardedBy-range` (kind `Range`, from the axiom `rads:awardedBy rdfs:range rads:Organization`) also derives the type.

```text
statement  S_type = (O rdf:type rads:Organization) in scope rads
asserted   Field meta.funders[0]
derived    rule rads:rule/awardedBy-range, version sha256:r1…, premises [S_awardedBy]
```

The materialized statement keeps both supports under one ID.

### E3 — Event

A logbook activity entry `logbook[2]` projects `E rdf:type rads:ResearchEvent`, plus:

```text
E rads:event_timestamp "2026-03-04T15:00:00Z"^^xsd:dateTime   evidence Field logbook[2].timestamp
E rads:hasEventType rads:WorkshopEventType                     evidence Field logbook[2].event_type
```

`"next spring"^^xsd:dateTime` would fail decoding (U4). The RAD validator already rejects it before projection.

### E4 — Ontology class from an imported ontology

`ex-ontology.ttl` (source `vocab`, version IRI `ex:onto/2`) declares:

```text
ex:Dataset rdfs:subClassOf rads:ResearchOutput .        scope { dataset: ex:onto/2, default, ontology }
ex:Dataset owl:unionOf ( ex:A ex:B ) .                 retained, unsupported axiom (U11)
```

That generates the rule `urn:acorn:rule:5d…` (kind `SubClassOf`, body `[?x rdf:type ex:Dataset]`, head `?x rdf:type rads:ResearchOutput`, axioms `[S_subclass]`). The rule runs only when a profile allows `ex:onto/2` for the target scope. When the concept document in E5 asserts `ex:ds1 rdf:type ex:Dataset`, the concept `ex:ds1` lists both its asserted type and its derived `rads:ResearchOutput` type. The derived type lands in the concept document's scope, not in the ontology's.

### E5 — Explicit RDF edge in a concept document

`concepts.ttl` (source `bucket-b`, path `knowledge/concepts.ttl`, digest `sha256:cc…`), default graph, role `Concept`:

```text
ex:ds1 rdf:type ex:Dataset .
ex:ds1 dcterms:isPartOf ex:collection7 .               U1: retained, unmapped predicate
ex:ds1 ex:mass "5 mg"^^ex:quantity .                   U3: retained, opaque datatype
```

Each statement has scope `{ dataset: opaque_id("dataset", ["bucket-b", "knowledge/concepts.ttl"]), default, concept }` and one support:

```json
{ "kind": "document", "source": "bucket-b", "path": "knowledge/concepts.ttl",
  "digest": "sha256:cc…", "graph": { "kind": "default" }, "role": "concept" }
```

Replacing the file with new bytes changes only the digest in the evidence. Unchanged triples keep their statement IDs.

### E6 — Nanopublication graph roles

`np1.trig` (source `bucket-b`, path `knowledge/np1.trig`) contains four named graphs. Each becomes its own scope in one dataset `D`:

| Graph | Role | Example statement |
| --- | --- | --- |
| `ex:np1#Head` | `NanopublicationHead` | `ex:np1 np:hasAssertion ex:np1#assertion` |
| `ex:np1#assertion` | `NanopublicationAssertion` | `ex:geneX ex:associatedWith ex:diseaseY` |
| `ex:np1#provenance` | `NanopublicationProvenance` | `ex:np1#assertion prov:wasDerivedFrom ex:study3` |
| `ex:np1#pubinfo` | `NanopublicationPublicationInfo` | `ex:np1 dcterms:created "2026-01-02T00:00:00Z"^^xsd:dateTime` |

- The head must link `ex:np1` to exactly the three other graphs through `np:hasAssertion`, `np:hasProvenance` and `np:hasPublicationInfo` (U14).
- An assertion statement records what the nanopublication claims, with `Document` evidence for role `NanopublicationAssertion`. It is not a RAD fact. It never joins provenance or publication-info statements in a rule (scope rule).
- The nanopublication's verification status is separate from its statements (ORN-05). A matching `SourceDigest` is not verification.

### E7 — A fact supported by a field and a rule, with the field later removed

This example shows the support mechanics. The field pointer `meta.outputs[0].awards[0]` is illustrative, because the output-to-award crosswalk is RDO-05's to define. The flow is the RADS assertion lifecycle: a rule explanation, then a reviewer saves the field, then the reviewer later removes it.

The RAD for activity `A` holds output `O` and funder award `W`. Assume a single shared award node `W`.

```text
S1 = (A rads:produces O)               asserted   Field meta.outputs[0]
S2 = (O rads:producedByActivity A)     derived    rads:rule/produces-inverse, premises [S1]
S3 = (A rads:fundedBy W)               asserted   Field meta.funders[0].awards[0]
S4 = (O rads:attributedToAward W)      asserted   Field meta.outputs[0].awards[0]
                                       derived    rads:rule/attributedToAward-chain, version sha256:c1…,
                                                  premises [S2, S3]    (body order: producedByActivity, fundedBy)
```

Before removal, `S4` is materialized with `asserted` = {Field `meta.outputs[0].awards[0]`} and `derived` = {chain proof [S2, S3]}. `is_asserted()` and `is_derived()` are both true.

The reviewer removes `meta.outputs[0].awards[0]` and saves. That is a new revision of the same source, so the source is replaced:

1. Remove asserted supports from `bucket-a:projects/alpha.json`, then re-add those of the new projection. `S1` and `S3` come back, and `S4`'s field support does not.
2. Re-evaluate. The chain rule matches `[S2, S3]` again.
3. `S4` keeps the same ID. `asserted` is now empty and `derived` = {chain proof [S2, S3]}. The rule explanation survives. The asserted view drops `S4`, and the inferred view still explains it through `S2` and `S3`.

Removing `meta.funders[0].awards[0]` instead would drop `S3`, then the chain proof, and then `S4` too, unless the output field still asserted it.

If the RAD also asserted `O rads:outputFunding W`, `rads:rule/outputFunding-subproperty` would add a second derived proof with premises `[S_outputFunding]`. That shows multiple proofs for one statement, ordered by `(rule, version, premises)`.

## Open questions for the owner

1. **Cross-scope joins.** Version 1 rejects rule joins across two non-ontology scopes. That covers a RAD and an imported document, and two nanopublication assertion graphs. If those joins are wanted, which scope should hold the conclusion? Should it be a dedicated derived scope?
2. **Same fact in two scopes.** A RAD and an imported document stating one triple produce two statements, grouped only by `FactKey`. Confirm that presentation grouping is enough, with no shared identity.
3. **RAD digest.** `Evidence::Field.digest` is optional because typed `GraphRecord`s carry no bytes. Should hosts be required to supply RAD file digests once RDO-04 lands?
4. **Bounds.** The U16 ceilings are initial values chosen without measurement.
