# ACORN Workspace Design System publication contract

Status: frozen on 2026-12-12; amended on 2026-12-22, before any release, to drop Graph and Terminal from the first release and record the distribution formats. This contract defines the first publishable boundary; later releases may add artifacts within it but must not silently widen the runtime guarantee.

## Identity and maturity

- Logical package ID: `acorn-workspace-design-system`.
- Product name: **ACORN Workspace Design System**.
- Code name: **LEAF** (Layouts and Elements for Accessible Frontends). Use it in prose; it is not a package, schema or CSS identifier. The `leaf` asset is unrelated artwork.
- Initial maturity: pre-1.0. A published package still uses semantic versioning; `0.y.z` does not make breaking changes implicit.
- Source of truth: the reviewed files under `crates/acorn-web/design-system/` plus generated artifacts whose inputs and build command are named in the distribution manifest.
- Application relationship: the package is produced from ACORN Web/Desktop presentation assets, but it is versioned independently from the ACORN application.

The package is a presentation and recipe system. It is not an ACORN runtime, component framework, route library, or host SDK.

## Supported consumers

[`consumers.json`](consumers.json) is the machine-readable consumer matrix. The first release must prove these two consumers:

1. `vanilla-html-reference`: a static HTML fixture using only published CSS, assets, manifests, and recipes.
2. `dioxus-reference`: a small Dioxus fixture that uses published files without importing ACORN route, workspace, session, host, service, or signal types.

ACORN Web and Storybook are producer/conformance surfaces, not evidence that a downstream consumer can import private ACORN behavior. React, Tailwind, shadcn, Tauri commands, and runtime theme installation are neither required nor prohibited consumer technologies; they are simply unsupported by the first package.

## Public artifact boundary

The distribution contains only the following artifact families:

| Family | Public guarantee |
| --- | --- |
| Semantic CSS | Documented tokens, theme selectors, component selectors, responsive constraints, reduced-motion behavior, and forced-colors guidance. |
| Tokens and themes | Versioned machine-readable values and theme IDs. System preference is a consumer policy; distributable visual themes are explicit IDs. |
| Assets | Locally bundled, package-relative artwork, icons, and fonts selected by the manifest, with license and provenance records. |
| Component recipes | Static DOM, ARIA, state, keyboard, responsive, token, asset, and portability requirements. |
| Page/workflow recipes | Compositions of component recipes using synthetic data and no ACORN-private state. |
| Agent guidance | Machine-readable and prose constraints that separate required semantics, recommended structure, optional polish, and prohibited claims. |
| Storybook | A browsable rendering and inspection reference built from the same public recipes. Storybook internals are not a consumer API. |
| Release metadata | Package version, contract/schema versions, source revision, build identity, checksums, license notices, compatibility notes, and file allowlist. |

Package-relative references must work from a filesystem directory and from a non-root web base path. Public artifacts must have no runtime network dependency.

## Explicit exclusions

The first package does not expose or guarantee:

- `Route`, navigation history, URL query ownership, or ACORN page registration;
- workspace, session, bucket, selected-file, validation-result, or planning-portfolio state;
- Dioxus signals, context providers, hooks, event handlers, or application components;
- Tauri commands, native dialogs, filesystem authority, credentials, repository transport, WebMCP tools, services, or agent execution;
- editor, map, graph, carousel, dashboard, storage, or Oakley application bridges;
- application data, private source files, generated application build paths, or credentials;
- behavior inferred from copied Storybook HTML; or
- pixel identity with a live ACORN route unless a named visual acceptance artifact says so.

Recipes may describe these surfaces and identify their nonportable behavior. They must not claim to implement it.

## Compatibility policy

Package versions use `MAJOR.MINOR.PATCH` and declare the versions of every public JSON schema and this publication contract.

### Major

A major version is required after the first stable release for:

- removing or renaming a public token, theme, component, pattern, state, asset ID, or export;
- changing a token's type or semantic meaning incompatibly;
- changing required DOM, ARIA, keyboard, responsive, or reduced-motion behavior incompatibly;
- moving or removing a documented package-relative asset path without an alias;
- narrowing supported consumer or browser requirements; or
- turning previously static/optional behavior into a required runtime dependency.

Before 1.0, the same changes increment the minor version and must be called out as breaking in release metadata.

### Minor

A minor version may add tokens, themes, components, states, patterns, assets, optional effects, or consumer guidance. Intentional visible changes to default presentation are minor changes and require release notes plus updated visual evidence.

### Patch

A patch may correct documentation, provenance, metadata, or presentation defects without changing required semantics or public identifiers. A patch must not remove a supported state or change an accessibility contract.

Consumers may depend on schema major versions and package semver ranges. Drift checks compare IDs and semantics, not only file bytes.

`scripts/check-drift.mjs` applies these rules to the last release recorded in `released.json`. Removing or changing a public ID, selector, state, role, element, key or exported path is breaking, and so is a larger minimum size. Additions and changed token values need a minor version. Any other change to packaged content needs a patch. It cannot judge prose, so a reviewer must still decide whether reworded requirements are breaking.

## Distribution formats and channels

Every release produces one canonical static directory and one deterministic archive of that directory. Registry channels may wrap the same bytes:

- downloadable archive: required;
- static Storybook/Pages view: required;
- OCI artifact: built as an image layout whose only layer is the archive;
- npm package: not offered.

A wrapper must not add files outside the canonical allowlist or alter checksummed content. External publication requires explicit authorization. Local builds may produce an unpublished release candidate.

## Behavioral and accessibility guarantees

For every public component or pattern, the package must name:

- semantic role and accessible-name requirements;
- required states and state communication that is not color-only;
- keyboard behavior and focus ownership;
- responsive, zoom, forced-colors, and reduced-motion constraints;
- required tokens and assets;
- static behavior that a native browser control supplies;
- behavior that a consumer must implement; and
- ACORN-specific behavior that is intentionally nonportable.

Storybook interaction and axe results are supporting evidence only. They do not establish screen-reader announcements, Dioxus routing, native Desktop behavior, file access, map/editor behavior, or application state transitions.

## Security, privacy, and provenance guarantees

- Builds are deterministic for the same source revision, toolchain, and inputs.
- The distribution contains no credentials, workspace/session data, private repository data, telemetry, or executable agent authority.
- Examples use bounded synthetic data.
- Every distributed file is selected by an allowlist and covered by checksum metadata.
- Every third-party asset carries a local license/provenance record; trademarks identify their projects and imply no endorsement.
- CSS, JSON, HTML, Markdown, and assets are package data. No package script may contact a network service during consumer runtime.

## Consumer fixture acceptance

The HTML and Dioxus fixtures must reproduce representative workspace chrome, forms, cards, tables, tabs, a drawer and Portfolio. Graph and Terminal patterns are outside the first release because they have no recipes; an example must not invent them. The fixtures must:

- install or copy only the public distribution;
- run without ACORN application imports or network assets;
- preserve documented accessible names, keyboard behavior, and responsive constraints;
- identify mocked or omitted runtime behavior visibly; and
- pass the package's schema, asset, keyboard, accessibility, and clean-room build checks.

The Dioxus fixture proves framework consumption of published presentation and recipes. It does not establish a public Dioxus component crate. A later adapter requires an owned downstream consumer and a separate extraction plan.

## Contract authority

When artifacts disagree, the precedence order is:

1. the versioned schemas and release manifest;
2. this contract and the matching compatibility notes;
3. component and pattern records;
4. consumer examples;
5. Storybook and prose documentation.

The current catalog and Storybook predate this contract. Their known gaps are recorded in [`publication-audit.md`](publication-audit.md) and are not public guarantees unless this contract or a recipe states them.
