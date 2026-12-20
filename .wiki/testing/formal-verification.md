---
okf_version: "0.1"
type: Plan
title: Formal verification
code: E-FMV
description: Coordinate the machine-checked proof work for portable algorithms (Lean models and Verus executable cores) and the tooling they share.
created: "2026-12-19"
updated: "2026-12-19"
difficulty: high
impact: high
package: [workspace, acorn-core, acorn-pid-checksum, acorn-schema]
tags: [testing, verification, lean, verus, miri, proofs, portability]
status: planned
execution: coordination
---

# Outcome

Coordinates every plan that adds machine-checked proofs for ACORN code. The two current child plans use different provers for different kinds of claim: Lean proves mathematical models that SMT solvers handle poorly, and Verus proves executable Rust cores that production paths call. Neither replaces property tests, fixtures, or fuzz targets.

This Epic is complete when both child plans are retired: the Big-O dominance verdicts have an assumption-free Lean soundness proof connected to Rust by generated vectors, and the production PID checksum cores (and the `Rational` core) are Verus-verified with Miri over the public portable PID APIs.

# Child plans

- [Invariant tests and Lean proofs for portable algorithms](invariant-verification.md) — codec and Big-O parse fuzz targets, the pinned Lean toolchain, and Lean soundness proofs for Big-O verdicts linked to Rust through generated vectors.
- [Consolidate and verify portable PID algorithms](pid-verification.md) — the Verus toolchain and portable checksum crate, production-connected ORCID/ISNI, ISBN, ROR and ARK/NOID proofs, shared PID parsing helpers, the curated Miri target, and the `Rational` proof (PID-17).

No other plan currently claims formal proof work. [ZON codec hardening](../refactors/zon-codec-hardening.md) and [portable diff hardening](../refactors/acorn-diff-resource-and-api-hardening.md) add property, conformance and fuzz tests only; link them here only if they take on proofs.

# Current coordination

- **One Rust verifier.** Verus is the only Rust verifier; Creusot is not reintroduced. Lean models algorithms and never claims to have verified the Rust itself.
- **CI/build lock order.** PID-14 claims the CI/build lock first; INV-12 and INV-14 follow and serialize with PID-05 and PID-11.
- **Toolchains stay optional.** The Lean project and the Verus binary are pinned separately (Miri has its own toolchain pin) and are never required by `cargo build`, `cargo test`, or `make check-wasm`.
- **No trusted shortcuts.** Claimed results use no `sorry`, `admit`, new `axiom`, `assume`, `external_body`, or solver-disable flags. If INV-14 or PID-14 cannot build a trivial proof project in its phase, its dependent proof phases stop for replanning.
- **Shared property-test baseline.** PID-17's `Rational` proof uses the completed `Rational` property tests owned by invariant verification.
