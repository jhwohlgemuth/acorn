# Feature plans

DTL is the highest-priority plan as of 2026-12-25, followed by SDK, DCK and RDO. See the [portfolio review](../index.md#portfolio-review) for scope, checks and blockers.

> Retained external acceptance assets are sanitized; see [privacy and reuse limits](../privacy.md).

## Implementation and design

- [Dashboard tile layout and chart tiles](dashboard-tiles.md) — **Top priority.** DTL-01 is ready: fix number tiles that collapse on phones. A portfolio or bookmarks switch, one resizable grid, packed by default with **Place freely** kept, and value, bar, donut, trend, coverage and update tiles follow.
- [Create an SDK with one copy of each ACORN image](acorn-sdk.md) — **High priority.** SDK-01 is ready: create `acorn-sdk` with the shared images; removing the duplicate SVGs, utilities for new CLI apps, a compiled starter and the ACORN skill follow.
- [Create RevealJS presentations from projects, plans and Epics](revealjs-presentations.md) — **High priority.** Implemented in the browser and CLI (2026-12-23). DCK-11 waits for one observed Desktop save; DCK-18 is ready: publish RevealJS as an OCI artifact on GitLab that ACORN can load, then DCK-19 for Savannah.
- [RADS v1 reasoning across docs, CLI and the workspace graph](rads-ontology-reasoning.md) — The [v1 guide](../../docs/src/concepts/rads-ontology.md) is published and GitLab CI runs the reference suite. The [discovery evaluation](rads-ontology-reasoning.md#offline-discovery-evaluation) informs the planned shared evaluator for default local reasoning with `--skip ontology`, reviewed enrichment and evidence in Graph. The [assertion lifecycle](rads-ontology-reasoning.md#assertion-lifecycle) separates evidence from authority to save a reviewed field.
- [Run the assistant service from the acorn CLI and acornd](assistant-service-hosting.md) — **High priority.** ASV-01 is ready: freeze the Rust service (no Node or npm), the ACRE `assistant` and `daemon.assistant` sections and secret handling; then the `acorn-assistant` crate, `acorn serve assistant`, acornd supervision, Node retirement and Oakley setup follow.
- [Authenticated GitHub and GitLab bucket downloads](repository-bucket-credentials.md) — RBC-01 is ready: freeze GitHub/GitLab credential forms from primary docs, then a GitHub token, repository-bucket netrc, CLI wiring and docs follow.
- [Deterministic and assisted gather extraction](gather-extraction.md) — DOM extraction, bounded fetching and the typed inference contract and adapter landed. GAT-04 CLI composition is ready.
- [Conversational RAD assistance and reviewed fixes](assisted-rad-workspace.md) — Browser chat, grounding, checked proposals and the review draft are implemented against the fixture service (2026-12-17); browser acceptance (ACK-09) completed on 2026-12-18. Its repairs ACK-12 (bounded provider output) and ACK-13 (distinct proposal names) landed the same day. Desktop save and acceptance follow, after observed DSH-02/DSH-03.
- [Database-backed artifact generation](database-backed-artifact-generation.md) — SQLite resolution is implemented. DBA-03 DuckDB parity and DBA-04 manifest work are planned; the plan is proposed (2026-12-21).
- [SharePoint JSONL download for ACORN intake](sharepoint-jsonl-download/index.md) — Browser and device fixtures pass. SPD-07 capture, SPD-13 presentation and SPD-24 cache coordination are ready. Live consent and native acceptance remain open.
- [Model acquisition and metadata hardening](model-acquisition-hardening.md) — MOD-03 typed request/file-set API and consumer migration remain; independent producer artifacts and registry matrix pending.
- [Compose automatic RAD enrichment with optional agents](automatic-rad-enrichment.md) — AEN-01 freezes deterministic-first capability planning, followed by optional bounded agent proposals and reviewed Desktop integration.
- [Automated image caption enrichment](automated-caption-enrichment.md) — CAP-01 freezes separate caption and accessibility text semantics before runtime qualification, bounded image loading, reviewed proposals, and native Save.
- [Visual media similarity and duplicate evidence](visual-media-similarity.md) — VMS-01 freezes a licensed image-pair corpus; exact/perceptual baselines precede optional FastEmbed ranking and a read-only Desktop report.
- [ACORN Terminal page in Desktop](desktop-terminal.md) — TER-01 defines a fixed ACORN command catalog before bounded process streaming, cancellation, and an in-app Terminal page.
- [Support GitHub Copilot CLI as an agent](copilot-cli-agent.md) — CPL-01 verifies the actual Copilot CLI transport, auth and permissions before adding it beside Claude, Codex and OpenCode.
- [Ontology-aligned knowledge concepts and nanopublications](knowledge-graph-concepts.md) — Portable concept, statement, evidence and rule values have landed; ORN-03 bounded non-RAD RDF import is next, then reasoning and nanopublication evidence.
- [Add full-page group separators to a combined activity report](grouped-report-separators.md) — Ordered report groups and full-page PDF dividers remain distinct from existing combined reports.
- [Make monthly sponsor highlights easier to interpret and reuse](sponsor-highlights-clarity.md) — Editorial pilot, typed ASPECT graduation and target-specific integration remain.
- [Mint persistent names for research activities](rad-activity-identifiers.md) — Names use `urn:ornl:acorn:<meta.identifier>`; derivation and the changed-identifier check are ready, then configuration, crosswalk emission and docs.
- [Add read-only dPID research-object support](dpid-research-object-support.md) — Resolver fixtures, the portable identifier, RO-Crate mapping, resolver client, gather and import remain.
- [Pilot optional CEL metadata validation profiles](cel-validation-profile-pilot.md) — Rule owner, representative corpus and enforceable runtime budgets before optional CEL integration; the plan is proposed (2026-12-23).
- [Azure Cosmos DB bucket downloads](azure-cosmos-buckets.md) — Named consumer/container and SDK qualification before Cosmos integration.
- [Release-gated Beam inference integration](beam-inference-integration.md) — Verified model release/license/serving contract before Beam fixtures or integration; the plan is proposed (2026-12-23).
- [Swift SLM capability profile](swift-slm-profile.md) — Swift license/host/runner/quality gates remain; an available Mac is not a model acceptance result.
- [Julia decision sidecar profile](julia-decision-sidecar.md) — Julia protocol, pinned runner/assets, parity and quality gates remain; final release needs the generic router.
- [macOS acornd bundle, activation, and SSH acceptance](acornd-macos.md) — ACDM-16 is ready: build, sign and publish the macOS ARM64 daemon bundle; then local signed activation, SSH support and SSH acceptance follow.
- [Install and operate the acornd background service](acornd-service.md) — Shared daemon documentation and final closeout, after the macOS and Windows plans finish.
- [Automated JSONL management with the Vergil GitLab bot](vergil-gitlab-jsonl-automation/index.md) — BOT authority/boot/intake/recovery/review/report/schedule acceptance first; PA integration deferred until BOT-03.
- [Power Automate Teams workflow bot](powerautomate-teams-bot/index.md) — Owner-only slice exists; PAB-02 interaction/privacy gate then governed solution, durable effects and pilot release.
- [Intake approval pilot acceptance and cutover](powerapps-jsonl-intake/approval-release/index.md) — Participant/usability, role denial and real service-fault evidence before explicitly approved cutover.
- [Shared Power Platform intake deployment](powerapps-jsonl-intake/shared-deployment/index.md) — PA-41A and named environment, owners, DLP/licensing/roles/storage policy before shared deployment.
- [Windows acornd service, bundle, and acceptance](acornd-windows.md) — Windows SCM, registration, local control and signed bundle activation are accepted; SSH acceptance remains.
- [Headless CI SharePoint JSONL download](sharepoint-headless-ci-download/index.md) — Shared auth exists; SPD-26 accepted capture/native handoff and tenant federation approval precede HCI.

## Acceptance and deferred work

- [Scheduled GitLab and SharePoint sync release](powerapps-jsonl-intake/scheduled-sync/index.md) — Offline definitions exist; named isolated targets/connector acceptance precede authorized activation.
- [Retained GitLab intake fallback hardening](powerapps-jsonl-intake/gitlab-fallback-hardening/index.md) — Isolated byte-boundary, concurrent-writer and native restore acceptance need authorized disposable systems.
- [Browser Workspace](acorn-browser-workspace/index.md) (Epic E-BWS) — Coordinates acceptance and channel delivery for the implemented browser/desktop workspace. Needle and Apple signing deferred.
  - [Accept the Tauri shell, native effects and host foundations](acorn-browser-workspace/desktop-shell/index.md) — DSH shell, effects, companion and credentials.
  - [Accept desktop local checks, edits, exports and report publication](acorn-browser-workspace/local-workflows/index.md) — DLW diagnostics, mutation, exports and reports.
  - [Accept consented repository intake and integration provisioning](acorn-browser-workspace/repository-intake/index.md) — DRI intake and provisioning.
  - [Accept desktop agents, models and local services](acorn-browser-workspace/agents-services/index.md) — DAS agents, MCP, models, acornd, servers, Rhai and bot status.
  - [Accept the Research Activity Index and multiple buckets](acorn-browser-workspace/research-index/index.md) — RIX index and multi-bucket acceptance.
  - [Accept browser, Skill and hosted workspace behavior](acorn-browser-workspace/browser-acceptance/index.md) — BWA Skill Save, browser matrix, Pages and final accessibility.
  - [Accept and publish macOS and Linux desktop releases](acorn-browser-workspace/desktop-release/index.md) — DRP host matrix, bundles and trusted channels.
  - [Accept and publish the Windows desktop app](acorn-browser-workspace/windows-desktop/index.md) — DWN Windows daemon adapter, bundle, accessibility and channels (resumed 2026-12-21).
- [Browser RADS project templates and editor URL intake](browser-rads-templates.md) — TPL-06 packaged acceptance.
- [Needle routing, executor adapters, and Needle 3 release](needle-routing-release.md) — PAR-16, ADP-06/07 and NDL-02/06 consolidated; all Needle work indefinitely owner-deferred. Non-Needle agents, MCP and adapters unaffected.

## Coordination

- [PowerApp and Power Automate highlight intake portfolio](powerapps-jsonl-intake/index.md) — Coordinates approval release, fallback, shared deployment and scheduled sync; no duplicate phases.
- [Ask routing and sidecar coordination](slm-sidecars.md) — Coordinates four proposals: the deferred routing release, independent Swift and Julia feasibility and the Beam endpoint; no duplicate phases.
- [Discovery and Enrichment](discovery-enrichment/index.md) — Coordinates deterministic-first discovery, structured enrichment, agent-assisted ambiguity, caption proposals and visual similarity.
- [Ontology, Reasoning, and Nanopublications](ontology-reasoning/index.md) — Coordinates local RADS v1 reasoning, bounded non-RAD concepts and traceable nanopublication evidence.

See the [dependency network](../plan-network.md) and [execution locks](../parallel-execution.md) before claiming a phase.
