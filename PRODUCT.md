# Product

<!-- impeccable:product-schema 1 -->

## Platform

web

The Dioxus/WASM browser workspace (`crates/acorn-web`) is the primary visual surface. The Tauri desktop shell (`crates/acorn-desktop`) wraps the same workspace and adds native tools; its design language is still web.

## Users

- **Research communicators.** Staff who turn project records into fact sheets, status updates, and PDF/PowerPoint reports for leadership, sponsors, and the public. They work across many projects and care about accurate, presentable output.
- **Researchers and principal investigators.** Scientists who describe and maintain their own project's research activity data (RAD): what the work does, how it works, and how it relates to people, organizations, publications, funding, and other projects.

Developers, data stewards, and portfolio reviewers also use ACORN (the CLI, Rust crates, RPC/gRPC, MCP, CI). They are not the primary audience for visual surfaces.

## Product Purpose

ACORN (Accessible Content Optimization for Research Needs) makes the **project** the primary research object. It validates research activity data, adds linked-data context and persistent identifiers, and exports records as PDF, PowerPoint, CFF, Markdown, JSON, YAML, or ZON. Success means a project's purpose, evidence, participants, and outputs can be read in context by both people and software, and fact sheets and reports can be regenerated from the maintained source record at any time.

## Positioning

ACORN is file-first. Source records are portable, version-controlled files validated against an open JSON Schema, so they can be processed locally and stay readable if a hosted service goes away. Other tools hold one slice of a project (publications, people, approvals, budgets). ACORN links those slices with persistent identifiers (CURIEs, RAiDs, DOIs, ORCIDs) and makes the connections and gaps between projects visible.

## Operating Context

- **Surfaces governed by this record:** the browser workspace ("ACORN Research Intelligence"), the Tauri desktop shell, the mdBook documentation at https://acorn.ornl.gov/docs/, and the design-system catalog and Storybook (`crates/acorn-web/design-system/`).
- The workspace runs locally without a backend. It works with loaded RAD files, multiple repository buckets with source provenance, and organization locations on a Cesium globe.
- Typical workflows: author or check a record → format and migrate it → review diffs → analyze relationships (Graph, portfolio) → export fact sheets and reports (PDF/PPTX) → save to the workspace or a version-controlled bucket.
- Schema changes reach users through `acorn format` migrations and reviewed diffs. CI templates pin an ACORN version, so each bucket adopts updates explicitly.
- Developed at Oak Ridge National Laboratory (repository: https://code.ornl.gov/research-enablement/acorn).

## Capabilities and Constraints

- Ten browser operations (including Format, Review, Graph analysis, Content diff, Export) built on portable WASM; the browser bundle excludes `acorn-lib` and `acorn-host`.
- Desktop adds native file tools, model/integration setup, automation, a Bot page, and opt-in authenticated loopback RPC/gRPC servers.
- Oakley, the ACORN agent, appears as a corner chat avatar. Context review works in the browser; agent chat needs the Desktop companion.
- Input and output size limits, offline behavior, and explicit user review before any write are deliberate product constraints.
- Records may contain sensitive research data. Access control and the guidance in `SECURITY.md` apply.
- Terminology: RAD (Research Activity Data), ACRE, bucket, logbook, fact sheet, status update. RAD schema paths live under `acorn_schema::standard::rads`.
- AI use is disclosed at Level 4 (`VisidataMachineAssistanceLevel::Significant`). Humans keep review and decision authority.

## Brand Commitments

- **Name:** ACORN, with its expansion "Accessible Content Optimization for Research Needs." The product name for the workspace is "ACORN Research Intelligence."
- **Design system:** LEAF (Layouts and Elements for Accessible Frontends), the code name of the ACORN Workspace Design System in `crates/acorn-web/design-system/`. Its package ID is `acorn-workspace-design-system`.
- **Mascot/agent:** Oakley (`crates/acorn-web/design-system/oakley/`), including the Pixel Oakley variant.
- **Artwork:** the acorn and oak-leaf marks, banners, and app icons under `docs/src/_assets/themes/{dark,grid,light,uswds}/`, plus the ORNL oak-leaf globe pin.
- **Appearances users can select today:** System, Dark, Light, USWDS, Grid (with accents), and Retro. The USWDS appearance is "USWDS-informed" and must not claim official USWDS implementation or federal conformance.
- **Voice:** plain, precise, and evidence-bound. Docs state what has been verified and what is still pending, and avoid overclaiming.

## Evidence on Hand

- Motivation and research model: `docs/src/motivation.md` (with `docs/src/_assets/figures/acorn-research-ecosystem.svg` and `docs/src/_assets/figures/project_focus.png`).
- Built-in synthetic sample data ("Try Sample Data") and three validated RADS templates.
- 40 managed 3D models (`crates/acorn-web/assets/models/`).
- Component catalog (`design-system/components.json`) and component-parity screenshot tooling.
- **Not on hand:** user testimonials, adoption metrics, named customer deployments, or formal accessibility conformance results. Do not fabricate any of these.

## Product Principles

1. **The project is the unit.** Every surface should help a person understand one project in context, or how projects relate to each other.
2. **The file is the source of truth.** Surfaces read from and write to portable records with review and diffs, and never trap data in the UI.
3. **Show provenance and gaps honestly.** Make identifiers, sources, and missing information visible instead of hiding them behind polish.
4. **Review before write.** Changes to records are previewed, diffed, and explicitly confirmed.
5. **Works offline and locally first.** Network features are opt-in and respect offline mode.

## Accessibility & Inclusion

WCAG 2.2 AA and Section 508 are binding requirements across every appearance (System, Dark, Light, USWDS, Grid, Retro) and every governed surface. This covers text and control contrast, visible focus, full keyboard operation, reduced-motion support (already honored by animated theme effects and Oakley), 200% zoom, and narrow mobile widths. Passing automated checks does not establish conformance; manual assistive-technology review is a separate acceptance step.
