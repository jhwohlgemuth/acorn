# Migration plans

Currency reviewed 2026-12-01; scope, checks and blockers are in the [portfolio review](../index.md#portfolio-review). These entries describe remaining work.

## Implementation and design

- [Unify development toolchains with mise](mise-toolchain-integration.md) — Locked tool census and native/CI/Make migration remain; no mise inventory is checked in.
- [Replace Docker with Podman in the Makefile](podman-makefile.md) — Make still uses Docker/Buildx; Podman migration and platform/publication evidence remain; the plan is proposed (2026-12-23).

See the [dependency network](../plan-network.md) and [execution locks](../parallel-execution.md) before claiming a phase.
