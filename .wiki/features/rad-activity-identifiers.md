---
type: Plan
title: Mint persistent names for research activities
description: Derive an institution-scoped persistent name from each RAD meta.identifier under a namespace ORNL controls, without a directorate segment or a new stored RAD field.
created: "2026-12-04"
updated: "2026-12-05"
difficulty: medium
impact: high
package: [acorn-schema, acorn-lib]
tags: [feature, pid, urn, ark, tag-uri, rad, identity, crosswalk]
status: planned
execution: phased
phase_budget_hours: 5
---

# Goal

Give every research activity a globally unique, persistent name derived from its local `meta.identifier`. The name is computed, not stored, so it cannot drift from the local identifier. It is emitted where ACORN already exports activity identity (DataCite and RAiD alternate identifiers) and documented as a stable contract.

The initial proposal was `urn:ornl:acorn:<directorate>:<meta.identifier>`. This plan keeps the derivation idea and replaces two parts of it: the namespace must be one ORNL actually controls, and the directorate is excluded from identity.

# Current evidence

Reviewed 2026-12-04 against the working tree at `084ff00f` plus uncommitted URN-04 browser work. CodeGraph was consulted before focused source inspection. The mintability characterization below passed on 2026-12-04 (`cargo nextest run -p acorn-schema kebab logbook`: 27 passed; `cargo clippy -p acorn-schema --no-deps --all-targets`: no warnings).

- `ResearchActivityMetadata::identifier` (`crates/acorn-schema/src/standard/rads/mod.rs:256-265`) is a trimmed string validated by `rules::kebabcase` and aliased from `id`. Since 2026-12-05 the rule (`crates/acorn-schema/src/validation/mod.rs`) accepts a value only if it is non-empty ASCII, has no leading, trailing or doubled hyphen, and satisfies `value.to_case(Case::Kebab) == value`. The same rule applies to `computation` environment and logbook identifiers.
- `test_is_kebabcase_mintability` (`crates/acorn-schema/src/validation/tests/custom.rs`) pins the acceptance set:
  - Rejected: the empty string (and `ResearchActivityMetadata` with an empty identifier), non-ASCII letters (`café`, `über-cool`, `研究`), leading, trailing and doubled hyphens (`-a`, `a-`, `a--b`), digit-letter adjacency without a hyphen (`a1b2`, `a1-2b`), underscores, spaces and uppercase.
  - Accepted: lowercase ASCII kebab values, including `.` and `/` (`ab.cd-ef`, `a/b`).
  - Every accepted value is a valid RFC 8141 NSS. ARK-name validity still differs (for example `my-project`), which decision 1 covers.
  - As an ACORN ARK name (`ark:/12345/<id>`), any hyphen in the base name, a leading digit, or a leading `l` is rejected, so ordinary values such as `my-project` fail. The ARK specification treats hyphens as allowed and identity-inert (inference from the spec, not re-checked here), so ACORN's ARK parser is stricter than ARK.
- `tag:` specifics ([RFC 4151](https://www.rfc-editor.org/rfc/rfc4151)) use the same ASCII `pchar` set plus `/` and `?`, so the RFC 8141 NSS results predict `tag:` mintability. This is inference; ACORN has no `tag:` parser to test against.
- Logbook-discovered identifiers are provider-prefixed (for example `openalex-…`), capped at 100 characters, and always nonempty ASCII, so they are always URN-mintable (`test_logbook_discovered_identifier_is_urn_mintable`). Authored identifiers carry the mintability gaps above. The identifier space therefore mixes authored and machine-generated names.
- Uniqueness is not global. The research graph keys a project node by `(source, meta.identifier)` (`crates/acorn-schema/src/standard/rads/graph.rs:201`). No registry enforces one identifier per activity across sources.
- The identifier is already exported: as a DataCite alternate identifier of type `ACORN` (`crosswalk/rads/datacite.rs:19,106-110`), as a RAiD alternate identifier of type `ACORN` (`crosswalk/rads/mod.rs:270-273`), and as the OSTI provider key (`rads/mod.rs:957`).
- Directorate is already derivable from affiliation through the embedded ORNL organization hierarchy (`OrganizationType::Directorate`, `crates/acorn-schema/src/types.rs:135,624`). It does not need to be part of identity to be recoverable.
- ACORN parses ARK and generic URN (`acorn_schema::pid::{ARK, URN}`). It has no `tag:` URI ([RFC 4151](https://www.rfc-editor.org/rfc/rfc4151)) parser.
- The existing `urn:acorn:graph:*` IRIs use an unregistered `acorn` NID. The URN plan keeps them byte-stable as ACORN-internal names, not globally assigned identifiers.
- ACRE options live in `crates/acorn-lib/src/io/config/application.rs`; `options.crosswalk` (line 533) is the nearest precedent for institution-level defaults.

# Open decisions (owner)

These are prerequisites, not phase work. AID-02 onward stays blocked until they are recorded here.

1. **Namespace authority.** Choose one:
   - **ARK under an ORNL NAAN.** Registration is free and names can later resolve through n2t.net. Requires ORNL to hold or obtain a NAAN, and requires relaxing ACORN's ARK parser to accept hyphens (adds a phase), because it currently rejects `my-project`.
   - **`tag:` URI under `ornl.gov`.** No registration; ORNL already controls the domain. Requires a new portable PID parser (adds a phase).
   - **`urn:ornl:` after IANA registration.** Requires an ORNL-owned namespace specification and IANA expert review. Using `ornl` before registration is not RFC 8141 conformant and is not an option.
2. **Mintability compatibility.** Decided 2026-12-05: tighten validation rather than percent-encode during derivation. Empty, non-ASCII and malformed-hyphen identifiers are now rejected, so every accepted `meta.identifier` can be minted as a URN NSS without encoding.
3. **Stability policy.** Confirm that `meta.identifier` is immutable once an activity is published, and how "published" is recognized.

# Boundaries

- No directorate, division, or other organizational segment in the name. Organizational placement stays metadata.
- No new stored RAD field. The name is derived from `meta.identifier` plus configured authority.
- No resolver, registry submission, or network access. Minting is local; resolution is a separate future plan.
- Do not change `urn:acorn:graph:*` IRIs or graph identity. Graph nodes may later carry the minted name as an identifier, but not in this plan.
- Do not remove the existing `ACORN` alternate identifiers; the minted name is added alongside them.
- Do not prefix other organizations' identifiers (DOI, Handle, ORCID) into the namespace.

# Dependencies and coordination

- Depends on the [URN plan](urn-persistent-identifiers.md) only if the `urn:ornl:` option is chosen; ARK and `tag:` do not need it. Do not edit URN plan files while URN-04AB/05 hold them.
- Shares `crates/acorn-schema/src/standard/crosswalk/rads/` with any concurrent crosswalk work; claim the RAD crosswalk lock before AID-04.

# Validation

- Every accepted `meta.identifier` either derives a valid name for the chosen scheme or is rejected with a clear diagnostic; never a silently invalid name.
- Derivation is deterministic, portable (alloc-only and WASM), and round-trips through the chosen PID parser.
- Existing DataCite, RAiD, and OSTI outputs remain byte-identical apart from the added identifier.

# Acceptance criteria

1. A documented public derivation API returns a typed PID for the configured authority and a `meta.identifier`.
2. The authority is configured once in ACRE and absent configuration mints nothing.
3. DataCite and RAiD exports carry the minted name as an additional alternate identifier with the correct scheme label.
4. Identifier mintability and the stability policy are enforced or reported as decided.
5. Public docs describe the name format, why directorate is excluded, and that minting does not imply resolution.

# Execution phases

## AID-02 — Portable derivation API

- Status: blocked
- Budget: 5 active hours maximum
- Prerequisites: Open decisions 1 and 2 recorded
- Exact write set: `crates/acorn-schema/src/standard/rads/identity.rs` (new), `crates/acorn-schema/src/standard/rads/identity/tests.rs` (new), `crates/acorn-schema/src/standard/rads/mod.rs` (module declaration only)
- Primary integration lock: acorn-schema RAD public API
- Outcome: An alloc-only function derives the typed PID for an authority and `meta.identifier`, applying the decided encoding or rejection rule. If `tag:` is chosen, a `tag:` PID parser phase is inserted before this one.
- Focused validation: `cargo nextest run -p acorn-schema identity`; `cargo check -p acorn-schema --no-default-features --features alloc`
- Handoff: AID-03 becomes ready.

## AID-03 — Configure the naming authority

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: AID-02 removed
- Exact write set: `crates/acorn-lib/src/io/config/application.rs`, `crates/acorn-lib/src/io/config/tests/mod.rs`, `crates/acorn-lib/src/io/config/tests/snapshots/`
- Primary integration lock: ACRE configuration schema
- Outcome: ACRE accepts an optional naming-authority option; omitting it disables minting. Generated ACRE schema is updated.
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
- Handoff: AID-05 becomes ready once Open decision 3 is recorded.

## AID-05 — Enforce identifier stability

- Status: blocked
- Budget: 5 active hours maximum
- Prerequisites: Open decision 3 recorded; exact write set fixed from the chosen mechanism before starting
- Exact write set: to be fixed when unblocked (expected in `crates/acorn-diff/src/` or RAD check analyzers)
- Primary integration lock: to be named when unblocked
- Outcome: A changed `meta.identifier` on a published activity is reported as decided.
- Focused validation: focused tests for the chosen surface
- Handoff: AID-06 becomes ready.

## AID-06 — Document the contract and run integration gates

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: AID-04 and AID-05 removed
- Exact write set: `docs/src/concepts/persistent-identifiers.md`, `docs/src/concepts/urn.md` (only if `urn:ornl:` is chosen), `docs/src/cli-reference/configuration.md`, `docs/src/packages/acorn-schema.md`, `.wiki/features/rad-activity-identifiers.md`, `.wiki/features/index.md`, `.wiki/index.md`, `.wiki/plan-network.md`, `.wiki/parallel-execution.md`
- Primary integration lock: PID documentation and final validation
- Outcome: Public docs describe the minted-name format, authority configuration, the exclusion of directorate, and the no-resolution boundary. Broad gates pass and the plan is retired.
- Focused validation: `cargo check -p acorn-schema --no-default-features --features alloc`; `make check-wasm`; `make lint`; `make test`; `mdbook build docs`; `python .agents/skills/planning/scripts/validate_wiki.py .`
- Handoff: Delete this plan and every index, network, and lane entry.
