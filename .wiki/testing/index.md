# Testing plans

Currency reviewed 2026-12-01; scope, checks and blockers are in the [portfolio review](../index.md#portfolio-review). These entries describe remaining work.

## Implementation and design

- [Speed up the local test and coverage loop](coverage-throughput.md) — COVT-01 done: coverage reuses instrumented builds; COVT-02..04 ready (profile trim first: full coverage overflows 60 GB disk).
- [Close high-value CLI coverage gaps](cli-coverage.md) — Named link/serve/SWHID/binary behavior matrix and shared test support remain; rebaseline coverage inventory.
- [Frontend static analysis and release minification](frontend-build-quality.md) — Compiler coverage and consistent release-asset minification/ownership remain after accepted lint gates.
- [Invariant tests and Lean proofs for portable algorithms](invariant-verification.md) — Additional codec/Big-O fuzzing and Lean proofs remain; diff laws wait for DIF-05/08.
- [Consolidate and verify portable PID algorithms](pid-verification.md) — PID characterization, Verus checksum/toolchain proofs and public Miri acceptance remain.
- [Automate visual regression tests for report PowerPoint decks](powerpoint-report-visual-regression.md) — Reviewed LibreOffice/native-Windows visual baselines and CI remain; OOXML tests alone are insufficient.
- [Evaluate ACORN WebMCP and MCP interoperability](webmcp-evaluations.md) — Independent eval trajectories, Inspector/conformance and opt-in live/plugin controls remain.

## Acceptance and deferred work

- [GitLab shell runner readiness](gitlab-shell-runner-readiness.md) — GSR-02 needs resumed Windows work and a successful tagged job; last retained final-status 403 is historical.

See the [dependency network](../plan-network.md) and [execution locks](../parallel-execution.md) before claiming a phase.
