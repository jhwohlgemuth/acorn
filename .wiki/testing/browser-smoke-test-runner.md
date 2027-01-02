---
okf_version: "0.1"
type: Plan
title: Move the browser smoke scripts to the Playwright test runner
description: Replace 38 standalone browser smoke programs with specs that run under Playwright's test runner, without losing a check.
created: "2027-01-01"
updated: "2027-01-01"
difficulty: high
impact: medium
package: [acorn-web]
tags: [testing, browser, playwright, smoke, ci]
status: waiting-on-validation
execution: phased
phase_budget_hours: 5
---

# Outcome

Maintainers run the browser checks as named tests: one command runs one test, each browser is a project, and a failure leaves a screenshot, with a trace on request. Every check that the 38 scripts made at the start is still made, in the same browsers and at the same base paths, through the same Make targets.

# Current evidence

Measured on 2027-01-01 at `1afa7fa73`, on Windows 11 with Playwright 1.65.0. That commit added a script, `oakley-fixes`, so 38 are in scope.

- Five scripts are specs: `buckets`, `graph-sources`, `mermaid`, `site` and `syntax`. `crates/acorn-web/scripts/` still holds 36 `*-smoke.mjs` programs: 33 to port and the three that stay.
- `crates/acorn-web/package.json` pins `playwright` 1.65.0, whose `playwright/test` export and `playwright test` command are installed. `acorn-web` has `publish = false`, so no published crate is affected.
- Before the first port, Make ran 23 of the 38 scripts, an npm script ran `model-viewer`, and 14 ran only by hand.
- `.github/workflows/acorn-web-pages.yml` runs `make web-pages-check` with only the Chromium headless shell installed. `.gitlab-ci.yml` runs `make site-test` with the same shell. Neither has run with the specs yet.

## Baseline

PWT-01 ran every script on unchanged code, against builds for `/acorn` and `/`. 32 of 38 passed. Every script that Make runs is among them. The [inventory](#inventory) has each duration.

Table: Scripts that fail on unchanged code. Each failed at the same step twice. A port must reach that step, and must not hide the failure.

| Script | Stops at | What happens |
| --- | --- | --- |
| `indexeddb` | line 44 | Settings has no button named **Delete all data** |
| `parity` | line 1273 | the details drawer, opened from an organization on the map page, stays open after Escape. The scopes `index` and `components` pass. |
| `planning-closeout` | line 50 | no `.planning-plans li` appears |
| `results-filter` | line 73 | the result count is visible before filtering, and the script expects it hidden |
| `retro` | line 73 | the second choice of the first `.choice-bar` is not visible, so it can't be clicked |
| `workspace-storage` | line 32 | the sidebar never shows `4 activities · 20 files` |

The causes were not looked into. All six run only by hand, so the scripts may have fallen behind the app. `parity` may instead show a defect in the drawer.

`parity` and `editor` also failed when a compiler and a local model had used up the memory, and passed those steps alone. Run few things beside these checks.

## What the brief did not say

These findings change the work. Each is assigned to a phase below.

- **Another program starts a smoke script.** `scripts/component-parity.mjs` runs `parity-smoke.mjs` with an output folder, a base path and `ACORN_PARITY_SCOPE=components`, then reads eight pictures and `checks.json` from that folder. PWT-13 changes it to start the runner.
- **A `node --test` file requires `parity-smoke.mjs` to exist.** `design-system-catalog.test.mjs` checks the path, and `design-system/index.html` links to it. Design-system tests are otherwise out of scope, but this path must change with the script.
- **Seven scripts use `assistant-service.mjs`, not five.** `oakley-fixes` starts the service, and `desktop-chat` calls `renderDesktopAsk`, so it needs the `acorn` binary too.
- **There is a third executable override.** `PROJECT_MAP_WEBKIT` works like `ACORN_WEBKIT_PATH`, for `project-map` only.
- **`project-map` skips a browser that does not start.** It passes if any one browser ran. Under the runner a missing browser fails its project. This is stricter than today and intended.
- **Two scripts serve Desktop's content security policy.** `desktop-chat` and `desktop-assistant` send the policy from `tauri.conf.json` with every response. A shared server without that header would stop testing it.
- **Some servers hide base-path mistakes.** At least ten scripts, including `buckets`, `graph-sources`, `page-settings` and `local-files`, also serve a file requested without the base path. Others answer 404. Both behaviors are kept during the port.
- **Some scripts take inputs besides the folder and base path.** See [Inputs](#inputs).
- **`model-collection` is mainly a picture generator.** It rewrites the renders and contact sheets in `assets/models/previews/`, where 344 files are tracked in Git, and its `--contacts-only` mode loads no model. See [Open decision](#open-decision).

## How the runner behaves

Seen with the pinned version on Windows, in Git Bash.

- A file argument is a pattern matched against the whole path. `graph` also runs `graph-sources`, and `assistant.spec` also runs `desktop-assistant.spec`. `browser/assistant.spec` runs one file.
- An argument that starts with `/` is rewritten by Git Bash and then matches nothing.
- **A name that matches no file is ignored when another name matches.** The run passes, so a misspelled spec in the Makefile would silently remove a check.
- A failed `node:assert` inside `test.step()` shows the step name, the assertion's message and the source line.
- Failure screenshots and traces work for pages from `browser.newPage()`, even when the test closes them in `finally`. A browser that the test launches itself leaves a trace but no screenshot once it is closed in `finally`.
- A failure saves a picture of every page that the test opened, also of those it closed. `site` leaves 29.

# Scope

In scope: the 38 scripts in the [inventory](#inventory), the Make targets that call them, and current instructions that name them.

These stay standalone programs: `workspace-scale` (a benchmark with its own options), `map-budget` (a performance budget with a GPU mode) and `dev-smoke` (needs a running development server and edits source files).

Out of scope: other `node --test` files, Storybook tests, `tests/webmcp-workspace.mjs`, application code, and dated evidence in READMEs, acceptance records and the wiki. An application bug that a check exposes is reported, not fixed here, and the check is not weakened.

# Decisions

## Rules for every port

1. Keep every assertion, its message, its engines and its base paths. Do not add engines during a port.
2. `retries` is 0. Add no fixed sleep, skip or longer timeout to get a pass. An intermittent failure is a race to fix.
3. Port first and restructure later. Start with one `test()` per script and put its stages in `test.step()`. Split only where a stage does not depend on earlier state.
4. Keep selectors and `node:assert` calls in the first port. Use `expect()` only where its automatic waiting replaces a hand-written wait.
5. Keep Make target names and their `WEB_PUBLIC` and `WEB_BASE_PATH` inputs.
6. Search the repository for a script's name, then delete it in the commit that adds its passing replacement. Update current instructions and active plans that name it in the same commit.
7. Add no dependency. `@playwright/test` and Cypress are not needed.
8. Commit each phase separately. Do not push or open a pull request unless the owner asks.
9. Once PWT-02 is accepted, write new browser checks as specs, not as new `*-smoke.mjs` scripts.

## Layout and configuration

- `crates/acorn-web/playwright.config.mjs`, specs in `crates/acorn-web/tests/browser/*.spec.mjs`, and fixtures and the shared server in `tests/browser/support/`. Specs stay inside `crates/acorn-web` so that `playwright` resolves.
- Shared `*-checks.mjs` helpers, `assistant-service.mjs`, `source-name.mjs`, `deck-inspect.mjs` and `model-viewer.mjs` stay in `scripts/` and are imported.
- `workers: 1`, `retries: 0`, `forbidOnly` in CI, artifacts under the repository's `target/`, and screenshots only on failure. Traces are off, because they added 24% to the run time of the pilot, over the limit of 15%. The README documents `--trace on`.
- Projects are `chromium`, `firefox` and `webkit`. Each lists the specs that support it, as in the inventory.
- **A project lists what a spec supports; a Make target lists what it runs.** A target names both its projects and its specs, so scripts that Make does not run today are not added to a target by accident.
- Specs are named `browser/<name>.spec` in the Makefile, with no leading `/`, and run through its `WEB_SPECS` function. That first runs `tests/browser/support/check-names.mjs`, which fails unless every name matches exactly one file that the project lists.
- Keep the global `use` small, because it also applies to `browser.newContext()`. Launch flags go in the spec that needs them, through `test.use({ browserFlags })`, which keeps the project's own launch options: SwiftShader for `parity` and `template`, and `--disable-features=OverlayScrollbar` for `syntax`.
- The runner has no default action timeout and stops a whole test after 30 seconds. Carry over each script's `setDefaultTimeout`, use 30 seconds where a script relied on the library default, and set each whole-test timeout from the measured baseline.

The [browser README](../../crates/acorn-web/README.md#browser-specs) has the command for one spec, the inputs and where a failure leaves its files. Extend it when a port adds an input.

## Inputs

- `ACORN_WEB_PUBLIC` (default `target/dx/acorn-web/release/web/public`) and `ACORN_WEB_BASE_PATH` (default empty) replace the positional arguments. One function treats empty and `/` alike, and `/acorn` and `/acorn/` alike. The Makefile sets both and adds `MSYS2_ENV_CONV_EXCL` for the base path, as `storybook-test` does. A value that Git Bash rewrote is refused with the way to keep it.
- A build works at one base path only. When the built `index.html` uses a different one, the server fixture stops with a message that names both.
- `site` reads `ACORN_SITE`, which Make sets from `SITE`. `deck` gets a folder input of its own for `target/decks`.
- `--project` replaces `ACORN_BROWSER_ENGINE` and `ACORN_WEB_ENGINE` for ported specs. `workspace-storage-browser.test.mjs` and `design-system-oakley.test.mjs` are not ported and keep them.
- `ACORN_CHROMIUM_PATH` and `ACORN_WEBKIT_PATH` apply to their whole project. `PROJECT_MAP_WEBKIT` keeps working for `project-map`.
- Other optional variables keep their names: the `ACORN_ASSISTANT_*` live settings, `ACORN_UI_SCREENSHOT_DIR`, `LOCAL_FILES_SHOTS`, `DIAGRAM_SHOTS`, `DIAGRAM_OUTPUT`, `PORTFOLIO_SHOTS`, `ACORN_PARITY_SCOPE`, `ACORN_REVIEW_CSS`, `ACORN_DASHBOARD_GEOMETRY`, `PROJECT_MAP_GPU` and `ACORN_ACCEPT_DEFERRED_NEEDLE`.
- Output folders keep their default locations. `parity` also gets an output variable, because `component-parity.mjs` sets that folder. `graph` and `models` take an optional picture path and `drone-image` can test a running server; each gets a variable in its port.

## Shared server

One worker-scoped fixture serves on `127.0.0.1` at a random port and closes its open connections on teardown. Every variant keeps the protection against paths outside the served folder. Each behavior is a responder in `tests/browser/support/server.mjs`. A and E exist, and a phase adds another only when a spec needs it.

Table: What each server does today. The inventory refers to these letters.

| Letter | A missing file gets | Scripts that differ within the group |
| --- | --- | --- |
| A | `index.html` with status 200 | `editor-app`, `tab-sync`, `presentation`, `template` and `assistant` answer 404 outside the base path. `assistant` also records such requests. |
| B | `index.html` with status 404 | `pages` sends `404.html`, and delays the WebMCP and Pikchr files by 750 ms to expose races. `project-map` can break its index on request and adds an organization to one file. |
| C | 200 for a path without an extension, 404 for one with | `retro` only. |
| D | As A, with Desktop's content security policy on every response | `desktop-chat` and `desktop-assistant`. |
| E | A plain 404, and a redirect from a folder to its `/` address | `site` only. |
| F | The script's own page or files | `editor`, `czml`, `landmark` and `models`. `bot` adds an event stream with its own origin, beside an A server. |
| – | No server of its own | `deck`, `mermaid` and `syntax` load files directly. `model-viewer` and `model-collection` use `model-viewer.mjs`. |

## Behavior to preserve

- Fail on `pageerror` only where the script does so now. Keep each script's request blocking and its list of expected failures.
- Multi-window tests open their pages in one context, or storage and window sync do not connect.
- `cross-engine` keeps `launchPersistentContext` for its dashboard checks, through the runner's `playwright` fixture. It has to take its own failure screenshot.
- `deck` opens files from disk with the network off, and `presentation` opens its downloaded decks offline.
- `editor`, `graph`, `czml`, `workspace-storage`, `presentation` and `project-map` use Chromium's DevTools protocol.
- `assistant`'s live mode stays opt-in and never runs by default or in CI.
- Paths resolve from `import.meta.url` or one repository-root constant, not from the current folder.

## Open decision

`model-collection` is in scope, so PWT-03 ports it with variables for its folder, category and contact-sheet mode. Recommendation: keep it as a fourth standalone program instead. It is an authoring tool that writes into the source tree, and `model-viewer` and `models` already check loading. The owner can decide at the review after PWT-02.

# Inventory

Engines are C (Chromium), F (Firefox) and W (WebKit); parentheses mark engines that a script accepts but does not run by default. "Asserts" counts `assert` calls in the source, not checks made in a run, and leaves out shared helpers.

Baseline is the time of one run with one to three scripts at once. A star marks a run beside a compiler, which a quiet run should beat. Several browsers in one cell ran one after another, except in `deck`, which runs them together.

| Phase | Script | Lines | Asserts | Engines | Server | Run by | Baseline |
| --- | --- | ---: | ---: | --- | --- | --- | --- |
| ported | `buckets` | 435 | 70 | C | A | `web-test-pages` | 15 s |
| ported | `graph-sources` | 180 | 24 | C | A | `web-test-pages` | 5 s |
| ported | `mermaid` | 79 | 9 | C (F W) | – | `web-test-pages` | 1 s |
| ported | `site` | 79 | 4 | C | E | `site-test` | 8 s |
| ported | `syntax` | 97 | 12 | C | – | `web-test-pages` | 3 s |
| PWT-03 | `drone-image` | 256 | 31 | C | A | by hand | 9 s |
| PWT-03 | `indexeddb` | 50 | 3 | C | B | by hand | fails |
| PWT-03 | `landmark` | 80 | 7 | C | F | by hand | 68 s* |
| PWT-03 | `model-collection` | 66 | 3 | C | – | by hand | 41 s (`drone`) |
| PWT-03 | `model-viewer` | 186 | 60 | C | – | npm `test:models-viewer` | 117 s* |
| PWT-03 | `models` | 86 | 5 | C | F | by hand | 24 s* |
| PWT-03 | `planning-closeout` | 72 | 8 | C | A | by hand | fails |
| PWT-03 | `results-filter` | 134 | 36 | C | B | by hand | fails |
| PWT-04 | `editor` | 580 | 168 | C | F | `web-test-pages` | 9 s |
| PWT-04 | `editor-app` | 344 | 99 | C | A | `web-test-pages` | 23 s |
| PWT-04 | `template` | 297 | 40 | C | A | `web-test-pages` | 20 s |
| PWT-05 | `graph` | 737 | 240 | C | B | `web-test-pages` | 17 s |
| PWT-05 | `czml` | 281 | 32 | C | F | by hand | 230 s* |
| PWT-05 | `workspace-storage` | 378 | 58 | C | B | by hand | fails |
| PWT-06 | `page-settings` | 440 | 62 | C F W | A | `web-test-pages` (C), `web-test-engines` (F W) | C 19 s, F 24 s, W 38 s |
| PWT-06 | `repository-feedback` | 106 | 8 | C W | A | `web-test-pages` (C), `web-test-engines` (W) | C 5 s, W 8 s |
| PWT-06 | `local-files` | 349 | 29 | C W | A | `web-test-pages` (C), `web-test-engines` (W) | C 26 s, W 38 s |
| PWT-06 | `project-map` | 220 | 18 | C F W | B | by hand | 45 s |
| PWT-07 | `bot` | 118 | 19 | C W | A F | `desktop-bot-test` | C 6 s, W 8 s |
| PWT-07 | `assistant` | 395 | 37 | C W | A | by hand | 37 s |
| PWT-07 | `desktop-assistant` | 252 | 32 | C W | D | `desktop-ui-test` | C 8 s, W 13 s |
| PWT-07 | `oakley-browser` | 362 | 75 | C W | A | by hand | 120 s |
| PWT-08 | `tab-sync` | 509 | 87 | C (F W) | A | `web-test-pages` | 24 s |
| PWT-08 | `oakley-fixes` | 367 | 29 | C W | A | `desktop-ui-test` | 45 s |
| PWT-08 | `oakley-window` | 261 | 24 | C W | A | `desktop-ui-test` | 36 s |
| PWT-08 | `oakley-actions` | 778 | 79 | C W | A | `desktop-ui-test` | 105 s |
| PWT-09 | `desktop-chat` | 1,050 | 202 | C W | D | `desktop-ui-test` | C 39 s, W 79 s |
| PWT-09 | `retro` | 122 | 21 | C F W | C | by hand | fails |
| PWT-10 | `presentation` | 699 | 97 | C (F W) | A | `web-test-pages` | 30 s |
| PWT-10 | `deck` | 500 | 72 | C F W | – | `deck-test` | 163 s |
| PWT-11 | `cross-engine` | 318 | 29 | F W | B | `web-test-engines` | F 70 s, W 86 s |
| PWT-11 | `pages` | 1,934 | 441 | C (F W) | B | `web-test-pages` | 175 s |
| PWT-13 | `parity` | 2,194 | 468 | C | B | by hand, and `component-parity.mjs` | fails; `index` 18 s, `components` 38 s |

`bot`, `indexeddb`, `planning-closeout`, `results-filter`, `retro` and `workspace-storage` take no base path, so they need a build made for `/`. `desktop-ui-test` passes none either.

# Checks for every port

Each phase that ports scripts runs all of these. Its "Focused validation" lists only what is added.

1. Run the old script and the new spec on the same build, engines and base path. Run the spec alone.
2. Compare the assertions with the original, and explain each one removed or combined.
3. Break one expectation in each new spec, confirm a useful failure, and restore it.
4. Confirm that no server, browser or assistant process remains after a pass and after a failure.
5. Run the pinned Oxlint and Oxfmt on changed files, then `make web-lint` once at the end.
6. Run the changed Make targets, then `MSYS2_ARG_CONV_EXCL="WEB_BASE_PATH=" make web-test-pages WEB_BASE_PATH=/acorn`. Never run `web-pages-check` or `web-stop`, which stop the owner's servers.

While fixing a failure, rerun only that spec. Name any check that could not run. After each phase, report what was ported, what ran and its result, the run time against the baseline, and open problems.

# Acceptance criteria

- All 38 scripts are replaced and deleted, and the three exceptions still run. If the owner takes the recommendation on `model-collection`, these numbers are 37 and four.
- Every original assertion is present, or its removal is explained in a phase report.
- The existing Make targets pass with the same engines and base paths as the baseline, apart from the failures in the [baseline](#baseline).
- No dependency was added, and no current instruction or active plan names a deleted script.

# Risks

- **A port could look complete and check less.** The runner ignores unknown spec names, and fixtures can hide a missing header or status. The name check, the server table and check 2 guard against this.
- **Other plans edit the same scripts.** The related plans below have phases that name them. One holder of the browser smoke suite lock at a time avoids conflicting edits.
- **The baseline can go stale.** `main` keeps moving, so check 1 runs the old script again just before its port.
- **Two base paths share one output folder.** A build for `/` replaces the one for `/acorn`. Copy the first to `target/` before building the second.
- **A running `make web-dev` locks the map's packages.** `make web-pages` then fails in its `npm ci` step. Ask the owner to stop the server; do not stop it.
- **Some suites may get slower.** `deck` runs its three browsers at the same time today, and one worker runs them in turn. Report the difference.

# Related plans

- [Frontend static analysis and release minification](frontend-build-quality.md): FBQ-06 edits `pages` and `parity`, and FBQ-05 edits the Makefile and the Pages workflow.
- [Accept accessibility across the workspace, themes and sponsor PDF](accessibility-acceptance.md) and [Accept browser, Skill and hosted workspace behavior](../features/acorn-browser-workspace/browser-acceptance/index.md): their phases edit `pages`, `parity` and `cross-engine`.
- [Modular web and desktop themes with complete Retro settings coverage](../refactors/modular-app-themes/index.md): runs `retro` and `desktop-chat`, and plans new smoke scripts that should be specs.
- [RADS v1 reasoning across docs, CLI and the workspace graph](../features/rads-ontology-reasoning.md): runs `graph` and `graph-sources`.
- [Make validation messages readable and forgiving](../features/validation-message-clarity.md): edits `results-filter` and `workspace-storage`.
- [Accept the Research Activity Index and multiple buckets](../features/acorn-browser-workspace/research-index/index.md): edits `parity` and `workspace-storage`.
- [Accept and publish macOS and Linux desktop releases](../features/acorn-browser-workspace/desktop-release/index.md) and [Accept and publish the Windows desktop app](../features/acorn-browser-workspace/windows-desktop/index.md): edit `parity`.
- [Browser workspace runtime performance](../refactors/browser-performance.md): edits `pages`.
- Assistants for other apps (AOA, retired 2027-01-01): its [client smoke](../../crates/acorn-assistant/client/browser-smoke.mjs) belongs to another crate and stays there.
- [Browser RADS project templates and editor URL intake](../features/browser-rads-templates.md) and [Create RevealJS presentations from projects, plans and Epics](../features/revealjs-presentations.md): name `template`, `desktop-chat` and `presentation` as evidence.
- [Evaluate ACORN WebMCP and MCP interoperability](webmcp-evaluations.md): its native check also runs in `web-test-pages` and is not ported.

# Execution phases

## PWT-02 — Set up the runner and port five pilot scripts

- Status: waiting-on-validation
- Budget: 5 active hours maximum
- Prerequisites: none
- Exact write set: `crates/acorn-web/playwright.config.mjs`, `crates/acorn-web/tests/browser/`, `Makefile`, `crates/acorn-web/README.md`
- Primary integration lock: browser smoke suite
- Outcome: The owner accepts the runner, or names what to change, before more scripts are ported.
- Focused validation: The owner reviews the five specs, the configuration, the shared server and a failure's output. Run one after another on the same builds, the five scripts took 28 s, the specs 28 s, and the specs with traces 35 s. Every assertion is unchanged.
- Handoff: Record the answer to the [open decision](#open-decision) and any design change. One proposal: picture only the pages that are open when a test fails. PWT-03 then becomes ready.

## PWT-03 — Port the simple Chromium checks

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: PWT-02; the owner's review of the pilot
- Exact write set: `crates/acorn-web/tests/browser/{drone-image,indexeddb,landmark,model-collection,model-viewer,models,planning-closeout,results-filter}.spec.mjs` (new), `crates/acorn-web/scripts/{drone-image-smoke,indexeddb-smoke,landmark-smoke,model-collection-smoke,model-viewer-smoke,models-smoke,planning-closeout-smoke,results-filter-smoke}.mjs` (deleted), `crates/acorn-web/tests/browser/support/`, `crates/acorn-web/playwright.config.mjs`, `crates/acorn-web/package.json`, the `models-smoke.mjs` entry in `Cargo.toml`, `crates/acorn-web/README.md`, `crates/acorn-web/assets/models/README.md`, `.wiki/features/validation-message-clarity.md`
- Primary integration lock: browser smoke suite
- Outcome: Eight small scripts that Make does not run are specs, and `npm run test:models-viewer` still works.
- Focused validation: `npm --prefix crates/acorn-web run test:models-viewer`. Run `indexeddb`, `planning-closeout` and `results-filter` on the build for `/`. Confirm that `indexeddb` reaches the same point as its baseline.
- Handoff: Record each result against the baseline. PWT-04 becomes ready.

## PWT-04 — Port the editor and template checks

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: PWT-03
- Exact write set: `crates/acorn-web/tests/browser/{editor,editor-app,template}.spec.mjs` (new), `crates/acorn-web/scripts/{editor-smoke,editor-app-smoke,template-smoke}.mjs` (deleted), `crates/acorn-web/tests/browser/support/`, `crates/acorn-web/playwright.config.mjs`, `Makefile`, `crates/acorn-web/README.md`, `.wiki/features/browser-rads-templates.md`
- Primary integration lock: browser smoke suite
- Outcome: The editor and template checks are specs in `web-test-pages`.
- Focused validation: Confirm that `editor` still sends raw touch events and that `template` still runs with SwiftShader.
- Handoff: Record each result against the baseline. PWT-05 becomes ready.

## PWT-05 — Port the graph, CZML and workspace storage checks

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: PWT-04
- Exact write set: `crates/acorn-web/tests/browser/{graph,czml,workspace-storage}.spec.mjs` (new), `crates/acorn-web/scripts/{graph-smoke,czml-smoke,workspace-storage-smoke}.mjs` (deleted), `crates/acorn-web/tests/browser/support/`, `crates/acorn-web/playwright.config.mjs`, `Makefile`, `crates/acorn-web/README.md`, `.wiki/features/rads-ontology-reasoning.md`, `.wiki/features/validation-message-clarity.md`, `.wiki/features/acorn-browser-workspace/research-index/index.md`
- Primary integration lock: browser smoke suite
- Outcome: The graph checks run as a spec in `web-test-pages`, and the CZML and storage checks run as specs by hand.
- Focused validation: Confirm that memory measurements still run, that `czml` covers both base paths, and that `workspace-storage` reaches the same point as its baseline.
- Handoff: Record each result against the baseline. PWT-06 becomes ready.

## PWT-06 — Port the one-window checks for several browsers

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: PWT-05
- Exact write set: `crates/acorn-web/tests/browser/{page-settings,repository-feedback,local-files,project-map}.spec.mjs` (new), `crates/acorn-web/scripts/{page-settings-smoke,repository-feedback-smoke,local-files-smoke,project-map-smoke}.mjs` (deleted), `crates/acorn-web/tests/browser/support/`, `crates/acorn-web/playwright.config.mjs`, `Makefile`, `crates/acorn-web/README.md`, `crates/acorn-web/STORAGE.md`
- Primary integration lock: browser smoke suite
- Outcome: Settings, feedback, local file and project map checks are specs with the same browsers per Make target as today.
- Focused validation: `MSYS2_ARG_CONV_EXCL="WEB_BASE_PATH=" make web-test-engines WEB_BASE_PATH=/acorn`. Confirm that `project-map` fails when a browser is missing, and that `PROJECT_MAP_WEBKIT` still works.
- Handoff: Record results per browser. PWT-07 becomes ready.

## PWT-07 — Port the bot and assistant service checks

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: PWT-06
- Exact write set: `crates/acorn-web/tests/browser/{bot,assistant,desktop-assistant,oakley-browser}.spec.mjs` (new), `crates/acorn-web/scripts/{bot-smoke,assistant-smoke,desktop-assistant-smoke,oakley-browser-smoke}.mjs` (deleted), `crates/acorn-web/tests/browser/support/`, `crates/acorn-web/playwright.config.mjs`, `Makefile`, `crates/acorn-web/README.md`, `crates/acorn-web/assistant/README.md`
- Primary integration lock: browser smoke suite
- Outcome: The checks that start the bot fixture or the real assistant service are specs in Chromium and WebKit.
- Focused validation: `cargo build --bin acorn`, `make desktop-bot-test` and `make desktop-ui-test`, with a build for `/`. Confirm that Desktop's content security policy is sent, that the live mode is off by default, and that a failed test stops the service.
- Handoff: Record results per browser. PWT-08 becomes ready.

## PWT-08 — Port the window sync and Oakley checks

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: PWT-07
- Exact write set: `crates/acorn-web/tests/browser/{tab-sync,oakley-fixes,oakley-window,oakley-actions}.spec.mjs` (new), `crates/acorn-web/scripts/{tab-sync-smoke,oakley-fixes-smoke,oakley-window-smoke,oakley-actions-smoke}.mjs` (deleted), `crates/acorn-web/tests/browser/support/`, `crates/acorn-web/playwright.config.mjs`, `Makefile`, `crates/acorn-web/README.md`, `crates/acorn-web/assistant/README.md`
- Primary integration lock: browser smoke suite
- Outcome: Checks that use several windows at once are specs whose windows share one context, and Oakley's fixes in the editors are checked by a spec.
- Focused validation: `make desktop-ui-test` with a build for `/`. Break one sync expectation and confirm that the failure shows each open window.
- Handoff: Record results per browser. PWT-09 becomes ready.

## PWT-09 — Port the Desktop chat and Retro checks

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: PWT-08
- Exact write set: `crates/acorn-web/tests/browser/{desktop-chat,retro}.spec.mjs` (new), `crates/acorn-web/scripts/{desktop-chat-smoke,retro-smoke}.mjs` (deleted), `crates/acorn-web/tests/browser/support/`, `crates/acorn-web/playwright.config.mjs`, `Makefile`, `crates/acorn-web/README.md`, `.wiki/features/browser-rads-templates.md`, `.wiki/refactors/modular-app-themes/index.md`
- Primary integration lock: browser smoke suite
- Outcome: The Desktop chat and Retro theme checks are specs, and `desktop-ui-test` starts no standalone smoke script.
- Focused validation: `make desktop-ui-test` with a build for `/`, and `retro` in all three browsers. Run the wiki validator, because the themes plan links to `retro-smoke.mjs`.
- Handoff: Record results per browser. PWT-10 becomes ready.

## PWT-10 — Port the presentation and deck checks

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: PWT-09
- Exact write set: `crates/acorn-web/tests/browser/{presentation,deck}.spec.mjs` (new), `crates/acorn-web/scripts/{presentation-smoke,deck-smoke}.mjs` (deleted), `crates/acorn-web/tests/browser/support/`, `crates/acorn-web/playwright.config.mjs`, `Makefile`, `crates/acorn-web/README.md`, a comment in `crates/acorn-export/examples/render_deck.rs`, `.wiki/features/revealjs-presentations.md`
- Primary integration lock: browser smoke suite
- Outcome: Presentation and deck checks are specs that still open their decks with the network off.
- Focused validation: `make deck-test` in all three browsers, with its run time compared. Confirm that a deck which requests a network file fails.
- Handoff: Record results per browser. PWT-11 becomes ready.

## PWT-11 — Port the Pages and cross-engine suites

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: PWT-10
- Exact write set: `crates/acorn-web/tests/browser/{cross-engine,pages}.spec.mjs` (new), `crates/acorn-web/scripts/{cross-engine-smoke,pages-smoke}.mjs` (deleted), `crates/acorn-web/tests/browser/support/`, `crates/acorn-web/playwright.config.mjs`, `Makefile`, `crates/acorn-web/README.md`, `.wiki/features/acorn-browser-workspace/browser-acceptance/index.md`, `.wiki/testing/accessibility-acceptance.md`, `.wiki/testing/frontend-build-quality.md`, `.wiki/refactors/browser-performance.md`, `.wiki/parallel-execution.md`
- Primary integration lock: browser smoke suite
- Outcome: Each suite is one test with named steps, and `web-test-pages` and `web-test-engines` start no standalone smoke script.
- Focused validation: `MSYS2_ARG_CONV_EXCL="WEB_BASE_PATH=" make web-test-engines WEB_BASE_PATH=/acorn`. Confirm that the 750 ms delays, the `404.html` check and the persistent profile are kept, and that a `cross-engine` failure leaves a screenshot.
- Handoff: List the stages that depend on earlier state, for PWT-12.

## PWT-12 — Split the Pages and cross-engine suites by feature

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: PWT-11
- Exact write set: `crates/acorn-web/tests/browser/{cross-engine,pages}.spec.mjs`, `crates/acorn-web/tests/browser/pages/` (new), `crates/acorn-web/tests/browser/support/`, `crates/acorn-web/playwright.config.mjs`, `Makefile`, `crates/acorn-web/README.md`
- Primary integration lock: browser smoke suite
- Outcome: Each feature is a named test that sets up its own state and passes alone.
- Focused validation: Run every new test alone and then together. Compare the assertions with PWT-11's specs and report the change in run time.
- Handoff: Record the final test list. PWT-13 becomes ready.

## PWT-13 — Port the parity suite

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: PWT-12
- Exact write set: `crates/acorn-web/tests/browser/parity.spec.mjs` (new), `crates/acorn-web/scripts/parity-smoke.mjs` (deleted), `crates/acorn-web/scripts/component-parity.mjs`, the script's path in `crates/acorn-web/scripts/design-system-catalog.test.mjs`, `crates/acorn-web/tests/browser/support/`, `crates/acorn-web/playwright.config.mjs`, `crates/acorn-web/README.md`, `crates/acorn-web/design-system/{README.md,index.html}`, `crates/acorn-web/design-system/storybook/README.md`, `.wiki/features/acorn-browser-workspace/{browser-acceptance,desktop-release,research-index,windows-desktop}/index.md`, `.wiki/testing/{accessibility-acceptance,frontend-build-quality}.md`
- Primary integration lock: browser smoke suite
- Outcome: The parity suite is one test with named steps, and `component-parity.mjs` starts it through the runner.
- Focused validation: Run it with no scope, `ACORN_PARITY_SCOPE=index` and `ACORN_PARITY_SCOPE=components`. Run `component-parity.mjs` before and after and compare the two manifests. Run `make design-check` and `npm --prefix crates/acorn-web run test:design-system`.
- Handoff: Confirm that it reaches the same point as its baseline. List the stages that depend on earlier state, for PWT-14.

## PWT-14 — Split the parity suite by feature

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: PWT-13
- Exact write set: `crates/acorn-web/tests/browser/parity.spec.mjs`, `crates/acorn-web/tests/browser/parity/` (new), `crates/acorn-web/tests/browser/support/`, `crates/acorn-web/playwright.config.mjs`, `crates/acorn-web/scripts/component-parity.mjs`, `crates/acorn-web/README.md`
- Primary integration lock: browser smoke suite
- Outcome: Each parity feature is a named test that sets up its own state and passes alone.
- Focused validation: Run every new test alone and then together. Compare the assertions with PWT-13's spec, and run `component-parity.mjs` again.
- Handoff: Record the final test list. PWT-15 becomes ready.

## PWT-15 — Finish the Make targets, CI and instructions

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: PWT-14
- Exact write set: `Makefile`, `.github/workflows/acorn-web-pages.yml`, `crates/acorn-web/playwright.config.mjs`, `AGENTS.md`, `crates/acorn-web/README.md`, `crates/acorn-web/STORAGE.md`, `crates/acorn-web/assistant/README.md`, `crates/acorn-web/assets/models/README.md`, `.wiki/refactors/modular-app-themes/index.md`, `.wiki/testing/accessibility-acceptance.md`; this plan and its index, network and lane entries for retirement
- Primary integration lock: CI/build
- Outcome: Each Make target starts the runner as few times as practical, CI keeps failure artifacts, and current instructions describe only the specs.
- Focused validation: List the tests that each Make target runs, compare them with the inventory, and confirm that none runs twice in one browser. Run every changed target. Try two workers, with the performance and memory checks alone; keep two only if that is faster and passes three runs in a row. Search for the name of each deleted script.
- Handoff: The Pages workflow uploads the screenshots when browser tests fail; its first hosted run is observed after the owner pushes. Planned theme scripts become specs in their plans. Retire this plan once the acceptance criteria hold.
