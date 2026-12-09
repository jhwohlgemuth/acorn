# Feature plans

Currency reviewed 2026-12-01, with ACK priority refreshed 2026-12-05; scope, checks and blockers are in the [portfolio review](../index.md#portfolio-review). These entries describe remaining work.

> Retained external acceptance assets are sanitized; see [privacy and reuse limits](../privacy.md).

## Implementation and design

- [Deterministic and assisted gather extraction](gather-extraction.md) — GAT-00 parser dependency qualification is ready; extraction, transport and CLI/TUI integration follow.
- [Conversational RAD assistance and reviewed fixes](assisted-rad-workspace.md) — Owner priority: ACK-01 selects a browser service boundary for the existing Dioxus Oakley panel; grounded chat follows, with reviewed fixes consuming the implemented `Untrusted` fix-action boundary.
- [Database-backed artifact generation](database-backed-artifact-generation.md) — DBA-02 SQLite current/revision resolution is ready; renderers and provenance follow.
- [SharePoint JSONL download for ACORN intake](sharepoint-jsonl-download/index.md) — SPD-04 browser OAuth and SPD-24 cache coordination ready; capture, native cache and tenant acceptance remain.
- [Interactive metadata chat and terminal prompts](interactive-metadata-chat.md) — IMC-12 TUI consumer seam and IMC-14 multi-select are ready; final release follows.
- [Model acquisition and metadata hardening](model-acquisition-hardening.md) — MOD-03 typed request/file-set API and consumer migration remain; independent producer artifacts and registry matrix pending.
- [Compose automatic RAD enrichment with optional agents](automatic-rad-enrichment.md) — AEN-01 freezes deterministic-first capability planning, followed by optional bounded agent proposals and reviewed Desktop integration.
- [Automated image caption enrichment](automated-caption-enrichment.md) — CAP-01 freezes separate caption and accessibility text semantics before runtime qualification, bounded image loading, reviewed proposals, and native Save.
- [Visual media similarity and duplicate evidence](visual-media-similarity.md) — VMS-01 freezes a licensed image-pair corpus; exact/perceptual baselines precede optional FastEmbed ranking and a read-only Desktop report.
- [ACORN Terminal page in Desktop](desktop-terminal.md) — TER-01 defines a fixed ACORN command catalog before bounded process streaming, cancellation, and an in-app Terminal page.
- [Support GitHub Copilot CLI as an agent](copilot-cli-agent.md) — CPL-01 verifies the actual Copilot CLI transport, auth and permissions before adding it beside Claude, Codex and OpenCode.
- [Ontology-aligned knowledge concepts and nanopublications](knowledge-graph-concepts.md) — ORN-01 defines portable concept, statement and rule values for bounded non-RAD RDF, reasoning and nanopublication evidence.
- [CZML standard data model](czml-standard-model/index.md) — CZM-14 public usage/classification documentation; optional AGI types require a confirmed consumer.
- [Add full-page group separators to a combined activity report](grouped-report-separators.md) — Ordered report groups and full-page PDF dividers remain distinct from existing combined reports.
- [Make monthly sponsor highlights easier to interpret and reuse](sponsor-highlights-clarity.md) — Editorial pilot, typed ASPECT graduation and target-specific integration remain.
- [Mint persistent names for research activities](rad-activity-identifiers.md) — Mintability is characterized; owner decisions on namespace authority, mintability compatibility and stability gate derivation, configuration and crosswalk emission.
- [Accept TOML for ACRE configurations, RADs, and prompt front matter](toml-document-support.md) — TOML bridge, anchored `---` front matter, dependency guards, ACRE `.acorn.toml`, `+++` front matter for prompts, logbooks and Markdown RADs, TOML RAD reading, and CLI, adapter, and ACRE filename surfaces implemented; TOM-09 docs and TOM-11 browser workspace entries are ready. The TOM-10 fuzz run needs a cargo-fuzz host; RAD writing is owner-deferred.
- [Add read-only dPID research-object support](dpid-research-object-support.md) — Resolver/trust fixtures, PID/RO-Crate model and read-only adapters remain.
- [Pilot optional CEL metadata validation profiles](cel-validation-profile-pilot.md) — Rule owner, representative corpus and enforceable runtime budgets before optional CEL integration.
- [Azure Cosmos DB bucket downloads](azure-cosmos-buckets.md) — Named consumer/container and SDK qualification before Cosmos integration.
- [Release-gated Beam inference integration](beam-inference-integration.md) — Verified model release/license/serving contract before Beam fixtures or integration.
- [Swift SLM capability profile](swift-slm-profile.md) — Swift license/host/runner/quality gates remain; an available Mac is not a model acceptance result.
- [Julia decision sidecar profile](julia-decision-sidecar.md) — Julia protocol, pinned runner/assets, parity and quality gates remain; final release depends on ADP.
- [Install and operate the acornd background service](acornd-service.md) — macOS ARM64 daemon release wiring/publication, signed activation and SSH; final docs/gates. Recorded native runner/key readiness is not release acceptance.
- [Automated JSONL management with the Vergil GitLab bot](vergil-gitlab-jsonl-automation/index.md) — BOT authority/boot/intake/recovery/review/report/schedule acceptance first; PA integration deferred until BOT-03.
- [Power Automate Teams workflow bot](powerautomate-teams-bot/index.md) — Owner-only slice exists; PAB-02 interaction/privacy gate then governed solution, durable effects and pilot release.
- [Intake approval pilot acceptance and cutover](powerapps-jsonl-intake/approval-release/index.md) — Participant/usability, role denial and real service-fault evidence before explicitly approved cutover.
- [Shared Power Platform intake deployment](powerapps-jsonl-intake/shared-deployment/index.md) — PA-41A and named environment, owners, DLP/licensing/roles/storage policy before shared deployment.
- [Windows acornd service, bundle, and acceptance](acornd-windows.md) — Windows SCM, registration, control, signed bundle and SSH remain owner-deferred.
- [Headless CI SharePoint JSONL download](sharepoint-headless-ci-download/index.md) — Shared auth exists; SPD-26 accepted capture/native handoff and tenant federation approval precede HCI.

## Acceptance and deferred work

- [Scheduled GitLab and SharePoint sync release](powerapps-jsonl-intake/scheduled-sync/index.md) — Offline definitions exist; named isolated targets/connector acceptance precede authorized activation.
- [Retained GitLab intake fallback hardening](powerapps-jsonl-intake/gitlab-fallback-hardening/index.md) — Isolated byte-boundary, concurrent-writer and native restore acceptance need authorized disposable systems.
- [ACORN CLI shell completion files](cli-shell-completions.md) — Completion implementation is complete; CSC-03 retains final lint/drift/help evidence after the dependency-build stall.
- [Rust browser and Tauri desktop workspace for ACORN tools](acorn-browser-workspace/index.md) — Capability batch implemented; worksheet/native/provider/accessibility acceptance, Save-panel diagnosis and channel delivery remain. Windows, Needle and Apple signing deferred.
- [Browser RADS project templates and editor URL intake](browser-rads-templates.md) — TPL-06 packaged template/deep-link/keyboard and native-save acceptance only.
- [Research activity graph in the ACORN browser](browser-research-graph.md) — Graph/Turtle and bucket provenance implemented; GPH-07 combined-source acceptance remains.
- [Add an optional USWDS theme to the ACORN browser workspace](uswds-browser-theme.md) — USW-05 observed screen-reader and live-map keyboard acceptance only.
- [Live GitLab bot status feed](gitlab-bot-live-status.md) — Feed/auth implemented; GBO-01/02 sustained-client and deployment credential/origin acceptance remain.
- [Opt-in netrc authentication for native downloads](netrc-support.md) — Implementation/macOS/Linux evidence accepted; NTR-07 native Windows acceptance deferred. Earthdata excluded.
- [Needle routing and native capability parity](needle-router-native-parity.md) — PAR-16 final release is blocked on explicit resumption; all Needle work is indefinitely deferred.
- [Generic ask executor adapters](ask-executor-adapters.md) — Heterogeneous executor matrix/release waits for owner-deferred PAR-16; existing non-Needle adapters remain available.

## Coordination

- [PowerApp and Power Automate highlight intake portfolio](powerapps-jsonl-intake/index.md) — Coordinates approval release, fallback, shared deployment and scheduled sync; no duplicate phases.
- [Live bot observability over SSE](sse-bot-observability.md) — Coordinates GBO live acceptance and ABW-70 native/deployment checks; hosted-web implementation accepted.
- [Ask routing and sidecar coordination](slm-sidecars.md) — Coordinates deferred routing release and independent Swift/Julia feasibility; no duplicate phases.
- [Discovery and Enrichment](discovery-enrichment/index.md) — Coordinates deterministic-first discovery, structured enrichment, agent-assisted ambiguity, caption proposals and visual similarity.
- [Ontology, Reasoning, and Nanopublications](ontology-reasoning/index.md) — Coordinates non-RAD concepts, traceable reasoning and nanopublication evidence without confusing them with RAD facts.

See the [dependency network](../plan-network.md) and [execution locks](../parallel-execution.md) before claiming a phase.
