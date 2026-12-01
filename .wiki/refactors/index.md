# Refactor plans

Currency reviewed 2026-12-01; scope, checks and blockers are in the [portfolio review](../index.md#portfolio-review). These entries describe remaining work.

## Implementation and design

- [Browser workspace runtime performance](browser-performance.md) — Binding, ROR, observer and build/cache/size work remains after accepted worker/render improvements.
- [Centralize Rust subprocess construction through cmd! and args!](command-macro-convergence.md) — Prepared macro forms and direct process/argv migrations remain; rebaseline call-site inventory.
- [Complete structured research-activity enrichment](core/research-activity-enrichment-integration.md) — Typed contributor/date/funding merge policy and provider/consumer integration remain.
- [Harden container creation on remote Docker hosts](core/remote-create-container-targets.md) — Whole-attempt runner/GPU/container preflight and rollback remain; desktop bot staging is a narrower accepted contract.
- [Bound and extend portable diff operations](acorn-diff-resource-and-api-hardening.md) — Typed resource/output limits and richer diff/patch APIs remain; existing tests do not prove missing limits.
- [Complete the shared API client contract](api/shared-client-contract.md) — Provider inventory/shared client contract and bounded migrations remain.
- [Establish the CLI composition boundary](core/cli-composition-boundary.md) — Parser/startup/request/dispatch/exit composition remains coupled; desktop DTOs do not close it.
- [Resolve workspace dependency audit findings](workspace-dependency-audit.md) — AUD-01 ready: cached scan has 52 unignored entries; refresh database, map reachability and bound remediation.
- [Modular web and desktop themes with complete Retro settings coverage](modular-app-themes/index.md) — MTH design/census and immutable before images precede separately authorized Dioxus theme discovery/Retro implementation.
- [Review and harden the ZON codec](zon-codec-hardening.md) — Grammar/escaping consolidation, conformance/property tests and measured parser decisions remain.
- [Coordinate incremental builds and reload development](blaze-development-pilot/index.md) — Isolated Blaze qualification/measurements and daemon/function reload pilots remain; Cargo stays authoritative.
- [Type agent-generated content as untrusted](agent-generated-content.md) — The `Untrusted` type, lint gate and typed inference boundary are implemented. CLI inference output and chat answers render through the terminal view. UNT-04 per-fix approval is ready, then fix text and payload phases follow. RAD will not record generation source.
- [Isolate GitLab CI test and reporting runners](ci-runner-pools.md) — RUN-01 needs runner administration and capacity; config/token/build-volume isolation unverified.

## Coordination

- [Split ACORN along layered crate boundaries](crate-boundary-architecture.md) — Coordinates unfinished package boundaries; web/desktop crates already exist.

See the [dependency network](../plan-network.md) and [execution locks](../parallel-execution.md) before claiming a phase.
