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
| assistant service boundary | `crates/acorn-web/assistant/` contract, schema, decision records and conformance suite | Implemented and accepted on 2026-12-26; CPL-04 extends the agent list. |
| assistant service crate | `crates/acorn-assistant/` config, server and provider modules | Implemented 2026-12-25; no open phase holds it. |
| browser dashboard | `crates/acorn-web/src/dashboard/`, dashboard rules in `assets/app.css`, `assets/dashboard-layout.js`, and dashboard assertions in `pages-smoke.mjs` | DTL phases run one at a time, except DTL-20, which owns the Desktop window allowlist. Serialize `app.css` edits with MTH, and `workspace.rs` and `pages-smoke.mjs` edits with other browser work. Edits to `app.css` also own the files that `design-system/build.mjs` writes. |
| map model staging | `crates/acorn-web/geospatial/vite.config.ts` model copying and `Assets/Models/runtime.json` | Stages 35 drone GLBs and their renders (accepted 2026-12-22); serialize `vite.config.ts` edits with BWP-08 and FBQ build work. |
| geospatial CZML overlay | `crates/acorn-web/geospatial/src/czml.tsx`, its tests and CZML smoke fixtures | Catalog models and GPX conversion accepted 2026-12-22; serialize with BWA-03 route acceptance. |
| RADS template catalog | `crates/acorn-web/assets/templates/` catalog, template files and illustrations | Serializes with TPL-06 acceptance. |
| portable deck export | `crates/acorn-export/` deck model, slide templates and RevealJS renderer | Implemented and uncommitted (2026-12-23). DCK-18 owns the OCI artifact contract, `scripts/publish-reveal.sh` and the CLI loader. Other exporters stay out until E-CRB has an extraction plan for them. |
| map resource budget | `crates/acorn-web/scripts/map-budget-smoke.mjs` and the browser README budget section | Accepted 2026-12-21 in Chromium, Firefox and WebKit, with drone sites and overlays on 2026-12-22 (hardware-GPU reference); serialize later map measurements with BWP. |
| Documentation generation | `CommandLineHelp.md`, book indexes | Regenerate once after the implementation batch. |

## SDK and dashboard parallel run

The owner plans to have two agents carry out [SDK](features/acorn-sdk.md) and [DTL](features/dashboard-tiles.md) at the same time on separate machines. One branch, probably the dashboard, lands on `main` first; the other then merges `main` and lands second (2026-12-26). The plans' write sets were compared on 2026-12-26. They share only five wiki pages, which each branch updates when its turn to land comes.

### Start from one commit

Both branches start from the same commit, and that commit must contain the work that was uncommitted on 2026-12-26: 132 changed or deleted files and 28 new paths, mostly the assistant service. Each machine gets only what is committed and pushed. Without that commit, both agents would miss changes to `Cargo.toml`, `Cargo.lock`, the `Makefile`, `app.css` and these plans, and both would conflict with it later. Committing it, and pushing it to a remote that both machines can reach, is the owner's decision. After fetching it, each machine creates its own branch:

```sh
git switch -c feat/acorn-sdk <baseline>         # SDK machine
git switch -c feat/dashboard-tiles <baseline>   # dashboard machine
```

Each agent records the baseline commit in its first handoff. Until the first branch lands, neither branch takes changes from `main` or from the other. If `main` must be brought in sooner, both branches merge the same commit.

### Who owns what

| Area | SDK branch | Dashboard branch |
| --- | --- | --- |
| Cargo manifests, `Cargo.lock`, `Makefile`, `.gitlab-ci.yml`, `scripts/`, `AGENTS.md`, `ARCHITECTURE.md` | Owns | Does not edit |
| `crates/acorn-sdk/`, `crates/acorn-cli/`, `crates/acorn-export/`, `docs/`, `tests/` | Owns | Does not edit |
| `crates/acorn-web/` | Only `assets/NOTICE.md` and `src/util/constants/skills.rs` | Owns the rest |
| `crates/acorn-web/design-system/`, including generated files | Does not edit | Owns |
| `crates/acorn-desktop/` | Does not edit | Owns the files in DTL-20 |
| Its own plan file | Edits | Edits |
| `.wiki/index.md`, `.wiki/features/index.md`, `.wiki/plan-network.md`, `.wiki/progress.md` and this guide | Edits only in SDK-10 and after | Edits only just before landing, in DTL-16 or DTL-20 |

- Each phase's exact write set still applies; this table only settles which branch a file belongs to. An agent that needs a file from the other side stops and asks the owner.
- For this run, keep handoffs in a `# Handoff` section of the plan itself, above `# Execution phases`, instead of in `.wiki/progress.md`. Status changes and pruning also stay in the plan until its branch updates the shared pages.
- Neither plan links to the other or names the other's phases as prerequisites, so the first one can be retired without breaking the second.
- Do not commit formatter changes outside the phase's write set.
- While both branches are open, do not start other phases that hold the Workspace graph, CI/build, CLI contract, Export dispatch, Skill bundle or browser dashboard lock, or that edit `app.css`, `workspace.rs` or `pages-smoke.mjs`. BWP-05, MUD-01 and MTH product phases are examples.

### Two machines

Each agent works on its own machine (owner, 2026-12-26), so ports, build folders and test load are not shared. Both can run `make web-dev`, Storybook and the full test suites whenever they need to.

- **Tools:** Each machine needs the full set: Rust with the WASM target, Node.js, Python and the Playwright browsers. The SDK agent needs them too, because SDK-02 and SDK-03 run browser checks. `make web-doctor` reports what is missing, and `make web-setup` installs the Dioxus version that ACORN pins.
- **Sharing work:** The machines exchange work only through commits on a remote. Agents do not push unless the owner allows it, so the owner pushes the baseline and lands each branch.

### Merge steps

The first branch needs no merge phase. It finishes its own acceptance, updates the shared wiki pages for its own plan, and lands on `main`. The second branch then follows these steps. SDK-10 owns them while the dashboard is expected to land first.

1. Commit all work on the second branch, then run `git fetch`. Check that each branch changed only its own files: `git diff --name-only <baseline> <branch>`.
2. On the second branch, run `git merge --no-ff <remote>/main`. If `main` received nothing else, no conflict is expected. A conflict between the two plans means that one edited a file it does not own, so find out why before resolving it.
3. Run `make design-check`. If generated design files are out of date, rebuild them with `node crates/acorn-web/design-system/build.mjs`; never merge them by hand.
4. Run the checks listed in SDK-10 on the merged code. Passing on each branch does not show that the two work together: the browser includes `acorn-export`, which SDK-02 changes.
5. Update the shared wiki pages for the second plan, move lasting handoff notes to their usual places, and run the wiki validator.
6. Land the second branch. Delete this section once both plans are retired.

If the SDK lands first instead, move SDK-10 to the dashboard plan as a new phase before DTL-16, and make SDK-09 depend only on SDK-03, SDK-06, SDK-08 and owner approval. The file ownership rules stay the same.

## Ready phase inventory

DTL has first priority (owner, 2026-12-25); DTL-01 holds the browser dashboard lock. SDK is second, so SDK-01 claims the Workspace graph lock before MUD-01. The two run at the same time under the [parallel run rules](#sdk-and-dashboard-parallel-run). DCK is third; DCK-18 holds the OCI artifact contract and can run beside it. RDO is fourth. The [offline experiment](features/rads-ontology-reasoning.md#offline-discovery-evaluation) adds no runtime or CI dependency. Its reference suite runs in GitLab CI. ORN-02 has landed the shared types that RDO-03 and RDO-06 consume. Coordinate secondary shared files and check each plan's prerequisites, exact files and focused validation. Eligibility grants no assignment or permission for external actions. Owner-deferred Needle/Windows and incomplete external prerequisites are excluded from ready work.

The December 14 inventory had 45 ready phases and no active implementation locks. MUD-01 must serialize dependency/lockfile writes with PR 5 (AUD).

| Phase | Plan | Primary lock |
| --- | --- | --- |
| DTL-01 | [Dashboard tile layout and chart tiles](features/dashboard-tiles.md) | browser dashboard |
| SDK-01 | [Create an SDK with one copy of each ACORN image](features/acorn-sdk.md) | Workspace graph |
| DCK-18 | [Create RevealJS presentations from projects, plans and Epics](features/revealjs-presentations.md) | OCI artifact contract |
| BWP-05 | [Browser workspace runtime performance](refactors/browser-performance.md) | CI/build |
| RBC-01 | [Authenticated GitHub and GitLab bucket downloads](features/repository-bucket-credentials.md) | none (documentation of external contracts) |
| MUD-01 | [Use Maud for generated reports and document markup](refactors/maud-rendering/index.md) | Workspace graph |
| DPID-01 | [Add read-only dPID research-object support](features/dpid-research-object-support.md) | dPID fixtures |
| MTH-01 | [Modular web and desktop themes with complete Retro settings coverage](refactors/modular-app-themes/index.md) | Theme visual baseline |
| SEP-01 | [Add full-page group separators to a combined activity report](features/grouped-report-separators.md) | API/config roots |
| MOD-03 | [Model acquisition and metadata hardening](features/model-acquisition-hardening.md) | model acquisition API |
| SPD-24 | [SharePoint JSONL download for ACORN intake](features/sharepoint-jsonl-download/index.md) | Host credential cache lifecycle |
| SPD-07 | [SharePoint JSONL download for ACORN intake](features/sharepoint-jsonl-download/index.md) | Graph file transfer |
| SPD-13 | [SharePoint JSONL download for ACORN intake](features/sharepoint-jsonl-download/index.md) | CLI interactive controls |
| URL-01 | [Remove TEST ONLY from Sponsor Highlights storage URLs](features/powerapps-jsonl-intake/storage-url-migration/index.md) | Power Platform pilot environment (read-only) |
| HIL-01 | [Make monthly sponsor highlights easier to interpret and reuse](features/sponsor-highlights-clarity.md) | documentation generation |
| HIL-08 | [Make monthly sponsor highlights easier to interpret and reuse](features/sponsor-highlights-clarity.md) | ASPECT authoring contract |
| API-01 | [Complete the shared API client contract](refactors/api/shared-client-contract.md) | shared API contract |
| BLZ-01 | [Coordinate incremental builds and reload development](refactors/blaze-development-pilot/index.md) | Blaze pilot tooling |
| CLI-01 | [Establish the CLI composition boundary](refactors/core/cli-composition-boundary.md) | CLI syntax and generated help |
| RCC-01 | [Harden container creation on remote Docker hosts](refactors/core/remote-create-container-targets.md) | create-runner workflow |
| ENR-01 | [Complete structured research-activity enrichment](refactors/core/research-activity-enrichment-integration.md) | discovery candidate merge |
| ACDM-16 | [macOS acornd bundle, activation, and SSH acceptance](features/acornd-macos.md) | CI/build |
| AUD-03 | [Resolve workspace dependency audit findings](refactors/workspace-dependency-audit.md) | CI/build |
| COV-04 | [Close high-value CLI coverage gaps](testing/cli-coverage.md) | serve command tests |
| COV-05 | [Close high-value CLI coverage gaps](testing/cli-coverage.md) | SWHID command tests |
| COV-08 | [Close high-value CLI coverage gaps](testing/cli-coverage.md) | link command tests |
| FBQ-01 | [Frontend static analysis and release minification](testing/frontend-build-quality.md) | frontend asset inventory |
| PID-14 | [Consolidate and verify portable PID algorithms](testing/pid-verification.md) | CI build entry points |
| PID-01 | [Consolidate and verify portable PID algorithms](testing/pid-verification.md) | portable PID helpers |
| PVR-01 | [Automate visual regression tests for report PowerPoint decks](testing/powerpoint-report-visual-regression.md) | report command tests |
| AID-02 | [Mint persistent names for research activities](features/rad-activity-identifiers.md) | acorn-schema RAD public API |
| AID-05 | [Mint persistent names for research activities](features/rad-activity-identifiers.md) | RAD check analyzers |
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

## Acceptance and external systems

The Browser Workspace implementation interfaces and release tooling are available; its remaining native/provider/accessibility, worksheet and package lifecycle checks reclaim only their bounded test/evidence scope. Desktop Format review and its native Save were accepted on Windows on 2026-12-06; broader native workflow acceptance stays in the child plans' matrix. TPL retains its specific unobserved acceptance row. BWA-02 is a host-session blocker, not an ongoing product-code lock.

Power Platform service tests share one acceptance lock and require named disposable systems and authority. HCI still follows accepted SPD-26 and approved federation. Vergil native/deployment/callback acceptance remains separate from generic bot implementation. ACDM macOS daemon release work owns its daemon bundle/CI files, separate from deferred desktop Developer ID signing.

Needle remains indefinitely deferred; PAR-16 and dependent ADP release are not ready. Windows desktop work resumed on 2026-12-21 in DWN; other Windows-native rows keep their own plan gates. Historical runner failures and licenses/host checks are evidence to revalidate, not standing authority or present-day availability guarantees. MTH-01 and later capture phases change no product code. MTH's product phases need complete browser and native baselines plus owner authorization, and a concurrent UI change needs a new versioned reference.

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
| [Ontology, Reasoning, and Nanopublications](features/ontology-reasoning/index.md) | Coordination only | `acorn_schema::knowledge` (ORN-02) supplies the shared types and RDO-06 owns the evaluator. RDO-13 owns [proposal typestate](features/rads-ontology-reasoning.md#assertion-lifecycle) under the enrichment lock. RDO-14 consumes it under the CLI lock. Serialize ORN-04/05 module registration, ORN-06 graph edits with RDO-18–20 and RDO-23–26, ORN-07 CLI edits with RDO-12–16 and AEN/ENR workflow changes with RDO-13. |
| [Install and operate the acornd background service](features/acornd-service.md) | ACD-23 (planned) | Documentation generation |
| [Windows acornd service, bundle, and acceptance](features/acornd-windows.md) | ACDW-22 (blocked) | External Windows service host |
| [Azure Cosmos DB bucket downloads](features/azure-cosmos-buckets.md) | COS-01 (blocked) | Cosmos adoption decision |
| [Release-gated Beam inference integration](features/beam-inference-integration.md) | BEAM-01 (blocked; plan proposed) | Beam adoption decision |
| [Browser RADS project templates and editor URL intake](features/browser-rads-templates.md) | TPL-06 (blocked) | Browser and desktop template acceptance |
| [Pilot optional CEL metadata validation profiles](features/cel-validation-profile-pilot.md) | CEL-01 (blocked; plan proposed) | CEL pilot contract |
| [Julia decision sidecar profile](features/julia-decision-sidecar.md) | JUL-01 (planned; plan proposed) | Julia adoption decision |
| [Needle routing, executor adapters, and Needle 3 release](features/needle-routing-release.md) | PAR-16 (blocked; plan proposed) | Router release gate |
| [Intake approval pilot acceptance and cutover](features/powerapps-jsonl-intake/approval-release/index.md) | PA-40B (blocked) | Power Platform user acceptance |
| [Publish the ACORN workspace design system](refactors/published-workspace-design-system.md) | WDS-08 (blocked) | workspace design-system release |
| [Retained GitLab intake fallback hardening](features/powerapps-jsonl-intake/gitlab-fallback-hardening/index.md) | PA-15 (blocked) | GitLab intake route |
| [PowerApp and Power Automate highlight intake portfolio](features/powerapps-jsonl-intake/index.md) | Coordination only | Child phases own locks |
| [Scheduled GitLab and SharePoint sync release](features/powerapps-jsonl-intake/scheduled-sync/index.md) | SGS-01 (blocked) | Power Platform deployment |
| [Shared Power Platform intake deployment](features/powerapps-jsonl-intake/shared-deployment/index.md) | PA-12 (blocked) | Power Platform shared deployment |
| [Power Automate Teams workflow bot](features/powerautomate-teams-bot/index.md) | PAB-02 (planned) | Teams conversation adapter |
| [Headless CI SharePoint JSONL download](features/sharepoint-headless-ci-download/index.md) | HCI-01 (blocked) | isolated CI federation provisioning. |
| [Ask routing and sidecar coordination](features/slm-sidecars.md) | Coordination only | Child phases own locks |
| [Swift SLM capability profile](features/swift-slm-profile.md) | SLM-01 (blocked; plan proposed) | SLM release gate |
| [Automated JSONL management with the Vergil GitLab bot](features/vergil-gitlab-jsonl-automation/index.md) | BOT-01 (blocked) | deployment approvals |
| [Formal verification](testing/formal-verification.md) | Coordination only | Child phases own locks |
| [Invariant tests and Lean proofs for portable algorithms](testing/invariant-verification.md) | INV-12 (blocked) | CI build entry points |
| [Database-backed artifact generation](features/database-backed-artifact-generation.md) | DBA-03 (planned; plan proposed) | database fixtures |
| [Unify development toolchains with mise](migrations/mise-toolchain-integration.md) | MSE-01 (planned; plan proposed) | development tool version contract |
| [Replace Docker with Podman in the Makefile](migrations/podman-makefile.md) | POD-01 (planned; plan proposed) | Makefile |
| [Isolate GitLab CI test and reporting runners](refactors/ci-runner-pools.md) | RUN-01 (blocked) | runner administration |
| [Split ACORN along layered crate boundaries](refactors/crate-boundary-architecture.md) | Coordination only | Child phases own locks |
| [GitLab shell runner readiness](testing/gitlab-shell-runner-readiness.md) | GSR-02 (blocked) | Windows runner host |
