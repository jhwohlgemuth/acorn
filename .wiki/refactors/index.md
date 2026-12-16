# Refactor plans

Currency reviewed 2026-12-01; scope, checks and blockers are in the [portfolio review](../index.md#portfolio-review). These entries describe remaining work.

## Implementation and design

- [Extract ACRE into the portable acorn-acre crate](acorn-acre-crate.md) — Owner's top priority. Crate, release wiring, type inventory, job vocabulary and bucket/folder values landed 2026-12-16; ACR-05 moves model, registry, runner and daemon values next; then attribute-by-attribute extraction, optional RON, service validation and the eleventh WebMCP tool.
- [Use Maud for generated reports and document markup](maud-rendering/index.md) — Qualify one release, replace report HTML and CLI Percy composition, and migrate ASPECT SVG with escaping, XML and PDF parity; retain Dioxus and runtime templates.
- [Browser workspace runtime performance](browser-performance.md) — BWP-03 needs paired release measurements only. Observer, ROR, build and cache work remain.
- [Centralize Rust subprocess construction through cmd! and args!](command-macro-convergence.md) — Prepared macro forms and direct process/argv migrations remain; rebaseline call-site inventory.
- [Complete structured research-activity enrichment](core/research-activity-enrichment-integration.md) — Typed contributor/date/funding merge policy and provider/consumer integration remain.
- [Harden container creation on remote Docker hosts](core/remote-create-container-targets.md) — Whole-attempt runner/GPU/container preflight and rollback remain; desktop bot staging is a narrower accepted contract.
- [Bound and extend portable diff operations](acorn-diff-resource-and-api-hardening.md) — Typed resource/output limits and richer diff/patch APIs remain; existing tests do not prove missing limits.
- [Complete the shared API client contract](api/shared-client-contract.md) — Provider inventory/shared client contract and bounded migrations remain.
- [Establish the CLI composition boundary](core/cli-composition-boundary.md) — Parser/startup/request/dispatch/exit composition remains coupled; desktop DTOs do not close it.
- [Resolve workspace dependency audit findings](workspace-dependency-audit.md) — triaged 2026-12-13: 57 unignored entries; AUD-03 (stale ignores) ready; AUD-02 (compatible lockfile updates, 35 entries) ready; major upgrades follow.
- [Modular web and desktop themes with complete Retro settings coverage](modular-app-themes/index.md) — Rebaseline current production, extract all five appearances into generated packages, and preserve route/control visuals across browser and native hosts.
- [Publish the ACORN workspace design system](published-workspace-design-system.md) — The schemas are frozen. WDS-03 can package production-derived tokens, themes, assets, component/pattern recipes, Storybook and agent guidance for downstream apps.
- [Review and harden the ZON codec](zon-codec-hardening.md) — Grammar/escaping consolidation, conformance/property tests and measured parser decisions remain.
- [Coordinate incremental builds and reload development](blaze-development-pilot/index.md) — Isolated Blaze qualification/measurements and daemon/function reload pilots remain; Cargo stays authoritative.
- [Isolate GitLab CI test and reporting runners](ci-runner-pools.md) — RUN-01 needs runner administration and capacity; config/token/build-volume isolation unverified.

## Coordination

- [Split ACORN along layered crate boundaries](crate-boundary-architecture.md) — Coordinates unfinished package boundaries; web/desktop crates already exist.

See the [dependency network](../plan-network.md) and [execution locks](../parallel-execution.md) before claiming a phase.
