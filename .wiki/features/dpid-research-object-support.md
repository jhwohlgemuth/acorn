---
type: Plan
title: "Add read-only dPID research-object support"
description: "Recognize dPIDs, resolve immutable versions and manifests, import resolver RO-Crate metadata into RAD, and preserve identity and provenance boundaries without adding minting or key custody."
created: "2026-09-09"
updated: "2026-12-28"
difficulty: high
impact: high
package: [acorn-schema, acorn-lib, acorn-cli]
tags: [feature, pid, dpid, research-object, ro-crate, json-ld, ipfs, cid, resolver, import, provenance]
status: proposed
execution: phased
phase_budget_hours: 5
---

# Outcome

This plan is a proposal (2026-12-28). Its phases are ready to schedule once the owner promotes it, starting with DPID-01.

ACORN recognizes a dPID, resolves it to one exact version, and imports that version's metadata as a research activity with its provenance intact. `acorn gather --resolve` and a new `acorn import dpid` command share the same behavior.

The first release is read-only and imports metadata only. It does not mint or update dPIDs, sign transactions, manage wallets or keys, download IPFS content, or claim that a content identifier (CID) was verified.

# Current evidence

ACORN's code was reviewed on 2026-12-28 at `c8f0f3946` by source inspection. The public resolver was last checked on 2026-12-23 with read-only requests.

## ACORN

- **No dPID support exists.** There is no `PID` variant, provider, RO-Crate module or `tests/fixtures/dpid/` directory.
- **`meta.pid` can store a dPID.** It is a list of `TypedIdentifier`, each with a value and an optional scheme and scheme URI that must agree. `ResearchActivityMetadata::identifiers` returns each entry once, with its type and a key that all its spellings share. Without a dPID type, an entry such as `https://dpid.org/46` counts as a plain web address, which the RADS projection leaves unresolved and bucket transfer skips.
- **A new `PID` variant reaches several files.** Exhaustive matches in `TypedIdentifier::is_valid` (`crates/acorn-schema/src/standard/rads/common.rs`) and `canonical` (`crates/acorn-schema/src/standard/rads/ontology/mod.rs`) stop compiling until they handle it. `TypedIdentifier::scheme_from_uri` in `common.rs` needs an entry for `https://dpid.org`. `identifier_choices` in `crates/acorn-web/src/ui.rs` has a fallback arm, so the browser identifier picker simply omits a kind it does not list.
- **RADS v1 has no dPID scheme.** The [SHACL shape](../../docs/src/_assets/ontology/rads-shapes.ttl) allows 13 values for `pid_scheme`, so a dPID node would fail validation.
- **Two places derive project identity, and they differ.** `ArtifactCandidate::identity_keys` uses `Identifier::identity_key` for every project identifier. The bucket `candidate` function in `crates/acorn-lib/src/io/config/transfer.rs` takes every recognized entry of `meta.pid` except web addresses, plus `meta.raid`, and stores the type with the full normalized value. It would therefore give each version of one dPID its own key.
- **Discovery has the needed shape.** `Record::resolve` dispatches by `PID` and returns `ResolutionOutcome::Unsupported` for other kinds. ISNI already resolves once per distinct value through a shared outcome map, which is the pattern to reuse for dPID roots. `ArtifactCandidate::to_partial_rad_json_with_vocabulary` writes only ARK, DOI, Handle and SWHID identifiers to `meta.pid`, so dPID must join that list.
- **Providers read `crates/acorn-lib/assets/constants/application.json`.** It lists 20 endpoints, and `test_endpoints_catalog` in `crates/acorn-lib/src/io/api/tests/mod.rs` asserts that count.
- **Crosswalks live in `crates/acorn-schema/src/standard/crosswalk/`.** `Crosswalk`, `Conversion` and `ConversionWarning` provide the value-plus-warnings contract.
- **`acorn import` has `model` and `spec` subcommands,** dispatched in `crates/acorn-cli/src/commands/mod.rs`.

## Resolver

The pinned source is [desci-labs/dpid-resolver at `7dcd59b9`](https://github.com/desci-labs/dpid-resolver/tree/7dcd59b9aeb0ac70f80e3c7bf4df394477890f75). On 2026-12-23 `HEAD` was one commit ahead and changed only CI and test files, so the pin still describes the current routes. The service is under active development; treat its wire format as a versioned provider contract, not a standard.

Observed on 2026-12-23 with legacy record 46 and stream-backed records 500 and 700:

| Request | Result | Consequence |
| --- | --- | --- |
| History, `/api/v2/resolve/dpid/46` | `id` and every `version` are empty strings; `owner`, `manifest`, and `time` and `manifest` per version are present | Registry ID and version commit are optional. Only the manifest is a required version invariant. |
| History for 500 and 700 | `id` and `version` are populated; versions also carry `title` and `license` | Accept additive optional fields. |
| Root `046` | Same record as `46` | Leading zeros do not name a different object. |
| `46/v0`, `46/v99`, `999999` | HTTP 404 with a JSON error body; `v99` is reported as index 98 | `vN` is one-based. Out-of-range versions are a clear not-found outcome. |
| `https://dpid.org/46/v1?format=jsonld` | Redirects to `beta.dpid.org`, `application/ld+json` | Allow only the configured HTTPS hosts across the redirect. |
| JSON-LD graph for 46 and 500 | No manifest CID and no version; root `url` names the bare root for 46 and is absent for 500 | The graph cannot prove which version it describes. The link is the exact-version request itself. |
| Same graphs | Root `./` is a `CreativeWork` with no `hasPart`; a separate `./root` `Dataset` lists some parts, and other components are unreferenced siblings | Collect components from the whole graph, not from the root's `hasPart`. |

RO-Crate 1.1 expects a `Dataset` root that links its parts ([data entities](https://www.researchobject.org/ro-crate/specification/1.1/data-entities.html)), so ACORN needs a documented resolver profile rather than a claim of generic RO-Crate conformance.

# Decisions

## Identifier and identity

- **Forms accepted:** `dpid://<root>[/vN][/path]` and HTTPS URLs on `dpid.org` and `beta.dpid.org`. Never infer a dPID from a bare integer.
- **Canonical form:** `https://dpid.org/<root>[/vN][/path]`.
- **Root:** ASCII decimal digits kept as a string, never a machine integer. Strip leading zeros, because the resolver treats `046` and `46` as one record. Reject an empty or all-zero root.
- **Version:** `vN` with `N` of at least 1. Do not accept the resolver's zero-based numeric index as identifier syntax.
- **Component path:** a locator inside one selected version, never a project identity. Reject empty segments, dot segments, encoded separators, queries, fragments, user information and lookalike hosts.
- **Project identity key:** `dpid:<root>`. Every version and path of a root shares it. Never merge projects by owner, registry ID, CID or path.
- **Storage:** the `meta.pid` list, as text or as an object with the scheme `dPID`. There is no separate `dpid` field.
- **RADS projection:** a dPID stays unresolved in the projection, as PIDINST does. Adding the scheme changes the v1 shape and belongs to the RADS vocabulary lock.

## Resolution and trust

- Resolve history first, select the requested or newest version, then request JSON-LD for that exact version. Select the newest by time and check it against the record's current `manifest`, rather than trusting array position.
- Record the selected version and manifest even when the user gave only a root. Never call a root lookup immutable.
- Take the manifest from history alone. Reject JSON-LD whose root `url`, when present, names a different dPID, and state that the graph itself carries no version evidence.
- Treat `owner` and the registry ID as opaque provenance. An owner that looks like a wallet or DID is not an author, a controller or proof of authorship.
- Resolver output is gateway evidence. No status or message may describe it as CID-verified.
- Offline mode makes no request. Local parsing and validation still work.

## RO-Crate mapping

| Source | RAD destination | Rule |
| --- | --- | --- |
| Normalized source dPID | `meta.pid` | Keep the exact version; the root supplies the merge key. |
| Root `name`, `description` | Title and description | Map non-empty values only. |
| Root `creator` or `author` | Contributors and organizations | Follow local graph references. An empty list stays empty. |
| Root `license` | `meta.rights` | Keep the URI and label; warn when RAD cannot express it exactly. |
| Root keywords or subjects | `meta.keywords` | Deduplicate deterministically; do not invent vocabulary URIs. |
| Every entity except the metadata descriptor, `./` and the `./root` container | `ResearchOutput` | One output per entity in graph order, whether or not a `hasPart` references it. |
| Entity `/` and `url` | Alternate identifiers | Keep the CID and gateway URL as typed alternates. |
| Entity name, description, encoding format, version, license | Output metadata | Map when type-compatible; otherwise warn. |
| Version `time` | Provenance only | Never infer a started, completed or published date. |
| Other graph entities or properties | Loss report | Never drop a value silently. |

Missing optional values do not fail an import. A missing root entity, a missing manifest, a duplicate graph ID or conflicting scalar values do. Never dereference remote contexts, entity IDs or IPFS links.

## Import workflow

`acorn import dpid <DPID> [OUTPUT]` resolves a root to its newest version or imports the version given. It rejects a component path before any request, follows the existing import output and overwrite rules, prints every crosswalk warning, and writes nothing when resolution or conversion fails.

## Concept boundaries

| Concept | What it identifies | ACORN treatment here |
| --- | --- | --- |
| dPID | A versioned research object and its components | First-class project identifier with read-only resolution and metadata import |
| Nanopublication | One RDF assertion with provenance | Out of scope; keep its URI as a related identifier |
| W3C DID | A controller or subject in a DID method | Out of scope; keep an owner string as opaque provenance even if it is a DID |

[Knowledge concepts and nanopublications](knowledge-graph-concepts.md) owns nanopublication work. DID resolution and signature checks have no plan. See [W3C DID Core](https://www.w3.org/TR/did/) and the [nanopublication guidelines](https://nanopub.net/guidelines/working_draft/).

# Acceptance criteria

- Accepted `dpid://` and HTTPS forms round-trip to one canonical dPID. Bare integers, lookalike hosts, unsafe paths and numeric version indexes are not discovered.
- Every version and path of one root produces the same `dpid:<root>` key in discovery and in the database.
- Existing RAD documents deserialize and reserialize unchanged. A dPID is kept in `meta.pid`; when it has a scheme and scheme URI, they agree.
- Legacy and stream-backed fixtures both resolve to an exact selection with version number, manifest and time, plus registry ID and commit when present.
- A root import records the version and manifest it selected. An unavailable or inconsistent version fails without partial output.
- Components become outputs even when no `hasPart` references them, and unsupported values appear in the loss report.
- Owner values never become contributors, and registry times never become activity dates.
- `gather --resolve` makes at most one history request per root and one JSON-LD request per selected version.
- `import dpid` rejects component paths, honors output safety and downloads no referenced file.
- Documentation states that dPID is neither a DID nor a nanopublication and that ACORN does not verify CIDs or file integrity.
- No required test contacts a public service. Portable, WASM, lint, test, help and documentation gates pass.

# Risks

| Risk | Impact | Mitigation |
| --- | --- | --- |
| The resolver changes routes or fields. | High | Pin source and fixtures, keep wire types in one module, configure the endpoint, and tolerate only additive optional fields. |
| A root changes between discovery and import. | High | Resolve history and the exact JSON-LD as one workflow and persist the selection. |
| The gateway returns the wrong version's graph and ACORN cannot tell. | Medium | Request exact versions only, record the request, and make no integrity claim. A separate plan would have to fetch and verify the manifest itself. |
| Root, version and path forms split or merge projects wrongly. | High | Use one parser and one identity key, and test discovery and transfer against the same cases. |

# Related plans

- [RADS v1 reasoning](rads-ontology-reasoning.md) also edits `ontology/mod.rs`. Serialize DPID-04 with RDO-05.
- DPID-13 and DPID-14 use the [merge rules for typed fields](../../docs/src/cli-reference/commands/gather.md#merge-rules-for-typed-fields): add identities to `candidate/evidence`, and never merge values in provider code. Serialize them with RDO-15, which edits the same discovery files.
- [Shared API client contract](../../docs/src/packages/acorn-lib.md#api-clients) owns provider conventions. DPID-10 follows the contract in force when it starts.
- [Persistent names for research activities](rad-activity-identifiers.md) derives names without a new RAD field, so it does not block this plan.

No phase may add an IPFS client, Ceramic SDK, blockchain RPC, wallet, DID driver or nanopublication library.

# Execution phases

## DPID-01 — Capture history and JSON-LD fixtures

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: none
- Exact write set: `tests/fixtures/dpid/legacy-history.json`, `tests/fixtures/dpid/legacy-v1.jsonld`, `tests/fixtures/dpid/stream-history.json`, `tests/fixtures/dpid/stream-v1.jsonld`, `tests/fixtures/dpid/README.md`; named external system: read-only GET requests to the public dPID resolver
- Primary integration lock: dPID fixtures
- Outcome: One legacy and one stream-backed record are pinned offline, each with its history, its version 1 graph and a recorded source.
- Focused validation: Every file parses as JSON; the README names each source URL, retrieval date, media type, root, version and manifest; no credential or cookie is stored.
- Handoff: Remove DPID-01 and mark DPID-02 ready.

## DPID-02 — Add failure and edge-case fixtures

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: DPID-01
- Exact write set: `tests/fixtures/dpid/failures.json`, `tests/fixtures/dpid/identifiers.json`, `tests/fixtures/dpid/README.md`
- Primary integration lock: dPID fixtures
- Outcome: Every acceptance case has a named offline fixture, including identifier forms, length limits, not found, missing manifest, conflicting versions and duplicate graph IDs.
- Focused validation: A checklist in the README maps each acceptance criterion to a fixture; each identifier case states its expected canonical form or rejection.
- Handoff: Remove DPID-02 and mark DPID-03 and DPID-07 ready.

## DPID-03 — Implement the portable dPID value

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: DPID-02
- Exact write set: `crates/acorn-schema/src/pid/dpid/mod.rs`, `crates/acorn-schema/src/pid/dpid/tests.rs`, `crates/acorn-schema/src/pid/mod.rs` (module declaration and re-export only)
- Primary integration lock: PID schema
- Outcome: A `DPID` type parses, validates and prints root, version and path components without converting the root to a number.
- Focused validation: `cargo nextest run -p acorn-schema pid::dpid`; `cargo check -p acorn-schema --no-default-features --features alloc`; fixture-driven round trips, leading zeros, Unicode digits, percent encoding, traversal and deceptive hosts.
- Handoff: Remove DPID-03 and mark DPID-04 ready.

## DPID-04 — Register dPID as a project identifier

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: DPID-03
- Exact write set: `crates/acorn-schema/src/pid/mod.rs`, `crates/acorn-schema/src/pid/tests.rs`, `crates/acorn-schema/src/validation/mod.rs`, `crates/acorn-schema/src/standard/rads/common.rs`, `crates/acorn-schema/src/standard/rads/ontology/mod.rs`
- Primary integration lock: PID schema
- Outcome: `PID::DPID` works in discovery, normalization, typed-identifier checks and project classification, and its identity key is `dpid:<root>`. The RADS projection leaves it unresolved.
- Focused validation: `cargo nextest run -p acorn-schema pid`; `cargo nextest run -p acorn-schema rads`; `make check-wasm`; existing ontology output is unchanged for documents without a dPID; plain text, `dpid://` and object forms in `meta.pid` share one key.
- Handoff: Remove DPID-04 and mark DPID-10 ready, and DPID-06 ready.

## DPID-06 — Persist the dPID root key

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: DPID-04
- Exact write set: `crates/acorn-lib/src/io/config/transfer.rs`, `crates/acorn-lib/src/io/config/tests/mod.rs`
- Primary integration lock: database transfer identity
- Outcome: Transferring a bucket stores one `dpid:<root>` project key from `meta.pid` and keeps every existing key.
- Focused validation: `cargo nextest run -p acorn-lib io::config`; root, version and path forms collapse to one key; documents without a dPID produce the same keys as before, including arXiv versions and SWHID qualifiers.
- Handoff: Remove DPID-06.

## DPID-07 — Decode the resolver RO-Crate profile

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: DPID-02
- Exact write set: `crates/acorn-schema/src/standard/rocrate/mod.rs`, `crates/acorn-schema/src/standard/rocrate/tests.rs`, `crates/acorn-schema/src/standard/mod.rs` (module declaration only)
- Primary integration lock: portable standards schema
- Outcome: The resolver's JSON-LD decodes into a typed graph with a located root, indexed entities and retained unrecognized properties, without network access.
- Focused validation: `cargo nextest run -p acorn-schema rocrate`; both fixture graphs, `CreativeWork` and `Dataset` roots, scalar and array forms, duplicate IDs, a missing root and stable entity order; `make check-wasm`.
- Handoff: Remove DPID-07.

## DPID-08 — Map root metadata to RAD

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: DPID-04, DPID-07
- Exact write set: `crates/acorn-schema/src/standard/crosswalk/rocrate/mod.rs`, `crates/acorn-schema/src/standard/crosswalk/rocrate/tests.rs`, `crates/acorn-schema/src/standard/crosswalk/mod.rs` (module declaration only)
- Primary integration lock: portable standards schema
- Outcome: A decoded graph and its source dPID become a research activity with identifier, title, description, keywords and rights, plus structured warnings.
- Focused validation: `cargo nextest run -p acorn-schema crosswalk::rocrate`; both fixtures, missing optional values, conflicting scalars and a repeated conversion that yields the same result.
- Handoff: Remove DPID-08 and mark DPID-09 ready.

## DPID-09 — Map agents and components to RAD

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: DPID-08
- Exact write set: `crates/acorn-schema/src/standard/crosswalk/rocrate/mod.rs`, `crates/acorn-schema/src/standard/crosswalk/rocrate/tests.rs`
- Primary integration lock: portable standards schema
- Outcome: Creators become contributors or organizations, and every component entity becomes one output with its alternate identifiers and loss warnings.
- Focused validation: `cargo nextest run -p acorn-schema crosswalk::rocrate`; unreferenced components are included, `./root` is not an output, order is stable, an empty creator list adds nobody, and no date is inferred.
- Handoff: Remove DPID-09.

## DPID-10 — Resolve version history through the provider

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: DPID-04
- Exact write set: `crates/acorn-lib/src/io/api/dpid/mod.rs`, `crates/acorn-lib/src/io/api/dpid/tests.rs`, `crates/acorn-lib/src/io/api/mod.rs` (module declaration only), `crates/acorn-lib/src/io/api/tests/mod.rs` (endpoint count), `crates/acorn-lib/assets/constants/application.json`
- Primary integration lock: API/config roots
- Outcome: A configurable read-only endpoint returns one selected version with its manifest, time and optional registry data.
- Focused validation: `cargo nextest run -p acorn-lib dpid`; `cargo nextest run -p acorn-lib io::config`; local-server cases for both histories, newest and exact selection, empty commits, not found, conflicts, timeout, oversize body, redirect limits and invalid input rejected before any request.
- Handoff: Remove DPID-10.

## DPID-11 — Resolve the selected version's metadata

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: DPID-09, DPID-10
- Exact write set: `crates/acorn-lib/src/io/api/dpid/mod.rs`, `crates/acorn-lib/src/io/api/dpid/tests.rs`
- Primary integration lock: dPID provider
- Outcome: One call returns the selected version, its decoded graph, the converted research activity and its warnings.
- Focused validation: `cargo nextest run -p acorn-lib dpid`; wrong media type, malformed or oversize JSON-LD, a root `url` naming another dPID, an absent root `url`, and messages that make no CID-verification claim.
- Handoff: Remove DPID-11 and mark DPID-16 ready.

## DPID-13 — Resolve dPIDs during gather

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: DPID-11
- Exact write set: `crates/acorn-lib/src/analyzer/host/discovery/mod.rs`, `crates/acorn-lib/src/analyzer/host/discovery/tests/mod.rs`
- Primary integration lock: discovery candidate merge
- Outcome: `gather --resolve` records a resolved or failed outcome for each dPID and requests each root and selected version once.
- Focused validation: `cargo nextest run -p acorn-lib discovery`; repeated roots, mixed versions and paths, each failure kind, and no request when offline or without `--resolve`.
- Handoff: Remove DPID-13 and mark DPID-14 ready.

## DPID-14 — Build project candidates from dPIDs

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: DPID-06, DPID-13
- Exact write set: `crates/acorn-lib/src/analyzer/host/discovery/mod.rs`, `crates/acorn-lib/src/analyzer/host/discovery/tests/mod.rs`
- Primary integration lock: discovery candidate merge
- Outcome: Each dPID root yields one project candidate that carries its exact version in `meta.pid`, its manifest, outputs and component evidence.
- Focused validation: `cargo nextest run -p acorn-lib discovery`; `cargo nextest run -p acorn-cli gather`; the candidate key equals the transfer key, and owner and registry time add no contributor or date.
- Handoff: Remove DPID-14.

## DPID-16 — Add the dPID import command

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: DPID-11
- Exact write set: `crates/acorn-cli/src/cli/mod.rs`, `crates/acorn-cli/src/cli/arguments/mod.rs`, `crates/acorn-cli/src/cli/tests/mod.rs`, `crates/acorn-cli/src/commands/mod.rs`, `crates/acorn-cli/src/commands/import/mod.rs`, `crates/acorn-cli/src/commands/import/dpid.rs`, `crates/acorn-cli/src/commands/import/tests/mod.rs`, `CommandLineHelp.md`, `completions/`
- Primary integration lock: CLI syntax and generated help
- Outcome: `acorn import dpid` writes one research activity from a root or exact version and shows every conversion warning.
- Focused validation: `cargo nextest run -p acorn-cli import`; root, version and rejected component path, offline refusal, output collision, resolver failure without partial output; `make help-cli`; `make check-completions`.
- Handoff: Remove DPID-16.

## DPID-17 — Document dPID support

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: DPID-14, DPID-16
- Exact write set: `docs/src/concepts/persistent-identifiers.md`, `docs/src/cli-reference/commands/gather.md`, `docs/src/cli-reference/commands/import.md`
- Primary integration lock: PID documentation
- Outcome: Users can tell a root from a version, know what the resolver does and does not prove, and see how dPID differs from DID and nanopublication.
- Focused validation: `make book`; documented examples run against the fixtures; internal links resolve.
- Handoff: Remove DPID-17 and mark DPID-18 ready.

## DPID-18 — Run final gates and retire

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: DPID-17
- Exact write set: `.wiki/features/dpid-research-object-support.md`, `.wiki/features/index.md`, `.wiki/features/ontology-reasoning/index.md`, `.wiki/index.md`, `.wiki/plan-network.md`, `.wiki/parallel-execution.md`
- Primary integration lock: dPID acceptance
- Outcome: The complete feature passes the workspace gates offline and the plan is retired.
- Focused validation: `make check-wasm`; `make lint`; `make test`; `make doc`; planning wiki validation.
- Handoff: Delete this plan and every index, network and lane entry.
