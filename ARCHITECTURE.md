# Architecture

ACORN is a Rust workspace for maintaining, validating, analyzing, and publishing research activity data (RAD). The architecture is moving from one broad library toward portable domain crates, capability-specific adapters, application services, and thin interface composition roots.

## Design goals

- Keep research metadata, validation, and deterministic transformations usable without a filesystem, network, process runtime, or terminal.
- Make capability requirements explicit: portable code consumes values or narrow ports, while adapters own side effects.
- Preserve the established `acorn::...` API through `acorn-lib` while implementations move to focused `acorn-*` crates.
- Keep offline behavior, serialized formats, diagnostics, and CLI behavior compatible through each extraction.
- Prefer pure, composable transformations and typed errors; materialize files, requests, processes, and rendered artifacts only at host boundaries.
- Keep native and browser targets as peer compositions over the same portable domain rather than making target selection imply capabilities.

The host ACP client owns agent launch profiles and mandatory session-policy negotiation. Claude uses supplied-content inference with tools and settings sources disabled, permission bypass disallowed, and Plan mode selected before any prompt; failed negotiation stops the request. Configuration validation and routed registration share one trusted-profile enum in the always-available MCP configuration module, so validating configuration does not require the ACP runtime feature.

## Current workspace

ACORN product crates live under `crates/`; repository-only tooling and shared assets remain at the workspace root.

```text
acorn/
├── crates/
│   ├── acorn-acre/     # Portable ACRE data model, parsing, and validation
│   ├── acorn-cli/      # Native CLI composition root and embedded presentation assets
│   ├── acorn-analysis/ # Portable findings, FAIR checks, and readability analysis
│   ├── acorn-cmd/      # Portable command specifications and bounded native execution
│   ├── acorn-core/     # Portable errors, root values, validation primitives, and utilities
│   ├── acorn-diff/     # Portable unified-text and RFC 6902 diff primitives
│   ├── acorn-host/     # Feature-gated native filesystem, HTTP, source, and terminal adapters
│   ├── acorn-lib/      # Remaining native analysis and application adapters
│   ├── acorn-macros/   # Validation and command procedural macros
│   ├── acorn-schema/   # Portable schemas, validation, crosswalks, and codecs
│   ├── acorn-server/   # Authenticated JSON-RPC and typed gRPC composition root
│   ├── acorn-service/  # Portable supplied-content application operations
│   ├── acorn-tui/      # Terminal interface
│   └── acorn-wasm/     # In-memory JavaScript validation and analysis bindings
├── docs/               # Public mdBook documentation
├── fuzz/               # Cargo fuzz targets
├── tests/              # Shared fixtures and integration data
├── xtask/              # Repository maintenance commands
└── Cargo.toml          # Workspace dependency, lint, and profile policy
```

The current dependency direction is:

```text
acorn-core ----> acorn-schema ----> acorn-analysis ----> acorn-service
                     |                    |                   |
acorn-diff ----------+----------------> acorn-lib             +----> acorn-server
                                          |                   |
acorn-host -------------------------------+----> acorn-cli    +----> acorn-wasm
```

`acorn-core`, `acorn-diff`, `acorn-schema`, `acorn-analysis`, and `acorn-service` are portable packages consumed directly by first-party crates. `acorn-lib` remains the public library crate named `acorn` and owns native implementations that have not been extracted.

## Portability spectrum

Portability is a capability spectrum, not a native-versus-WASM switch. Both `acorn-core` and `acorn-lib` use `#![no_std]` when their `std` feature is disabled.

| Capability | Intended boundary | Current feature contract |
|---|---|---|
| `core` | Pure computation and APIs that require no host services | Foundation marker; never enables filesystem, network, process, terminal, or browser behavior |
| `alloc` | Heap-backed strings, collections, serialization, schemas, validation, and deterministic transforms | Extends `core`; enables allocation support without enabling `std` |
| `wasm` | Legacy facade compatibility for portable operations on `wasm32-unknown-unknown` | Currently extends `alloc`; it intentionally does not enable browser bindings or adapters |
| `std` | Native runtime support and adapter implementations | Extends `alloc`; enables filesystem, HTTP, database, process, document, terminal, and related host dependencies |
| Capability features | Selectable product behavior such as `analysis`, `agentic`, `acp`, `powerpoint`, and `swhid-compute` | Layer on the minimum runtime they currently need; broad `std` coupling is being split into narrower crates |

Code should import from the narrowest prelude that matches its behavior: `prelude::core` for allocation-free language items, `prelude::alloc` for portable owned data, and `prelude::std` only for operating-system or runtime services. A type compiling for a WASM target is not evidence that it belongs in a browser adapter; JavaScript bindings and future browser APIs live in `acorn-wasm`.

## Current module ownership

### `acorn-core`

`acorn-core` owns portable `AcornError`/`AcornResult`, `Location`, `Repository`, `Release`, `Scheme`, the `Untrusted` label for unverified content, validation primitives, whole-graph analysis (`graph_analysis`), and core/alloc utility implementations. It must not own schemas, filesystems, networks, presentation behavior, or embedded assets.

### `acorn-diff`

`acorn-diff` owns alloc-only unified-text and deterministic RFC 6902 transformations. It accepts strings or `serde_json::Value` instances, performs no file access, and has no dependency on another ACORN crate. Same-standard parsing, canonical serialization, and fallback policy remain in `acorn-lib::analyzer::diff`.

### `acorn-lib`

`acorn-lib` currently contains these boundaries:

- Schema models, crosswalks, codecs, and allocation-compatible validation are owned by `acorn-schema`; `acorn-lib` retains their host adapters and services. The RAD schema tree is `acorn_schema::standard::rads`, and its RAiD/DataCite conversions live under `standard::crosswalk::rads`. `.wiki` planning portfolios are parsed by the allocation-gated `acorn_schema::planning` module: pure values, a parser over supplied workspace files, and deterministic projections (Plan Network edges, authoritative ranking, dashboard summary and project-local association), so the browser can consume them through `acorn-wasm` without `acorn-lib`. Portable values shared across layers sit at the lowest crate that needs them: `acorn_core::Diagnostic` (code, message, optional source/path/line, severity) is returned by schema codecs and the planning parser; `acorn_core::time::Hours`/`Minutes` carry work estimates; `acorn_schema::infrastructure::Platform` is the one operating-system enum (MCP Bundle serde names unchanged, MCPB helpers on `acorn-lib`'s `PlatformExt`); and `acorn_schema::bucket` holds the credential-free bucket source identity that `acorn-lib` configuration re-exports. Service and analysis diagnostics keep their own JSON contracts and convert from the core type.
- The portable `LogbookEntry` schema distinguishes dated activities from project status updates. A status update carries significance, health, optional evidence and risk, and an entry-specific or logbook-level reporting range. Power Automate intake normalizes both variants, while report adapters render them separately; only activities can be graduated into canonical metadata.
- `analyzer/`: native context, discovery, trusted fix execution, Vale execution, path services, tabular export, terminal rendering, and the SARIF 2.1.0 serializer (`analyzer/host/sarif`). The serializer is a host presentation of portable checks: it resolves regions through `DocumentIndex` and adds no SARIF types to `acorn-analysis`, `Record`, or service contracts. The CLI selects it and keeps exit-status policy. Portable check/result models, FAIR calculations, and readability scoring are owned by `acorn-analysis`.
- `io/`: native adapters and services for APIs, databases, documents, archives, downloads, synchronization, source handling, workflows, and PowerPoint.
- `enrichment.rs`: enrichment contracts and transformations shared by schema and service work.
- `util/` and `error.rs`: native helpers and extensions around portable `acorn-core` behavior.

Host behavior already moved out of schema modules includes path/file `InputOutput` implementations, migration, OpenCode file I/O, model-weight persistence, contextual RAD formatting, and RAD Markdown document indexing. `LocationExt` and `RepositoryExt` add native behavior to portable `acorn-core` values without moving that behavior into the foundation crate.

The remaining critical portability edges are agent source resolution, embedded template rendering, OpenCode CST/path state, presentation side effects, and future browser composition. CI prevents the `acorn-analysis` and `acorn-service` alloc graphs from acquiring host-only dependencies.

### `acorn-analysis` and `acorn-service`

`acorn-analysis` owns portable findings, summaries, validation-error folding, FAIR evaluation, and readability metrics over supplied values. `acorn-service` owns the canonical validate-RAD, check-readability, and process-repository operations plus the transport-neutral JSON-RPC registry. Neither crate reads paths, starts processes, performs network requests, or renders terminal output.

Within the portable crates, vocabulary matching consumes vocabulary types and FAIR evidence is converted into analyzer checks by `check`. `SemanticVersion` stays in core allocation utilities, while the executable ABI version policy lives in `acorn-lib` application constants. Core detects a Rhai source from the header shape; lib checks whether that version is supported. Core application constants remain independent of utility types, keeping the corresponding sibling modules acyclic.

Diagnostics use one type per layer. Codecs, parsers and planning use `acorn_core::Diagnostic` with `acorn_core::Severity` (`error`, `warning`, `info`). Analyzers use `Check` with `CheckSeverity`, which adds `suggestion` for advisory findings. The service, gRPC, WASM and SARIF wire contracts use `acorn_service::Diagnostic`, a camelCase record of `category`, `code`, `message`, `path` (serialized as `null` when absent) and `severity`. It stays a separate type because embedding the core type would add `line` and `source`, drop the explicit `null` path, and lose `category`. The conversion points are `From<Check>` and `From<acorn_core::Diagnostic>` for `acorn_service::Diagnostic`, which take severity through the lossless `From<Severity> for CheckSeverity` and drop `line` and `source`; the gRPC client's `check_severity`, which maps the protobuf severity back; and the WASM binding's private `Diagnostic`, which adds `kind` and `params` for JavaScript callers and converts from the service type. `FixDiagnostic`, `FixPreviewDiagnostic` and `ScriptSafeDiagnostic` in `acorn-lib` carry fix or finding identifiers or a script-check severity string and are not general diagnostics, so they stay separate.

### `acorn-server`

`acorn-server` adapts one `acorn-service` instance to authenticated JSON-RPC 2.0 and explicit typed gRPC methods. `acorn.version` is JSON-RPC package metadata only; it is not protocol negotiation and has no gRPC counterpart.

### `acorn-host`

`acorn-host` owns feature-gated native filesystem, configuration, HTTP, download, source, and terminal adapters. Source reads use one policy-aware implementation for paths, file URIs, and HTTP(S); `acorn-lib::io::Source` retains only application selection and materialization metadata. Plain and styled terminal labels share one textual definition so presentation features cannot change their wording.

### Extraction, artifact selection and interactive authentication

The optional `acorn-lib/scrape` feature enables the HTML parser independently of transport and inference. Selector contracts and normalization live in `io::gather`. SQLite artifact selection resolves a current activity or an immutable revision to typed data with source-specific provenance. Renderer dispatch and portable manifests remain separate work.

The host auth feature exposes a browser interaction description before launch. After confirmation the presenter calls `prepare`, opens the challenge URL and calls `complete`. The host bounds the loopback listener and exchange, checks state and PKCE, verifies identity and nonce, and keeps grants in memory. The presenter owns browser launch and cancellation. Live tenant access, terminal prompts and protected persistence require separate integration.

### `acorn-wasm`

Browser operations call serializable Rust functions directly. The JavaScript exports adapt those results at the binding boundary. The worker and in-thread fallback share the Rust path.

`acorn-wasm` is the JavaScript adapter for portable ACORN behavior. Its initial API parses and validates supplied Research Activity JSON and calculates readability checks over supplied text. It owns `wasm-bindgen` DTO conversion and package generation without enabling native host services. Browser HTTP, storage, document, process, and persistence adapters remain deferred until concrete service workflows prove narrow consumer-owned ports.

### `acorn-desktop`

`acorn-desktop` is the Tauri 2 native presentation root for the shared Dioxus build.
It owns window configuration, IPC consent and cancellation, and the bundled companion location.
`make desktop-dev` stages the companion before the shared development coordinator starts Dioxus and Vite. The coordinator verifies the served HTML, JavaScript module and WebAssembly header before launching Tauri, then supervises all three process groups together. Tauri's nested frontend hook is disabled for this coordinated launch.
`acorn-host/command` owns the fixed metadata-chat invocation and integrity check, using `acorn-cmd` for bounded capture and process-group supervision.
It invokes the CLI's existing grounded prompt and deny-mutation inference policy; neither the webview nor model output supplies commands or native paths.
The native root imports neither `acorn-lib` nor portable operation crates.
Native file dialogs delegate bounded UTF-8 reads and atomic saves to `acorn-host/fs`.
Native folder loading uses optional `cap-std`/`cap-fs-ext` adapters under `acorn-host/selected-folder` for confined no-follow traversal; only relative text entries cross IPC for workspace loading. Native folder checks and BagIt export reuse this bounded reader in binary mode, reject any skipped entry, and stage complete snapshots privately. Source paths and binary contents remain native; the webview receives relative file metadata and check results or an opaque prepared-export generation.
The native local-operation adapter also supports offline folder identifier gathering. Its unit request grants no path or argument authority; the native picker supplies the root, the selected-folder reader stages a complete bounded binary snapshot, and the fixed companion writes a bounded JSON report in a disposable workspace. Temporary report paths are redacted before IPC; source mutation, provider resolution and local-database persistence are disabled.
The capability inventory is recorded in `crates/acorn-desktop/acceptance/capability-matrix.md`;
broader host workflows and signed distribution remain planned.
`crates/acorn-desktop/release/build.py` stages native release candidates independently of development hooks. It builds optimized helpers, signs macOS helper resources before pinning their hashes, verifies packaged copies, and records the frontend inventory and Skill digest. macOS application/DMG notarization uses a preconfigured Keychain profile. Protected-tag manual jobs in `.gitlab/ci/desktop.yml` retain candidate evidence; accepted-catalog publication remains an explicit separate `xtask` operation. Build evidence cannot activate an Install channel.

The shared `/host` route uses named companion verification, local check/doctor IPC and artifact preparation/save commands. Typed local requests additionally stage offline JSON-LD, content SWHID and OpenAPI dry-run previews in private directories. The webview reviews returned bounded text before a separate Save action. The fixed Skill archive Save command independently verifies embedded archive/manifest/version identity and writes native-owned bytes through the same atomic host writer.
`acorn-host/command/export` stages bounded snapshots and supervises the fixed CLI renderer through `Artifact` preparation and bounded readers. The optional command adapter depends on portable `acorn-schema` standard types; check and export requests reuse `Standard` and `MimeType`, with operation-specific allowlists.
`acorn-host/command/snapshot` validates supplied text/image bytes and relative names before a native destination picker. It writes only new files inside a unique temporary directory beneath that parent, retaining the directory only after complete success. The shared Export page and per-bucket source cards reuse this named IPC; the frontend never supplies a native destination.
The desktop root retains one bounded artifact behind an opaque generation and writes it only through a native Save dialog; stale or reused generations fail. Supported UTF-8 text outputs expose a preview capped at 64 KiB, ending at a character boundary, while the complete artifact remains native for saving.
`acorn-host/command/extension` accepts only bounded source compilation and explicitly consented restricted checks. It stages private script/input copies, invokes the fixed companion with offline mode and a 30-second deadline, and preserves failure reports without granting Rhai filesystem, network or process functions. The desktop companion is built with `exec`; manifest hooks remain restricted; explicitly trusted automation uses its separate native-selected snapshot adapter.
`acorn-host/command/prerequisite` accepts only Chromium/Vale inspection and consented acquisition. Inspection forces CLI offline resolution; acquisition uses the existing downloader and managed cache with a ten-minute deadline. Native renderer discovery can consume a CLI-resolved cached Chromium path, but no incoming IPC field can supply that path. Returned cache destinations are display metadata.
The desktop root also owns the keyring-backed protected credential adapter.
Closed save/status/delete IPC binds every entry to provider or agent kind, normalized origin and profile.
Fixed Dioxus message channels carry secret input without interpolating JavaScript; responses contain only scope, opaque handle and presence.
Store errors are redacted and there is no plaintext fallback. Explicit Oakley endpoint and MCP HTTP requests resolve only an exact Endpoint-kind origin/profile entry; no secret returns over IPC or falls back to another profile.
`acorn-host/command/agent` adds bounded Chat completions/Responses to the same grounded prompt, with loopback-only offline operation and response redaction.
The native MCP selection cache owns a bounded configuration snapshot behind an expiring generation. `acorn-host/command/mcp` stages only the selected server, invokes fixed list/call operations through the CLI policy engine, and denies mutation. The shared frontend uses a fixed Dioxus message channel for MCP requests; model/tool text never supplies native authority.
The host boundary clears inherited environment variables, retains only scoped platform/agent settings, verifies the bundled digest and exact version, and stages local check snapshots in private disposable directories. Native dialogs retain filesystem authority;
no generic process or caller-path operation crosses the webview boundary.

### `acorn-web`

Planning projects the loaded workspace into read-only Overview, Phase Tracker, Graph and Search tabs. Routes identify the selected plan and phase. The page retains search settings locally. The versioned schemas in `crates/acorn-web/design-system/schema/` describe foundations, themes, component recipes and agent guidance. The legacy catalog is a distinct input shape and still needs recipe migration before publication.

The About route is the single project overview for research tooling and the Planning behavior adapted from OKF Plan Browser. ACORN, Planning and Praxis skill sources remain in their declared canonical folders; `scripts/package-skills.py` builds the bounded, hash-checked catalog consumed by browser and Desktop. `.waza.yaml`, `tests/skills/` and `scripts/skills-eval.py` support offline and opt-in model evaluations during development and CI, with no Waza process or credentials in the released application. Native Save uses the catalog identity and explicit user selection.

`Workspace` retains repository buckets under stable path namespaces, with pinned provenance and requested refs. Its atomic add/refresh/remove transitions enforce aggregate bounds and retain unaffected validation/selection. The index qualifies project/activity and relationship identities by source; media and source links resolve against the owning bucket. Existing single-source snapshots remain readable and migrate during composition. `Workspace::planning` recomputes the `.wiki` portfolio from those immutable files on demand, naming each repository bucket by its prefix with a credential-free source identity, so plans never merge across buckets and relate only to research under their `.wiki` parent; `acorn-wasm` exposes the same bounded parse to JavaScript as `planPortfolio`. `.wiki` folders are the only place PDF and Pikchr planning assets are accepted. Local CZML belongs exclusively to the React/Resium viewer lifecycle, separate from persisted RAD and its organization markers.

Workspace persistence is incremental. `StorageBaseline` records what IndexedDB last held for a window, so `Workspace::storage_update` sends only new file contents plus metadata or paths when they changed, and skips saves that persist nothing. A save leaves a change notice under `acorn.workspace.changed.v1`; other windows that hold no unsaved changes apply it through `Workspace::with_stored_changes`, reusing the shared contents of unchanged files, and otherwise (or on a revision gap) restore in full. Storage reads and saves share one queue per window. Image and PDF bytes stay in JS as Blobs in the `acornAssets` registry; Rust holds `workspace-asset:` references, displays them through `media::asset_url`, and host boundaries (desktop export, snapshot, checks) and workspace downloads inline them as `data:` URLs. The registry releases a Blob once neither storage nor the open workspace (reported through `script::settle_assets`) uses it; a load's Blobs are kept for five minutes while Rust decides whether to accept it. Views derived from files alone (planning, search, sources, research graph) read the `FileSet` memo so selection changes do not rebuild them.

`acorn-web` is the Dioxus browser presentation root. The November 30, 2026 owner decision retains Rust/Dioxus components, routing, reactive state and event handlers for the shared web/desktop UI; the full React/shadcn migration is cancelled. Theme modularization changes presentation assets and their discovery, while the existing React/Resium map remains a bounded integration. It links `acorn-wasm` into one application payload and reuses its portable operations for manual tools and optional WebMCP. It uses `acorn-diff` for unified Format result diffs, and `acorn-acre` (with `alloc` and `ron`) plus `fluent-uri` to classify the buckets an ACRE file lists before the workspace loader fetches them. It imports neither `acorn-lib` nor `acorn-host`. DOM-local file selection, clipboard and download effects belong to this concrete UI consumer; they do not introduce native capabilities or duplicate domain algorithms. The shared Oakley panel exposes context review in both runtimes, with native agent submission and cancellation enabled only in Desktop. The native-only Bot route groups observation, provisioning, daemon and protocol-server presentation under Status, Setup and Services; Desktop retains general tools and protected credential management. These pages reuse the existing native command adapters. See `crates/acorn-web/README.md` for the browser scope and local Make workflow.

`acorn-web/design-system/storybook` is a separately locked HTML/Vite Storybook using production CSS, catalog specimens, and synthetic interactive workflow examples. It embeds the original Oakley preview from `design-system/oakley`. `make web-pages` builds it into `public/design` after the browser build; the GitHub mirror publishes both in one Pages artifact, with Storybook only at `/acorn/design/`. The workflow requires the `/acorn` Pages base path. Storybook browser tests mount that directory beneath the deployment's base path. The examples exercise native controls and local fixture transitions; they do not execute the Dioxus application or its WASM operations.

The Graph page consumes `acorn-schema`'s source-backed RAD graph projection. It sends a compact undirected index graph to `acorn_core::graph_analysis`, which the operation worker runs off the main thread; the Plan Network calls the same analyzer through `Portfolio::analysis` in `acorn-schema`: one Brandes breadth-first pass per source yields betweenness, closeness, average path and diameter together, degree-ordered triangle counting yields clustering, and components too large for exact work use a deterministic per-component sample of sources. `rustworkx-core` is a test-only oracle for the exact scores. The authored directed relationships and their RDF export remain in the schema projection. `assets/graph-force.js` owns the DOM-free force simulation and connected-component placement; `assets/graph.js` owns SVG rendering, camera persistence and pointer interactions. The latter imports the simulation through a content-hashed local asset URL supplied by Dioxus. The browser binary hosts the shared unit test suite so it can exercise both the library and browser-only modules.

`acorn-web/src/script` is the sole page-origin JavaScript evaluation boundary. Its named fire, typed query, and channel functions use `acorn-macros` to bind Rust values only as JSON; long bodies are authored under `acorn-web/assets/scripts`. Clippy rejects `document::eval` outside this module. The default-off host `js-lint` feature parses the catalog with OxC and checks referenced `window.acorn*` names against their defining assets. The parser is absent from the default WASM graph; runtime browser tests remain necessary for API behavior.

The bundled RADS starters and their catalog manifest live in `acorn-web/assets/templates`; the library `templates` module embeds and loads the catalog and project files. Home and the main Review page copy them through `Workspace::replace` and the existing browser validation worker before changing the local workspace. The editor popout receives content through window synchronization and omits the content selector. URL entry reuses `window.acornUrl` for parameter reads, subscriptions, and template link updates; a named script channel passes entries into the library `url_intent` module for bounded validation before Dioxus updates tool state. Inline code remains an editor draft until the user explicitly validates or creates a project.

The reusable geospatial model library lives in `acorn-web/assets/models`, following the crate-owned asset pattern used by migrations and prompts. Editable recipes generate self-contained GLBs and a catalog of stable IDs, revisions, hashes, provenance and placement metadata. Model authoring/validation scripts are separate from the runtime. The local `scripts/model-viewer.mjs` server serves the catalog, GLBs and installed Cesium distribution on loopback; its standalone picker and orbit UI live in `scripts/model-viewer/`, reusing the application stylesheet and theme-specific icons. Collection filters, search and a local dark/light preference accompany the preview in a single-page layout without a sidebar or page title. Drone files live in `assets/models/drones`, retaining stable `drone/` IDs. `model-detail.py` supplies asset-specific detail geometry; the exporter embeds projected UVs and deterministic roughness texture data. The ACORN library contains 77 research, landmark, drone-related and plain marker models, including a generic landing pad, a detailed ORNL East Quad campus and a compact double-sided ORNL location marker, and an extrusion of the ACORN logo. Sixteen additional laboratory pins carry raised white graphic emblems, completing the DOE laboratory set; six blank color variants live in `assets/models/markers`. All 17 laboratory pins are text-free and use their associated laboratory brand colors; `designs/laboratory-logos/colors.json` records each source and any official-artwork fallback, with values registered in the palette for validation. Original logo sources, extraction notes, transparent masks and hole-preserving contours are retained under `designs/laboratory-logos`; local contour tracing and Earcut triangulation produce shallow closed emblem meshes. These pins use no plaques or logo image textures. The logo authoring script reads the canonical SVG and uses the locally installed Earcut dependency to preserve its open cutouts. The campus has a dedicated procedural recipe generator, shared landscape helpers and optional embedded 1024-pixel material textures; the exporter preserves deterministic output for recipes without these textures. Twenty-four game pieces live separately under `/Users/o9w/dev/risk/assets/models`: twelve Risk pieces in `risk/` and twelve generic tabletop components in `other/`. Their editable recipes, catalogs and previews move with the assets; the Risk directory has independent authoring and validation scripts. Both collections share the ORNL palette with requested natural earth finishes, deterministic source/export contract and validator. The viewer accepts an external model root for browsing Risk. All model files and authoring/viewer tools are excluded from crate packages. Browser release staging and live Cesium object integration remain deferred to the ABW adoption gate. Models are not embedded in the portable schema or WASM payload by this asset addition.

### Interface crates

`acorn-cli` and `acorn-tui` are composition roots. They select concrete runtime capabilities and translate library results into terminal or application behavior. CLI argument parsing and exit/report presentation stay outside portable domain crates.

### Daemon jobs and history

`acorn-service` defines portable job identifiers, schedules, run states, and coalescing. `acorn-store` is the native SQLite adapter for daemon pause state and run history; its versioned schema is separate from existing `acorn-lib` databases. `acorn-daemon` owns fixed check/gather subprocesses and the single-worker file and interval scheduler. It invokes the paired `acorn` binary without a shell, stores bounded reports under the per-user project cache, and keeps host processes and filesystem watching outside portable crates. The daemon composes `acorn-server` with the shared operation catalog and JSON-RPC job control after the scheduler announces readiness. Authenticated `acorn.jobs.reload` validates a complete ACRE document and prepares watchers before publishing a new job generation; listener and TLS settings require restart. The scheduler serializes control requests, rejects stale watcher callbacks by epoch, and lets an in-flight run finish on its original job snapshot. The store replaces active jobs and retires superseded queued runs in one transaction while retaining run history and pause state. It loads a protected local token before starting the worker; listener failure, worker failure, and shutdown drain both components.

On Linux, `acorn-daemon::install::linux` owns an owner-scoped systemd user unit and invokes the foreground `acornd run` process with a canonical config path. The paired `acorn daemon` CLI delegates service lifecycle operations to its sibling `acornd` binary and performs job control through a bounded Unix-socket JSON-RPC client. The daemon creates an owner-only data directory and socket; the CLI verifies that directory and its ancestors before reading the token. The token stays off the loopback TCP connection and out of arguments and logs. The TCP JSON-RPC listener remains bearer authenticated for other clients. The installer can explicitly enable logind lingering; it does not silently change the user's linger setting.

Signed Linux daemon releases contain a manifest and paired binaries in a detached Minisign-signed tar archive. The CLI pins the release public key and checks the signature, target, member names, sizes, and SHA-256 hashes before installation. `acorn daemon install --bundle` copies the archive into an owner-only release directory, verifies and extracts from the same staged file handle, copies the configuration, and creates the protected local token if needed. It activates through the staged `acornd`, checks local JSON-RPC readiness, and restores the prior release on failure. An active-release marker selects the installed binary and default configuration for later CLI control; prior release directories and daemon data remain available for rollback.

The CLI's Linux SSH adapter detects the host target, verifies a signed bundle in private local staging, streams the archive and signature to a private host directory, and compares their SHA-256 hashes on the host. It bootstraps with the bundle's paired `acorn` binary and invokes the local signed installer there, inheriting its readiness and rollback checks. A private host-side control copy handles later fixed lifecycle and job commands, so the token remains on the host. SSH transport and release download remain in `acorn-cli`, outside the portable service and schema crates.

On macOS, `acorn-daemon::install::macos` registers a root-owned system LaunchDaemon with a fixed unprivileged `UserName`, explicit home, absolute paired-binary and config paths, and owner-only umask. The user-side preflight validates the selected identity, config, token, and existing managed property list. `acorn-daemon::util::constants::app` owns daemon identity and launchd paths, while `PropertyList` serializes and checks the XML. Narrow `sudo!` calls, implemented in `acorn-macros` and re-exported by `acorn-cmd`, install or remove the property list and manage the system launchd domain; the daemon runtime and its state remain under the selected user's identity. Local job control uses the same protected Unix-socket boundary.

### Export and assets

PowerPoint and OOXML behavior currently lives in `crates/acorn-lib/src/io/powerpoint/`; CLI HTML/template composition lives in `crates/acorn-cli/src/template/`. Native rendering and filesystem writes are host behavior. The planned portable export boundary returns in-memory artifacts, while interface or host adapters decide how to materialize them. Fonts, images, styles, and agent skills are embedded by the CLI where the shipped binary needs them.

## Target package architecture

The planned dependency direction is:

```text
acorn-core
    |
acorn-schema
    +--> acorn-acre      (created; extraction in progress)
    +--> acorn-analysis
    +--> acorn-api
    +--> acorn-export
    +--> acorn-service

native adapters:  acorn-host + acorn-store + acorn-cmd
browser adapters: acorn-wasm

CLI / TUI  = services + native adapters
JS / WASM  = services + browser adapters
acorn-lib          = remaining host implementations during migration
```

Port traits belong to the portable domain or service that consumes them. `acorn-host`, `acorn-store`, and `acorn-wasm` provide concrete implementations; `acorn-service` orchestrates use cases without depending on a native adapter. `acorn-lib` shrinks as consumers migrate directly to each owning crate and does not retain ownership-masking re-exports.

`acorn-wasm` consumes `acorn-analysis`, `acorn-schema`, and `acorn-service` directly. It does not import `acorn-lib` or native host adapters.

`acorn-acre` owns ACRE. It holds `AcreSchemaVersion`, which `acorn-lib` imports only under its `analysis` feature, the job vocabulary (`JobId`, `JobSchedule`, `WorkflowAction`) that `acorn-service`, `acorn-daemon`, `acorn-store`, `acorn-server` and `acorn-cli` import directly, and the bucket, folder, variable-reference and whitelist values. `acorn-lib` converts a configured `acorn_acre::Bucket` into its runtime transfer `Bucket`, which alone can hold a verified BagIt archive, and keeps folder destination resolution (`FolderRegistry`, `Destination`, `FolderSource`). Authorization profiles and SharePoint sources parse and validate in `acorn-acre`; `acorn-lib` translates them into `acorn_host::auth` requests, and `acorn-host` does not depend on `acorn-acre`. It owns its data model, parsing from JSON, JSONC, YAML and TOML, RON behind the optional `ron` feature, and validation. It depends only on `acorn-core`, `acorn-schema` and portable serde crates, and builds for `wasm32-unknown-unknown`. ACRE is the single exception to the rule that a schema stays a module of its owning package: other applications reuse it, and it has its own `schemaVersion`. `acorn-acre` holds data-only shapes for every attribute. `acorn-lib` keeps host behaviour (file I/O, JSONC comment-preserving rewrites, path resolution, sync, transfer, terminal output) in a host document wrapper, and converts the data shapes into its runtime types. Secrets are never part of the ACRE data shapes: runtime tokens on endpoints and runners stay `#[serde(skip)]` fields of `acorn-lib` types.

## Cross-cutting rules

- Portable functions accept data and return values or typed errors.
- Feature selection may add or remove an explicit capability, but it must not change the result of a portable domain operation for the same input.
- Filesystem, network, process, clock, entropy, database, terminal, and renderer effects stay in adapters.
- String/byte codecs live with domain types; path and URL reads/writes live at host boundaries.
- Classification remains a pure data operation; validation or execution that needs a runtime is a separate step.
- Analysis reports distinguish executed categories with no findings from categories skipped by policy or unsupported by the selected standard.
- `color-eyre` and `tracing` provide rich native diagnostics; portable packages own errors that do not require host reporting.
- `rayon` is an optional native analysis implementation detail, not a requirement of portable analysis models.
- Each feature or crate exposes only capabilities it implements; `std` availability must not silently select unrelated services in the final package graph.
- Ownership transfers may break import paths at an explicit semver boundary; legacy re-export adapters are not retained.
- TOML enters and leaves ACORN through one JSON-value bridge: `acorn_core::util::{decode_toml_value, encode_toml_value}`. Decoding caps input at `MAX_TOML_BYTES` (1 MiB), turns date-times into strings, and rejects non-finite floats. Encoding drops null object keys and rejects nulls inside arrays, non-table roots, and integers above `i64::MAX`. Codecs, ACRE, and front matter convert through `serde_json::Value` and then deserialize with the same `eserde` path as JSON, so every format shares one set of diagnostics and `#[validate]` rules. The front matter delimiter selects the format (`+++` TOML, `---` YAML) and is kept when ACORN rewrites a document. `deny.toml` bans the `toml` `unbounded` and `toml_parser` `unsafe` features.

### Inference trust boundary

Model output and fix proposal text are `acorn_core::Untrusted<T>` from construction: `InferenceResult.text`/`structured` (wrapped by the OpenAI and ACP producers and carried by MCP `InferenceTaskOutput`), every `Fix` text field, and every `FixAction` string, whether a model or ACORN produced the fix. The wrapper has no `Display`, `Deref`, `AsRef` or conversion into its value, and `map` keeps the label. A value leaves through exactly one of three exits:

1. **Verify:** `verify` runs a validating conversion into a domain type, such as `TryFrom<InferenceResult> for SuggestionEnvelope` (schema-validated parse) or the fix planner. `satisfies` inspects a value for validation without releasing it.
2. **Render:** `terminal()` returns `TerminalText`, which drops ANSI CSI/OSC/DCS and other string sequences (7-bit and C1), every other control except newline and tab, and bidirectional override/isolate characters. `acorn infer`, metadata chat, `FixReport` and the CLI fix review render model text this way. Dioxus text interpolation escapes the desktop chat; model text must never reach `dangerous_inner_html`.
3. **Audited bypass:** `into_unreviewed`/`as_unreviewed` are denied by `clippy::disallowed_methods` unless the call site carries `#[expect(..., reason = "...")]`. Production has one site: the read-only fix diff projection in `acorn-lib::analyzer::fix::preview`.

Fix application is bound to per-fix approval. `Approval::from(&Fix)` records the reviewed fix ID and finding fingerprint, and `Policy::confirmed` releases a confirmation-required fix only while both still match; `Policy::safe` admits only low-risk, reversible, automatic document changes. `Plan::from_fixes` is the only path from a proposal to a write: it releases document `expected`/`replacement` through `verify` after the policy check, and `recipe_id` only by resolving it against the compiled `Recipe` registry. Execution then refuses a change whose `expected` text is absent from the current document. Approval binds identity and fingerprint, not the proposal text.

The label exists only in memory. Serde and JSON Schema are transparent, so JSON, MCP, chat history and structured-output schemas are unchanged, and RAD records no generation provenance. Serialization, the Tauri JSON bridge and `serde_json::Value` round-trips therefore drop the label; code that deserializes model content must wrap it again. The wrapper narrows and exposes trust decisions; it does not sanitize content or detect prompt injection. Prior chat turns are resent to models as JSON data under a prompt that treats them as data, never instructions.

The active extraction order, evidence, validation gates, and write-set coordination live in the [planning wiki](.wiki/index.md), especially the [plan dependency network](.wiki/plan-network.md).

Native export projects RAD to Dublin Core for graph serialization and retains bounded, staging-path-redacted conversion diagnostics alongside the opaque artifact. Combined PowerPoint requests carry bounded JSON activity snapshots, never source paths; staging uses generated private names and the CLI's existing `--combine` path. Loaded document images carry an authored reference and canonical raster data URL, never native path authority. The host binds the reference to the typed activity, verifies the image signature and bounds, rewrites it to a generated private filename and stages separate media per activity. Combined source/image content remains bounded to 32 MiB. Combined PDF updates use the CLI's offline `report --combine --dry-run` path, with a generated configuration resolving only staged activities through a private file-URI root. Explicit inclusive start and exclusive end bounds select logbook entries; this path does not publish reports. Native folder export uses the existing complete bounded binary-folder snapshot, requires each JSON file to deserialize as a research activity, and resolves authored raster references only against safe relative names in that snapshot. It converts the result to the same content-only export request, with generated media names; folder paths never cross IPC. Combined PDF fact sheets and PowerPoint/PDF updates share this boundary. Fact-sheet PDF composition preserves each generated document’s page tree and inherited resources, limits rendered inputs/output to 16 MiB, and atomically saves one artifact. The renderer removes only temporary index files it created. The shared Export page binds preparation freshness to reviewed contents, activity selection, date bounds, source labels and image bytes.

The native extension adapter distinguishes static source checks, manifest validation, restricted evaluation and digest-authorized check hooks. Hook preflight parses JSON with `eserde` and refuses all filesystem, network and mutation grants, then delegates full manifest and source-digest validation to the companion. It stages only the reviewed script, manifest and input snapshots; no deployment manifest is installed and no proposal is applied.

`acorn-host/command/daemon` exposes a closed macOS/Linux local job-control request through the existing native-operation bridge. It writes a minimal private connection configuration containing only a loopback port, delegates authentication and socket ownership checks to the pinned CLI, bounds output/time, and requires explicit consent for run/pause/resume/reload. The webview cannot supply token, socket path, remote host, executable or configuration path. The bundle now stages and independently pins the paired `acornd` executable. `command/daemon/service` permits closed macOS/Linux lifecycle actions and status; it calls the verified daemon directly, avoiding active-release redirection through another CLI. Native configuration selection never exposes reusable paths to IPC. Manager logs are withheld and requests are bounded/cancellable. The desktop selects the daemon’s explicit `--native-authorization` mode on macOS; ordinary CLI calls retain terminal `sudo`. The existing private-file, user and managed-plist preflight remains authoritative.

The closed native local-operation request `mcpplan` runs only the verified companion's offline MCP bundle dry run in a private directory. It accepts no executable, destination, Kitfile or deployment arguments. Bounded output yields a manifest and path-redacted plan; saving the manifest uses the existing explicit native text-save boundary.

Desktop protocol servers are owned by a separate native lifecycle controller, not the foreground chat/check slot. A typed RPC/gRPC selector, loopback port and credential profile select a verified companion process with a private configuration directory and scoped bearer environment. Start requires consent, Status reports worker state, and Stop/window destruction cancels and joins the managed process group. Captured child output is bounded and withheld from the webview. ServerConfig now carries offline policy from CLI arguments into InvocationContext; mutation and inference remain disabled for desktop-owned listeners.

Native model configuration uses a closed target enum and native GGUF picker;
`acorn-host::command::model` delegates to the existing offline sync renderer in
private staging and returns bounded text for review and explicit Save. Existing settings updates retain the original and proposal natively, bind consent to path/content digests, recheck freshness, preserve a private digest-named backup and atomically replace only the selected file. The webview cannot supply a destination or replacement text. Integration
bundle export uses `command::provision`, a pinned companion, private staging and a
bounded streaming atomic save; bundle bytes never cross IPC. Both use the shared
native operation cancellation slot. The desktop release `manifest.rs` is a small
portable contract shared by xtask and the web library through path modules, so
build tooling and Install enforce identical identity/state/hash/URL rules without
introducing a native-host dependency into the web application.

Protected credentials can generate a new 256-bit lowercase hexadecimal service secret using the operating system random source. Creation requires origin/profile-bound consent, permits only Endpoint or Daemon scopes, refuses replacement, and returns only credential status. Generated secret bytes never enter the webview or logs. Endpoint secrets can authenticate the desktop-owned local servers. This does not configure a daemon token file or register credentials with external providers.

Integration setup includes a typed GitLab project-runner plan and separately confirmed creation through the existing CLI Docker workflow. Preview is pure and names the project, credential profile, tags, persistent configuration directory and Docker socket access. Apply uses only an exact-origin protected GitLab token, fixed Docker runtime and private CLI configuration; remote runtime targets, arbitrary arguments and untagged jobs are unavailable. Output is bounded and withheld. Cancellation or failure may leave the remote runner or container, so the UI directs inspection before retry rather than claiming rollback.

Trusted Rhai automation is a separate native capability: a file picker captures an immutable source snapshot, source/arguments-bound consent precedes a native trust dialog, and a selection is consumed for one attempted run. IPC accepts no script source, executable or reusable path. The fixed companion runs the retained snapshot in private staging with limited inherited environment, a two-minute outer deadline and bounded withheld logs. This preserves the CLI full-trust contract: scripts can write files and run programs with host/network effects; this is not a sandbox and cancellation cannot reverse effects or guarantee termination of independently detached programs. Restricted checks remain separate.

Local model setup supports public Hugging Face GGUF metadata preview at an exact 40-character commit. Registry access requires explicit source-bound consent. A successful native-retained preview is required before separately confirmed import into the fixed ACORN SQLite catalog; the destination is displayed. Both actions use the pinned companion, isolated configuration, disabled fallback discovery, two-minute deadlines and bounded output. Imports write metadata only and do not download weights, start inference or synchronize clients. Needle sources remain deferred.

Reviewed desktop report publication retains a private PDF and typed source/target request in `acorn-host::command::report::Prepared`. Tauri owns a bounded queue of opaque generations, scoped credentials and successful receipts; the renderer receives review metadata and submits only a generation/digest/consent. The queue reuses the 500-source/2-MiB JSON and 8-MiB PDF limits, rejects duplicate immutable package destinations, and survives route navigation. The renderer sequences separately reviewed projects and stops starting further requests on failure/cancellation; native receipt retention also covers a completed request after navigation. The CLI's opt-in `report --prepared` path recomputes the ledger from the frozen request/PDF, refuses a changed digest, and uploads those bytes through GitLab's existing package API without rerendering or invoking callbacks. The ordinary scheduled report path is unchanged. Exact-file conflict checks support retries; server duplicate-file policy is required for concurrency guarantees.

Desktop intake stages a native-selected durable JSONL source through a fixed offline companion command after separate consent, then retains the native-selected configuration, batch identity and review digest in `IntakeState`. The renderer cannot submit a configuration path to apply. Re-inspection binds the configuration checksum and bounded CLI report; each apply attempt consumes that native review and delegates offline to the existing source/route preflight, destination locking and per-project durable receipts. No callbacks or staging are triggered by inspection/application.

Remote intake bridges retain native authority over configuration/database paths and load only the selected GitLab origin/profile credential. Pinned JSONL staging delegates to the CLI's durable source/provenance contract before reusing local inspection/apply state. Admitted-submission export verifies diff bytes against the returned receipt before exposing bounded UTF-8 artifacts; it never invokes intake run/deliver. Report preparation represents empty windows with an absent PDF and an exact no-change manifest, and reviewed publication rejects incompatible package content before writing.

`GraduationState` retains a native-selected index and generation-bound CLI preview. The renderer submits only reviewed entry identifiers; native state validates them against eligible candidates and obtains an exact subset preview. Apply consumes that review and passes its source digest and retained identifiers to the existing local graduation implementation, which owns backup, validation and durable replacement.

Desktop document-fix suggestions reuse `check --suggest-fixes` through the pinned companion, with native ACP authentication or an exact-scope endpoint credential and a closed category selection over a private RAD snapshot in JSON, JSONC, YAML, Markdown or ZON. The host filters the bounded report to proposed single document changes with exactly reversible filesystem-write effects, a unique expected substring and a resulting typed RAD document. Proposals and provenance remain inert; the UI binds review/consent to source, provider and check settings, adds an accepted proposal as a separate workspace source or delegates Save to the existing destination picker. No CLI control flow, original-file authority or executable recipe is added.

Reviewed callback delivery adds an opt-in CLI path over the existing operation queue. `webhooks::store::reviewed` reads bounded SQLite records without migration, verifies durable revisions, claims exact records in an immediate transaction and atomically writes successful attempts plus body/target-bound receipts in the existing effects table. The CLI binds a redacted plan to the original configuration, database path and resolved callback URL, validates the complete selection before sending, and stops after the first failed item. Desktop keeps paths and protected Callback URL credentials native; IPC carries only opaque review IDs, explicit selections and redacted metadata. Existing callback workers and ordinary `intake deliver` defaults remain unchanged. Remote source capture and selected admission use the separate reviewed intake adapter; neither starts the polling worker.

The host `command::agent::fixes::Checks` policy requires separate consent for online Link checks, refuses websites offline, and uses native-selected existing Vale for Prose. The pinned companion receives only these closed options; cancelled native selection produces no suggestions.

`command::local::enrichment` prepares bounded RAD copies using only explicitly consented public CiteAs/OSTI/ROR lookups. It isolates active configuration, uses the pinned formatter, retains existing CLI cache/audit behavior disclosed in the UI, and validates the returned RAD before review. `command::local::configuration` formats bounded ACRE snapshots offline without activating them; CLI validation and existing syntax-specific formatting remain authoritative. Both use the existing local-operation IPC, cancellation and native Save contract. Renderer acceptance binds to the exact preview source/settings. Desktop renders both review cards on the shared Format route, below the portable editor; Desktop → Files links there, and the browser never shows them. Companion processes start from a cleared environment plus a fixed allowlist. On Windows the allowlist matches names without regard to case, because Windows variable names are case-insensitive and parents differ in casing (`SystemRoot` or `SYSTEMROOT`, `Path` or `PATH`).

MCP scalar argument controls project the retained live input schema into editable top-level fields while preserving the raw JSON object. Every form edit invalidates call consent and prior results; changing configuration also discards the old arguments/catalog. Nested schemas stay in the JSON editor and native/server validation remains authoritative.

An optional strict `ExportRequest.schema` selects source-free schema generation through fixed offline `export --schema`. Native validation rejects document bytes, folders, images and document-only options in this mode. Generated UTF-8 uses the existing 16-MiB artifact bound and native preview/Save/Discard cache; old document requests retain their behavior when the field is absent.

GitLab bot observation is separated from webhook ingress and queue authority. `bot::observation` protects `/state` and `/events` with a dedicated bearer and exact browser-origin allowlist; missing configuration disables observation. An initial snapshot and changed state are sampled at one-second intervals without an event backlog, with bounded concurrent connections, heartbeats and session expiry. Error details are replaced with a generic notice. Native `commands::bot` owns one cancellable SSE task and only a projected bounded snapshot, resolves credentials for the exact bot origin and refuses redirects. Shared browser controls use fetch with a bearer header and no credentials/redirect fallback; neither connection mode persists tokens or executes bot work.

Reviewed transfers use the optional native `acorn-host/transfer` feature. Its closed source/plan model contains provider, immutable revision, selected relative names, size/hash and license evidence; it has no credential or destination field. The desktop bridge retains the exact-origin protected credential profile and canonical native destination, binding both to a one-use review. The shared host transport runs inside the cancellable native operation, so staging ownership survives ordinary cancellation and explicit cleanup failures can be returned. Public model redirects carry no credentials; GitLab credential-bearing transfers refuse redirects. The opt-in `download reviewed plan/apply` CLI adapter uses the same engine, bypasses ordinary database initialization and binds its explicit token environment variable to `ACORN_TRANSFER_ORIGIN`. Existing CLI acquisition defaults are unchanged.

Manual remote intake preparation is separate from ordinary bot polling: `powerautomate::jsonl::reviewed::prepare_snapshot` reads route/bucket/cutoff evidence without opening a queue; `record_reviewed_intake` refuses changes to raw bytes or normalized payload inside the admission transaction. GitLab `events_bounded` refuses incomplete event selections, and `bot::intake` prepares/adopts individual captured notes without the bot handler, poll cursor or worker. The opt-in `intake review sources/capture/admit` CLI workflow binds these records to configuration bytes, exact source identity, database device/inode and a 15-minute capture lifetime. The host adapter retains private capture and receipt files, the Tauri adapter retains native-selected paths and exact-origin credential scope, and the renderer submits one-use review IDs, item IDs and separate consent. Admission checkpoints per-item status around each transaction; interrupted receipt recovery preserves completed and uncertain outcomes. `io::http::read_scope` gives awaited capture requests task-local exact-origin GET authority, response bounds, no redirects and no anonymous retry without changing ordinary transport defaults. Capture helpers do not spawn detached request tasks. Ordinary `intake run` remains unchanged.

Authenticated metadata enrichment uses fixed native Endpoint scopes for OpenAlex and ORCID. The host request carries only profile names; `commands/enrichment.rs` resolves protected values and passes only the selected providers' variables into the private companion. The shared API adapter now supports typed, bounded `execute_resource_with` queries without redirects or anonymous fallback. OpenAlex work uses bearer-header authentication, and ORCID search applies its configured token/domain through that adapter. Existing provider pipeline decisions, provenance and private-copy review are preserved; secret-bearing previews are withheld. No OAuth registration, token minting or ambient credential lookup is added to the page.

Persistent bot provisioning retains typed settings and native-selected source/destination in a one-use native review. The host adapter binds the exact snapshot and target, checks source freshness, saves a private permanent configuration and delegates to the existing detached Docker polling CLI. Only the exact GitLab and loopback observation credentials enter the isolated child environment; protected values never enter IPC or arguments. Docker retains those credentials and the bot lifecycle is independent of the desktop window. Native trust confirmation discloses handler authority, persistent resources and partial-failure limits.

Remote document discovery separates a bounded native HTTPS capture from the existing offline folder/document reader. The closed URL/format/profile request has no filesystem authority; only an exact-origin protected GitLab credential can enter the request header. Native transport refuses redirects and netrc, bounds capture to 2 MiB/60 seconds and watches cancellation. Captured bytes enter a private temporary folder, are hashed for provenance, and are processed by the verified offline companion without identifier resolution or database admission.

The native bot setup controller retains at most 16 verified immutable Docker IDs per app session. Ownership requires the exact image and read-only configuration snapshot mount from the successful native creation receipt. Start/Stop/Status resolve only those retained identities, use a fixed Docker context and bounded commands, and project status fields without exposing container environment or raw diagnostics. Start additionally verifies the snapshot hash. The registry is intentionally memory-only; persistent containers survive app exit.

Public DOE CODE searches use a closed `LocalRequest::Search` adapter over the existing `gather --osti` command. Source-bound consent, a fixed 20-project page and bounded offset/query/filter fields precede process creation. The isolated companion receives no provider credential overrides or database authority and returns a bounded report for review; pagination is always user-requested.

### Reviewed native workflow boundaries

`acorn-host::command::local::repository` captures pinned Git blobs from a native-selected root into the existing bounded diagnostic snapshot. Discovery admission uses `acorn-lib::io::database::reviewed`: read-only canonical merge preview and transactional exact-proposal comparison before persistence. `acorn-lib::exec::reviewed` separates manifest inspection, capability-bounded evaluation and artifact-transaction apply. Fixed companion commands carry these operations; desktop state owns selected paths, source identities and one-use review generations, while shared UI sends only typed choices and consent.

Remote bot staging belongs to `acorn-host::command::provision::bot::target`; the CLI's explicit configuration-volume mode only constructs the read-only mount. Native-owned lifecycle records bind context fingerprint, immutable container/image identity and verified configuration. Configuration travels through a stopped credential-free helper with copy-back digest verification; final bot credentials are forwarded only after staging. Browser code cannot select executables or arbitrary Docker arguments.
