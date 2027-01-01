---
type: Plan
title: "Accept accessibility across the workspace, themes and sponsor PDF"
description: "Record observed accessibility results for the browser workspace, the macOS, Linux and Windows desktop apps, every theme and the sponsor PDF report."
created: "2026-12-31"
updated: "2026-12-31"
difficulty: high
impact: high
package: [acorn-web, acorn-desktop, acorn-cli]
tags: [testing, acceptance, accessibility, screen-reader, keyboard, themes, pdf, os:macos, os:linux, os:windows]
status: planned
execution: phased
phase_budget_hours: 5
---

# Outcome

People who use a keyboard, a screen reader, zoom, high contrast or reduced motion can complete the supported work in the browser workspace and the desktop apps, and can read the sponsor PDF. Each result is observed on a named build and host, and anything not checked is listed as unverified.

# Current evidence

Collected on 2026-12-31 at `6c1c21285` from the owning plans, the workspace and desktop guides and the acceptance records. No accessibility check was run for this review.

- **No acceptance record shows a screen-reader run.** The [dashboard limits](../../crates/acorn-web/README.md#dashboard-acceptance) and the [template record](../../crates/acorn-desktop/acceptance/templates.md) say none was used. The owner waived it for the USWDS theme on 2026-12-23 and for Oakley chat on 2026-12-25.
- **Keyboard checks are partial.** Headless Chromium 158 passed a live-map keyboard review under USWDS, and the smoke scripts cover focus return and some forced-colors and reduced-motion cases. Most were not repeated in other engines or a packaged app.
- **Automated rule checks reach only the design system.** Its HTML consumer test uses axe, and Storybook loads the accessibility add-on. No workspace smoke script runs axe on the application's own routes.
- **Oakley has one known defect.** Proposals repeated across turns share a name, so their Accept buttons cannot be told apart.
- **Native checks are narrow.** An unsigned Windows package passed [keyboard-only use of Oakley](../../crates/acorn-desktop/acceptance/assistant.md), and an unpackaged Windows build passed some template steps. The [Linux record](../../crates/acorn-desktop/acceptance/linux.md) lists accessibility as open, and the `macos.md` and `windows.md` records that these phases write do not exist yet.
- **The sponsor PDF has no accessibility record.** Its headings, reading order, text alternatives and contrast are unaudited.

# Decisions

- **One plan owns accessibility acceptance.** At the owner's request on 2026-12-31, phases whose main outcome is accessibility moved here. They keep their IDs, so existing references still name the right phase.
- **BWA-05 was split.** It combined three platforms, documentation and final gates in one five-hour phase. BWA-05 now covers the browser, BWA-05A macOS and BWA-05B Linux. Its documentation and final gates became BWA-06 in the [browser acceptance plan](../features/acorn-browser-workspace/browser-acceptance/index.md).
- **Accessibility checks inside feature phases stay there.** A new page or control must be accessible when it lands, so its own phase keeps that check. [Checks that stay with their feature](#checks-that-stay-with-their-feature) lists them.
- **Defects become repair phases.** A defect outside a phase's write set gets its own bounded repair phase here. An unchecked row is never recorded as a pass.

## Phase sources

| Phase | Moved from | Waits for |
| --- | --- | --- |
| BWA-05, BWA-05A, BWA-05B | [Accept browser, Skill and hosted workspace behavior](../features/acorn-browser-workspace/browser-acceptance/index.md) | The browser matrix, then each desktop bundle |
| DWN-03 | [Accept and publish the Windows desktop app](../features/acorn-browser-workspace/windows-desktop/index.md) | The Windows bundle |
| MTH-09A | [Modular web and desktop themes](../refactors/modular-app-themes/index.md) | The Retro repairs |
| HIL-06 | [Make monthly sponsor highlights easier to interpret and reuse](../features/sponsor-highlights-clarity.md) | The rendered project and portfolio pages |

# Shared check matrix

The workspace phases use these rows. Report failures with the [worksheet check IDs](../features/acorn-browser-workspace/acceptance-reference.md): 4.6 covers the map and project lists, and 10.6 covers the final review.

| Area | What is observed |
| --- | --- |
| Keyboard | Routes, forms, editor, results, folder tree, Portfolio, geospatial table, CZML picker, status and clear, drawer, tour, copy and download work without a pointer |
| Focus | Visible focus, focus return, the skip link and heading focus |
| Semantics | Roles, accessible names and headings |
| Announcements | Status and results are spoken by an observable screen reader |
| Display | 200% zoom, reduced motion, contrast and no state shown by color alone |

# Acceptance criteria

- Every row of the matrix has a dated result for the browser, macOS, Linux and Windows, or is listed as unverified with the reason.
- Each result names the build, operating system, browser or webview, and assistive technology with its version.
- Settings controls in every theme pass their keyboard, contrast, forced-colors, reduced-motion, zoom and narrow-width checks.
- The sample sponsor PDF has repeatable results for tagged headings, reading order, text alternatives and contrast.
- Every defect found is repaired or has a bounded repair phase.

# Risks

| Risk | Impact | Mitigation |
| --- | --- | --- |
| Every phase waits for work in another plan, so results arrive late. | High | Each phase names only the work it needs, and each platform can finish alone. |
| The browser matrix is larger than one window. | Medium | Split the remaining rows into a new phase with its own ID instead of shortening the checks. |
| UI changes after acceptance make a result out of date. | Medium | Record the revision, and repeat the affected rows when a route or control changes. |

# Checks that stay with their feature

| Phase | Plan | Check |
| --- | --- | --- |
| TPL-06 | [Browser RADS project templates](../features/browser-rads-templates.md) | Keyboard and screen-reader review of the picker, preview, URL field and save |
| MTH-10, MTH-11, MTH-11A | [Modular web and desktop themes](../refactors/modular-app-themes/index.md) | Keyboard and zoom in each packaged app, plus Windows contrast themes |
| CAP-01, CAP-03, CAP-07 | [Automated image caption enrichment](../features/automated-caption-enrichment.md) | Alternative text kept separate from the visible caption |
| TER-05 | [ACORN Terminal page in Desktop](../features/desktop-terminal.md) | Keyboard, focus and announced output |
| VMS-06 | [Visual media similarity](../features/visual-media-similarity.md) | Keyboard and reduced motion |
| RDO-19, RDO-20, RDO-24 | [RADS v1 reasoning](../features/rads-ontology-reasoning.md) | Accessible table, keyboard selection and reduced motion |
| ORN-06 | [Ontology-aligned knowledge concepts](../features/knowledge-graph-concepts.md) | List that matches the graph |
| SPD-13 | [SharePoint JSONL download](../features/sharepoint-jsonl-download/index.md) | Accessible fallbacks for the sign-in panel |
| VAL-08 | [Readable validation messages](../features/validation-message-clarity.md) | Keyboard use of the problem controls |

Accessibility work for the Power Apps intake is deferred by the owner. The [approval release](../features/powerapps-jsonl-intake/approval-release/index.md) records that, and this plan does not reopen it.

# Related plans

- [Browser Workspace](../features/acorn-browser-workspace/index.md) needs BWA-05, BWA-05A, BWA-05B and DWN-03 before it is complete.
- [macOS and Linux desktop releases](../features/acorn-browser-workspace/desktop-release/index.md) supplies the bundles for BWA-05A and BWA-05B.
- [Research Activity Index](../features/acorn-browser-workspace/research-index/index.md) leaves its keyboard and semantic checks to BWA-05.

# Execution phases

## BWA-05 — Accept browser accessibility

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: BWA-03 and DRP-01; accepted Home/chrome and manual-tool/folder/WebMCP matrices; an observable screen reader
- Exact write set: `crates/acorn-web/scripts/pages-smoke.mjs`, `crates/acorn-web/scripts/parity-smoke.mjs`, `crates/acorn-web/scripts/cross-engine-smoke.mjs`, `crates/acorn-web/README.md`, `.wiki/testing/accessibility-acceptance.md`
- Primary integration lock: browser accessibility acceptance
- Outcome: Every matrix row has a dated browser result at desktop, phone portrait and phone landscape sizes, including the Research Activity Index controls.
- Focused validation: The full matrix on the built release, by keyboard only and with a screen reader; automated accessibility checks on every route; exact browser, operating-system and screen-reader versions, fixture, outcome and unavailable rows recorded in the browser README.
- Handoff: Remove BWA-05 and give the row list to BWA-05A and BWA-05B. It stays open until its matrix passes.

## BWA-05A — Accept macOS desktop accessibility

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: BWA-05 and DRP-03; the retained macOS bundle on its native host with an observable screen reader
- Exact write set: `crates/acorn-desktop/acceptance/macos.md`, `crates/acorn-desktop/README.md`, `.wiki/testing/accessibility-acceptance.md`
- Primary integration lock: macOS desktop accessibility acceptance
- Outcome: The applicable keyboard, zoom, focus, announcement and semantic rows have observed results in the packaged macOS app.
- Focused validation: The applicable rows under the system WebKit webview; exact macOS, WebKit and screen-reader versions, fixture, outcome and unavailable rows recorded. Browser evidence is not reused.
- Handoff: Remove BWA-05A and report the result to BWA-06.

## BWA-05B — Accept Linux desktop accessibility

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: BWA-05 and DRP-04; the retained Linux bundle on its native host with an observable screen reader
- Exact write set: `crates/acorn-desktop/acceptance/linux.md`, `crates/acorn-desktop/README.md`, `.wiki/testing/accessibility-acceptance.md`
- Primary integration lock: Linux desktop accessibility acceptance
- Outcome: The applicable keyboard, zoom, focus, announcement and semantic rows have observed results in the packaged Linux app.
- Focused validation: The applicable rows under WebKitGTK; exact distribution, WebKitGTK and screen-reader versions, fixture, outcome and unavailable rows recorded. Browser and macOS evidence is not reused.
- Handoff: Remove BWA-05B and report the result to BWA-06.

## DWN-03 — Accept Windows desktop accessibility

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: DWN-02; authorized Windows/WebView2 host and observable Windows screen reader
- Exact write set: `crates/acorn-desktop/acceptance/windows.md`, `crates/acorn-desktop/README.md`, `.wiki/testing/accessibility-acceptance.md`
- Primary integration lock: Windows desktop accessibility acceptance
- Outcome: Keyboard routes, forms, editor, results, folder tree, Portfolio, map and CZML, native dialogs, focus return, semantics, announcements, 200% zoom, reduced motion, contrast and no color-only state have observed results in the packaged Windows app.
- Focused validation: Exact Windows, WebView2 and screen-reader versions, fixtures and observed results against the packaged application; unavailable rows stay unverified.
- Handoff: Keep the evidence, remove DWN-03 after its matrix passes and record it for the [Browser Workspace](../features/acorn-browser-workspace/index.md) Epic.

## MTH-09A — Check themes under accessibility conditions

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: MTH-08B
- Exact write set: `crates/acorn-web/scripts/theme-conditions-smoke.mjs`, `crates/acorn-web/scripts/fixtures/theme-visual/results/conditions.json`
- Primary integration lock: Theme browser acceptance
- Outcome: Settings controls in every appearance stay usable by keyboard and under contrast, forced-colors, reduced-motion, zoom and narrow-width conditions.
- Focused validation: The new smoke test in Chromium, Firefox and WebKit at 320, 390, 768 and 1280 px and at 200% zoom; an unavailable condition is recorded as pending.
- Handoff: Remove MTH-09A, which MTH-12 waits for. A failure becomes a new bounded repair phase.

## HIL-06 — Audit sponsor PDF accessibility

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: HIL-04 and HIL-05
- Exact write set: `docs/src/cli-reference/commands/report.md`, `tests/fixtures/report/README.md`
- Primary integration lock: report validation evidence
- Outcome: Record repeatable checks for tagged headings, reading order, text alternatives and contrast on the generated sample PDF.
- Focused validation: Inspect generated PDF structure and reading sequence with an accessibility checker and a screen reader or equivalent accessibility-tree inspection; keep the findings reproducible.
- Handoff: Preserve pass evidence, or create a bounded repair phase with its own exact write set. HIL-18 waits for this result.
