---
type: Plan
title: "RADS v1 reasoning across docs, CLI and the workspace graph"
description: "Project validated RAD into the v1 vocabulary, explain local inferences by default and guard reviewed edits with Rust typestate."
created: "2026-12-18"
updated: "2026-12-28"
difficulty: high
impact: high
package: [acorn-schema, acorn-analysis, acorn-lib, acorn-cli, acorn-service, acorn-wasm, acorn-web]
tags: [feature, rads, ontology, reasoning, owl, shacl, provenance, enrichment, graph, documentation]
status: ready
execution: phased
phase_budget_hours: 5
---

# Outcome

Under [Ontology, Reasoning, and Nanopublications](ontology-reasoning/index.md), give an author one answer to “which outputs are associated with this award, and why?” across the book, CLI and browser. Preserve the evidence for every answer. Keep the ontology at v1 (version info `1.0.0`, version IRI `https://acorn.ornl.gov/ontology/rads/1`). Keep the five existing assets authoritative.

# Current evidence

Reviewed 2026-12-28 at `c8f0f3946`. The entailment, SHACL, migration and view checks and `make ontology-projection` (51 assertions) passed offline. The ROBOT profile check was not rerun, because its JAR was not cached.

The [portable projection](../../crates/acorn-schema/src/standard/rads/ontology/mod.rs) consumes the same typed inputs as the display graph. The reference checks compare the entire fixture closure with and without 15 redundant mappings, run the entailment query, exercise 20 negative SHACL cases and two completeness warnings, and check all 66 migration mappings. Product integration and parity remain open.

- [Ontology](../../docs/src/_assets/ontology/rads.owl), [shapes](../../docs/src/_assets/ontology/rads-shapes.ttl), [fixture](../../docs/src/_assets/ontology/rads-entailment-fixture.ttl), [ASK](../../docs/src/_assets/ontology/rads-entailment-tests.sparql) and [migration](../../docs/src/_assets/ontology/rads-v1-migration.sparql) are checked by the [reference runner](../../scripts/qa/ontology.py). Keep Java, ROBOT, uv and Python in development and CI only. Since 2026-12-21 the `test-ontology` job in [`.gitlab-ci.yml`](../../.gitlab-ci.yml) runs `make ontology` on the default branch and on merge requests touching these assets, `scripts/qa/`, the `Makefile` or the Rust semantic consumers. It pins Java (Temurin JRE image digest), uv and Python, caches by lockfile and ROBOT digest, and requires all four PASS lines. [CONTRIBUTING](../../CONTRIBUTING.md#ontology-checks-in-ci) documents clean setup and cache refresh. Local cold, warm and drift-failure runs passed; no GitLab runner log has been reviewed.
- The [v1 guide](../../docs/src/concepts/rads-ontology.md) (2026-12-21) links all five assets, walks through Ontology Playground and the runner's migrate, reason, ASK and validate steps, and works four questions whose answers the entailment ASK pins. It labels CLI, evaluator and Graph paths as planned.
- [RAD metadata](../../crates/acorn-schema/src/standard/rads/mod.rs) has final field names since 2026-12-28, and each field takes short text or an object. `pid` and `raid` identify the activity, `related` lists other works, `keywords` holds every topic, `infrastructure` holds `requires` (hardware) and `environments` (compute), and `organizations` carry a `type`. The [field coverage table](../../docs/src/concepts/rads-ontology.md#field-coverage) lists what the projection reads.
- **Identifiers without a scheme are recognized from their text (2026-12-28).** A contributor or organization needs an ORCID, ROR or ISNI, and an output needs a type that identifies works. Bare digits that fit both ORCID and ISNI, local numbers, web addresses and a scheme that contradicts its scheme URI stay unresolved. `languages` maps to `activity_language` and an organization's `type` to `hasOrganizationKind`.
- **Output fields with a v1 term but no mapping:** `resourceTypeGeneral` (`Dataset`, `Software` or `Model`), `publisher`, `access` and `relatedIdentifiers`. **Fields with no v1 activity term:** `rights`, `spatial`, `technology`, `partners`, `websites` and `media`.
- **Evidence paths use Rust names.** The projection reports `meta.typed_dates[0].date` where a RAD file has `typedDates` or its alias `dates`. Source navigation needs the authored key.
- An [award](../../crates/acorn-schema/src/standard/rads/output.rs) can omit its title. A missing award title or output identifier triggers a completeness warning. Authoring accepts those warnings and strict exports require resolution. A valid source record can have an incomplete semantic projection.
- [GraphRecord and ResearchGraph](../../crates/acorn-schema/src/standard/rads/graph.rs) retain source identity and authored field paths. [Existing Turtle](../../crates/acorn-schema/src/standard/rads/graph_rdf.rs) uses `urn:acorn:graph:` terms. [Graph tests](../../crates/acorn-schema/src/standard/rads/tests/graph_rdf.rs) pin that export. The [browser](../../crates/acorn-web/src/research_graph.rs) sends edge endpoints to undirected analysis. Feeding closure edges into this calculation would change centrality.
- **Graph model assessment (2026-12-21).** The Graph page and its `.ttl` download use only `ResearchGraph`: 6 node kinds (Activity, Project, Contributor, Organization, Identifier, Reference), 5 edge kinds (contains, credits, involves, hasIdentifier, relatesTo) and unversioned `urn:acorn:graph:class:*`/`predicate:*` terms. It reads `pid`, `raid`, `organizations`, `contributors` and `related` only. The RADS `Projection` is used only by `examples/rads_ontology.rs`. Against rads.owl: Project has no RADS class (`meta.identifier` is the `activity_activityId` literal) and adds a hop that changes centrality. `credits` drops the Participation role and dates. `to_turtle` drops the `relatesTo` relation type and all provenance. Reference nodes turn unresolved targets into entities. Node IDs carry no ORN scope or statement ID. Awards, outputs, subjects and resources never appear. The owner decided on 2026-12-21 that the Graph page and its Turtle must derive from the RADS projection (RDO-23 to RDO-26), with `ResearchGraph` and its `urn:acorn:graph:` Turtle retired after one release as a labeled legacy download.
- [Category definitions](../../crates/acorn-analysis/src/check.rs) have eight summary slots, explicit skip names and several exclusion-based standard checks. [CLI parsing](../../crates/acorn-cli/src/cli/parse.rs) checks variant names before conversion. [Check and export](../../crates/acorn-cli/src/cli/arguments/mod.rs) accept category lists. Format and gather need command-local plumbing. [Host analysis](../../crates/acorn-lib/src/analyzer/host/service/mod.rs) filters skips before dispatch. [Execution reporting](../../crates/acorn-cli/src/commands/check/execution.rs) distinguishes skipped and unsupported categories.
- [Workflow planning](../../crates/acorn-lib/src/io/workflow/mod.rs) separates changes and decisions. `EnrichmentDecision` already carries the source, field and original value for stale-value checks. Its serializable candidate list can support review. Current origins cover providers and vocabulary. [`KeywordSubject`](../../crates/acorn-schema/src/vocabulary/mod.rs) already maps ACORN keywords to ANZSRC 2020 subject and scheme URIs offline, which gives RDO-13 its first source of candidates. [Provider enrichment](../../docs/src/concepts/enrichment.md) requires explicit network consent. [Gather](../../crates/acorn-cli/src/commands/gather/mod.rs) has its own source and output handling.

## How to read the graph

Run `make ontology-view` to see domain classes, controlled values and the nine property chains. The view shows one direction of each inverse pair. Both directions remain available for queries. Open [rads.owl](../../docs/src/_assets/ontology/rads.owl) alone in [Ontology Playground](https://microsoft.github.io/Ontology-Playground/) to explore the schema. Use the reference runner for entailment.

### Which project produced this DOI, and who created the work?

Solid arrows show what the [Rust example](../../crates/acorn-schema/examples/rads_ontology.rs) supplies. Dashed arrows show answers after OWL RL. Run `make ontology-projection` to exercise the query. The dotted paths give access to another entity's identifier. Only the solid PID links establish ownership.

```mermaid
flowchart LR
    A[Activity] -->|hasActivityPID| R([RAiD])
    A -->|produces| W[Research output]
    W -->|hasOutputPID| D([DOI])
    W -->|outputCreatedByPerson| P[Creator]
    P -->|hasAgentPID| I([ORCID])
    A -. producedOutputPID .-> D
    W -. creatorPID .-> I
    A -->|fundedBy| F[Award]
    F -->|awardedBy| O[Organization]
    O -->|hasAgentPID| G([ROR])
    W -. attributedToAward .-> F
```

The award is associated through the project. To answer “Which outputs explicitly report this award?”, require `outputFunding`. The example returns none. The [reference fixture](../../docs/src/_assets/ontology/rads-entailment-fixture.ttl) also includes a second output with the same DOI. It gains neither the first output's creator nor its activity.

| Evidence | Assert | Query after reasoning |
| --- | --- | --- |
| Activity RAiD, agent ORCID or ROR, output DOI | `hasActivityPID`, `hasAgentPID`, `hasOutputPID` | `hasPersistentIdentifier` and inverse `identifies` |
| Explicit award DOI or resource RRID | `hasAwardPID` or `hasResourcePID` | Find the named award or resource. Keep local numbers separate. |
| Related publication mentioned on the activity | `referencesPID` | Find a mention without claiming ownership or production. |
| Activity creator role | `hasParticipation` with `CreatorRole` | Require explicit scope across every output before asserting `hasCreatorParticipation`. |
| Legacy `person_orcid` or `output_doi` literal | Keep the original literal | Validate the typed field before creating a PID node. The vocabulary migration only maps controlled values. |

The [shape](../../docs/src/_assets/ontology/rads-shapes.ttl) checks one nonblank value and one of 13 scheme names. Rust applies the corresponding parser. A PID node uses the scheme and full normalized value. Keep arXiv versions, SWHID qualifiers and URN components even when a work-level lookup key groups them. Treat a matching PID as a lookup result. No registry lookup, identity merge or provider attribution follows. Keep revision and provider evidence outside the RDF. Expire stale suggestions when their source changes.

### Which context did an output inherit?

```mermaid
flowchart LR
    A[Activity] -->|requiresResource| H[Minimum GPU]
    A -->|executesIn| C[Compute environment]
    A -->|produces| W[Output]
    A -->|hasSubject| S[Activity topic]
    W -->|outputAssignedSubject| T[Catalogued topic]
    W -. outputHasSubject .-> S
    W -. outputHasSubject .-> T
    W -. generatedUsingResource .-> C
    A -->|hasEvent| E[Workshop]
    E -->|hasEventClassification| L[Classification]
```

The GPU requirement alone gives no evidence of use. The compute environment supplies that evidence through `executesIn` and `usesResource`. A workshop's classification stays on the event. Direct and inherited subjects both answer the broad topic query. Only the catalogued subject answers the direct query.

### Where do answers and explanations come from?

```mermaid
flowchart TB
    R[Typed GraphRecord inputs] --> P[Shared Rust projection]
    R --> G[Display graph and metrics]
    P --> A[Asserted facts]
    P --> E[Local field evidence]
    A --> T[Opaque Turtle export]
    T --> V[Reference OWL RL and SHACL]
    A -. planned .-> B[Bounded Rust evaluator]
    B -.-> D[Derived facts and premise IDs]
    D -.-> F[Shape findings and explanations]
    E -.-> F
    F -.-> C[CLI check and reviewed enrichment]
    F -.-> W[Browser evidence overlay]
    G -.-> W
```

Solid lines are available today. Dashed lines are planned. The evaluator consumes statements directly. It never reparses a rendering. `--skip ontology` will bypass local reasoning and ontology proposals. Graph metrics use the asserted metric edge set of the RADS Graph view (RDO-23), never inferred edges. Keep the asserted graph available when a reviewer hides inferred links.

## Offline discovery evaluation

The [evaluation runner](../../scripts/qa/ontology_eval.py) exercised [Ontology Anything at 7f6eedc](https://github.com/gogoymh/ontology-anything/tree/7f6eedcb1da5a9fb4a8ee4c912292d7456b44f42) on 2026-12-19. Use the [reproduction steps](../../CONTRIBUTING.md#evaluate-extraction-offline) and keep this experiment separate from the default CLI path. The sample includes three [fictional project reports](../../tests/fixtures/report/README.md) with 68 developments, a [RAD project description](../../tests/fixtures/schema/rads/valid.yaml), [DataCite publication metadata](../../tests/fixtures/schema/datacite/4.7/valid-4.7-deltas.json) and two [logbook](../../tests/fixtures/schema/logbook/whiteboard.json) [samples](../../tests/fixtures/logbook/entries.json). The comparison covers structured records. It measures neither PDF comprehension nor model accuracy.

| Offline mode | Entities | Relations | Held items |
| --- | ---: | ---: | ---: |
| Strict | 4 | 0 | 387 |
| Hybrid | 164 | 227 | 0 |
| Open | 164 | 227 | 0 |

These totals were unchanged after the v1 extension. The RAD sample has since moved to the current field names, so expect different counts if the evaluation is run again. Strict extraction missed the relationships in the nested source records. Hybrid and open extracted the same counts, including document structure such as `Index` and `Meta`. Counts alone cannot establish that a fact is correct. Keep generic extraction outside automatic enrichment. Accept a new concept only after checking its source, a useful question and a counterexample.

**Import boundaries.** The v0.1.0 Windows release lacked the schema inspection command. The pinned build rejected direct RDF/XML import when it treated RADS and Schema.org `parentOrganization` as one relation. The temporary Turtle view combines OWL and SHACL, omitting external declarations and external parent mappings. The runner compares local class and relation IRIs plus the ordered paths of all nine chains. The extractor reports incomplete support for restrictions and shape targets. Run OWL RL and SHACL on the original assets for acceptance. Never write a translated schema back over `rads.owl`.

### Which provider found the entry, and when?

Hybrid extraction proposed `Discovery` and `HAS_DISCOVERY`. Three nested objects agree with the records at the provider, source and discovery-time pointers. The portable projection represents an accepted lookup as `DiscoveryEvidence`. A matching source key can recur across events. A provider gains no authorship, PID ownership or reporter role from that lookup.

```mermaid
flowchart LR
    A[Activity] -->|hasEvent| E[Accepted event]
    E -->|hasDiscoveryEvidence| D[Discovery evidence]
    D -->|evidence_provider| P[Provider]
    D -->|evidence_discoveredAt| T[Discovery time]
    D -->|evidence_sourceKey| K[Opaque lookup key]
    A -. activityDiscoveryEvidence .-> D
    E -->|event_timestamp| U[Event time]
```

Run this question on the inferred [fixture](../../docs/src/_assets/ontology/rads-entailment-fixture.ttl). The answer is the OSTI lookup at 16:00 UTC for a workflow release at 15:00 UTC. The manual workshop has no lookup. An upcoming event may have a discovery time before its event time.

```sparql
PREFIX rads: <https://acorn.ornl.gov/ontology/rads/>
SELECT ?event ?provider ?occurred ?discovered WHERE {
  ?activity rads:activityDiscoveryEvidence ?lookup ; rads:hasEvent ?event .
  ?lookup rads:discoveryForEvent ?event ; rads:evidence_provider ?provider ;
          rads:evidence_discoveredAt ?discovered .
  ?event rads:event_timestamp ?occurred .
}
```

Withdrawing the lookup must remove the derived association without affecting unrelated PID answers. Source pointers let reviewers check the proposal. Follow the same review rules for every candidate.

## Assertion lifecycle

A rule can explain why a missing subject URI is a good match. Only a reviewer can choose to save it. The following diagram shows the planned path for that edit.

```mermaid
flowchart TB
    S[Saved RAD] -->|project| A[Asserted statement]
    A -->|evaluate rules| D[Derived statement]
    D -->|eligible field and unique match| P[Pending proposal]
    P -->|explicit choice| R[Approved]
    P -->|decline or cancel| X[No write]
    R -->|check current source and evidence| V[Revalidated]
    R -->|stale or conflicting| X
    V -->|guarded save succeeds| W[Applied change]
    V -->|revision changed or save failed| X
    W -->|read saved revision| S
```

**Statement identity.** A scoped fact can have several independent supports. Keep the `AssertedStatement` and `DerivedStatement` evidence together under one statement ID. An inferred statement can feed further rules while remaining derived. If a field later supplies the same fact, retain both proofs. Remove only the support lost when recomputing from a changed source.

**Write authority.** Use consuming Rust transitions in the host enrichment workflow. Keep construction private and bind the exact proposed value, source identity, revision, field, previous value, rule, premise IDs, evidence and ontology version to the decision. Preserve the reviewer’s choice and the original proposal through each step.

| Value | Allowed operation | Failure behavior |
| --- | --- | --- |
| `Proposal<Pending>` | Call `approve` only for the exact choice the reviewer selects. | Decline or cancel without changing the record. |
| `Proposal<Approved>` | Call `revalidate` to check the source revision, previous value, field eligibility, rule, ontology version and current evidence. | Discard stale approval. A changed choice requires a new review. |
| `Proposal<Revalidated>` | Call `apply` once through the existing write policy. Check the expected revision at the point of persistence. | On conflict, preserve the newer record. On error, report no successful change. |
| `AppliedChange` | Record provenance for the successful save and project the saved revision again. | If reprojection fails, report the saved change and mark the graph unavailable until recomputed. |

Typestate enforces call order. The storage adapter must guard the revision through the write. A preflight check alone leaves a race. If the adapter cannot enforce this condition, offer preview only. Keep the asserted graph unchanged until projection reads the saved source.

**Trust and transport.** Keep generic state markers out of RDF, OWL, the evaluator and mixed review queues. Use plain status enums for display, JSON and WASM. Never deserialize or clone an approval or write capability. Rebuild a pending proposal from current evidence before reviewing imported data. Keep model text in [`Untrusted`](../../crates/acorn-core/src/untrusted/mod.rs) until verified. Verification alone grants no approval.

# CLI contract

**Run local RADS reasoning by default.** A normal command needs no enabling flag. Use the existing category spelling and semantics of `--skip ontology` and `-S ontology`. No new `--ontology`, `--infer` or `--inferred` switch. No model, database, provider key, network, download or external process is required by the ontology stage.

| Proposed invocation | Default behavior | With `--skip ontology` |
| --- | --- | --- |
| `acorn check index.json` | Check the typed RAD, derive the supported closure and report semantic findings separately. | Do no ontology work. Record a skipped category in execution metadata. |
| `acorn format index.json --dry-run` | Preview ordinary formatting plus evidence-backed local suggestions. The same local pass runs on ordinary format. | Preserve existing formatting, vocabulary, review and optional provider behavior. |
| `acorn gather path/to/project` | Evaluate typed RAD candidates and report gaps and suggested links. Keep raw JSON Lines and draft records clean. | Omit inference and its decisions. Preserve discovery, watch and output policy. |
| `acorn export index.json --format turtle` | For direct RADS Turtle, include supported derived statements with a separate trace identifying their premises. | Serialize the asserted RADS projection alone. No closure, validation or inference trace. |

- Skip is per invocation. Accept comma-separated and repeated arguments, mixed case and duplicate names. Validate against the command's supported set before conversion. Reject unknown values before work or writes. Check and export retain existing categories. Format and gather initially accept only `ontology` in this list. Preserve existing short-option assignments and test Clap conflicts.
- `acorn --offline check index.json --skip prose,link` still runs ontology. `--skip schema` only disables schema reporting. A typed decode is still necessary. An undecodable record yields an explicit unavailable reason with no invented triples or duplicate schema diagnostics. Continue independent records. Selecting `--skip ontology` must bypass construction, inference, validation and candidate generation at the earliest applicable boundary. Test with invocation counters.
- Apply ontology to RAD inputs only. Test mixed batches and all standards, particularly DataCite, DCAT, Dublin Core and Invenio, which currently exclude specific categories. Unsupported inputs retain their existing behavior. Preserve `export --schema` conflicts, explicit `--from`/`--to` crosswalks, Dublin Core Turtle, document exports, `--skip crosswalk`, JSON-LD linking and unrelated commands. Do not change the default export format.
- Run after deterministic normalization and any explicitly requested provider merge, before optional agent review. Keep `--enrich` and `--provider` opt-in and their offline restrictions intact. Skipping ontology neither disables nor enables providers. Keep model suggestions untrusted. Machine-readable stdout remains machine-readable and secrets and private source paths stay out of exported IRIs and diagnostics.
- A missing optional RAD field required by a shape is a named completeness warning. A provable contradiction in explicit facts is an ontology error for check. Apply existing severity, exit, `--no-fail` and report policy. Absence alone is unknown under OWL. Bound exhaustion or unsupported rules produce an explicit incomplete result. Never claim full conformance for a partial evaluation or write a partial export.
- Follow the [assertion lifecycle](#assertion-lifecycle). Offer only a missing `valueUri` on a `meta.keywords` entry, uniquely resolved from an explicit scheme and matching subject. Preserve populated fields and ambiguous matches. Ordinary format retains its existing changes. Check, gather, dry-run, cancellation and Graph never apply ontology proposals.

## Acceptance examples

Use the same local fixture for every pair. Capture the semantic stage invocation count separately from the number of findings. An empty result can still mean the evaluator ran.

| Default invocation | Opt-out comparison | Required difference |
| --- | --- | --- |
| `acorn --offline check index.json --skip prose,link` | `acorn --offline check index.json --skip prose,link,ontology` | Only the first run reports the sparse award and its source field. Schema findings match. |
| `acorn format index.json --dry-run` | `acorn format index.json --dry-run -S ontology` | Only the first preview explains the candidate. Source bytes stay identical in both runs. |
| `acorn gather project --raw` | `acorn gather project --raw --skip ontology` | Both streams parse as the same RAD candidates. Only the first run has a local decision in the separate report. |
| `acorn export index.json --format turtle` | `acorn export index.json --format turtle --skip ontology` | Compare fresh destinations. Both include the activity and award assertions. Only the first includes contextual attribution and its proof. Neither claims direct output funding without evidence. |

# Shared semantics

Start from validated `GraphRecord` inputs. The Graph page view derives from the asserted statements, not from a second projection. Reuse the [ORN](knowledge-graph-concepts.md) owned terms and statement IDs. Keep pure mapping in `acorn-schema` and one allocation-only, deterministic evaluator in `acorn-analysis`. Host and WASM adapters consume the same explicit facts, derived facts, shape findings and traces. The reference suite exercises full OWL 2 RL and SHACL. Publish a versioned list of supported runtime rules and constraints and flag unsupported cases. Avoid claims of general OWL or SHACL support.

| Source or test | Expected interpretation | Boundary to test |
| --- | --- | --- |
| Activity title, identifier, status and classification | Typed activity facts and canonical controlled individuals | Distinguish defaults from authored fields. Preserve unknown literals for review. |
| Structured contributors, organizations and dated roles | Participation with explicit agent and role | Never create output authorship from investigator, generic credit or a role literal. Only emit `hasCreatorParticipation` when its scope covers the outputs in question. |
| Activity funder awards and produced outputs | `producedByActivity` then `fundedBy` implies `attributedToAward` | Require direct output award evidence for `outputFunding`. A funder name alone supplies no award. |
| `meta.keywords`, output `subjects` and declared hierarchies | Output subject, broader subject and organization ancestry | Preserve direct links. A transitive ancestor is not a direct parent or affiliation. |
| Datasets, software, resources, statements and events | Typed use, maintenance, reporting and contextual connections where fields support them | Resource use cannot establish derivation or influence. Addressing a mission cannot establish support. Leave unmapped terms explicit in the crosswalk. |
| Two sources with the same path or local person ID | Distinct source-scoped entities, stable replay and provenance | Never merge on labels or repeated literals, generate `owl:sameAs` from proximity, or treat unresolved references as facts. |

The projection hashes length-delimited source, path, class and field coordinates for local nodes. List positions can change on reorder. Track revisions separately, and add stable typed local identity when available before enabling incremental reuse. Keep field pointers and original identity in local evidence. Separate asserted and inferred sets even if a fact has both kinds of support. Sort and deduplicate facts and premise sets. Keep alternative proofs bounded, deterministic and cycle-safe. Invalidate by input fingerprint, revision, rule version and profile digest. Never fetch an import, context or vocabulary while evaluating a record.

# Coordination and acceptance

- `acorn_schema::knowledge` holds the [public contract](../../crates/acorn-schema/src/knowledge/contract.md) and portable values for the runtime. ORN-04 adapts imported concepts to the same evaluator. External RDF, nanopublications and dPID do not block local RADS work. The accepted Graph page is the [baseline](../../crates/acorn-web/README.md#graph-identity-and-turtle-profile) RDO-24 replaces.
- Serialize graph edits with ORN-06, CLI edits with ORN-07, workflow edits with [AEN](automatic-rad-enrichment.md) and [ENR](../refactors/core/research-activity-enrichment-integration.md). They share files and contracts. No agent or provider integration is a prerequisite for local reasoning.
- RDO-13 holds the enrichment capability contract lock that AEN-01 also holds, and edits `io/enrichment/mod.rs` with AEN-02 and AEN-03. RDO-14 and RDO-15 edit the format and gather commands with AEN-04. RDO-15 edits `analyzer/host/discovery/` with ENR-01 to ENR-05. RDO-03 to RDO-12 share only `ARCHITECTURE.md` (RDO-06 with AEN-06). RDO-21 updates command and enrichment pages that ENR-07 and AEN-06 also edit.
- The [dPID proposal](dpid-research-object-support.md) would edit `ontology/mod.rs` with RDO-05 and the discovery files with RDO-15. It blocks nothing here. The v1 shape allows 13 identifier schemes and dPID is not one of them, so dPIDs stay unresolved in the projection until the vocabulary adds the scheme.
- Phases that change `crates/acorn-web/` also run `make design-check` and the Pages build and browser tests that [AGENTS.md](../../AGENTS.md) requires. The Graph page itself is outside the published design system.
- Accept when the published example and a real RAD fixture produce matching scoped statements, traces and diagnostics natively and in WASM. Demonstrate both answers to “Which outputs relate to award A?” and “Which explicitly report funding from A?” Prove the default and skipped paths, explicit approval, rejection of stale writes, reprojection after save, accessibility, bounded execution, Graph metrics computed from the documented asserted metric edge set with recorded deltas from the legacy graph, and a labeled legacy export until its retirement. CI must detect rule, mapping, shape and fixture drift.

# Execution phases

## RDO-03 — Generate a versioned portable vocabulary

- Status: ready
- Budget: 5 active hours maximum
- Prerequisites: none; consume the portable values in `acorn_schema::knowledge`
- Exact write set: `scripts/qa/ontology.py`, `crates/acorn-schema/src/knowledge/mod.rs`, `crates/acorn-schema/src/knowledge/rads_v1.rs`, `crates/acorn-schema/src/knowledge/tests/mod.rs`, `Makefile`
- Primary integration lock: RADS vocabulary
- Outcome: Extract deterministic term IDs, typed ranges, controlled individuals and supported rule descriptors from the checked-in ontology, migration and shapes. Generate a small checked-in Rust table with source digests and coverage manifest. Fail on unknown or changed constructs until classified. Keep source assets canonical.
- Focused validation: Regenerate twice and compare bytes. Include a drift check in `make ontology-check`. Verify all 66 pairs, invalid terms, v1 identity, and `cargo test -p acorn-schema knowledge`.
- Handoff: Freeze the versioned table and explicit supported, unsupported and unmapped lists.

## RDO-04 — Adapt the shared projection to ORN statements

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: RDO-03
- Exact write set: `crates/acorn-schema/src/knowledge/mod.rs`, `crates/acorn-schema/src/knowledge/projection/mod.rs`, `crates/acorn-schema/src/knowledge/projection/tests.rs`, `tests/fixtures/ontology/activity.json`, `tests/fixtures/ontology/asserted.ttl`
- Primary integration lock: Schema roots
- Outcome: Convert existing `Projection` assertions and evidence to ORN-02 `AssertedStatement` values and generated term IDs. Preserve source scope, precise timestamps, unresolved assignments and all supporting fields. Give each evidence path the key as a RAD file spells it, such as `meta.typedDates[0].date`. Distinguish defaults from authored values at ingestion. Test stale evidence on record replacement and reordering.
- Focused validation: Run `cargo test -p acorn-schema projection` on repeated local IDs, same path in two buckets, source replacement, role ambiguity, invalid dates and shuffled input. Compare the expected assertion set. Verify each asserted value has a source reference and no review state.
- Handoff: Provide a minimal RAD fixture, canonical triples and source lookup for every emitted assertion.

## RDO-05 — Complete the crosswalk and coverage checks

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: RDO-04
- Exact write set: `crates/acorn-schema/src/knowledge/projection/mod.rs`, `crates/acorn-schema/src/standard/rads/ontology/mod.rs`, `crates/acorn-schema/src/standard/rads/ontology/tests.rs`, `crates/acorn-schema/src/knowledge/projection/tests.rs`, `tests/fixtures/ontology/activity.json`, `tests/fixtures/ontology/asserted.ttl`, `docs/src/concepts/rads-ontology.md`
- Primary integration lock: RADS projection
- Outcome: Document existing PID, credit, award, topic, hardware, compute, statement and logbook mappings. Map an output's `resourceTypeGeneral`, `publisher` and `access` to their v1 terms. List `rights`, `spatial`, `technology`, `partners`, `websites` and `media` as omissions, because v1 has no activity term for them. Add supported citation and resource links only for explicit typed relationships with resolved targets. Record field, predicate, datatype, cardinality, source scope and loss in the crosswalk. Preserve unresolved evidence. Never manufacture missing titles or relationship types.
- Focused validation: Run projection tests on multiple outputs with different author and award lists, sparse awards, aliases, unmapped terms and duplicates. Parse the golden triples and verify the documented field paths against the fixture.
- Handoff: Freeze the asserted product graph, omissions and completeness diagnostics.

## RDO-06 — Implement a bounded shared rule evaluator

- Status: ready
- Budget: 5 active hours maximum
- Prerequisites: none; consume the portable values in `acorn_schema::knowledge`
- Exact write set: `crates/acorn-analysis/src/lib.rs`, `crates/acorn-analysis/src/ontology/mod.rs`, `crates/acorn-analysis/src/ontology/tests.rs`, `ARCHITECTURE.md`
- Primary integration lock: ontology reasoning
- Outcome: Implement a reusable fixed-point evaluator over the ORN statement and rule types with stable ordering, direct premise references, inverse links, subclass, subproperty, domain and range. Emit `DerivedStatement` support keyed by the same scoped IDs as explicit inputs. Index by predicate. Bound nodes, facts, rounds, join attempts and proofs per fact. Stop with a typed incomplete result on exhaustion. Keep I/O and imported graph policy in adapters.
- Focused validation: Run `cargo test -p acorn-analysis ontology` for empty input, duplicate derivations, cycles, missing premises, multiple supports and each limit at and above its boundary. Check `cargo check -p acorn-analysis --no-default-features --features alloc --target wasm32-unknown-unknown`.
- Handoff: Record measured fixture sizes, chosen finite limits, deterministic replay and the API shared with ORN-04.

## RDO-07 — Evaluate the v1 chains and preserve explanations

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: RDO-03 and RDO-06
- Exact write set: `crates/acorn-analysis/src/ontology/mod.rs`, `crates/acorn-analysis/src/ontology/rads.rs`, `crates/acorn-analysis/src/ontology/tests.rs`, `tests/fixtures/ontology/derived.ttl`, `tests/fixtures/ontology/forbidden.ttl`
- Primary integration lock: ontology reasoning
- Outcome: Apply the supported v1 transitive properties and nine ordered property chains, including `activityDiscoveryEvidence`, `creatorPID` and `producedOutputPID`. Preserve direct evidence and alternate derivations without recursive explanation loops. Include rule IRI, version and ordered premise IDs. Exclude unconstrained identity merging and blanket creator attribution.
- Focused validation: Run the ontology tests for every positive and forbidden example in the ASK, including affiliation ancestry, award attribution, mission context, dataset use, reverse citations and creator scope. Delete one premise and verify dependent answers disappear. Remove one of two independent supports and verify the other still explains the fact.
- Handoff: Expose stable derived facts and inspectable proofs with no mutations to input.

## RDO-08 — Evaluate v1 constraints after reasoning

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: RDO-05 and RDO-07
- Exact write set: `crates/acorn-analysis/src/ontology/mod.rs`, `crates/acorn-analysis/src/ontology/shapes.rs`, `crates/acorn-analysis/src/ontology/tests.rs`, `scripts/qa/ontology.py`, `tests/fixtures/ontology/violations.json`
- Primary integration lock: RADS constraints
- Outcome: Compile supported shape paths and targets for count, class, datatype, pattern, node kind, membership, fixed value exclusive participation, role date order and hierarchy cycles. Preserve focus node, field, source shape and constraint component. Compare against the reference runner and disclose unsupported shapes. Distinguish an incomplete source from a contradiction.
- Focused validation: Run `make ontology-validate` and Rust shape tests against the valid closure, the 20 negative cases and a valid RAD with an untitled award. Check that missing fields yield warnings and conflict evidence points to the original record.
- Handoff: Publish a tested shape coverage matrix and stable finding identifiers.

## RDO-09 — Serialize asserted and derived RADS views

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: RDO-05 and RDO-07
- Exact write set: `crates/acorn-schema/src/knowledge/mod.rs`, `crates/acorn-schema/src/knowledge/turtle/mod.rs`, `crates/acorn-schema/src/knowledge/turtle/tests.rs`, `tests/fixtures/ontology/asserted.ttl`, `tests/fixtures/ontology/derived.ttl`, `tests/fixtures/ontology/trace.json`
- Primary integration lock: RADS serialization
- Outcome: Extend the asserted Turtle writer to ORN statements and combined views. Export a deterministic JSON trace keyed by statement ID with rule and premise references. Redact private paths and credentials. The same writer serves the Graph page download (RDO-25); the legacy `ResearchGraph` Turtle is not extended.
- Focused validation: Run `cargo test -p acorn-schema turtle`. Parse both files with RDFLib, compare sorted triples and trace identity, exercise escaping, typed literals, duplicate edges, secret-like source paths and a fact with both forms of support.
- Handoff: Provide one serializer and trace format for browser and CLI consumers.

## RDO-10 — Prove reference parity before enabling commands

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: RDO-08 and RDO-09
- Exact write set: `scripts/qa/ontology.py`, `crates/acorn-analysis/src/ontology/tests.rs`, `tests/fixtures/ontology/parity.json`, `Makefile`
- Primary integration lock: CI/build
- Outcome: Generate sorted reference facts, forbidden facts and shape outcomes from the original RDF fixture and a separately projected RAD fixture. Compare scoped native results to OWL RL and pySHACL on equivalent inputs. Check generated artifacts without updating goldens in the test path.
- Focused validation: Run `make ontology` and `cargo test -p acorn-analysis ontology`. Inject a missing premise, an overclaim and a shape mismatch separately. Each must fail for the expected reason. Exclude unrelated axiomatic triples explicitly.
- Handoff: Freeze reproducible comparisons and scope exclusions for service, CLI and WASM.

## RDO-11 — Register and run the default ontology check

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: RDO-10
- Exact write set: `crates/acorn-analysis/src/check.rs`, `crates/acorn-analysis/src/tests/mod.rs`, `crates/acorn-lib/src/analyzer/host/service/mod.rs`, `crates/acorn-lib/src/analyzer/host/service/tests/mod.rs`, `crates/acorn-lib/src/analyzer/host/runtime/mod.rs`, `crates/acorn-lib/src/analyzer/host/render.rs`, `crates/acorn-lib/src/analyzer/host/sarif/mod.rs`, `crates/acorn-cli/src/commands/check/tests/mod.rs`, `crates/acorn-web/src/presentation/mod.rs`, `crates/acorn-wasm/src/lib.rs`, `crates/acorn-wasm/src/tests.rs`
- Primary integration lock: Analyzer/check contract
- Outcome: Add CheckCategory::Ontology with stable spelling, display order, old summary deserialization, counts and exhaustive matches across consumers. Restrict support to RAD explicitly. Dispatch the local check by default after skip filtering. Expose finding IDs, severity and source pointers to terminal, JSON and SARIF. Keep existing category values and order stable.
- Focused validation: Run focused `check_summary`, `check_capabilities`, `ontology` and skipped/unsupported service tests. Check affected crates for exhaustive matches. Exercise a mixed directory, empty input, all categories skipped and schema-only skip. Count zero evaluations on explicit opt-out.
- Handoff: Deliver a functioning default category using existing check parsing, ready for CLI and portable service tests.

## RDO-12 — Pin CLI opt-out and reporting behavior

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: RDO-11
- Exact write set: `crates/acorn-cli/src/cli/mod.rs`, `crates/acorn-cli/src/cli/parse.rs`, `crates/acorn-cli/src/cli/tests/mod.rs`, `crates/acorn-cli/src/commands/check/mod.rs`, `crates/acorn-cli/src/commands/check/execution.rs`, `crates/acorn-cli/src/commands/check/tests/mod.rs`, `crates/acorn-lib/src/analyzer/host/sarif/tests.rs`
- Primary integration lock: CLI contract
- Outcome: Exercise the real check dispatch and execution metadata. Document the default in check help. Reject typos before fallback conversion. Keep skip handling intact across local files, batches, watch reruns and offline execution. Keep schema diagnostics independent and avoid duplicate findings.
- Focused validation: Run `cargo nextest run -p acorn-cli ontology` and SARIF tests. Compare default, `-S ontology`, `--skip prose,ontology`, repeated and mixed-case values, `--skip schema`, `--no-fail`, malformed RAD and non-RAD. Verify skipped versus unsupported JSON, no input writes and no network.
- Handoff: Pin check transcripts, totals, exit behavior and machine-readable examples.

## RDO-13 — Guard ontology proposals with Rust typestate

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: RDO-10
- Exact write set: `crates/acorn-lib/src/io/workflow/mod.rs`, `crates/acorn-lib/src/io/workflow/tests/mod.rs`, `crates/acorn-lib/src/io/enrichment/mod.rs`, `crates/acorn-lib/src/io/enrichment/ontology/mod.rs`, `crates/acorn-lib/src/io/enrichment/ontology/tests.rs`, `crates/acorn-lib/src/io/enrichment/rads.rs`
- Primary integration lock: enrichment capability contract
- Outcome: Build bounded, side-effect-free ontology decisions from normalized RAD. Add an ontology origin with rule, version and premise evidence. Implement the [proposal transitions](#assertion-lifecycle) and restrict mutation to a consumed revalidated choice. Reuse source and stale-value checks. Start with a unique scheme-bound `valueUri` for a `meta.keywords` entry, taken from `KeywordSubject`. Never turn a provider lookup, contextual award link or inherited affiliation into direct credit. Keep provider registration unchanged and generic extractor output outside the automatic path.
- Focused validation: Run `cargo nextest run -p acorn-lib ontology`. Cover ambiguous and absent candidates, provider identity versus reporter credit, explicitly populated values, changed sources, conflicts, repeated acceptance, declined decisions, unavailable providers, deterministic replay and no network. Pair a compiling review path with `compile_fail` doctests for applying pending or approved values, bypassing approval, forging or deserializing a privileged state and reusing a consumed choice. Run `cargo test -p acorn-lib --doc` explicitly.
- Handoff: Expose decisions for read-only use in gather and a separate checked write path for format. Prevent generic enrichment from applying ontology choices without review.

## RDO-14 — Enable local suggestions in format

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: RDO-11 and RDO-13
- Exact write set: `crates/acorn-cli/src/cli/arguments/mod.rs`, `crates/acorn-cli/src/cli/parse.rs`, `crates/acorn-cli/src/cli/mod.rs`, `crates/acorn-cli/src/cli/tests/mod.rs`, `crates/acorn-cli/src/commands/mod.rs`, `crates/acorn-cli/src/commands/format/mod.rs`, `crates/acorn-cli/src/commands/format/tests/mod.rs`, `crates/acorn-cli/src/io/interactive/mod.rs`, `crates/acorn-cli/src/io/interactive/tests.rs`
- Primary integration lock: CLI contract
- Outcome: Route format through local decisions by default. Add command-local `-S` and `--skip ontology` using the shared parser restricted to this command. Show evidence in dry-run and interactive review. Require explicit selection, revalidate and guard the source revision through persistence. Emit `AppliedChange` only on success and reproject the saved record. Preserve existing provider order, conflict handling, ordinary formatting and write policy.
- Focused validation: Run format and parser tests with no flags, skip, dry-run, interactive choose/skip/cancel, stale edits, unrelated standards, disabled network and mocked provider enrichment. Compare file bytes and prove skip performs zero ontology calls. Inject a revision change after revalidation, a failed save and a replay. Verify no overwrite or false success. Confirm a successful edit gains source evidence only after reprojection.
- Handoff: Deliver an offline preview and explicit review workflow with regression tests for provider opt-in.

## RDO-15 — Enable local findings in gather

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: RDO-14
- Exact write set: `crates/acorn-cli/src/cli/arguments/mod.rs`, `crates/acorn-cli/src/cli/tests/mod.rs`, `crates/acorn-cli/src/commands/mod.rs`, `crates/acorn-cli/src/commands/gather/mod.rs`, `crates/acorn-cli/src/commands/gather/tests/mod.rs`, `crates/acorn-lib/src/analyzer/host/discovery/mod.rs`, `crates/acorn-lib/src/analyzer/host/discovery/tests/mod.rs`
- Primary integration lock: CLI contract
- Outcome: Reuse the restricted skip parser and pass the decision through discovery options. Evaluate each typed RAD candidate once after merge. Attach diagnostics and review references to the report. Suppress human commentary on raw stdout. Keep draft persistence, non-RAD discoveries and optional resolution independent.
- Focused validation: Run gather tests for local directory, stdin, watch re-evaluation, duplicate paths, raw JSON Lines, drafts, offline, mock providers and opt-out. Parse every raw line. Compare source and draft contents before and after.
- Handoff: Pin gathering behavior and the scope of the no-network guarantee.

## RDO-16 — Route direct RAD Turtle through the shared serializer

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: RDO-09 and RDO-11
- Exact write set: `crates/acorn-cli/src/cli/arguments/mod.rs`, `crates/acorn-cli/src/cli/tests/mod.rs`, `crates/acorn-cli/src/commands/export/mod.rs`, `crates/acorn-cli/src/commands/export/ontology.rs`, `crates/acorn-cli/src/commands/export/tests/mod.rs`
- Primary integration lock: Export dispatch
- Outcome: For direct RAD input reuse `--format turtle` and the existing skip list. Emit asserted plus derived Turtle and a sibling .trace.json by default. Emit asserted-only Turtle on skip. Handle output collisions and stale companion files without deleting user data. Preflight writes and leave existing artifacts intact on failure. Respect dry-run and explicit crosswalk precedence.
- Focused validation: Run export tests for default, skipped, blocked writes, same-name sources, combined data, invalid input and sparse records. Compare parsed output to goldens. Exercise explicit Dublin Core, schema and crosswalk modes and the existing PDF default.
- Handoff: Publish deterministic export examples and trace lookup by statement ID.

## RDO-17 — Share the category with portable Review and WASM

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: RDO-11
- Exact write set: `crates/acorn-service/src/service.rs`, `crates/acorn-service/src/tests/mod.rs`, `crates/acorn-wasm/src/lib.rs`, `crates/acorn-wasm/src/tests.rs`, `crates/acorn-web/src/operations.rs`, `crates/acorn-web/src/ui.rs`, `crates/acorn-web/src/tests/operations.rs`, `crates/acorn-web/src/tests/operations_wasm.rs`, `crates/acorn-analysis/src/check.rs`
- Primary integration lock: browser Review and Format controls
- Outcome: Run the same evaluator in portable RAD validation and expose ontology through supported skip names and Review controls. Pass typed diagnostics through existing wire values, JS declarations and presentation. Do not offer it on unrelated standards. Preserve saved settings without the new key. Expose review status as read-only data. Never reconstruct approval from a wire value.
- Focused validation: Run `cargo test -p acorn-service ontology`, WASM binding tests and browser operation tests for enabled, skipped and unsupported input. Compare IDs, severity and premise references to native fixtures. Replay a payload marked approved and prove it cannot authorize a write.
- Handoff: Freeze portable diagnostics and settings for graph consumers.

## RDO-18 — Prepare a bounded browser graph overlay

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: RDO-07, RDO-08 and RDO-24
- Exact write set: `crates/acorn-web/src/research_graph.rs`, `crates/acorn-web/src/research_graph/ontology.rs`, `crates/acorn-web/src/operations.rs`, `crates/acorn-web/src/ui.rs`, `crates/acorn-web/src/tests/research_graph.rs`, `crates/acorn-web/assets/worker.js`
- Primary integration lock: mixed knowledge graph projection
- Outcome: Add derived statements as an inferred layer on the RADS Graph view from RDO-24. Compute through the operation worker with bounded fallback. Cancel or discard stale responses by snapshot identity. Cap displayed nodes and edges independently of complete result counts. Keep the asserted metric edge set as the sole metric input; inferred edges never change scores. Bind displayed review status to the same snapshot as its evidence.
- Focused validation: Run `cargo test -p acorn-web research_graph` with local and bucket cases, repeated paths, changed revisions, replacement, removal, cycles, large inputs, stale replies and missing worker. Compare metrics and asserted export bytes with the inferred layer on and off.
- Handoff: Provide an immutable overlay with trace and field lookups and explicit truncation state.

## RDO-23 — Derive a RADS Graph view from asserted statements

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: RDO-04
- Exact write set: `crates/acorn-schema/src/knowledge/mod.rs`, `crates/acorn-schema/src/knowledge/view/mod.rs` (new), `crates/acorn-schema/src/knowledge/view/tests.rs` (new)
- Primary integration lock: mixed knowledge graph projection
- Outcome: Add a portable, read-only `GraphView` built from ORN asserted statements. Node kinds are the projected rads.owl classes (`ResearchActivity`, `ResearchOutput` with `Dataset`/`Software`/`Model`, `FundingAward`, `Organization`, `Person`, `Agent`, `Participation`, `Subject`, `ResearchResource`, `ResearchEvent`, `ResearchStatement`, `PersistentIdentifier`), taken from the generated v1 vocabulary. Edge kinds are rads.owl properties with direction, keyed by ORN statement ID, with evidence lookups. One direction of each inverse pair is kept, as `make ontology-view` does. A record's `meta.identifier` stays the `activity_activityId` literal of its `ResearchActivity` and gets no node of its own. `meta.pid` and `meta.raid` supply `hasActivityPID`. Contributor credit goes through `Participation` with its role. Unresolved relation targets stay in an unresolved list, not in the node set. Define and document the asserted metric edge set (the authored activity, participation, organization, identifier and relation links). Add a correspondence table from legacy `GraphNodeKind`/`GraphEdgeKind` to view kinds.
- Focused validation: Run `cargo test -p acorn-schema view` and `make check-wasm`. Cover every vocabulary class and property, so a new term fails until the view maps it. Test two files sharing a `meta.identifier`, the same path in two sources, repeated local person IDs, unresolved targets, inverse-pair suppression and deterministic ordering. Check that every edge resolves to a statement ID with evidence.
- Handoff: Freeze the view kinds, metric edge set and legacy correspondence for RDO-24, RDO-19 and ORN-06.

## RDO-24 — Render the Graph page from the RADS view

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: RDO-23
- Exact write set: `crates/acorn-web/src/research_graph.rs`, `crates/acorn-web/src/tests/research_graph.rs`, `crates/acorn-web/assets/app.css`, `crates/acorn-web/scripts/graph-smoke.mjs`, `crates/acorn-web/scripts/graph-sources-smoke.mjs`
- Primary integration lock: mixed knowledge graph projection
- Outcome: Build the Graph page from `GraphView` in place of `ResearchGraph`. Give each RADS node kind a label, an icon or shape and a legend entry, and label each edge with its RADS property. Classes with no facts get no legend entry. Compute metrics over the asserted metric edge set. Keep source navigation, selection, bounds and the accessible table. Record the metric deltas from the legacy graph on the checked-in fixtures in `crates/acorn-web/README.md` under RDO-25.
- Focused validation: Run `cargo test -p acorn-web research_graph`, and both `graph-smoke.mjs` and `graph-sources-smoke.mjs` in `crates/acorn-web/scripts/` at `/` and `/acorn/`. The second script expects one project node per source today, so replace that count with the RADS nodes. Cover every view kind's legend and table text, source navigation from an edge to its RAD field, a shared `meta.identifier` across two files, multi-source snapshots and large bounded fixtures. Compare metrics with the legacy graph and assert the recorded deltas.
- Handoff: The Graph page no longer reads `ResearchGraph`; make RDO-18 and RDO-25 eligible.

## RDO-25 — Switch the Graph Turtle download to RADS

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: RDO-09 and RDO-24
- Exact write set: `crates/acorn-web/src/research_graph.rs`, `crates/acorn-web/src/tests/research_graph.rs`, `crates/acorn-web/scripts/graph-sources-smoke.mjs`, `crates/acorn-web/README.md`, `CHANGELOG.md`
- Primary integration lock: RADS serialization
- Outcome: The Graph page's primary `.ttl` download is asserted RADS v1 Turtle from the RDO-09 writer, covering the whole snapshot. The `urn:acorn:graph:` Turtle stays available for one release as a download labeled legacy, with a deprecation note in the changelog and README naming the release that removes it. Record the RDO-24 metric deltas and the term correspondence in the README.
- Focused validation: Run `cargo test -p acorn-web research_graph`. Parse the RADS download with the reference runner's tools, compare it to the RDO-09 goldens for the same fixture, and check that the legacy download is byte-identical to the current export.
- Handoff: Name the removal release; make RDO-26 eligible after that release ships.

## RDO-26 — Retire the legacy ResearchGraph projection

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: RDO-25 and one shipped release carrying the labeled legacy download
- Exact write set: `crates/acorn-schema/src/standard/rads/graph.rs`, `crates/acorn-schema/src/standard/rads/graph_rdf.rs`, `crates/acorn-schema/src/standard/rads/tests/graph.rs`, `crates/acorn-schema/src/standard/rads/tests/graph_rdf.rs`, `crates/acorn-schema/src/standard/rads/mod.rs`, `crates/acorn-web/src/research_graph.rs`, `crates/acorn-web/scripts/graph-sources-smoke.mjs`, `crates/acorn-web/README.md`, `CHANGELOG.md`
- Primary integration lock: mixed knowledge graph projection
- Outcome: Remove `ResearchGraph`, `GraphNodeKind`, `GraphEdgeKind`, the `urn:acorn:graph:` Turtle and the legacy download. Keep `GraphRecord` as the projection input. Move any remaining test value to `GraphView` tests.
- Focused validation: Run `cargo test -p acorn-schema`, `cargo test -p acorn-web research_graph`, `make check-wasm`, `graph-smoke.mjs` and `graph-sources-smoke.mjs`; search the workspace for remaining `urn:acorn:graph:` uses.
- Handoff: One graph model remains; update `ARCHITECTURE.md` in RDO-21.

## RDO-19 — Expose evidence, filters and questions in Graph

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: RDO-17, RDO-18 and RDO-23
- Exact write set: `crates/acorn-web/src/research_graph.rs`, `crates/acorn-web/src/research_graph/ontology.rs`, `crates/acorn-web/src/tests/research_graph.rs`, `crates/acorn-web/assets/app.css`
- Primary integration lock: mixed knowledge graph projection
- Outcome: Add independent asserted and inferred visibility controls, line style and text legend, output, award, subject and resource filters, and an accessible table. Select a connection to inspect its rule, premises and source fields or open a shape finding. Add local question presets for award attribution versus direct funding, creator credit, dataset use and ancestor affiliations. Show unknown and partial states explicitly. Show a fact with direct and inferred support once with both explanations.
- Focused validation: Test keyboard selection, filter and focus stability, table/diagram parity, empty states, source navigation and alternative proofs. Verify that contextual results never appear in direct-only answers and the graph cannot edit records.
- Handoff: Leave inspectable, read-only explanations and deterministic question results.

## RDO-20 — Offer browser RADS downloads and exercise Graph

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: RDO-19 and RDO-25
- Exact write set: `crates/acorn-web/src/research_graph.rs`, `crates/acorn-web/src/tests/research_graph.rs`, `crates/acorn-web/scripts/graph-smoke.mjs`
- Primary integration lock: browser acceptance and documentation
- Outcome: Beside the RDO-25 asserted download, add a clearly labeled combined RADS download plus trace JSON. Explain whether exports cover the whole snapshot or the view. Use the full snapshot and guard partial results. Test keyboard, reduced motion, source attribution and download privacy. Keep review capabilities and private approval data out of downloads.
- Focused validation: Run graph tests and `node crates/acorn-web/scripts/graph-smoke.mjs` with the built public directory at root and with its matching /acorn/ build and prefix. Parse all downloads, compare against CLI goldens and check no upload or ontology fetch occurs.
- Handoff: Record browser fixture evidence independently of live multi-bucket acceptance.

## RDO-21 — Publish the command and workspace contracts

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: RDO-12, RDO-15, RDO-16 and RDO-20
- Exact write set: `README.md`, `ARCHITECTURE.md`, `CommandLineHelp.md`, `completions/acorn.bash`, `completions/_acorn`, `completions/acorn.fish`, `completions/_acorn.ps1`, `docs/src/concepts/rads-ontology.md`, `docs/src/concepts/enrichment.md`, `docs/src/cli-reference/commands/check.md`, `docs/src/cli-reference/commands/format.md`, `docs/src/cli-reference/commands/gather.md`, `docs/src/cli-reference/commands/export.md`
- Primary integration lock: Documentation generation
- Outcome: Replace planned examples with tested defaults, opt-out, inference limits, approval, privacy, evidence and browser instructions. Explain local reasoning versus provider enrichment and linked JSON-LD. Regenerate CLI help and all four completions. Keep the coverage table tied to the runtime manifest. Include the reviewed subject URI example, lifecycle diagram and a stale edit.
- Focused validation: Run `make help-cli`, `make completions`, `make check-completions` and an isolated mdBook build. Exercise examples on the checked-in fixtures and compare default and skipped output to the documented results.
- Handoff: Deliver a complete user journey from the v1 download through inspection and review.

## RDO-22 — Gate native and WASM parity and close the plan

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: RDO-10 and RDO-21
- Exact write set: `.gitlab-ci.yml`, `Makefile`, `crates/acorn-web/src/tests/operations_wasm.rs`, `scripts/qa/ontology.py`, `.wiki/features/rads-ontology-reasoning.md`, `.wiki/features/ontology-reasoning/index.md`, `.wiki/features/knowledge-graph-concepts.md`, `.wiki/features/index.md`, `.wiki/index.md`, `.wiki/plan-network.md`, `.wiki/parallel-execution.md`
- Primary integration lock: CI/build
- Outcome: Wire equivalent fixtures and the default/skip matrix into CI. Compare normalized assertions, scoped closure, forbidden triples and shape codes against the Python reference. Compare proof IDs and premise chains between native and WASM. Publish scope, incomplete cases, runtime and size measurements. Gate forbidden transitions with the RDO-13 doctests and require the RDO-14 guarded save tests.
- Focused validation: Run `cargo test -p acorn-lib --doc`, `make ontology`, `make web-test-wasm`, `make check-wasm`, `make web-check`, `make lint` and `make test` in serialized integration. Verify that allowing a pending proposal to apply breaks the compile-fail check, deliberate rule drift fails CI and opt-out bypasses evaluation. Record unavailable external evidence separately and run the wiki validator.
- Handoff: Keep durable evidence in tests, book and architecture. Retire this child and its index, network and lock entries after acceptance. Retain the epic and unfinished siblings.
