---
type: Plan
title: "Publish the ACORN workspace design system"
description: "Turn the current web/Desktop design assets, Storybook, component inventory, and interaction contracts into a versioned package that other apps and agents can consume."
created: "2026-12-09"
updated: "2026-12-23"
difficulty: high
impact: high
package: [acorn-web, acorn-desktop]
tags: [refactor, design-system, storybook, tokens, publication, agents, accessibility]
status: blocked
execution: phased
phase_budget_hours: 5
---

# Currency review — 2026-12-13

Scope: `crates/acorn-web/design-system/`, `components.json`, the isolated HTML/Vite Storybook, production `assets/app.css`, shared Dioxus controls, generated theme artwork, the published application at <https://www.jasonwohlgemuth.com/acorn>, its published Storybook at `https://www.jasonwohlgemuth.com/acorn/design/`, Pages publication target, and the current [modular theme plan](modular-app-themes/index.md). The repository already has a 157-story Storybook, 20 catalog families, five workflow-pattern families, five appearance choices, local assets, a machine-readable component index, and a `/acorn/design/` Pages build. These artifacts are publishable references, but not yet a stable consumer package or proof that the published site matches the current source.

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

- **Publication boundary frozen (WDS-01, 2026-12-12):** `crates/acorn-web/design-system/contract.md` defines the presentation/recipe boundary, independent semver and compatibility guarantees; `consumers.json` selects clean-room HTML and Dioxus proof consumers; `publication-audit.md` records the live `/acorn/` and `/acorn/design/` review, all 151 stories/25 Docs titles, private application dependencies, asset provenance, and 13 bounded gaps. A fresh isolated Storybook 10.6.9 build passed its full `/acorn/design` test: 151 stories, 53 mobile examples, five catalog themes, six Oakley preview themes, keyboard/dialog behavior, Docs, assets, and base paths. The seven static catalog/Oakley tests also passed. The first package does not promise reusable Dioxus components.
- **Schemas frozen (WDS-02, 2026-12-13):** `crates/acorn-web/design-system/schema/` holds `tokens.schema.json` (foundations: tokens, assets, licenses), `theme.schema.json` (themes, variants, nonportable behavior), `component.schema.json` (a `oneOf` of the current legacy catalog and the publishable recipe set with states, semantics, keyboard, responsive, accessibility, behavior and patterns) and `agent-manifest.schema.json` (recommended structure, required accessible behavior, optional effects, prohibited claims). All are JSON Schema 2020-12 with URN `$id`s, `schemaVersion` `1.0.0`, closed objects, and confined local relative paths. `schema/tests.mjs` has a dependency-free validator plus cross-document checks (duplicate IDs, unresolved references, focusable components need a `focus` state, schema versions). `node --test design-system/schema/tests.mjs` passed 10 tests and the catalog test passed 3. The current `components.json` validates only as the legacy catalog; it must be regenerated as a recipe set (audit gaps A01, A04 and A06) before publication. The December 13 integration rerun passed all ten schema checks, seven design-system tests and the local Storybook Pages suite. Published distribution compatibility remains unverified.
- **Foundations packaged (WDS-03, 2026-12-17):** `crates/acorn-web/design-system/build.mjs` reads production `assets/app.css` and the repository artwork without changing either, and writes `tokens/foundations.json` (38 tokens, 31 assets, two licenses), `tokens/tokens.css`, `themes/themes.json` (Dark default, Light, Retro, USWDS and Grid with four accent variants), unchanged asset copies under `assets/`, and license texts under `licenses/`. Token values are the custom properties of the exact top-level `.workspace` theme selectors; six experimental tokens (`--font-family`, `--font-size-base`, `--radius-control`, `--control-min-height`, `--focus-outline-width`, `--duration-hover`) name ordinary production properties. Syntax-theme selectors (`data-syntax-theme`) and theme-specific component rules are out of scope and stay in `app.css`. The schema validator and cross-document checks moved to `schema/validate.mjs`, which `schema/tests.mjs` and `build.mjs --check` share. Checks: `build.mjs --check` (schemas, semantic references, stale or extra outputs, CSS syntax, no remote URLs except SVG namespaces and the sprite DTD), `scripts/design-system-foundations.test.mjs` (byte-stable rebuild and Chromium parity: every token resolves identically under `app.css` and `tokens.css` in all five themes and four accents), 10 schema tests, Oxlint, Oxfmt and Stylelint. Not done in the cloud session: existing-theme screenshots and root/subpath Pages checks, because `tokens.css` is not yet loaded by any page. The token and theme IDs are frozen for WDS-04.
- **Recipes and consumers (WDS-04/05, 2026-12-17):** `components.json` is now a schema 1.0.0 recipe set: 20 component recipes (semantics, states, keyboard, responsive limits, token and asset IDs, behavior ownership, CSS/Dioxus source locators without line numbers) and 5 workflow patterns, each linked to its Storybook Docs ID. Patterns stay in `components.json` because the frozen `recipeSet` schema requires them there, so no separate `patterns.json` exists. `build.mjs --check` also validates the recipe set and `agent-manifest.json`, and fails when a cited selector or `fn` symbol disappears from source (closes audit gaps A01, A04, A06). The legacy catalog moved to `schema/fixtures/legacy-components.json` for the schema failure tests. `storybook/story.js` reads the new fields; `storybook/test.mjs` requires every story family except the Oakley playground to resolve to a recipe; the static catalog test reads recipe fields. `agent-manifest.json` and `AGENTS.md` give agent inputs, required behavior, optional effects and prohibited claims. Clean-room consumers: `examples/html/` (tokens plus its own token-only stylesheet; `consumer.test.mjs` checks package-only inputs, production workspace colors in all five themes, keyboard order, focus outline, form errors, pressed state, 390 px reflow and zero serious axe findings) and `examples/dioxus/` (standalone crate, `[workspace]` of its own, Dioxus 0.7.10 SSR, no ACORN dependency; `cargo test` passes 3, clippy `-D warnings` clean; rendered output had zero serious axe findings in all five themes). Graph and Terminal recipes do not exist yet; the manifest forbids inventing them. Visual comparison is token-level (computed workspace colors), not pixel screenshots. Rebuilt Storybook test passed 3; design-system Node suite passed 22.
- **Distributions built (WDS-06, 2026-12-17):** The owner chose OCI and a downloadable archive. `design-system/package.json` sets id `acorn-workspace-design-system` and version `0.1.0-candidate` (it matches `agent-manifest.json`). It has no dependencies, so no lockfile exists. `scripts/package.mjs` writes the following to `target/design-system/`, all from an export allowlist under `package/`: a deterministic gzip ustar archive with `dist-metadata.json` (version, schema versions and a SHA-256 for each file), an OCI image layout (artifact type `application/vnd.acorn.design-system.v1`, an empty config, the archive as its only layer, ref name = version) as a directory and as one `-oci.tar`, and `SHA256SUMS`. `scripts/check-package.mjs` rebuilds the outputs and requires them to be byte-identical. It also checks the forbidden paths (node_modules, target, tests, lockfiles, env files), metadata against archive checksums, asset digests against foundations, licenses, agent inputs, remote references and OCI digests and sizes. Finally it unpacks the archive into an empty temp directory and loads the HTML consumer from there with no failed or non-file requests. `--with-dioxus` adds `cargo test` on the unpacked Dioxus consumer. `make design-package` builds Storybook into `target/design-system-storybook` and includes it under `package/storybook/` (152 files, 2.6 MB gzip); `make design-package-check DIOXUS_CHECK=1` passed. A tampered `SHA256SUMS` failed the check. Nothing was uploaded: pushing to a registry or attaching to a release waits for explicit authorization (WDS-08). Signatures were not added; WDS-08 must decide signing (for example cosign or GPG) together with the registry.
- **Search field contract (2026-12-12):** every search, filter and find input uses the shared `SearchField` (`crates/acorn-web/src/search/ui.rs`) with the code editor Find toggles inside the input: Aa (match case), .* (regular expression) and underlined ab (whole word), backed by one `SearchOptions` value in `crates/acorn-web/src/search/mod.rs`. Toggles combine freely; a pressed toggle shows border and text in `--focus`. The editor replace row pairs one replace button with a `choice-bar` one/all slide, and its Replace input matches the Find input width. The editor toolbar Find button toggles the panel and reports it through `aria-pressed`; the panel has no close button, and Escape still closes it. The `search-fields` catalog family (`components.json`, `index.html`, `storybook/stories/search-fields.stories.js`) records default, pressed, compact, invalid-regex and editor find/replace specimens; a local isolated Storybook build passed `storybook/test.mjs` with 157 stories and the catalog test passed. The WDS-01 publication audit counts (151 stories, 19 families) describe the live site at audit time; WDS-04 must carry this family's state, ARIA and theme contract, and the published Storybook lags until the next Pages build.
- **Drift and compatibility gates (WDS-07, 2026-12-22, uncommitted):** `make design-check` runs `build.mjs --check` and the new `scripts/check-drift.mjs`; `web-check` (GitLab `build-web`), `web-pages-check` (GitHub Pages) and `design-package` run it. The drift script compares theme IDs in `app.css`, the catalog, Storybook and the HTML example with `themes.json`, catalog sections and stories with `components.json`, package versions, and every repository file here with the export allowlist. It then applies the `contract.md` version rules against `released.json`, which does not exist until a release is recorded, so the version rule has only been exercised by tests. `scripts/check-drift.test.mjs` proves each drift kind fails, checks stale generation and eleven version cases, and updates a temporary downstream page by replacing only the package. `web-test-pages` now runs `test:design-system`, which no Make target or CI job ran before. `dist-metadata.json` and the OCI manifest record the source commit. The two examples now show tabs, a drawer and a searchable Portfolio; the Dioxus version was driven by keyboard in Chromium from a temporary web build.
- **Release path (WDS-08, 2026-12-22, uncommitted):** the owner chose both the GitLab package registry and an OCI registry; the OCI image goes to the project's own container registry. `.gitlab/ci/design-system.yml` adds `build-design-system` (merge requests and `main`) and the manual `publish-design-system`, which runs `scripts/upload-design-system.sh`. The version is 0.1.0. In Docker, the build job's commands passed in its pinned Playwright image. In the CI Rust image, the publish script passed against a local authenticated registry and an HTTP stand-in for the package registry (`cargo xtask upload-artifact` was replaced by a shim): first publish, identical repeat, wrong password, conflicting version and prerelease version. Not verified: a GitLab pipeline, whether the project's container registry is enabled, and anonymous download. A tag was avoided because `$IS_VERSION_TAGGED` holds an expression as text, so any tag probably starts the ACORN release jobs. The owner chose signing (2026-12-22): the job signs the archive with the acornd Minisign key through `cargo xtask sign-design-system` and publishes the `.minisig`; the OCI image is not signed separately. Whether the protected signing variables reach jobs on `main` is not verified.
- **Viable now:** CSS/asset publication, static Storybook publication, component metadata, theme references, agent recipes, and downstream static consumption.
- **Viable with medium difficulty:** extract semantic tokens and a stable package build while preserving the current CSS cascade.
- **High difficulty:** produce framework-independent interactive components because Storybook specimens are reconstructed HTML rather than production Dioxus components.
- **Separate concern:** [MTH](modular-app-themes/index.md) owns automatic theme package discovery and near-pixel-perfect extraction of existing themes. This plan consumes MTH's stable theme registry; it does not duplicate that migration.
- **Most important drift risk:** current catalog theme lists and production code already contain duplicated knowledge. Publication must generate or verify all IDs, themes, assets, states, and links from one contract.

# Acceptance criteria

- A clean checkout builds one deterministic, versioned distribution containing CSS, JSON manifests, assets, component recipes, agent instructions, and Storybook.
- A dated published-app review compares <https://www.jasonwohlgemuth.com/acorn> and its `/acorn/design/` artifact with the current production routes, component inventory, theme list, assets, and Storybook source. Missing, stale, extra, and behavior-inapplicable published entries are recorded explicitly.
- Storybook source, metadata, stories, controls, Docs, interaction tests, accessibility findings, and Pages deployment are reviewed for completeness and currency. Static Storybook evidence never substitutes for the live Dioxus route or native behavior it does not execute.
- A vanilla HTML fixture and a small Dioxus fixture can reproduce representative workspace chrome, forms, cards, tables, tabs, a drawer and Portfolio without importing ACORN state. Graph and Terminal are outside the first release because they have no recipes.
- Every published component record names semantics, states, keyboard contract, responsive constraints, required tokens, assets, accessibility notes, source locator, and known nonportable behavior.
- Every public asset has a documented license and local path; the package has no runtime network dependency.
- The published agent manifest explicitly distinguishes recommended structure, required accessible behavior, optional visual effects, and prohibited claims or effects.
- Drift checks fail when production tokens, theme IDs, component inventory, Storybook stories, package exports, or assets diverge.
- Publication produces immutable version metadata, checksums, release notes, and a validated consumer install path.
- No private credentials, source files, session content, or generated production build paths enter the package.

# Dependencies

- MTH owns `theme.json`, token/source extraction, discovery, and existing-theme visual parity. This plan can publish the current explicit themes before MTH, but it must switch to MTH's generated registry without another consumer rewrite.
- MTH remains the acceptance owner for its visual/accessibility claims. USWDS theme evidence and its limits are in the [workspace guide](../../crates/acorn-web/README.md#browser-appearance-and-component-catalog).
- [Desktop Terminal](../features/desktop-terminal.md), [Discovery and Enrichment](../features/discovery-enrichment/index.md), and Ontology graph work add components/recipes to the system after their UX stabilizes; earlier packages must not pretend those surfaces exist.
- The [Desktop workspace plan](../features/acorn-browser-workspace/index.md) owns actual packaged web/Desktop behavior. Static publication does not close native acceptance.
- Public artifacts use the repository's dependency audit, license, provenance, and release/channel policies.

# Execution phases

## WDS-08 — Publish the first release and retire

- Status: blocked
- Budget: 5 active hours maximum
- Prerequisites: the release changes are merged to `main`; the owner starts the manual `publish-design-system` job
- Exact write set: `crates/acorn-web/design-system/released.json`, `.wiki/refactors/published-workspace-design-system.md`, `.wiki/refactors/index.md`, `.wiki/index.md`, `.wiki/plan-network.md`, `.wiki/parallel-execution.md`, and the GitLab package and container registries through that job
- Primary integration lock: workspace design-system release
- Outcome: Publish 0.1.0, record it with `check-drift.mjs --baseline <archive> --record`, and retire the plan. Version, changelog, consumer guide and release steps are in place outside `.wiki`.
- Focused validation: Download from both registries, checksum and source commit, HTML and Dioxus consumer builds from the download, Storybook on Pages, docs links, wiki validation, and diff check.
- Handoff: Delete this plan and its portfolio references.
