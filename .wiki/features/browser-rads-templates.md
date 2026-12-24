---
type: Plan
title: Browser RADS project templates and editor URL intake
description: Accept bundled RADS templates, URL loading and editor popouts in the packaged desktop frontend.
created: "2026-11-24"
updated: "2026-12-24"
difficulty: medium
impact: high
package: [acorn-web, acorn-desktop]
tags: [browser, desktop, rads, templates, editor, url-intake, os:macos, os:linux]
status: blocked
execution: phased
phase_budget_hours: 5
---

# Outcome

People can start a project from a bundled RADS template, load a file from a URL and save the project in the packaged macOS and Linux desktop app, as they already can in the browser. The implementation is complete; one packaged acceptance session remains.

# Current evidence

Checked on 2026-12-24 at `696277e8` plus uncommitted changes. An unpackaged Windows build of the shell was run; no macOS or Linux package was. Results are in [templates.md](../../crates/acorn-desktop/acceptance/templates.md).

- **Web behavior is implemented.** `crates/acorn-web/assets/templates/catalog.json` lists 19 starters in five groups, each in JSON and YAML. The shared picker searches, sorts, previews and creates them through worker validation. `crates/acorn-web/scripts/template-smoke.mjs`, part of `make web-test-pages`, covers the catalog, `?code`, `?template` and `?url` entry, draft protection, ZIP download and popout sync.
- **The Review popout has no template picker.** The smoke test asserts that. The popout follows the main window's editor instead.
- **Desktop project export has a native path.** Settings links to Export's **Workspace folder → Review snapshot files**, which saves the loaded files through `save_snapshot`. The browser keeps its ZIP download. On Windows the real dialog saved a starter whose files matched, and cancelling wrote nothing.
- **Desktop loads file URLs natively.** `fetch_file` reuses the bounded HTTPS capture behind `gather_remote`; `connect-src` is unchanged. Repository loading still uses a page fetch that the production policy should block. It is outside this plan and belongs with the DSH-01 content-selection check.
- **Desktop supports the editor popout.** The main window may open only app URLs that carry `acorn-editor`. The popout matches no native capability and saves through the main window.
- **Fixtures cover all three.** `crates/acorn-web/scripts/desktop-chat-smoke.mjs` runs them in Chromium and WebKit with simulated native calls.
- **Desktop has no way to open a link.** It has no address bar and registers no URL scheme.
- **Packages are out of date.** The [Linux evidence](../../crates/acorn-desktop/acceptance/linux.md) describes packages built on 2026-11-29. Native Save was also disabled in the recorded macOS session, in TextEdit as well as ACORN.

# Decisions

- **Desktop deep links are out of scope.** `?code`, `?template` and `?url` stay browser features, covered by the web smoke test. This plan adds no URL scheme or deep-link bridge.
- **Desktop exports a project as a folder.** Desktop reuses the reviewed snapshot save instead of adding a native ZIP command. The browser keeps its ZIP download.
- **Desktop fetches a URL natively.** The owner approved the plan on 2026-12-24 with the recommended native command, replacing the earlier rule against a native URL bridge.
- **Desktop supports the editor popout.** The owner chose this on 2026-12-24 over hiding the button.

# Acceptance criteria

In a package built from the current checkout, on macOS or Linux:

- the picker shows the same 19 starters as the web build, and each one creates offline with its expected activity count;
- replacing a workspace stays explicit in fresh, dirty and restored sessions;
- a public HTTPS file loads from the URL field, and a refused, oversized or offline load explains itself and leaves current content unchanged;
- the project saves to a new folder whose files match the workspace, and cancelling writes nothing;
- the picker, preview, URL field and save flow work by keyboard and screen reader;
- the editor popout opens in its own window, stays in sync, saves through the main window and closes with it.

# Related plans

- [DSH](acorn-browser-workspace/desktop-shell/index.md) accepts the shell (DSH-01) and native open and save (DSH-02).
- Serialize edits to shared `acorn-web` UI, scripts and styles with the Browser Workspace, ACK and FBQ owners.

# Execution phases

## TPL-06 — Accept templates and URL loading in the packaged desktop app

- Status: blocked
- Budget: 5 active hours maximum
- Prerequisites: accepted DSH-01 shell; accepted DSH-02 native save for the project-save row; a macOS or Linux host with a package built from the current checkout
- Exact write set: `crates/acorn-desktop/acceptance/templates.md`, `crates/acorn-web/README.md`, `.wiki/features/browser-rads-templates.md`
- Primary integration lock: browser and desktop template acceptance
- Outcome: Every acceptance criterion above has a recorded result from the packaged app, with its platform, build and evidence.
- Focused validation: `make web-check`; `make web-test-pages`; one packaged session covering each acceptance criterion, including manual keyboard and screen-reader review.
- Handoff: Keep the results in `crates/acorn-desktop/acceptance/templates.md` and retire this plan when every row passes. Open a bounded repair phase for any defect.
