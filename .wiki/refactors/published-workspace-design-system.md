---
type: Plan
title: "Publish the ACORN workspace design system"
description: "Turn the current web/Desktop design assets, Storybook, component inventory, and interaction contracts into a versioned package that other apps and agents can consume."
created: "2026-12-09"
updated: "2026-12-09"
difficulty: high
impact: high
package: [acorn-web, acorn-desktop]
tags: [refactor, design-system, storybook, tokens, publication, agents, accessibility]
status: planned
execution: phased
phase_budget_hours: 5
---

# Currency review — 2026-12-09

Scope: `crates/acorn-web/design-system/`, `components.json`, the isolated HTML/Vite Storybook, production `assets/app.css`, shared Dioxus controls, generated theme artwork, the published application at <https://www.jasonwohlgemuth.com/acorn>, its published Storybook at `https://www.jasonwohlgemuth.com/acorn/design/`, Pages publication target, and the current [modular theme plan](modular-app-themes/index.md). The repository already has a 151-story Storybook, 19 catalog families, five workflow-pattern families, five appearance choices, local assets, a machine-readable component index, and a `/acorn/design/` Pages build. These artifacts are publishable references, but not yet a stable consumer package or proof that the published site matches the current source.

The current specimens are synthetic HTML using production CSS. They are not production Dioxus components, and the catalog/source locators do not form a complete implementation contract. Production controls still depend on shared application state, routing, host events, editor/map bridges, and context providers. Therefore the first published design system should package presentation and recipes, not promise a drop-in ACORN UI runtime.

# Goal

Publish one versioned ACORN Workspace Design System that can:

- style a static HTML or JavaScript application with the same foundations and component states;
- guide a Dioxus consumer without sharing ACORN's private route/workspace state;
- let agents create ACORN-like pages from machine-readable layouts, tokens, constraints, examples, and prohibited patterns;
- preserve accessible names, keyboard behavior, responsive behavior, and reviewable theme differences;
- provide a browsable Storybook and downloadable distribution; and
- remain generated from, or continuously checked against, the production workspace.

# Product boundary

The initial package includes:

- versioned design tokens and semantic CSS;
- locally licensed fonts/icons/artwork and theme assets;
- component state catalog and HTML recipes;
- layout/page pattern recipes;
- Storybook static output and screenshots;
- a machine-readable agent manifest; and
- package metadata, changelog, license notices, and validation tools.

The initial package does not include:

- ACORN routing, workspace/session state, Tauri commands, WebMCP tools, or credentials;
- a React, Tailwind, shadcn, or generated frontend rewrite;
- a promise that copied HTML has production event behavior;
- runtime theme installation in an already released ACORN binary;
- arbitrary agent-generated component code accepted without review; or
- a public Dioxus component crate.

A Dioxus adapter can be a later plan only if an owned consumer proves which components can be extracted without leaking ACORN session, host, router, or signal types.

# Current assessment

- **Viable now:** CSS/asset publication, static Storybook publication, component metadata, theme references, agent recipes, and downstream static consumption.
- **Viable with medium difficulty:** extract semantic tokens and a stable package build while preserving the current CSS cascade.
- **High difficulty:** produce framework-independent interactive components because Storybook specimens are reconstructed HTML rather than production Dioxus components.
- **Separate concern:** [MTH](modular-app-themes/index.md) owns automatic theme package discovery and near-pixel-perfect extraction of existing themes. This plan consumes MTH's stable theme registry; it does not duplicate that migration.
- **Most important drift risk:** current catalog theme lists and production code already contain duplicated knowledge. Publication must generate or verify all IDs, themes, assets, states, and links from one contract.

# Acceptance criteria

- A clean checkout builds one deterministic, versioned distribution containing CSS, JSON manifests, assets, component recipes, agent instructions, and Storybook.
- A dated published-app review compares <https://www.jasonwohlgemuth.com/acorn> and its `/acorn/design/` artifact with the current production routes, component inventory, theme list, assets, and Storybook source. Missing, stale, extra, and behavior-inapplicable published entries are recorded explicitly.
- Storybook source, metadata, stories, controls, Docs, interaction tests, accessibility findings, and Pages deployment are reviewed for completeness and currency. Static Storybook evidence never substitutes for the live Dioxus route or native behavior it does not execute.
- A vanilla HTML fixture and a small Dioxus fixture can reproduce representative workspace chrome, forms, cards, tables, tabs, drawer, Portfolio, Graph, and Terminal/command patterns without importing ACORN state.
- Every published component record names semantics, states, keyboard contract, responsive constraints, required tokens, assets, accessibility notes, source locator, and known nonportable behavior.
- Every public asset has a documented license and local path; the package has no runtime network dependency.
- The published agent manifest explicitly distinguishes recommended structure, required accessible behavior, optional visual effects, and prohibited claims or effects.
- Drift checks fail when production tokens, theme IDs, component inventory, Storybook stories, package exports, or assets diverge.
- Publication produces immutable version metadata, checksums, release notes, and a validated consumer install path.
- No private credentials, source files, session content, or generated production build paths enter the package.

# Dependencies

- MTH owns `theme.json`, token/source extraction, discovery, and existing-theme visual parity. This plan can publish the current explicit themes before MTH, but it must switch to MTH's generated registry without another consumer rewrite.
- The [USWDS plan](../features/uswds-browser-theme.md) and MTH remain acceptance owners for their visual/accessibility claims.
- [Desktop Terminal](../features/desktop-terminal.md), [Discovery and Enrichment](../features/discovery-enrichment/index.md), and Ontology graph work add components/recipes to the system after their UX stabilizes; earlier packages must not pretend those surfaces exist.
- The [Desktop workspace plan](../features/acorn-browser-workspace/index.md) owns actual packaged web/Desktop behavior. Static publication does not close native acceptance.
- Public artifacts use the repository's dependency audit, license, provenance, and release/channel policies.

# Execution phases

## WDS-01 — Audit publication and freeze the contract

- Status: ready
- Budget: 5 active hours maximum
- Prerequisites: none
- Exact write set: `crates/acorn-web/design-system/contract.md` (new), `crates/acorn-web/design-system/consumers.json` (new), `crates/acorn-web/design-system/publication-audit.md` (new), `.wiki/refactors/published-workspace-design-system.md`
- Primary integration lock: design-system public contract
- Outcome: Define the supported consumers, package boundary, versioning, compatibility policy, distribution formats, and guarantees. Review the published app and published Storybook alongside current production routes and Storybook source; inventory missing, stale, extra, broken, interactive, static-only, and native-only rows. Separate static presentation/recipes from production Dioxus behavior and select at least one non-ACORN HTML and one Dioxus consumer fixture.
- Focused validation: Inspect the published app at root and deep routes, current source routes, `components.json`, every Storybook group/story, controls, Docs, interaction tests, accessibility findings, theme toolbar, published asset responses, and root/subpath links. Compare Storybook story coverage with production controls and route patterns, then record every required ACORN-private capability that remains outside the package. Preserve the reviewed publication revision/date, URL, build identifiers where available, evidence screenshots, and precise source locators.
- Handoff: Freeze the artifact and consumer boundary plus a current published-app/Storybook gap report; make WDS-02 eligible. Publication audit defects become separately bounded repair phases rather than silently expanding the contract phase.

## WDS-02 — Define schemas for tokens, themes, components, and agents

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: WDS-01
- Exact write set: `crates/acorn-web/design-system/schema/tokens.schema.json` (new), `crates/acorn-web/design-system/schema/theme.schema.json` (new), `crates/acorn-web/design-system/schema/component.schema.json` (new), `crates/acorn-web/design-system/schema/agent-manifest.schema.json` (new), `crates/acorn-web/design-system/schema/tests.mjs` (new)
- Primary integration lock: design-system schemas
- Outcome: Establish versioned machine-readable contracts for semantic tokens, themes/variants, component states/semantics, page patterns, assets, licenses, responsive behavior, and agent-safe replication guidance.
- Focused validation: Current catalog and one synthetic downstream package validate; required, unknown-field, asset confinement, duplicate ID, missing state, and version cases fail deterministically.
- Handoff: Freeze schema versions and make WDS-03 eligible.

## WDS-03 — Inventory and package canonical foundations

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: WDS-02
- Exact write set: `crates/acorn-web/design-system/tokens/` (new), `crates/acorn-web/design-system/themes/` (new), `crates/acorn-web/design-system/assets/` (new), `crates/acorn-web/design-system/licenses/` (new), `crates/acorn-web/design-system/build.mjs` (new), `crates/acorn-web/assets/app.css`, this plan
- Primary integration lock: design-system foundation artifacts
- Outcome: Emit canonical semantic CSS variables, theme descriptors, icon/brand/Oakley assets, typography/spacing/radius/motion values, and license metadata from the reviewed current workspace. Preserve exact current rendering; generation/packaging does not migrate production themes.
- Focused validation: Byte-stable build, asset/link/license checks, root/subpath paths, CSS syntax, no network references, and representative existing-theme screenshots.
- Handoff: Publish an internal distribution candidate and freeze IDs/tokens.

## WDS-04 — Enrich component and workflow recipes

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: WDS-03
- Exact write set: `crates/acorn-web/design-system/components.json`, `crates/acorn-web/design-system/patterns.json` (new), `crates/acorn-web/design-system/index.html`, `crates/acorn-web/design-system/storybook/`, `crates/acorn-web/design-system/storybook/story.js`, `crates/acorn-web/design-system/storybook/test.mjs`
- Primary integration lock: component recipe catalog
- Outcome: Replace thin catalog records with complete state, DOM/ARIA, keyboard, focus, responsive, token, asset, theme, and portability contracts for each component and workflow. Mark behavior that remains Dioxus/map/editor/host-specific.
- Focused validation: Every Storybook story resolves to a complete schema-valid component/pattern record; no orphan, duplicate, missing state, inaccessible locator, broken asset, or undocumented private dependency remains.
- Handoff: Freeze a consumer-readable recipe catalog and make WDS-05 eligible.

## WDS-05 — Build agent and framework consumer artifacts

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: WDS-04
- Exact write set: `crates/acorn-web/design-system/agent-manifest.json` (new), `crates/acorn-web/design-system/AGENTS.md` (new), `crates/acorn-web/design-system/examples/html/` (new), `crates/acorn-web/design-system/examples/dioxus/` (new), `crates/acorn-web/design-system/README.md`
- Primary integration lock: downstream consumer contract
- Outcome: Produce agent instructions plus valid static-HTML and small Dioxus consumers using only published artifacts. The manifest distinguishes required semantics from optional visual polish and gives bounded examples for Home, Portfolio, Graph, settings, and future Terminal surfaces.
- Focused validation: Clean-room build in isolated fixtures, keyboard/axe checks, no ACORN-private imports, no network assets, no copied credentials/session data, and visual comparison with named catalog references.
- Handoff: Freeze consumer examples and prove external replication without repository application state.

## WDS-06 — Publish versioned distributions

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: WDS-05; owner selects npm/OCI/archive channel
- Exact write set: `crates/acorn-web/design-system/package.json` (new), `crates/acorn-web/design-system/package-lock.json` (new), `crates/acorn-web/design-system/scripts/package.mjs` (new), `crates/acorn-web/design-system/scripts/check-package.mjs` (new), `Makefile`, `crates/acorn-web/README.md`
- Primary integration lock: design-system publication
- Outcome: Build an immutable versioned package and downloadable archive containing the CSS, assets, manifests, recipes, agent instructions, changelog, and static Storybook. The Pages build continues to publish the browsable `/acorn/design/` view from the same source.
- Focused validation: Package install in the clean consumers, export allowlist, checksum, license/provenance, package contents, version/signature metadata, base-path Storybook, and no source/private-file leakage.
- Handoff: Record one accepted unpublished artifact and the selected release channel; external publication waits for explicit authorization.

## WDS-07 — Add drift and compatibility gates

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: WDS-06
- Exact write set: `Makefile`, `crates/acorn-web/design-system/scripts/check-drift.mjs` (new), `crates/acorn-web/design-system/package.json`, `.gitlab-ci.yml`, `crates/acorn-web/README.md`, `README.md`, `ARCHITECTURE.md`
- Primary integration lock: CI/build
- Outcome: Fail development/release checks when production CSS/token/theme/component/asset changes do not reconcile with the public package. Add semver compatibility checks and a deliberately temporary downstream fixture proving a package-only update works.
- Focused validation: Clean and stale-generation cases, fixture update, package consumer tests, Storybook build, `make web-lint`, `make web-test`, Pages base path, and dependency/license audit.
- Handoff: The package becomes the durable public source; make WDS-08 eligible.

## WDS-08 — Accept publication and retire

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: WDS-07; explicit release authorization and available publishing channel
- Exact write set: `CHANGELOG.md`, `crates/acorn-web/design-system/README.md`, `docs/src/packages/acorn-web.md`, `docs/src/SUMMARY.md`, `.wiki/refactors/published-workspace-design-system.md`, `.wiki/refactors/index.md`, `.wiki/index.md`, `.wiki/plan-network.md`, `.wiki/parallel-execution.md`
- Primary integration lock: workspace design-system release
- Outcome: Publish or prepare the approved immutable artifact, confirm consumer installation and Pages publication, and retire the plan with durable version/compatibility guidance.
- Focused validation: Download/install smoke, checksum/provenance, Storybook and Pages availability, HTML/Dioxus consumer builds, accessibility spot checks, docs links, wiki validation, and diff check.
- Handoff: Preserve published artifacts, compatibility policy, consumer examples, and release history outside `.wiki`, then delete this plan and its portfolio references.

