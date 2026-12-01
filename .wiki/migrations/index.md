# Migration plans

Currency reviewed 2026-12-01; scope, checks and blockers are in the [portfolio review](../index.md#portfolio-review). These entries describe remaining work.

## Implementation and design

- [Unify development toolchains with mise](mise-toolchain-integration.md) — Locked tool census and native/CI/Make migration remain; no mise inventory is checked in.
- [Replace Docker with Podman in the Makefile](podman-makefile.md) — Make still uses Docker/Buildx; Podman migration and platform/publication evidence remain.

## Acceptance and deferred work

- [Needle 2 to Needle 3 upgrade](needle-3-upgrade.md) — Needle and Windows work deferred; historical Linux passes do not close the native Windows release row.

See the [dependency network](../plan-network.md) and [execution locks](../parallel-execution.md) before claiming a phase.
