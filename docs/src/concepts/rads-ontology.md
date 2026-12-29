# RADS v1 ontology and reasoning

The RADS ontology describes research activities, the people and organizations involved, awards, outputs, subjects, resources and events as OWL classes and properties. With it, a reasoner can answer questions that the authored record answers only indirectly. One example is “which outputs are associated with this award, and why?”. The ontology is version 1 (`owl:versionInfo` `1.0.0`, version IRI `https://acorn.ornl.gov/ontology/rads/1`).

This chapter is a reference for the published v1 files and the development tools that check them. The ACORN command line does not yet reason over RAD. Sections marked **planned** describe future product paths.

## Downloads

The five files are the authoritative definition of v1. Keep them together in one folder. The ontology header points to the other three files by relative name.

| File | Format | What it contains |
| --- | --- | --- |
| [rads.owl](../_assets/ontology/rads.owl) | RDF/XML, OWL 2 RL | Classes, properties, inverses, nine property chains and the external vocabulary axioms RADS relies on. It imports nothing. |
| [rads-shapes.ttl](../_assets/ontology/rads-shapes.ttl) | Turtle, SHACL | Constraints on the inferred graph, such as allowed controlled values, identifier schemes, date types and completeness warnings. |
| [rads-entailment-fixture.ttl](../_assets/ontology/rads-entailment-fixture.ttl) | Turtle | A small, fictional activity with an award, outputs, people, organizations, subjects, resources, events and test identifiers. |
| [rads-entailment-tests.sparql](../_assets/ontology/rads-entailment-tests.sparql) | SPARQL ASK | Expected inferences and forbidden ones for the fixture. It is false before reasoning and true after. |
| [rads-v1-migration.sparql](../_assets/ontology/rads-v1-migration.sparql) | SPARQL CONSTRUCT | Maps 66 legacy controlled-value literals, such as `activity_status "completed"`, to v1 individuals. |

## Read the facts correctly

**Open world.** OWL assumes that unstated facts are unknown, not false. If no output asserts `outputFunding` for an award, the graph only lacks that statement. Absence is not evidence. Use SHACL to report missing fields. The negative checks in the ASK query (`FILTER NOT EXISTS`) apply to this fixture only. They show that the rules do not overreach, and they do not say anything about the world.

**Direct and inferred facts.** A direct fact is one that the source data states. An inferred fact follows from direct facts and the ontology. Keep the two sets apart when you explain an answer.

- Subproperties widen a direct fact. `outputAssignedSubject` implies `outputHasSubject`, and `outputFunding` implies `attributedToAward`.
- Inverses supply the other direction. `identifies` is the inverse of `hasPersistentIdentifier`.
- Transitive properties extend hierarchies. `broaderSubjectTransitive` and `ancestorOrganization` reach every ancestor, while `broaderSubject` and `parentOrganization` remain the direct parent.
- Property chains combine two or three links. Run `make ontology-view` for the complete list. The nine chains are:

| Chain | Inferred property |
| --- | --- |
| `produces` / `hasOutputPID` | `producedOutputPID` |
| `producedByActivity` / `fundedBy` | `attributedToAward` |
| `producedByActivity` / `hasSubject` | `outputHasSubject` |
| `producedByActivity` / `usesResource` | `generatedUsingResource` |
| `producedByActivity` / `hasStatement` | `addressesStatement` |
| `producedByActivity` / `hasCreatorParticipation` / `involvesAgent` | `outputCreatedByAgent` |
| `outputCreatedByAgent` / `hasAgentPID` | `creatorPID` |
| `affiliatedWith` / `ancestorOrganization` | `affiliatedWithAncestor` |
| `hasEvent` / `hasDiscoveryEvidence` | `activityDiscoveryEvidence` |

**Identity.** IRIs identify resources. Literal identifiers such as `person_personId` describe a resource but never merge two of them. The fixture deliberately gives two people the same local ID and two outputs the same DOI. The reasoner keeps them separate and infers no `owl:sameAs`.

## Explore the schema in Ontology Playground

[Microsoft Ontology Playground](https://microsoft.github.io/Ontology-Playground/) is a free browser app for viewing and editing ontologies. Use it to browse the RADS classes and relationships.

1. Download [rads.owl](../_assets/ontology/rads.owl).
2. Open Ontology Playground and import the file as RDF/XML. Load `rads.owl` alone. It is self-contained and carries Playground metadata annotations.
3. Browse the domain classes, such as `ResearchActivity`, `ResearchOutput`, `FundingAward` and `Person`, then the controlled-value classes, such as `ActivityStatus` and `ParticipationRole`.

The Playground does not run OWL reasoning or SHACL. It does not fetch imports either. It shows the schema only, so use the reference runner below for inferences and validation. Keep `rads.owl` unchanged and treat any Playground export as a derived file.

## Run the reference checks

The reference runner, [`scripts/qa/ontology.py`](https://code.ornl.gov/research-enablement/acorn/-/blob/main/scripts/qa/ontology.py), checks the five files with [rdflib](https://rdflib.readthedocs.io/), [OWL-RL](https://owl-rl.readthedocs.io/) and [pySHACL](https://github.com/RDFLib/pySHACL). Java, ROBOT, uv and Python are needed for development and CI only. None of them ships with ACORN.

**Prerequisites:** a clone of the repository, [uv](https://docs.astral.sh/uv/), and Java on your `PATH`. The first run needs network access. uv installs the locked Python dependencies in an isolated environment. The profile check downloads ROBOT 1.9.11 to `target/ontology/` and verifies its SHA-256 before each use.

```sh
make ontology
```

The four checks print:

```text
PASS  RADS v1 metadata and OWL 2 RL profile
PASS  Entailment ASK changed from false to true with OWL 2 RL reasoning
PASS  SHACL shapes, inferred fixture and 20 negative cases
PASS  66 RADS v1 mappings, unknown values and repeat application
```

Each step below corresponds to one of those checks. Use the same order for your own data: migrate, reason, query, validate.

### 1. Migrate legacy values and form the union

RAD written before v1 stores controlled values as literals. The migration query constructs the matching v1 statements. Add them to the source graph, and keep the original literals. A literal with no v1 mapping produces nothing and stays in place for a reviewer. For example, this input:

```turtle
ex:a rads:activity_status "completed" ;
     rads:activity_classification "top secret" .
ex:e rads:event_state "planned" .
```

produces two statements:

```turtle
ex:a rads:hasActivityStatus rads:CompletedStatus ;
     rads:hasSecurityClassification rads:TopSecretClassification .
```

The union then holds five statements: the three original literals and the two new terms. `"planned"` is not a v1 event state, so nothing replaces it. `make ontology-migrate` builds an input for each of the 66 mapped values plus an unknown value per field. It checks the exact output, and checks that running the query again on the union adds nothing.

### 2. Reason with OWL 2 RL

Merge `rads.owl` with your data and compute the OWL 2 RL closure. Together, the ontology and the fixture hold 2,102 asserted statements, and their closure holds 5,181. `make ontology-check` first confirms the v1 IRIs, that the ontology imports nothing, and that ROBOT accepts it as OWL 2 RL. `make ontology-test` also removes one discovery link and recomputes the closure to confirm that the derived evidence disappears while unrelated answers remain.

### 3. Ask the questions

The ASK query must be false on the asserted fixture and true on the closure. It checks positive inferences and also forbidden ones, such as an output gaining another record's creator.

### 4. Validate after reasoning

Validate the inferred graph with `rads-shapes.ttl`. Validating before reasoning would miss shapes that depend on inferred types and properties. `make ontology-validate` checks that the fixture conforms. It then removes an award title and an output identifier, which yields two warnings. The authoring profile accepts those warnings, while strict validation rejects them. Finally, it adds 20 distinct violations and expects each one to be reported.

## Worked questions

Each query below runs on the fixture after reasoning. The same answers appear as conditions in [rads-entailment-tests.sparql](../_assets/ontology/rads-entailment-tests.sparql), so `make ontology-test` reproduces them. Before reasoning, every query except the direct-subject one returns no rows. All queries use these prefixes:

```sparql
PREFIX rads: <https://acorn.ornl.gov/ontology/rads/>
PREFIX ex: <https://acorn.ornl.gov/ontology/rads/example/>
```

### Which outputs relate to an award, and which report it explicitly?

```sparql
SELECT ?output WHERE { ?output rads:attributedToAward ex:award }
SELECT ?output WHERE { ?output rads:outputFunding ex:award }
```

The first query returns `ex:output`. The activity that produced it is `fundedBy` the award, and the chain `producedByActivity` / `fundedBy` infers the association. The second query returns nothing. No output states the funding directly. Report the two answers separately: an association through the project does not amount to a funding acknowledgment on the output.

### Which project produced this DOI, and who created the work?

```sparql
SELECT ?activity ?creatorPid WHERE {
  ?activity rads:producedOutputPID ex:doi .
  ?work rads:hasOutputPID ex:doi ; rads:creatorPID ?creatorPid .
}
```

The answer is `ex:activity` and the ORCID node `ex:orcid`. A second record, `ex:second-record`, carries the same DOI. Both records are found through the DOI, but the second gains neither the creator nor the activity. The activity gains no `hasPersistentIdentifier` link to the DOI: `producedOutputPID` gives access to the output's identifier without claiming ownership of it.

```mermaid
flowchart LR
    A[ex:activity] -->|produces| W[ex:output]
    W -->|hasOutputPID| D([ex:doi])
    A -->|hasCreatorParticipation| C[ex:creator-participation]
    C -->|involvesPerson| P[ex:creator]
    P -->|hasAgentPID| I([ex:orcid])
    W -. outputCreatedByAgent .-> P
    A -->|fundedBy| F[ex:award]
    A -. producedOutputPID .-> D
    W -. creatorPID .-> I
    W -. attributedToAward .-> F
```

Solid arrows are asserted in the fixture. Dashed arrows come from property chains. The creator link needs a creator participation whose scope covers the activity's outputs. A creator role alone does not grant credit for every output.

### Which subjects and resources did an output inherit?

```sparql
SELECT ?output ?subject WHERE { ?output rads:outputHasSubject ?subject }
SELECT ?output ?subject WHERE { ?output rads:outputAssignedSubject ?subject }
SELECT ?output ?resource WHERE { ?output rads:generatedUsingResource ?resource }
```

The broad subject query returns `ex:output` with `ex:machine-learning`, inherited from the activity, and `ex:prior` with `ex:science`, assigned directly. The direct query returns only `ex:prior` with `ex:science`. The resource query returns `ex:output` with `ex:dataset`, because the activity `usesDataset` it. The activity's GPU requirement (`requiresResource`) is not evidence of use, so it does not reach the output. A workshop's security classification stays on the event and does not reach the activity.

### Which provider found an event, and when?

```sparql
SELECT ?event ?provider ?occurred ?discovered WHERE {
  ?activity rads:activityDiscoveryEvidence ?lookup ; rads:hasEvent ?event .
  ?lookup rads:discoveryForEvent ?event ; rads:evidence_provider ?provider ;
          rads:evidence_discoveredAt ?discovered .
  ?event rads:event_timestamp ?occurred .
}
```

The answer is the workflow release `ex:release`, found by `osti` at 2026-09-01 16:00 UTC for an event at 15:00 UTC. The manual workshop has no lookup. The provider gains no authorship, identifier ownership or reporter role from that lookup.

## Field coverage

The Rust projection in [`acorn-schema`](../packages/acorn-schema.md) converts typed RAD into asserted RADS statements. It reads these fields today:

| RAD field | RADS terms |
| --- | --- |
| `meta.identifier`, `title`, `meta.status`, `meta.classification`, `meta.typed_dates` | `ResearchActivity` with `activity_activityId`, `activity_title`, `hasActivityStatus`, `hasSecurityClassification` and date properties |
| `meta.raid`, `meta.pid`; `meta.related` | `hasActivityPID`; `referencesPID` (a mention, not ownership) |
| `meta.outputs` with creators, contributors, DOI, alternate identifiers, funding and subjects | `ResearchOutput`, `outputCreatedByPerson`/`Organization`/`Agent`, `outputContributor`, `hasOutputPID`, `outputFunding`, `outputAssignedSubject` |
| `meta.funders` with awards | `hasFunder`, `fundedBy`, `FundingAward`, `awardedBy`, `hasAwardPID` |
| `meta.keywords` | `hasSubject` |
| `meta.languages` | `activity_language`, one per language |
| `meta.contributors`, `meta.organizations` and their roles | `hasContributor`, `hasOrganization`, `Participation`, `hasParticipationRole` |
| `type` of an organization | `hasOrganizationKind`; the default `organization` adds nothing |
| `meta.infrastructure.requires`, `meta.infrastructure.environments` | `requiresResource`; `executesIn` with `ComputeEnvironment` |
| `sections` mission, challenge, focus, approach and impact | `ResearchStatement` with `hasStatementKind` |
| `logbook` activity entries and discovery records | `ResearchEvent` with category, type, state and origin; `DiscoveryEvidence` |

Contributors, organizations and output alternates can give an identifier without a scheme. The projection then recognizes its type from the text:

- A contributor or organization needs an ORCID, ROR or ISNI. An ORCID also makes the contributor a `Person`. Write the ORCID or ISNI as `https://orcid.org/0000-0002-2057-9115` or name its scheme, because the bare digits could be either one.
- An output needs a type that identifies works, such as a DOI, ISBN or SWHID.

Every other value stays unresolved: a local staff number, a web address, or a scheme that contradicts its scheme URI. A name never identifies anyone.

Some fixture facts have no RAD source yet: `hasCreatorParticipation`, `usesDataset`, `citesOutput`, `broaderSubject` and `parentOrganization`. The chains that depend on them run in the reference suite but return nothing for projected RAD until a field supplies the input. The projection keeps local field paths as evidence outside the RDF, and it does not mutate the record or contact providers.

## Development targets

| Target | What it does | Prerequisites |
| --- | --- | --- |
| `make ontology` | Reference checks: profile, entailment, SHACL and migration | uv, Java, network on first run |
| `make ontology-view` | Lists domain classes with their fields, controlled values and the nine chains, showing each inverse pair once | uv |
| `make ontology-evaluate` | Compares strict, hybrid and open offline extraction modes of an external engine on local fixtures | uv and the optional engine described in [`CONTRIBUTING.md`](https://code.ornl.gov/research-enablement/acorn/-/blob/main/CONTRIBUTING.md#evaluate-extraction-offline) |
| `make ontology-projection` | Runs the [Rust example](https://code.ornl.gov/research-enablement/acorn/-/blob/main/crates/acorn-schema/examples/rads_ontology.rs), then reasons over and validates its output with the same tools | uv and Cargo |

To see the asserted statements alone, run `cargo run --quiet -p acorn-schema --example rads_ontology`. The example links a project RAiD to an output DOI, a creator ORCID and a funder ROR. After reasoning, the work is attributed to the award, but it does not claim direct output funding.

## Planned product paths

These paths are **planned** and not available in a release yet:

- **Planned:** a bounded Rust rule evaluator that derives the supported closure natively and in WebAssembly, with the premises for each derived fact.
- **Planned:** local ontology reasoning in `acorn check`, `acorn format`, `acorn gather` and RADS Turtle export by default, bypassed with the existing `--skip ontology` category.
- **Planned:** evidence-backed suggestions that a reviewer approves explicitly before any write, such as a missing subject URI.
- **Planned:** an evidence overlay in the browser Graph view that keeps the asserted graph visible and graph metrics unchanged.

Until then, use the reference runner to evaluate RADS data. See [Standards, formats, and interoperability](standards.md) for linked-data formats that ship today, and [Metadata enrichment](enrichment.md) for provider lookups.
