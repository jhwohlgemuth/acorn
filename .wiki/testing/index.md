# Testing plans

Currency reviewed 2026-12-01; scope, checks and blockers are in the [portfolio review](../index.md#portfolio-review). These entries describe remaining work.

## Implementation and design

- [Close high-value CLI coverage gaps](cli-coverage.md) — Named link/serve/SWHID/binary behavior matrix and shared test support remain; rebaseline coverage inventory.
- [Frontend static analysis and release minification](frontend-build-quality.md) — Compiler coverage and consistent release-asset minification/ownership remain after accepted lint gates.
- [Move the browser smoke scripts to the Playwright test runner](browser-smoke-test-runner.md) — 37 standalone scripts become named tests; a baseline run is ready, then a pilot that waits for review.
- [Formal verification](formal-verification.md) — Epic coordinating the Lean (INV) and Verus/Miri (PID) proof plans below.
- [Invariant tests and Lean proofs for portable algorithms](invariant-verification.md) — Additional codec/Big-O fuzzing and Lean proofs remain.
- [Consolidate and verify portable PID algorithms](pid-verification.md) — PID characterization, Verus checksum/toolchain proofs and public Miri acceptance remain.
- [Automate visual regression tests for report PowerPoint decks](powerpoint-report-visual-regression.md) — Reviewed LibreOffice/native-Windows visual baselines and CI remain; OOXML tests alone are insufficient.
- [Evaluate ACORN WebMCP and MCP interoperability](webmcp-evaluations.md) — The native eleven-tool check runs in the Pages suite; the selection suite, Inspector, client conformance and an opt-in public-server check remain.

## Acceptance and deferred work

- [Accept accessibility across the workspace, themes and sponsor PDF](accessibility-acceptance.md) — Browser, macOS, Linux, Windows, theme and PDF checks collected from four plans; every phase waits for the work it checks.
- [GitLab shell runner readiness](gitlab-shell-runner-readiness.md) — GSR-02 needs resumed Windows work and a successful tagged job; last retained final-status 403 is historical.

See the [dependency network](../plan-network.md) and [execution locks](../parallel-execution.md) before claiming a phase.
