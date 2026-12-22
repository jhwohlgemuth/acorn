---
okf_version: "0.1"
---

# Parallel execution guide

Reviewed 2026-12-01 with the [portfolio](index.md#portfolio-review) and [dependency network](plan-network.md); URL-01, COV-01 and SEP-01 rows were reconciled on 2026-12-13. This is scheduling guidance, not an instruction to spawn agents or an active ownership register. No worker holds a lock merely because its files are dirty or its manual acceptance is pending. Claim one named phase's exact write set before editing, preserving existing changes.

## Orthogonality test

Two implementations may overlap only when their exact write sets are disjoint, neither changes a contract consumed by the other, they need different integration locks, and both validate against the same baseline. Land shared contracts before consumers. Serialize final workspace format/lint/test and portability gates; never auto-format while another implementation edits.

## Single-writer integration locks

| Lock | Files or boundary | Rule |
|---|---|---|
| report HTML composition | Shared logbook HTML, its public string/trait boundary and focused adapter tests | MUD-03 owns typed report composition; serialize shared renderer edits with SEP-02 and DBA export integration. The plan's exact write sets, rather than a blanket report freeze, determine overlap. |
| Workspace graph | root/crate manifests and `Cargo.lock` | One owner for dependency, feature, package, or profile changes. |
| Library roots | crate `lib.rs`, shared `mod.rs`, `acorn-lib`/`acorn-core` roots | Leaf modules do not self-register during a concurrent batch. |
| Analyzer/check contract | analyzer result/category types, check orchestration, shared snapshots | Policy and analysis leaves use a frozen result contract; one owner integrates categories and summaries. |
| Service/RPC contract | service requests/errors, JSON-RPC registry, protobuf definitions/generated code, server lifecycle | Freeze canonical service values first; one owner integrates protocol adapters, generated artifacts, health, and shutdown. |
| Daemon runtime | `acorn-daemon` runner, scheduler, control, and process lifecycle | Land job/config values and store contract before composing worker and listeners; serialize shared daemon roots. |
| Host service registration | `acorn-daemon/src/install/` and installed service definitions | Platform leaves may prepare separately, but shared registration, staging, and rollback have one integration owner. |
| API/config roots | `io/api/mod.rs`, `io/config/mod.rs`, endpoint catalog and shared snapshots | Provider leaves use a frozen contract; one owner integrates registration and snapshots. |
| Host authentication capability | `acorn-host/src/auth/`, ACRE auth profile translation | SPD establishes the reusable interface first; headless HCI-02/03/04 extend it after accepted SPD-26. Shared files serialize with API/configuration and intake owners. |
| HTTP transport | shared request, redirect, retry, response-bound, and redaction code | Provider work consumes policy and does not fork it. |
| Schema roots | PID/research-activity/standards module indexes, validation and shared fixtures | One schema integration owner; codec leaves use dedicated fixtures. |
| Planning contract | `acorn_schema::planning` values, parser/projections, `.wiki` source semantics, Plan Network edge vocabulary | Values and projections are implemented and frozen; changes to `crates/acorn-schema/src/planning/` must update WASM and UI consumers together. |
| CLI interactive controls | `acorn-cli/src/io/interactive/`, OAuth presentation and shared renderer tests | SharePoint SPD-13 serializes renderer changes; preserve current callers and machine-readable stdout. |
| CLI contract | `src/cli/`, `main.rs`, dispatch roots and generated help | Command leaves avoid syntax registration until the CLI owner integrates once. |
| Export dispatch | export command root, templates, shared snapshots and assets | PowerPoint leaves may prepare; context/renderer integration is serialized. |
| ACRE crate | `crates/acorn-acre/`, `acorn-lib/src/io/config/` data types, and their conversions | Extraction has landed. Plans that change those conversions still coordinate on the shared files. |
| browser Review and Format controls | `crates/acorn-web/src/ui.rs` Review/Format standard controls, `operations.rs` format pairs, and `pages-smoke.mjs` standard-bar assertions | ACRE is offered beside RADS. This is not the browser workspace loader lock. |
| Transfer/archive | archive, OCI, GGUF, bucket source/transfer and shared fixtures | Claim exact leaf files; one owner changes shared staging or safe-path policy. |
| Ask capability routing | `io/mcp/tools/`, Needle startup/catalog, inference dispatch | Caller-owned registry injection has landed; RTR owns binding/context contracts next. Serialize native registration and adapter integration; do not edit these roots concurrently with Needle or CLI inference work. |
| Sidecar artifacts | sidecar roots, manifests, OCI materialization and inference CLI | Needle and SLM jobs do not edit these concurrently. |
| CI/build | `Makefile`, `.gitlab-ci.yml`, reusable job templates | One owner wires targets/jobs after tool-specific leaves are ready. |
| Skill bundle and evaluation | skill catalogs/manifests, package scripts, release hashes, `.waza.yaml`, `tests/skills/`, skill CI | The skill catalog (`scripts/package-skills.py`) is frozen; Waza consumes its skill declaration, and browser, Desktop and release integration share one catalog owner. |
| assistant service boundary | `crates/acorn-web/assistant/` contract, schema, decision records and conformance suite | ASV-01 freezes it and ASV-12 retires the Node service; ACK acceptance consumes the contract unchanged. |
| assistant service crate | `crates/acorn-assistant/` config, server and provider modules | ASV-03, ASV-10 and ASV-11 serialize on it after ASV-04 creates the crate under the Workspace graph lock. |
| model runtime contract | `acorn:` catalog reference form, runtime allowlist and campaign-site encoding in `crates/acorn-web/assets/models/README.md` | Frozen by DRN-04 on 2026-12-21; DRN consumers do not change it. |
| map model staging | `crates/acorn-web/geospatial/vite.config.ts` model copying and `Assets/Models/runtime.json` | DRN-05 owns it; serialize `vite.config.ts` edits with BWP-08 and FBQ build work. |
| geospatial CZML overlay | `crates/acorn-web/geospatial/src/czml.tsx`, its tests and CZML smoke fixtures | DRN-06 then DRN-12; serialize with BWA-03 route acceptance. |
| RADS template catalog | `crates/acorn-web/assets/templates/` catalog, template files and illustrations | DRN-11 serializes with TPL-06 acceptance. |
| map resource budget | `crates/acorn-web/scripts/map-budget-smoke.mjs` and the browser README budget section | Accepted 2026-12-21 in Chromium, Firefox and WebKit (DRN-03); DRN-13 adds drone runs. |
| diagrams skill source | `.agents/skills/diagrams/` | FIG-01 renamed and restructured it and FIG-07 added the Mermaid reference; FIG-04 may add a portrait map only. |
| browser Skills route | `crates/acorn-web/src/util/constants/skills.rs`, `src/skill/`, `assets/effects.js` skill IDs and the skills smoke | FIG-04 owns it; serialize with other Skills page edits. |
| plan Markdown fence rendering | `crates/acorn-web/src/planning/detail/render.rs` fence dispatch and its figure components | FIG-10 added Mermaid fences; serialize further fence changes. |
| Desktop skill archive command | `crates/acorn-desktop/build.rs` skill copies and `save_skill_archive` | FIG-05 owns it. |
| Documentation generation | `CommandLineHelp.md`, book indexes | Regenerate once after the implementation batch. |

## Ready phase inventory

RDO has first priority. The [offline experiment](features/rads-ontology-reasoning.md#offline-discovery-evaluation) adds no runtime or CI dependency. Its reference suite runs in GitLab CI. ORN-02 has landed the shared types that RDO-03 and RDO-06 consume. Coordinate secondary shared files and check each plan's prerequisites, exact files and focused validation. Eligibility grants no assignment or permission for external actions. Owner-deferred Needle/Windows and incomplete external prerequisites are excluded from ready work.

The December 14 inventory had 45 ready phases and no active implementation locks. [ACK](features/assisted-rad-workspace.md) has no ready phase. ACK-08 waits for observed DSH-02/DSH-03 acceptance. ACK-09 and its repairs ACK-12 and ACK-13 completed on 2026-12-18. MUD-01 must serialize dependency/lockfile writes with PR 5 (AUD).

| Phase | Plan | Primary lock |
| --- | --- | --- |
| BWP-05 | [Browser workspace runtime performance](refactors/browser-performance.md) | CI/build |
| ASV-01 | [Run the assistant service from the acorn CLI and acornd](features/assistant-service-hosting.md) | assistant service boundary |
| DRN-05 | [Use the drone models in the browser workspace globe](features/drone-model-integration.md) | map model staging |
| FIG-03 | [Publish a diagrams skill for consistent Pikchr and Mermaid diagrams](features/diagrams-skill.md) | `tests/skills/diagrams/` |
| FIG-04 | [Publish a diagrams skill for consistent Pikchr and Mermaid diagrams](features/diagrams-skill.md) | browser Skills route |
| FIG-05 | [Publish a diagrams skill for consistent Pikchr and Mermaid diagrams](features/diagrams-skill.md) | Desktop skill archive command |
| DRN-08 | [Use the drone models in the browser workspace globe](features/drone-model-integration.md) | project-aware geospatial DTO and Cesium selection state |
| RBC-01 | [Authenticated GitHub and GitLab bucket downloads](features/repository-bucket-credentials.md) | none (documentation of external contracts) |
| MUD-01 | [Use Maud for generated reports and document markup](refactors/maud-rendering/index.md) | Workspace graph |
| DPID-01 | [Add read-only dPID research-object support](features/dpid-research-object-support.md) | dPID fixtures |
| GAT-04 | [Deterministic and assisted gather extraction](features/gather-extraction.md) | CLI syntax and generated help |
| SEP-01 | [Add full-page group separators to a combined activity report](features/grouped-report-separators.md) | API/config roots |
| MOD-03 | [Model acquisition and metadata hardening](features/model-acquisition-hardening.md) | model acquisition API |
| SPD-24 | [SharePoint JSONL download for ACORN intake](features/sharepoint-jsonl-download/index.md) | Host credential cache lifecycle |
| SPD-07 | [SharePoint JSONL download for ACORN intake](features/sharepoint-jsonl-download/index.md) | Graph file transfer |
| SPD-13 | [SharePoint JSONL download for ACORN intake](features/sharepoint-jsonl-download/index.md) | CLI interactive controls |
| URL-01 | [Remove TEST ONLY from Sponsor Highlights storage URLs](features/powerapps-jsonl-intake/storage-url-migration/index.md) | Power Platform pilot environment (read-only) |
| HIL-01 | [Make monthly sponsor highlights easier to interpret and reuse](features/sponsor-highlights-clarity.md) | documentation generation |
| HIL-08 | [Make monthly sponsor highlights easier to interpret and reuse](features/sponsor-highlights-clarity.md) | ASPECT authoring contract |
| DIF-06 | [Bound and extend portable diff operations](refactors/acorn-diff-resource-and-api-hardening.md) | analyzer diff integration |
| DIF-13 | [Bound and extend portable diff operations](refactors/acorn-diff-resource-and-api-hardening.md) | acorn-diff public API |
| API-01 | [Complete the shared API client contract](refactors/api/shared-client-contract.md) | shared API contract |
| BLZ-01 | [Coordinate incremental builds and reload development](refactors/blaze-development-pilot/index.md) | Blaze pilot tooling |
| CLI-01 | [Establish the CLI composition boundary](refactors/core/cli-composition-boundary.md) | CLI syntax and generated help |
| RCC-01 | [Harden container creation on remote Docker hosts](refactors/core/remote-create-container-targets.md) | create-runner workflow |
| ENR-01 | [Complete structured research-activity enrichment](refactors/core/research-activity-enrichment-integration.md) | discovery candidate merge |
| AUD-03 | [Resolve workspace dependency audit findings](refactors/workspace-dependency-audit.md) | CI/build |
| ZON-01 | [Review and harden the ZON codec](refactors/zon-codec-hardening.md) | ZON codec |
| COV-04 | [Close high-value CLI coverage gaps](testing/cli-coverage.md) | serve command tests |
| COV-05 | [Close high-value CLI coverage gaps](testing/cli-coverage.md) | SWHID command tests |
| COV-08 | [Close high-value CLI coverage gaps](testing/cli-coverage.md) | link command tests |
| FBQ-01 | [Frontend static analysis and release minification](testing/frontend-build-quality.md) | frontend asset inventory |
| PID-14 | [Consolidate and verify portable PID algorithms](testing/pid-verification.md) | CI build entry points |
| PID-01 | [Consolidate and verify portable PID algorithms](testing/pid-verification.md) | portable PID helpers |
| PVR-01 | [Automate visual regression tests for report PowerPoint decks](testing/powerpoint-report-visual-regression.md) | report command tests |
| WME-01 | [Evaluate ACORN WebMCP and MCP interoperability](testing/webmcp-evaluations.md) | WebMCP evaluation data |
| WME-08 | [Evaluate ACORN WebMCP and MCP interoperability](testing/webmcp-evaluations.md) | CI/build |
| WME-10 | [Evaluate ACORN WebMCP and MCP interoperability](testing/webmcp-evaluations.md) | compiled MCP contract tests |
| WME-06 | [Evaluate ACORN WebMCP and MCP interoperability](testing/webmcp-evaluations.md) | outbound MCP client integration tests |
| CMD-01 | [Centralize Rust subprocess construction through cmd! and args!](refactors/command-macro-convergence.md) | Command runtime API. |
| VMS-01 | [Visual media similarity and duplicate evidence](features/visual-media-similarity.md) | media similarity evaluation corpus |
| TER-01 | [ACORN Terminal page in Desktop](features/desktop-terminal.md) | Desktop command allowlist |
| CPL-01 | [Support GitHub Copilot CLI as an agent](features/copilot-cli-agent.md) | Copilot CLI protocol qualification |
| ORN-03 | [Ontology-aligned knowledge concepts and nanopublications](features/knowledge-graph-concepts.md) | linked-data adapter |
| RDO-03 | [RADS v1 reference checks](features/rads-ontology-reasoning.md) | RADS vocabulary |
| RDO-06 | [RADS v1 reference checks](features/rads-ontology-reasoning.md) | ontology reasoning |
| AEN-01 | [Compose automatic RAD enrichment with optional agents](features/automatic-rad-enrichment.md) | enrichment capability contract |
| WDS-07 | [Publish the ACORN workspace design system](refactors/published-workspace-design-system.md) | CI/build |

## Acceptance and external systems

The Browser Workspace implementation interfaces and release tooling are available; its remaining native/provider/accessibility, worksheet and package lifecycle checks reclaim only their bounded test/evidence scope. Desktop Format review and its native Save were accepted on Windows on 2026-12-06; broader native workflow acceptance stays in the child plans' matrix. ACK phases can consume the implemented host contracts before broad acceptance. TPL, GPH and USW retain their specific unobserved acceptance rows. BWA-02 is a host-session blocker, not an ongoing product-code lock.

Power Platform service tests share one acceptance lock and require named disposable systems and authority. HCI still follows accepted SPD-26 and approved federation. Vergil native/deployment/callback acceptance remains separate from generic bot implementation. ACD macOS daemon release work owns its daemon bundle/CI files, separate from deferred desktop Developer ID signing.

Needle remains indefinitely deferred; PAR-16 and dependent ADP release are not ready. Windows desktop work resumed on 2026-12-21 in DWN; other Windows-native rows keep their own plan gates. Historical runner failures and licenses/host checks are evidence to revalidate, not standing authority or present-day availability guarantees. MTH requires its design/baseline and implementation authorization gates; frozen before images must survive any concurrent feature changes.

## Handoff

Record the phase, baseline, exact update/create/delete set, locks, contract dependencies and focused validation before starting. If a slice expands beyond five active hours or its write set, split it rather than taking another owner's files. At handoff preserve durable evidence, prune completed phases, release locks, update newly eligible phases and reconcile the indexes/network. Do not retain completed logs as queued work.

## Queued, gated and coordination lanes

These plans have no ready slice listed above. Their first remaining phase is shown for ownership routing only; its prerequisites and owner deferrals must be satisfied before work.

| Plan | Next recorded phase | Primary lock |
| --- | --- | --- |
| [Browser Workspace](features/acorn-browser-workspace/index.md) | Coordination only | Child phases own locks |
| [Accept the Tauri shell, native effects and host foundations](features/acorn-browser-workspace/desktop-shell/index.md) | DSH-01 (planned) | workspace manifest and Tauri application shell |
| [Accept desktop local checks, edits, exports and report publication](features/acorn-browser-workspace/local-workflows/index.md) | DLW-01 (planned) | reviewed local write contract |
| [Accept consented repository intake and integration provisioning](features/acorn-browser-workspace/repository-intake/index.md) | DRI-01 (planned) | desktop source and network authority |
| [Accept desktop agents, models and local services](features/acorn-browser-workspace/agents-services/index.md) | DAS-01 (planned) | desktop agent transport and consent |
| [Accept the Research Activity Index and multiple buckets](features/acorn-browser-workspace/research-index/index.md) | RIX-01 (planned) | loaded Research Activity Index state and Portfolio route |
| [Accept browser, Skill and hosted workspace behavior](features/acorn-browser-workspace/browser-acceptance/index.md) | BWA-01 (planned) | shared Skill route and application chrome |
| [Accept and publish macOS and Linux desktop releases](features/acorn-browser-workspace/desktop-release/index.md) | DRP-01 (planned) | shared Install route and release presentation |
| [Accept and publish the Windows desktop app](features/acorn-browser-workspace/windows-desktop/index.md) | DWN-01 (planned) | Windows daemon control adapter |
| [Automated image caption enrichment](features/automated-caption-enrichment.md) | CAP-01 (blocked) | research-activity media schema contract |
| [Discovery and Enrichment](features/discovery-enrichment/index.md) | Coordination only | Child phases own locks |
| [Ontology, Reasoning, and Nanopublications](features/ontology-reasoning/index.md) | Coordination only | `acorn_schema::knowledge` (ORN-02) supplies the shared types and RDO-06 owns the evaluator. RDO-13 owns [proposal typestate](features/rads-ontology-reasoning.md#assertion-lifecycle) under the enrichment lock. RDO-14 consumes it under the CLI lock. Serialize ORN-04/05 module registration, ORN-06 and GPH graph edits with RDO-18–20 and RDO-23–26, ORN-07 CLI edits with RDO-12–16 and AEN/ENR workflow changes with RDO-13. |
| [Install and operate the acornd background service](features/acornd-service.md) | ACD-16 (blocked) | CI/build |
| [Windows acornd service, bundle, and acceptance](features/acornd-windows.md) | ACDW-17 (in progress) | CI/build |
| [Azure Cosmos DB bucket downloads](features/azure-cosmos-buckets.md) | COS-01 (blocked) | Cosmos adoption decision |
| [Release-gated Beam inference integration](features/beam-inference-integration.md) | BEAM-01 (blocked) | Beam adoption decision |
| [Browser RADS project templates and editor URL intake](features/browser-rads-templates.md) | TPL-06 (blocked) | browser and desktop template acceptance |
| [Research activity graph in the ACORN browser](features/browser-research-graph.md) | GPH-07 (blocked) | browser acceptance and documentation |
| [Pilot optional CEL metadata validation profiles](features/cel-validation-profile-pilot.md) | CEL-01 (blocked) | CEL pilot contract |
| [Julia decision sidecar profile](features/julia-decision-sidecar.md) | JUL-01 (planned) | Julia adoption decision |
| [Needle routing, executor adapters, and Needle 3 release](features/needle-routing-release.md) | PAR-16 (blocked) | Router release gate |
| [Intake approval pilot acceptance and cutover](features/powerapps-jsonl-intake/approval-release/index.md) | PA-40B (blocked) | Power Platform user acceptance |
| [Retained GitLab intake fallback hardening](features/powerapps-jsonl-intake/gitlab-fallback-hardening/index.md) | PA-15 (blocked) | GitLab intake route |
| [PowerApp and Power Automate highlight intake portfolio](features/powerapps-jsonl-intake/index.md) | Coordination only | Child phases own locks |
| [Scheduled GitLab and SharePoint sync release](features/powerapps-jsonl-intake/scheduled-sync/index.md) | SGS-01 (blocked) | Power Platform deployment |
| [Shared Power Platform intake deployment](features/powerapps-jsonl-intake/shared-deployment/index.md) | PA-12 (blocked) | Power Platform shared deployment |
| [Power Automate Teams workflow bot](features/powerautomate-teams-bot/index.md) | PAB-02 (planned) | Teams conversation adapter |
| [Mint persistent names for research activities](features/rad-activity-identifiers.md) | AID-02 (blocked) | acorn-schema RAD public API |
| [Headless CI SharePoint JSONL download](features/sharepoint-headless-ci-download/index.md) | HCI-01 (blocked) | isolated CI federation provisioning. |
| [Ask routing and sidecar coordination](features/slm-sidecars.md) | Coordination only | Child phases own locks |
| [Swift SLM capability profile](features/swift-slm-profile.md) | SLM-01 (blocked) | SLM release gate |
| [Add an optional USWDS theme to the ACORN browser workspace](features/uswds-browser-theme.md) | USW-05 (planned) | browser theme acceptance |
| [Automated JSONL management with the Vergil GitLab bot](features/vergil-gitlab-jsonl-automation/index.md) | BOT-01 (blocked) | deployment approvals |
| [Formal verification](testing/formal-verification.md) | Coordination only | Child phases own locks |
| [Invariant tests and Lean proofs for portable algorithms](testing/invariant-verification.md) | INV-12 (blocked) | CI build entry points |
| [Database-backed artifact generation](features/database-backed-artifact-generation.md) | DBA-03 (planned; plan proposed) | database fixtures |
| [Unify development toolchains with mise](migrations/mise-toolchain-integration.md) | MSE-01 (planned; plan proposed) | development tool version contract |
| [Replace Docker with Podman in the Makefile](migrations/podman-makefile.md) | POD-01 (planned) | Makefile |
| [Isolate GitLab CI test and reporting runners](refactors/ci-runner-pools.md) | RUN-01 (blocked) | runner administration |
| [Split ACORN along layered crate boundaries](refactors/crate-boundary-architecture.md) | Coordination only | Child phases own locks |
| [Modular web and desktop themes with complete Retro settings coverage](refactors/modular-app-themes/index.md) | MTH-01 (planned) | Retro design evidence |
| [GitLab shell runner readiness](testing/gitlab-shell-runner-readiness.md) | GSR-02 (blocked) | Windows runner host |
