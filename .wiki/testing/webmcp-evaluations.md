---
okf_version: "0.1"
type: Plan
title: Evaluate ACORN WebMCP and MCP interoperability
description: Run ACORN's WebMCP tools in a native browser on every Pages build, measure agent tool selection, and check its MCP server and client with independent tools.
created: "2026-11-07"
updated: "2026-12-23"
difficulty: medium
impact: medium
package: [acorn-wasm, acorn-web, acorn-lib, acorn-cli]
tags: [testing, webmcp, mcp, wasm, browser, agent-evaluation, interoperability]
status: ready
execution: phased
phase_budget_hours: 5
---

# Outcome

Maintainers learn from routine checks when a browser agent or another MCP implementation can no longer use ACORN's tools, and can measure whether a model picks the right tool.

Four signals stay separate, so a failure points at its owner:

| Signal | Question | Cadence | Phases |
| --- | --- | --- | --- |
| Native WebMCP | Do all eleven tools register and run through the browser's own `document.modelContext`? | Every Pages build | In place |
| Agent selection | Does a model choose the right tool and arguments from a plain request? | On demand, before releases | WME-01, WME-03 |
| MCP protocol | Do an independent client and an independent server agree with ACORN's? | Inspector on changes, conformance on releases | WME-08, WME-09, WME-10, WME-04 |
| Live endpoint | Can ACORN's client use a server that ACORN does not control? | On demand | WME-06 |

# Current evidence

Checked on 2026-12-23 against `7a80d9ec` plus the uncommitted tree. Package facts come from reading the published archives, which were not installed or run.

**ACORN's tools**

- [webmcp.js](../../crates/acorn-wasm/web/webmcp.js) registers eleven read-only tools. `acorn_parse_acre_metadata` joined on 2026-12-17 (`b42dab51`). Failures return `{ok: false, error: {code, message}}`; successes return `{ok: true, result}`.
- `make test-webmcp` checks the adapter against a fake model context. The staged demo's `?smoke=1` page checks native registration, schemas, annotations, execution, bounds, timing, Permissions Policy and cleanup, but only when someone opens it. Its last recorded pass (2026-12-06, Chrome 158) predates the eleventh tool.
- `make test-webmcp-workspace` checks the built workspace through a simulated context, then calls all eleven tools through native `document.modelContext` and requires the same results. It passed on 2026-12-23 in Chromium 158.0.8127.18 on Windows, against builds at `/` and `/acorn`. It failed as intended without the browser flag, with a renamed tool, with a failing tool, with a changed result and at the wrong base path.
- `make web-test-pages` includes that check, so the `acorn-web-pages` GitHub workflow runs it on `ubuntu-24.04` for every matching push to `main`. No Linux result exists yet; the first push that includes the check produces it.

**Native browser support**

- Playwright 1.65.0's bundled headless Chromium 158.0.8127.18, the version this repository locks, exposes `document.modelContext` with `--enable-features=WebMCP`. Without the flag there is no `modelContext`.
- This Chromium takes tool arguments as an object. Passing a JSON string raised a `TypeError`, unlike the Chrome 154 behavior that the demo README records.

**`webmcp-evals` 0.2.2** (Apache-2.0, labeled experimental)

- Its `smoke` command counts a call as failed only when the result has `success: false`, `isError: true`, or a string `error`. Its own check, run on ACORN's failure envelope, reported no failure. A suite in which every ACORN call failed would therefore exit 0.
- `smoke` writes no report files and starts Chrome only by installed channel, so it cannot use Playwright's Chromium.
- `browser` drives a model and exits 1 when a case fails. It supports Google, OpenAI, Anthropic and local Ollama models, writes JSON and HTML reports, and can express forbidden tools, call limits and cases that expect no call.

**ACORN's MCP server and client**

- `acorn serve mcp` speaks stdio only and lists nine tools under `--no-local-database`. It accepts protocol versions `2025-06-18` and `2025-11-25`, and answers a `2026-07-28` request with `2025-11-25`.
- [mcp.rs](../../crates/acorn-cli/tests/mcp.rs) and [mcp_client.rs](../../crates/acorn-cli/tests/mcp_client.rs) run the compiled binary. They cover initialization, JSON-RPC-only stdout, listing, one successful call, an unknown tool, allowlist denial and rejected arguments, but `acorn.version` is the only tool they call.
- The `acorn-lib` client tests use a synthetic HTTP server and cover bearer authentication, pagination, malformed catalogs, cancellation, timeouts, offline rejection and the output limit.

**MCP Inspector 2.20.0**

- It needs Node `^22.23.4 || ^24.22.1 || >=26.12.1`. The binary is `mcp-inspector`. In a stdio call, everything before `--` is the server command and everything after it is Inspector options.
- `--strict` exits 6 on an error-severity schema portability problem, and a tool error exits 5. `--method initialize` checks the connection alone.

**MCP conformance 0.2.0**

- The binary is `conformance`. It ships frozen requirement sets for `2025-11-25` and `2026-07-28`.
- The `2025-11-25` client set has 18 scenarios: 14 for OAuth, one for elicitation, and `initialize`, `tools_call` and `sse-retry`. ACORN's client supports static bearer tokens, not OAuth or elicitation, so three scenarios can apply.
- Server mode needs an HTTP URL and fixture tools, prompts and resources that ACORN does not provide.

**Public server**

- The [OpenAI Plugins quickstart](https://developers.openai.com/plugins/quickstart) still documents a public, no-authentication MCP server at `https://tinymcp.dev/api/moldy-aloof-zettabyte/mcp` with a read-only `roll_dice` tool. The page was read; the server was not called.

# Decisions

- **ACORN owns the native check.** It asserts `ok: true`, which `webmcp-evals smoke` cannot see, and needs no new dependency. `webmcp-evals` is used only for model-backed selection.
- **The native check runs on the built workspace**, in the existing Pages suite. The demo's `?smoke=1` page stays the manual check for branded Chrome.
- **Conformance runs named scenarios, not a requirement set.** `--requirements 2025-11-25` would need a baseline of 15 expected failures for features ACORN does not claim. Results never claim full MCP conformance.
- **Server conformance is out of scope.** It would need an HTTP server and test-only tools. Revisit it only if ACORN ships an HTTP MCP server for its own reasons.
- **The conformance client is the real binary.** A wrapper writes a temporary configuration for the scenario's URL and calls `acorn mcp`, so no separate example client can drift from the product.
- **Pin exact versions with committed lockfiles.** Upgrade deliberately, and rerun the affected check.
- **Model runs, public servers and credentials stay out of `make test` and required CI.** A model run is dated evidence for one model, browser and suite, not a compatibility guarantee.
- **No ChatGPT Work comparison.** The owner dropped it on 2026-12-23: it would test another vendor's client against another vendor's server, and needs a personal account.
- **Do not reword tools to please one model.** A repeatable selection failure can justify a separate adapter change.

# Acceptance criteria

- `make web-test-pages` runs all eleven tools through native `document.modelContext` in the built workspace at `/` and `/acorn`. It fails when a tool is missing, a call returns `ok: false`, or the browser has no native support.
- The selection suite covers every tool, every ambiguous pair below, and one request that should call no tool. One named model has a dated baseline of five runs per case, with every case matching its expected calls.
- `make test-mcp-inspector` initializes the built stdio server, passes the strict schema check, calls `acorn.version`, and exits nonzero for a connection, schema or tool error.
- `make test-mcp-conformance` runs the applicable client scenarios at `2025-11-25`. Any expected failure names one check and gives a reason.
- Every tool served over stdio has one accepted and one rejected call through the compiled binary.
- `make test-mcp-remote-smoke` lists and calls the public `roll_dice` tool through ACORN's client under its allowlist and bounds.
- Ordinary tests, offline runs and required CI contact no public MCP server or model provider.
- Developer documentation gives each signal's command, prerequisites, failure owner and upgrade steps.

# Risks

- **WebMCP is still changing.** Chromium already changed its argument format once. The native check follows the locked Playwright version, so a break appears in the change that upgrades Playwright.
- **`webmcp-evals` is experimental** and moved from 0.1.0 to 0.2.2 in six weeks. Only WME-03 depends on it.
- **The public server can change or disappear.** That blocks WME-06 only; do not loosen ACORN's policy to fit it.

# Related plans

- [Frontend build quality](frontend-build-quality.md) and [browser performance](../refactors/browser-performance.md) edit the same adapter, loader or Make targets; rerun `make test-webmcp-workspace` after either changes them.
- [CLI coverage](cli-coverage.md) may touch the same compiled-binary tests as WME-10 and WME-06.
- WME-04, WME-08 and WME-09 share the CI/build lock with every other `Makefile` owner. Claim it in the [execution locks](../parallel-execution.md) first.

# Execution phases

## WME-01 — Write the agent-selection suite

- Status: ready
- Budget: 4 active hours maximum
- Prerequisites: none
- Exact write set: `crates/acorn-wasm/examples/webmcp/evals.json` (new), `crates/acorn-wasm/web/webmcp.test.mjs`, `.wiki/testing/webmcp-evaluations.md`
- Primary integration lock: WebMCP evaluation data
- Outcome: A committed suite pairs plain-language requests with the expected tool and arguments for all eleven tools, and an adapter test keeps it in step with the registered schemas.
- Work: Write at least one direct case per tool, without naming tools in the request. Add a pair of cases for each likely confusion: discover or inspect an identifier; validate a research activity or another metadata standard; validate or assess FAIR; format or crosswalk; validate or parse ACRE; unified or JSON Patch diff. Add one request that needs no tool. Use matchers only where several arguments are correct.
- Focused validation: `make test-webmcp` fails when a case names an unknown tool, a registered tool has no case, or concrete arguments break the tool's schema. Prove each failure in a disposable copy.
- Handoff: Remove WME-01 and keep the suite with its test.

## WME-03 — Measure agent tool selection

- Status: planned
- Budget: 4 active hours maximum
- Prerequisites: WME-01; one owner-approved model, either local Ollama or a provider whose credential is in the operator's environment; an installed Chrome channel with WebMCP support.
- Exact write set: `tools/webmcp-evals/package.json` (new), `tools/webmcp-evals/package-lock.json` (new), `scripts/test-webmcp-evals.sh` (new), `Makefile`, `crates/acorn-wasm/examples/webmcp/README.md`, `.wiki/testing/webmcp-evaluations.md`
- Primary integration lock: WebMCP agent evaluation
- Outcome: `make test-webmcp-evals` runs the suite with an explicitly named model and produces a dated five-run baseline.
- Work: Pin `webmcp-evals`. Serve the staged demo on a free loopback port, run the `browser` command with JSON and HTML reports under `target/webmcp-evals/`, and stop only the server the script started. Require `WEBMCP_EVALS_MODEL`; read credentials from the environment and never print them. Request content reaches the chosen provider, so use only the committed synthetic cases.
- Focused validation: Missing model, credential, Chrome or staged demo each fail with a clear message. Read the JSON report for exact calls. Check that a tool failure in ACORN's envelope is not reported as a successful selection.
- Handoff: Remove WME-03. Record the date, model, Chrome, evaluator and suite revision with the result, and open a separate change for any repeatable selection defect.

## WME-08 — Check the stdio server with MCP Inspector

- Status: ready
- Budget: 3 active hours maximum
- Prerequisites: a Node version the pinned Inspector supports.
- Exact write set: `tools/mcp-testing/package.json` (new), `tools/mcp-testing/package-lock.json` (new), `scripts/test-mcp-inspector.sh` (new), `Makefile`, `.wiki/testing/webmcp-evaluations.md`
- Primary integration lock: CI/build
- Outcome: `make test-mcp-inspector` proves that an independent client can initialize ACORN's built stdio server, accept every tool schema, and call `acorn.version`.
- Work: Run three calls, each with `--connect-timeout` and `--format json`: `initialize`, `tools/list --strict`, and `tools/call`. The form is `mcp-inspector --cli target/debug/acorn --no-local-database serve mcp -- --method tools/list --strict --format json`. Point the Inspector's storage at `target/` so it does not write to the user's home folder.
- Focused validation: All three calls pass and stdout parses as JSON. An unknown tool exits 5, a missing binary exits nonzero, and an unsupported Node version fails with a clear message. No network connection is needed after `npm ci`.
- Handoff: Remove WME-08. Record the pinned version, negotiated protocol version, and any schema warnings. An error-severity schema finding becomes its own repair phase.

## WME-09 — Run the applicable client conformance scenarios

- Status: planned
- Budget: 4 active hours maximum
- Prerequisites: WME-08
- Exact write set: `tools/mcp-testing/package.json`, `tools/mcp-testing/package-lock.json`, `scripts/test-mcp-conformance.sh` (new), `tests/fixtures/mcp/conformance-expected-failures.yml` (new, only if required), `Makefile`, `.wiki/testing/webmcp-evaluations.md`
- Primary integration lock: CI/build
- Outcome: `make test-mcp-conformance` runs `initialize`, `tools_call` and `sse-retry` at `2025-11-25` against the real ACORN client, with results under `target/mcp-conformance/`.
- Work: The harness appends the server URL to its client command and names the scenario in `MCP_CONFORMANCE_SCENARIO`. The wrapper writes a temporary configuration that allowlists only the scenario's tool, then runs `acorn mcp list` or `acorn mcp call`.
- Focused validation: Inspect every `checks.json`, including `wire-schema-valid`. Force one failure to prove the gate. If the command-line client cannot exercise `sse-retry`, record why and drop that scenario instead of baselining it. Try `tools_call` once at `2026-07-28` and record the result without gating on it.
- Handoff: Remove WME-09. Keep the scenario list, the reason each other scenario does not apply, and any expected failure in developer documentation.

## WME-10 — Cover every served MCP tool through the binary

- Status: ready
- Budget: 4 active hours maximum
- Prerequisites: none
- Exact write set: `tests/fixtures/mcp/contracts.json` (new), `crates/acorn-cli/tests/mcp.rs`, `.wiki/testing/webmcp-evaluations.md`
- Primary integration lock: compiled MCP contract tests
- Outcome: The compiled stdio server answers one accepted and one rejected call for each tool it lists, driven by checked-in cases.
- Work: Compare the case list with `tools/list`, so a new tool without cases fails. Assert the few stable fields each caller relies on. Leave timeouts, cancellation, pagination, authentication and output limits to the `acorn-lib` client tests that already cover them.
- Focused validation: Run `cargo nextest run -p acorn-cli --test mcp --test mcp_client`. Remove one case and change one expected field to prove both failures. Fixtures hold no secrets, network URLs, machine paths or timestamps.
- Handoff: Remove WME-10 and keep the cases with their test.

## WME-04 — Run the MCP checks in CI

- Status: planned
- Budget: 3 active hours maximum
- Prerequisites: WME-08 and WME-09
- Exact write set: `.gitlab-ci.yml`, `Makefile`, `.wiki/testing/webmcp-evaluations.md`, `.wiki/parallel-execution.md`
- Primary integration lock: CI/build
- Outcome: CI runs the Inspector check when MCP code changes and the conformance scenarios on release paths, keeping JSON results when they fail.
- Work: Reuse an ACORN binary that an earlier job already built, and an image whose Node version the Inspector supports. Native WebMCP needs no job here, because the Pages workflow runs it. Contract cases already run with the Rust tests.
- Focused validation: Two consecutive candidate jobs pass. A disposable Inspector failure and a disposable conformance failure each fail their own job and keep their results. An unrelated change skips both.
- Handoff: Remove WME-04 and record the job links and tool versions.

## WME-06 — Call a public MCP server with ACORN's client

- Status: ready
- Budget: 3 active hours maximum
- Prerequisites: the public endpoint still offers `roll_dice` without authentication; network access is allowed for the live run.
- Exact write set: `tests/fixtures/mcp/tinymcp-public.json` (new), `crates/acorn-cli/tests/mcp_remote.rs` (new), `Makefile`, `.wiki/testing/webmcp-evaluations.md`
- Primary integration lock: outbound MCP client integration tests
- Outcome: `make test-mcp-remote-smoke` runs an ignored test that lists the public server's allowlisted tool, calls `roll_dice` with `sides: 20`, and accepts one integer from 1 through 20.
- Work: The fixture holds only the HTTPS URL and one `roll_dice` entry with the `network-read` effect, a timeout and an output limit. It names no token variable.
- Focused validation: Run the target twice. Offline mode rejects the endpoint before connecting, and `make test` does not run the test. An unavailable server, missing tool or changed result shape each gives a distinct message.
- Handoff: Remove WME-06. Record the date and observed tool schema with the fixture.

## WME-05 — Document the checks and retire the plan

- Status: planned
- Budget: 4 active hours maximum
- Prerequisites: WME-01, WME-03, WME-04, WME-06, WME-08, WME-09, and WME-10
- Exact write set: `docs/src/learn/developer.md`, `crates/acorn-wasm/examples/webmcp/README.md`, `.wiki/testing/webmcp-evaluations.md` (delete after acceptance), `.wiki/testing/index.md`, `.wiki/index.md`, `.wiki/plan-network.md`, `.wiki/parallel-execution.md`
- Primary integration lock: developer test documentation
- Outcome: Developer documentation explains the four signals, and the finished plan leaves the wiki.
- Work: For each signal, give the command, prerequisites, report location, failure owner and upgrade steps. Keep the pinned versions, applicable scenario list and dated baselines.
- Focused validation: Confirm that the Pages workflow has passed the native WebMCP check on Linux. Run every target this plan added, `make test-webmcp`, `make build-wasm`, `make lint`, `make test`, `make check-wasm`, the book build and wiki validation.
- Handoff: Delete this plan and its index, network and lock entries.
