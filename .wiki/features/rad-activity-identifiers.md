---
type: Plan
title: Mint persistent names for research activities
description: Derive a urn:ornl:acorn name from each immutable RAD meta.identifier, without a directorate segment or a new stored RAD field.
created: "2026-12-04"
updated: "2026-12-23"
difficulty: medium
impact: high
package: [acorn-schema, acorn-lib]
tags: [feature, pid, urn, rad, identity, crosswalk]
status: ready
execution: phased
phase_budget_hours: 5
---

# Outcome

Every research activity has one persistent name, `urn:ornl:acorn:<meta.identifier>`, that ACORN derives from its local identifier and includes in DataCite and RAiD exports. For example, `my-project` becomes `urn:ornl:acorn:my-project`.

The name is computed, not stored, so it cannot drift from the local identifier. The initial proposal also carried a directorate segment; organizational placement can change, so it stays out of the name.

# Current evidence

Reviewed 2026-12-04 against the working tree at `084ff00f` plus uncommitted URN-04 browser work. CodeGraph was consulted before focused source inspection. The mintability characterization below passed on 2026-12-04 (`cargo nextest run -p acorn-schema kebab logbook`: 27 passed; `cargo clippy -p acorn-schema --no-deps --all-targets`: no warnings).

- `ResearchActivityMetadata::identifier` (`crates/acorn-schema/src/standard/rads/mod.rs:256-265`) is a trimmed string validated by `rules::kebabcase` and aliased from `id`. Since 2026-12-05 the rule (`crates/acorn-schema/src/validation/mod.rs`) accepts a value only if it is non-empty ASCII, has no leading, trailing or doubled hyphen, and satisfies `value.to_case(Case::Kebab) == value`. The same rule applies to `computation` environment and logbook identifiers.
- `test_is_kebabcase_mintability` (`crates/acorn-schema/src/validation/tests/custom.rs`) pins the acceptance set:
  - Rejected: the empty string (and `ResearchActivityMetadata` with an empty identifier), non-ASCII letters (`café`, `über-cool`, `研究`), leading, trailing and doubled hyphens (`-a`, `a-`, `a--b`), digit-letter adjacency without a hyphen (`a1b2`, `a1-2b`), underscores, spaces and uppercase.
  - Accepted: lowercase ASCII kebab values, including `.` and `/` (`ab.cd-ef`, `a/b`).
  - Every accepted value is a valid RFC 8141 NSS.
- Logbook-discovered identifiers are provider-prefixed (for example `openalex-…`), capped at 100 characters, and always nonempty ASCII, so they are always URN-mintable (`test_logbook_discovered_identifier_is_urn_mintable`). Authored identifiers carry the mintability gaps above. The identifier space therefore mixes authored and machine-generated names.
- Uniqueness is not global. The research graph keys a project node by `(source, meta.identifier)` (`crates/acorn-schema/src/standard/rads/graph.rs:201`). No registry enforces one identifier per activity across sources.
- The identifier is already exported: as a DataCite alternate identifier of type `ACORN` (`crosswalk/rads/datacite.rs:19,106-110`), as a RAiD alternate identifier of type `ACORN` (`crosswalk/rads/mod.rs:270-273`), and as the OSTI provider key (`rads/mod.rs:957`).
- Directorate is already derivable from affiliation through the embedded ORNL organization hierarchy (`OrganizationType::Directorate`, `crates/acorn-schema/src/types.rs:135,624`). It does not need to be part of identity to be recoverable.
- `acorn check` already selects files by `--commit` (one commit or a range), `--branch` and `--merge-request`, but it checks only their current content (command line checked 2026-12-23). No check compares a record with its earlier version.
- ACORN parses generic URNs with `acorn_schema::pid::URN`.
- The existing `urn:acorn:graph:*` IRIs use an unregistered `acorn` NID. ACORN keeps them byte-stable as internal names, not globally assigned identifiers.
- ACRE options live in `crates/acorn-lib/src/io/config/application/mod.rs` (moved since the first review; path checked 2026-12-23); `options.crosswalk` is the nearest precedent for institution-level defaults.

# Decisions

Recorded by the owner:

1. **Namespace authority: `urn:ornl`** (2026-12-23). ACORN may mint names under it now. IANA registration is not expected soon, and no phase waits for it. This replaces the earlier position that `ornl` could not be used before registration. ARK and `tag:` were not chosen, so neither needs parser work.
2. **Mintability: tighten validation** (2026-12-05, confirmed 2026-12-23). Empty, non-ASCII and malformed-hyphen identifiers are rejected instead of percent-encoded, so every accepted `meta.identifier` is a valid namespace-specific string as written.
3. **Stability: `meta.identifier` is immutable** (2026-12-23). The rule applies from the first commit that records the activity. There is no draft exception, so ACORN does not need to recognize "published" records.

Following from these:

- The `acorn` segment from the initial proposal stays, so ORNL can use the rest of its namespace for other names.
- ACORN describes the names as unregistered wherever it documents them, as it already does for `urn:acorn:graph:*`.

# Boundaries

- No directorate, division, or other organizational segment in the name. Organizational placement stays metadata.
- No new stored RAD field. The name is derived from `meta.identifier` plus configured authority.
- No resolver, registry submission, or network access. Minting is local; resolution is a separate future plan.
- Do not change `urn:acorn:graph:*` IRIs or graph identity. Graph nodes may later carry the minted name as an identifier, but not in this plan.
- Do not remove the existing `ACORN` alternate identifiers; the minted name is added alongside them.
- Do not prefix other organizations' identifiers (DOI, Handle, ORCID) into the namespace.

# Risks

- **`ornl` is not a registered URN namespace.** The names pass ACORN's RFC 8141 syntax checks, but nothing guarantees global uniqueness until IANA registers the namespace. A later registration could go to someone else or require another form, and exported names would then need a documented mapping. The owner accepted this on 2026-12-23.
- **Two activities can share an identifier.** No registry enforces uniqueness across sources, so two sources that use the same `meta.identifier` derive the same name. AID-02 documents this limit; it does not add a registry.

# Dependencies and coordination

- Generic URN support is complete; see [Uniform Resource Names](../../docs/src/concepts/urn.md). The derived names rely on that syntax-only contract.
- Shares `crates/acorn-schema/src/standard/crosswalk/rads/` with any concurrent crosswalk work; claim the RAD crosswalk lock before AID-04.

# Validation

- Every accepted `meta.identifier` derives a name that ACORN's `URN` parser accepts unchanged.
- Derivation is deterministic, portable (alloc-only and WASM), and round-trips through the `URN` parser.
- Existing DataCite, RAiD, and OSTI outputs remain byte-identical apart from the added identifier.

# Acceptance criteria

1. A documented public derivation API returns a typed `URN` for the configured authority and a `meta.identifier`.
2. The authority is configured once in ACRE and absent configuration mints nothing.
3. DataCite and RAiD exports carry the minted name as an additional alternate identifier labeled `URN`.
4. `acorn check` reports a changed `meta.identifier` as an error when it checks a commit, range or merge request.
5. Public docs describe the name format, why directorate is excluded, that `ornl` is not registered with IANA, and that minting does not imply resolution.

# Execution phases

## AID-02 — Portable derivation API

- Status: ready
- Budget: 3 active hours maximum
- Prerequisites: none
- Exact write set: `crates/acorn-schema/src/standard/rads/identity/mod.rs` (new), `crates/acorn-schema/src/standard/rads/identity/tests.rs` (new), `crates/acorn-schema/src/standard/rads/mod.rs` (module declaration only), `.wiki/features/rad-activity-identifiers.md`
- Primary integration lock: acorn-schema RAD public API
- Outcome: An alloc-only method derives the typed `URN` for an authority and a validated `meta.identifier`; `urn:ornl` and `my-project` give `urn:ornl:acorn:my-project`.
- Focused validation: `cargo nextest run -p acorn-schema identity`; `cargo check -p acorn-schema --no-default-features --features alloc`. Cover identifiers with `.` and `/`, an authority that is not a URN prefix, and a round trip through the `URN` parser.
- Handoff: AID-03 becomes ready.

## AID-03 — Configure the naming authority

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: AID-02 removed
- Exact write set: `crates/acorn-lib/src/io/config/application/mod.rs`, `crates/acorn-lib/src/io/config/tests/mod.rs`, `crates/acorn-lib/src/io/config/tests/snapshots/`
- Primary integration lock: ACRE configuration schema
- Outcome: ACRE accepts an optional naming authority such as `urn:ornl`, and omitting it disables minting. Other institutions can set their own; ACORN ships no default. The generated ACRE schema is updated.
- Focused validation: `cargo nextest run -p acorn-lib config`; `acorn export --schema --standard acre`
- Handoff: AID-04 becomes ready.

## AID-04 — Emit minted names in crosswalks

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: AID-03 removed; RAD crosswalk lock free
- Exact write set: `crates/acorn-schema/src/standard/crosswalk/rads/datacite.rs`, `crates/acorn-schema/src/standard/crosswalk/rads/mod.rs`, `crates/acorn-schema/src/standard/crosswalk/rads/tests/mod.rs`
- Primary integration lock: RAD crosswalk
- Outcome: RAD to DataCite and RAD to RAiD add the minted name as an alternate identifier when an authority is configured, keeping the existing `ACORN` entries.
- Focused validation: `cargo nextest run -p acorn-schema crosswalk`
- Handoff: AID-06 becomes ready once AID-05 is also removed.

## AID-05 — Report changed identifiers

- Status: ready
- Budget: 5 active hours maximum
- Prerequisites: none
- Exact write set: `crates/acorn-lib/src/analyzer/host/identity/mod.rs` (new), `crates/acorn-lib/src/analyzer/host/identity/tests.rs` (new), `crates/acorn-lib/src/analyzer/host/mod.rs`, `crates/acorn-lib/src/io/mod.rs`, `crates/acorn-cli/src/commands/check/mod.rs`, `crates/acorn-cli/tests/check.rs`, `.wiki/features/rad-activity-identifiers.md`
- Primary integration lock: RAD check analyzers
- Outcome: `acorn check` with `--commit`, `--branch` or `--merge-request` reports an error when a record's `meta.identifier` differs from the version it is compared with.
- Work: Compare a single commit with its first parent, a range with its start, and a branch or merge request with its merge base. Follow Git renames, so moving a file does not hide a change. New and deleted records pass. A record whose earlier version cannot be read is reported as not compared, never as passing. Plain file checks have no earlier version and stay unchanged.
- Focused validation: `cargo nextest run -p acorn-lib identity` and `cargo nextest run -p acorn-cli --test check`, using temporary Git repositories. Cover a changed identifier, an unchanged one, a rename with and without a change, a new record, a deleted record, a root commit and unreadable history.
- Handoff: Remove AID-05. Document that a move Git does not recognize as a rename looks like one deleted and one new record.

## AID-06 — Document the contract and run integration gates

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: AID-04 and AID-05 removed
- Exact write set: `docs/src/concepts/persistent-identifiers.md`, `docs/src/concepts/urn.md`, `docs/src/cli-reference/configuration.md`, `docs/src/packages/acorn-schema.md`, `.wiki/features/rad-activity-identifiers.md`, `.wiki/features/index.md`, `.wiki/index.md`, `.wiki/plan-network.md`, `.wiki/parallel-execution.md`
- Primary integration lock: PID documentation and final validation
- Outcome: Public docs describe the minted-name format, authority configuration, the exclusion of directorate, identifier immutability, the unregistered namespace and the no-resolution boundary. `urn.md` no longer says that ACORN never builds a URN from a native identifier. Broad gates pass and the plan is retired.
- Focused validation: `cargo check -p acorn-schema --no-default-features --features alloc`; `make check-wasm`; `make lint`; `make test`; `mdbook build docs`; `python .agents/skills/planning/scripts/validate_wiki.py .`
- Handoff: Delete this plan and every index, network, and lane entry.
