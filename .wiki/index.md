---
okf_version: "0.1"
---

# ACORN planning portfolio

[Features](features/index.md) · [Refactors](refactors/index.md) · [Migrations](migrations/index.md) · [Testing](testing/index.md) · [Dependency network](plan-network.md) · [Execution locks](parallel-execution.md)

## Portfolio review

**Review completed: 2026-12-01 (began 2026-11-30).** Reviewed all 63 original Plan/Epic entrypoints against the current working tree at `b8579271869c8abf7d5ceb18d4eb2f18eeade19e`, including pre-existing uncommitted changes. The inventory contains **58 executable plans and 4 coordination records**, derived from frontmatter. Each retained entry records its evidence scope and remaining outcome. Supporting contracts, nearest indexes, dependency edges and execution lanes were reconciled with those outcomes.

Evidence scope: source/feature/module and fixture inventories; current Rust, browser and desktop tests; README/book/architecture and release contracts; Make/CI configuration; overlapping Git history, including `bd7d229e` desktop delivery and subsequent Pages fixes; retained Power Platform and native acceptance receipts. CodeGraph was consulted before focused source inspection. Historical external receipts retain their original dates; sanitized evidence has the [documented reuse limits](privacy.md). No live tenant, runner, bot, registry, browser/assistive-technology session, package installation or release publication was performed in this review. Upstream package/service versions were not refreshed.

The December additions include persistent activity names, storage URL migration, TOML support, caption enrichment, visual media similarity, Desktop Terminal, Copilot CLI, and knowledge-graph concepts. The agent-generated-content and URN plans were completed and retired on 2026-12-07 and 2026-12-05, respectively; browser and WebMCP metadata formatting parity was also completed and retired on 2026-12-06. A focused reconciliation on 2026-12-09 added the Discovery and Enrichment and Ontology, Reasoning, and Nanopublications Epics and derived **66 executable plans and 6 coordination records** from current entrypoint frontmatter. TOML document support was completed and retired on 2026-12-09. On 2026-12-10, CLI shell completions and interactive metadata chat were completed and retired, leaving **63 executable plans and 6 coordination records**. That day CZM-14 and the CZM-16 decode-diagnostic repair also landed; the owner then dropped optional CZM-10 AGI typing and retired the CZML standard data model, leaving **62 executable plans and 6 coordination records**. The owner then merged the three Needle plans (native routing, generic executor adapters and the Needle 3 upgrade) into one. With the SARIF check output and ACORN Planning workspace plans added the same day, the portfolio has **62 executable plans and 6 coordination records** derived from current entrypoint frontmatter. The dated 58-plan review count above remains the December 1 reviewed inventory rather than a retroactive claim about later entries.

Validation evidence: the same-tree Rust check logs reviewed from the preceding code cleanup report **3,634 tests passed, 48 skipped**, with the one leaky test passing an isolated rerun; 16 focused bot/auth/provision checks passed. Format, default-feature all-target workspace Clippy, portable `make check-wasm` and `acorn-web` WASM checks passed. These are earlier recorded runs, not reruns of all tests during this documentation review. This review ran non-mutating protobuf, shell and SQL lint successfully and a cached dependency scan. The all-feature Clippy attempt and one single-job retry stalled in the `aws-lc-sys` build script and were stopped (exit 143); neither is a pass or an application-source failure diagnosis. On 2026-12-10 on Windows, `make lint` (all-feature workspace Clippy, including `aws-lc-sys`) passed after creating CI's empty `target/dx/acorn-web/release/web/public` placeholder. `make test` then passed 3,681 tests with 44 skipped, and `make check-completions` matched all four completion files. Completion files are now pinned to LF in `.gitattributes` so the check also passes in CRLF checkouts. Focused 2026-12-10 reviews added SARIF output and the ACORN Planning workspace to the retained queue; together with the Needle-plan consolidation, the current entrypoint count is 62 executable plans and 6 coordination records without changing the December 1 reviewed baseline. The planning validator, local Markdown heading-link check and `git diff --check -- .wiki` pass. Broad tests do not establish manual or external acceptance.

The redundant Research Activity Index coordination record was retired; its outstanding acceptance remains explicitly in ABW-19/65. Completed ABW release identity/manifest/publication tooling has been pruned from the execution queue; its durable [release contract](../crates/acorn-desktop/release/contract.md) owns those details. Implemented capability phases now describe only remaining acceptance. Completed implementation ledgers, stale absent-module claims and indefinite ownership locks were removed. The separate Grid component-catalog and Oakley design-preview plan was retired on 2026-12-02; the implemented Grid theme and map controls are unaffected. The cancelled full React/shadcn migration stays retired; modular Dioxus themes remain a separate, authorization-gated plan.

### Blockers and deferred work

- **Desktop acceptance:** ABW-97 native Save is disabled in the recorded macOS session and also reproduced in TextEdit; no ACORN-specific cause is established. Native dialogs/providers, accessibility and package lifecycle still need observed evidence. Use stable [PDF worksheet names and check IDs](features/acorn-browser-workspace/acceptance-reference.md).
- **Release:** manual ARM64 preview/cask delivery has recorded public-byte evidence. Trusted desktop signing/notarization remains owner-deferred; pending Install channels are not claimed installable. ACD's macOS daemon Minisign bundle/activation/SSH work is separate and still unfinished despite recorded runner/key readiness.
- **Owner deferrals:** Needle is indefinitely deferred, including PAR-16 and dependent adapter release; Windows host work is deferred. Neither gates implemented shared/macOS/Linux desktop capability. The last retained Windows runner job failed with 403; its current service state was not checked.
- **External acceptance:** Power Platform participant/role/fault checks, isolated targets, tenant/application consent, operational cutover approval and runner administration remain explicit prerequisites. Bot origins are selected per ad hoc private-network deployment; no permanent public URL is required.
- **Research/design:** Cosmos consumer/container, CEL rule corpus/budgets, Beam release/serving contract and Swift/Julia license/host/quality evidence remain unresolved. MTH requires design/baseline acceptance and separate implementation authorization.
- **Dependency audit:** the current cached scan reports **52 unignored vulnerability entries** (53 including the existing exception). Cache freshness is unknown; AUD-01 must refresh advisories and map reachable feature/dependency paths before remediation. A passing compile is not a passing audit.

### Next implementation slices

ACK is the owner's first priority; the typed fix-action boundary ACK-06 needs is implemented. The other rows remain eligible but follow that priority. Claim each phase's named primary lock and exact write set first.

| Phase | Remaining outcome | Primary lock |
| --- | --- | --- |
| ACK-01 | Choose the browser chat service boundary for the existing Dioxus Oakley panel. | assistant service and provider contract |
| GAT-00 | Qualify and wire the bounded optional HTML/CSS extraction dependency. | Workspace graph |
| BWP-03 / BWP-06 | Remove the binding round trip and improve observer ownership, with measurements. | WASM bindings / syntax effects, respectively |
| SPD-04 | Implement browser OAuth using the existing shared auth contract. | Host OAuth authentication |
| DBA-02 | Resolve current/revision database artifact sources. | Database artifact API |

ACK-01 chooses a browser chat service boundary for the existing Dioxus Oakley panel; the assistant plan no longer schedules a React island. Dirty files alone do not constitute an active lock.

Focused ACK priority review on 2026-12-05 inspected the Oakley browser/desktop routes, endpoint boundary, ABW prerequisites, and the current fix types/planner at `33b972bd`. The MVP phases extend Dioxus; the fix-text and fix-action trust boundary ACK-06 depends on was completed on 2026-12-07.

## Executable plans

Owner priority places ACK first; the remaining order favors capability work and readiness. Acceptance-only and indefinitely deferred work are grouped later. Quality/value ratings retain prior assessments and do not imply fresh live acceptance.

| Order | Plan | Status | Impact | Difficulty | Quality | Value | Remaining work / gate |
| ---: | --- | --- | --- | --- | --- | --- | --- |
| 1 | [Conversational RAD assistance and reviewed fixes](features/assisted-rad-workspace.md) | planned | high | high | A- | High | ACK-01 selects a browser service boundary; existing Dioxus Oakley gains opt-in chat, grounded findings and reviewed fixes. |
| 2 | [Deterministic and assisted gather extraction](features/gather-extraction.md) | planned | high | high | A- | High | GAT-00 parser dependency qualification is ready; extraction, transport and CLI/TUI integration follow. |
| 3 | [Browser workspace runtime performance](refactors/browser-performance.md) | planned | high | high | A- | High | Binding, ROR, observer and build/cache/size work remains after accepted worker/render improvements. |
| 4 | [Database-backed artifact generation](features/database-backed-artifact-generation.md) | planned | high | medium | A- | High | DBA-02 SQLite current/revision resolution is ready; renderers and provenance follow. |
| 5 | [SharePoint JSONL download for ACORN intake](features/sharepoint-jsonl-download/index.md) | planned | high | high | A- | High | SPD-04 browser OAuth and SPD-24 cache coordination ready; capture, native cache and tenant acceptance remain. |
| 6 | [Centralize Rust subprocess construction through cmd! and args!](refactors/command-macro-convergence.md) | planned | medium | high | A- | Medium | Prepared macro forms and direct process/argv migrations remain; rebaseline call-site inventory. |
| 7 | [Complete structured research-activity enrichment](refactors/core/research-activity-enrichment-integration.md) | planned | high | medium | A- | High | Typed contributor/date/funding merge policy and provider/consumer integration remain. |
| 8 | [Model acquisition and metadata hardening](features/model-acquisition-hardening.md) | planned | high | high | A | High | MOD-03 typed request/file-set API and consumer migration remain; independent producer artifacts and registry matrix pending. |
| 9 | [Harden container creation on remote Docker hosts](refactors/core/remote-create-container-targets.md) | planned | high | high | A | High | Whole-attempt runner/GPU/container preflight and rollback remain; desktop bot staging is a narrower accepted contract. |
| 10 | [Bound and extend portable diff operations](refactors/acorn-diff-resource-and-api-hardening.md) | planned | high | high | A | High | Typed resource/output limits and richer diff/patch APIs remain; existing tests do not prove missing limits. |
| 11 | [Complete the shared API client contract](refactors/api/shared-client-contract.md) | planned | high | high | A- | Highest | Provider inventory/shared client contract and bounded migrations remain. |
| 12 | [Establish the CLI composition boundary](refactors/core/cli-composition-boundary.md) | planned | high | high | A- | High | Parser/startup/request/dispatch/exit composition remains coupled; desktop DTOs do not close it. |
| 13 | [Resolve workspace dependency audit findings](refactors/workspace-dependency-audit.md) | planned | high | high | B | High | AUD-01 ready: cached scan has 52 unignored entries; refresh database, map reachability and bound remediation. |
| 14 | [Add full-page group separators to a combined activity report](features/grouped-report-separators.md) | planned | medium | medium | A | High | Ordered report groups and full-page PDF dividers remain distinct from existing combined reports. |
| 15 | [Make monthly sponsor highlights easier to interpret and reuse](features/sponsor-highlights-clarity.md) | planned | high | mixed | B+ | High | Editorial pilot, typed ASPECT graduation and target-specific integration remain. |
| 16 | [Modular web and desktop themes with complete Retro settings coverage](refactors/modular-app-themes/index.md) | planned | high | high | Not assessed | High | 2026-12-09 review raised difficulty to high: Retro now exists as hard-coded production styling; no package registry or immutable MTH baseline exists. Current-state rebaseline, extraction and cross-platform screenshot parity remain. |
| 17 | [Review and harden the ZON codec](refactors/zon-codec-hardening.md) | planned | medium | medium | A | Medium | Grammar/escaping consolidation, conformance/property tests and measured parser decisions remain. |
| 18 | [Unify development toolchains with mise](migrations/mise-toolchain-integration.md) | planned | medium | medium | A- | Medium | Locked tool census and native/CI/Make migration remain; no mise inventory is checked in. |
| 19 | [Replace Docker with Podman in the Makefile](migrations/podman-makefile.md) | planned | high | medium | A- | Medium | Make still uses Docker/Buildx; Podman migration and platform/publication evidence remain. |
| 20 | [Coordinate incremental builds and reload development](refactors/blaze-development-pilot/index.md) | planned | medium | high | B+ | Medium | Isolated Blaze qualification/measurements and daemon/function reload pilots remain; Cargo stays authoritative. |
| 21 | [Speed up the local test and coverage loop](testing/coverage-throughput.md) | planned | medium | medium | A- | Medium | COVT-01 ready: coverage still forces clean builds; measured scope/timeouts/profile work follows. |
| 22 | [Close high-value CLI coverage gaps](testing/cli-coverage.md) | planned | medium | medium | A- | Medium | Named link/serve/SWHID/binary behavior matrix and shared test support remain; rebaseline coverage inventory. |
| 23 | [Frontend static analysis and release minification](testing/frontend-build-quality.md) | planned | medium | medium | A- | Medium | Compiler coverage and consistent release-asset minification/ownership remain after accepted lint gates. |
| 24 | [Invariant tests and Lean proofs for portable algorithms](testing/invariant-verification.md) | planned | high | mixed | B+ | Medium | Additional codec/Big-O fuzzing and Lean proofs remain; diff laws wait for DIF-05/08. |
| 25 | [Consolidate and verify portable PID algorithms](testing/pid-verification.md) | planned | medium | high | B+ | Medium | PID characterization, Verus checksum/toolchain proofs and public Miri acceptance remain. |
| 26 | [Automate visual regression tests for report PowerPoint decks](testing/powerpoint-report-visual-regression.md) | planned | medium | medium | A- | High | Reviewed LibreOffice/native-Windows visual baselines and CI remain; OOXML tests alone are insufficient. |
| 27 | [Evaluate ACORN WebMCP and MCP interoperability](testing/webmcp-evaluations.md) | planned | medium | medium | A- | Medium | Independent eval trajectories, Inspector/conformance and opt-in live/plugin controls remain. |
| 28 | [Add read-only dPID research-object support](features/dpid-research-object-support.md) | planned | high | high | A | Medium | Resolver/trust fixtures, PID/RO-Crate model and read-only adapters remain. |
| 29 | [Pilot optional CEL metadata validation profiles](features/cel-validation-profile-pilot.md) | planned | high | medium | B+ | Medium | Rule owner, representative corpus and enforceable runtime budgets before optional CEL integration. |
| 30 | [Azure Cosmos DB bucket downloads](features/azure-cosmos-buckets.md) | planned | high | high | B+ | Medium | Named consumer/container and SDK qualification before Cosmos integration. |
| 31 | [Release-gated Beam inference integration](features/beam-inference-integration.md) | planned | medium | high | B | Medium | Verified model release/license/serving contract before Beam fixtures or integration. |
| 32 | [Swift SLM capability profile](features/swift-slm-profile.md) | planned | high | high | B | Medium | Swift license/host/runner/quality gates remain; an available Mac is not a model acceptance result. |
| 33 | [Julia decision sidecar profile](features/julia-decision-sidecar.md) | planned | high | high | B | Medium | Julia protocol, pinned runner/assets, parity and quality gates remain; final release depends on ADP. |
| 34 | [Install and operate the acornd background service](features/acornd-service.md) | planned | high | high | B+ | High | macOS ARM64 daemon release wiring/publication, signed activation and SSH; final docs/gates. Recorded native runner/key readiness is not release acceptance. |
| 35 | [Automated JSONL management with the Vergil GitLab bot](features/vergil-gitlab-jsonl-automation/index.md) | planned | high | high | A | High | BOT authority/boot/intake/recovery/review/report/schedule acceptance first; PA integration deferred until BOT-03. |
| 36 | [Power Automate Teams workflow bot](features/powerautomate-teams-bot/index.md) | planned | high | high | A- | High | Owner-only slice exists; PAB-02 interaction/privacy gate then governed solution, durable effects and pilot release. |
| 37 | [Intake approval pilot acceptance and cutover](features/powerapps-jsonl-intake/approval-release/index.md) | planned | critical | high | A | Highest | Participant/usability, role denial and real service-fault evidence before explicitly approved cutover. |
| 38 | [Shared Power Platform intake deployment](features/powerapps-jsonl-intake/shared-deployment/index.md) | planned | critical | high | A- | High | PA-41A and named environment, owners, DLP/licensing/roles/storage policy before shared deployment. |
| 39 | [Scheduled GitLab and SharePoint sync release](features/powerapps-jsonl-intake/scheduled-sync/index.md) | waiting-on-validation | high | high | A- | High | Offline definitions exist; named isolated targets/connector acceptance precede authorized activation. |
| 40 | [Retained GitLab intake fallback hardening](features/powerapps-jsonl-intake/gitlab-fallback-hardening/index.md) | waiting-on-validation | medium | high | A- | Medium | Isolated byte-boundary, concurrent-writer and native restore acceptance need authorized disposable systems. |
| 41 | [Isolate GitLab CI test and reporting runners](refactors/ci-runner-pools.md) | planned | high | medium | A- | High | RUN-01 needs runner administration and capacity; config/token/build-volume isolation unverified. |
| 42 | [Rust browser and Tauri desktop workspace for ACORN tools](features/acorn-browser-workspace/index.md) | waiting-on-validation | high | high | A- | High | Capability batch implemented; worksheet/native/provider/accessibility acceptance, Save-panel diagnosis and channel delivery remain. Windows, Needle and Apple signing deferred. |
| 43 | [Browser RADS project templates and editor URL intake](features/browser-rads-templates.md) | waiting-on-validation | high | medium | A- | High | TPL-06 packaged template/deep-link/keyboard and native-save acceptance only. |
| 44 | [Research activity graph in the ACORN browser](features/browser-research-graph.md) | waiting-on-validation | high | high | A- | Medium | Graph/Turtle and bucket provenance implemented; GPH-07 combined-source acceptance remains. |
| 45 | [Add an optional USWDS theme to the ACORN browser workspace](features/uswds-browser-theme.md) | waiting-on-validation | medium | high | A- | Medium | USW-05 observed screen-reader and live-map keyboard acceptance only. |
| 46 | [Live GitLab bot status feed](features/gitlab-bot-live-status.md) | waiting-on-validation | medium | medium | B+ | Medium | Feed/auth implemented; GBO-01/02 sustained-client and deployment credential/origin acceptance remain. |
| 47 | [Opt-in netrc authentication for native downloads](features/netrc-support.md) | waiting-on-validation | medium | medium | A- | Medium | Implementation/macOS/Linux evidence accepted; NTR-07 native Windows acceptance deferred. Earthdata excluded. |
| 48 | [GitLab shell runner readiness](testing/gitlab-shell-runner-readiness.md) | waiting-on-validation | high | medium | A- | High | GSR-02 needs resumed Windows work and a successful tagged job; last retained final-status 403 is historical. |
| 49 | [Windows acornd service, bundle, and acceptance](features/acornd-windows.md) | planned | medium | high | B+ | Medium | Windows SCM, registration, control, signed bundle and SSH remain owner-deferred. |
| 50 | [Needle routing, executor adapters, and Needle 3 release](features/needle-routing-release.md) | waiting-on-validation | high | high | A- | High | PAR-16, ADP-06/07 and NDL-02/06 consolidated; all Needle work indefinitely owner-deferred. Non-Needle agents, MCP and adapters unaffected. |
| 51 | [Headless CI SharePoint JSONL download](features/sharepoint-headless-ci-download/index.md) | planned | high | high | A- | High | Shared auth exists; SPD-26 accepted capture/native handoff and tenant federation approval precede HCI. |
| 52 | [Mint persistent names for research activities](features/rad-activity-identifiers.md) | planned | high | medium | not-assessed | High | Added 2026-12-04 after the portfolio review. Mintability is characterized: empty and non-ASCII identifiers are accepted but unmintable, and ACORN's ARK parser rejects hyphens. Owner decisions on namespace authority, mintability compatibility and stability gate AID-02. |
| 53 | [Remove TEST ONLY from Sponsor Highlights storage URLs](features/powerapps-jsonl-intake/storage-url-migration/index.md) | planned | high | medium | not-assessed | Medium | Added 2026-12-07. URL-01 live path inventory is ready; target names, stored-link rewrite and a freeze window are owner decisions before cutover. |
| 54 | [Automated image caption enrichment](features/automated-caption-enrichment.md) | planned | high | high | not-assessed | High | Added 2026-12-09. CAP-01 is blocked on an owner-approved separation between visible captions and accessibility text; runtime qualification follows without treating FastEmbed vectors as generated captions. |
| 55 | [Visual media similarity and duplicate evidence](features/visual-media-similarity.md) | planned | medium | high | not-assessed | High | VMS-01 defines a licensed pair corpus; exact/perceptual baselines precede FastEmbed qualification and a read-only similarity report. |
| 56 | [ACORN Terminal page in Desktop](features/desktop-terminal.md) | planned | high | high | not-assessed | High | TER-01 freezes a fixed ACORN command catalog; native execution, streaming, cancellation and the Dioxus page follow without exposing an arbitrary shell. |
| 57 | [Support GitHub Copilot CLI as an agent](features/copilot-cli-agent.md) | planned | high | high | not-assessed | High | CPL-01 must verify Copilot CLI transport, authentication and permission semantics before adding a profile beside Claude, Codex and OpenCode. |
| 58 | [Ontology-aligned knowledge concepts and nanopublications](features/knowledge-graph-concepts.md) | planned | high | high | not-assessed | High | ORN-01 freezes owned concept/statement/rule types; bounded RDF import, traceable reasoning and nanopublication evidence follow. |
| 59 | [Compose automatic RAD enrichment with optional agents](features/automatic-rad-enrichment.md) | planned | high | high | not-assessed | High | AEN-01 freezes deterministic-first capability ordering; optional agents receive only unresolved, bounded fields and cannot bypass review. |
| 60 | [Publish the ACORN workspace design system](refactors/published-workspace-design-system.md) | planned | high | high | not-assessed | High | WDS-01 freezes a publishable presentation/recipe/agent package boundary; publication builds on the existing catalog and Storybook without claiming Dioxus component portability. |
| 61 | [Add SARIF output to acorn check](features/sarif-check-output.md) | planned | high | medium | not-assessed | High | SAR-01 adds a host-only SARIF 2.1.0 model; diagnostic expansion, source regions, CLI integration and generated-help acceptance follow. |
| 62 | [Integrate planning portfolios into the ACORN Browser Workspace](features/planning-workspace/index.md) | planned | high | high | not-assessed | High | PWB-01 freezes the Planning page, `.wiki` folder semantics, reusable parser/graph contract, ACORN/Planning/ACORN Dev Skills tabs, ast-grep rule boundary and Waza all-skill loop; portable and browser/Desktop phases follow. |

## Coordination records

- [PowerApp and Power Automate highlight intake portfolio](features/powerapps-jsonl-intake/index.md) — Coordinates approval release, fallback, shared deployment and scheduled sync; no duplicate phases.
- [Live bot observability over SSE](features/sse-bot-observability.md) — Coordinates GBO live acceptance and ABW-70 native/deployment checks; hosted-web implementation accepted.
- [Split ACORN along layered crate boundaries](refactors/crate-boundary-architecture.md) — Coordinates unfinished package boundaries; web/desktop crates already exist.
- [Ask routing and sidecar coordination](features/slm-sidecars.md) — Coordinates deferred routing release and independent Swift/Julia feasibility; no duplicate phases.
- [Discovery and Enrichment](features/discovery-enrichment/index.md) — Coordinates deterministic-first discovery, structured enrichment, agent-assisted ambiguity, caption proposals and visual similarity.
- [Ontology, Reasoning, and Nanopublications](features/ontology-reasoning/index.md) — Coordinates non-RAD concepts, ontology-aligned reasoning and immutable nanopublication evidence in the knowledge graph.

## Plans near retirement

These plans have little or no implementation left, but the wiki must retain them until their recorded acceptance gate passes:

| Plan | Minimal remaining work | Blocker |
| --- | --- | --- |
| [Browser RADS templates](features/browser-rads-templates.md) | One packaged Tauri keyboard, deep-link, offline and save acceptance session | Accepted ABW-11 shell and available native host |
| [Research activity graph](features/browser-research-graph.md) | One combined-source browser/accessibility acceptance session | ABW-65 multi-bucket acceptance |
| [USWDS theme](features/uswds-browser-theme.md) | One observed screen-reader/live-map keyboard session and durable evidence | Available assistive-technology/browser host |

Do not delete waiting-on-validation plans solely because implementation exists. Preserve external acceptance limits until a focused session produces durable evidence.

## Planning rules

Use the repository [planning skill](../.agents/skills/planning/SKILL.md). Keep executable phases at five active hours or less, with stable IDs, exact write sets, prerequisites, one primary integration lock and focused validation. Only actively executing work is `in-progress`. Prune completed phases, preserve durable evidence outside the queue, and retire a plan only after its acceptance criteria are met. Deferred or unavailable rows remain unverified. Run the wiki validator after reconciliation and recheck the whole portfolio monthly or after changes that may satisfy multiple plans.
