<div align="center">
  <img src="docs/src/_assets/banner-docs.svg" alt="ACORN Banner" width="350px">
</div>
<br>
<br>

[<img alt="gitlab" src="https://img.shields.io/badge/code.ornl.gov-research_enablement-00662C?style=for-the-badge&logo=gitlab&color=%2300662C
" height="20">](https://code.ornl.gov/research-enablement/acorn)
[<img alt="unsafe forbidden" src="https://img.shields.io/badge/unsafe-forbidden-00662C?style=for-the-badge&logo=rust" height="20">](https://github.com/rust-secure-code/safety-dance/)
[<img alt="crates.io" src="https://img.shields.io/crates/v/acorn-cli.svg?style=for-the-badge&color=fc8d62&logo=rust" height="20">](https://crates.io/crates/acorn-cli)
[![Latest Release](https://code.ornl.gov/research-enablement/acorn/-/badges/release.svg?style=flat-square)](https://code.ornl.gov/research-enablement/acorn/-/releases)
[<img alt="AI Assisted" src="https://www.aihonestybadge.com/badges/ai-assisted.svg" height="20">](https://www.aihonestybadge.com)
> Accessible Content Optimization for Research Needs

:seedling: ACORN is a Rust CLI and library for validating research activity data (RAD), adding linked-data context, and exporting records as PDF, PowerPoint, CFF, Markdown, JSON, YAML, or ZON. Its source records are portable files that can be version controlled and processed locally.

ACORN is context-aware at the data and workflow level. It keeps project descriptions with their identifiers, provenance, and relationships so people and software can interpret records in context. That awareness can unlock a fuller understanding of the work by making documented connections and gaps visible.

The browser and Desktop workspace also browse read-only `.wiki` planning portfolios from local folders and supported GitHub/GitLab repository buckets. Planning provides Overview, Phase Tracker, Graph and Search alongside research activities. The Skills page offers verified ACORN, Planning and Praxis bundles; Desktop Save requires explicit selection. See [the browser workspace guide](crates/acorn-web/README.md) and [the skill evaluation workflow](CONTRIBUTING.md#agent-skill-evaluations).

Rust library users: the RAD schema module is now `acorn_schema::standard::rads`. The former `acorn_schema::research_activity` path was removed. `ResearchActivity`, RAD file formats, and the `rads` CLI spelling retain their names and behavior.

> [!NOTE]
> **AI assistance disclosure, Level 4.** ACORN uses AI in accordance with [`VisidataMachineAssistanceLevel::Significant`](./crates/acorn-schema/src/standard/rads/aspect/mod.rs): humans author most project code, while AI tools may directly create or edit auxiliary files such as documentation and tests. Humans retain review and decision authority. AI-assisted contributions at this level must identify the model and version used and the responsible human operator in the contribution metadata.

[[_TOC_]]

## What ACORN does

The shared browser/desktop workspace supports multiple repository buckets with source provenance and local CZML globe overlays. Desktop groups native tools into Files, Models, Integrations and Automation tabs, with icons on section titles. The desktop-only Bot page follows Desktop in navigation and groups bot status, provisioning, daemon and protocol-server controls. The Export page below Convert exposes Source and Output choices directly: select JSON or YAML, choose PDF or PPTX, prepare, then save. It also supports archive and reviewed workspace-folder saves. A native folder can supply combined PDF fact sheets, PowerPoint or PDF updates, with confined local images and an included-activity review. Combined workspace reports offer activity selection, PowerPoint fact sheets and PDF updates with an explicit date window. Validated JSON PDF/PowerPoint exports can include loaded authored raster images; Integration setup previews and saves the companion's MCP manifest offline. It also adds reviewed offline JSON-LD, content-SWHID and OpenAPI previews, complete Skill ZIP saves, folder BagIt ZIP preparation, offline folder checks, restricted Rhai review/evaluation, explicit Chromium/Vale prerequisite acquisition and MCP tool-schema inspection with required-field guidance and explicit argument defaults. Desktop can explicitly start and stop authenticated, read-only loopback RPC/gRPC servers using a saved bearer credential. These newest capabilities have compilation/build evidence; broader acceptance remains pending. See the [workspace guide](crates/acorn-web/README.md) and [desktop guide](crates/acorn-desktop/README.md).

The `acorn` command checks and formats research records, adds linked-data context, and creates reusable outputs. It runs on Windows, macOS, and Linux. See [Why ACORN?](https://acorn.ornl.gov/motivation.html) for the project-level research model and its intended uses.

Run `acorn say` to print the acorn mascot greeting, or `acorn say "Hello, Oakley!"` to supply your own speech bubble. `--wrap` sets the text width in columns (40 by default).

Direct inference supports OpenCode, Codex, and Claude through ACP. Use `acorn infer run summarize input.json --agent claude` with an installed, authenticated Claude Agent ACP adapter. See [inference setup](docs/src/cli-reference/commands/infer.md#claude-through-acp) for installation, usage costs, and the content-only permission policy.

The bot can also consume a GitLab JSONL logbook inbox, durably admit authorized submissions, and propose project updates through review. See [ACRE inbox configuration](docs/src/concepts/acre.md#gitlab-logbook-inbox).

ACRE application configuration accepts JSON, JSONC, YAML, RON, and TOML. The portable parser is the [`acorn-acre`](docs/src/concepts/acre.md#portable-crate) crate (`alloc` for WebAssembly, optional `ron` for RON). See the [ACRE format guide](docs/src/concepts/acre.md) for filenames, validation, and formatting behavior. The workspace can also [load every GitHub and GitLab bucket an ACRE file lists](docs/src/concepts/acre.md#load-configured-buckets-in-the-workspace) as one previewed batch.

RAD files, logbooks, prompt data, crosswalk contacts, and front matter may also be TOML, with `+++` delimiting TOML front matter. TOML has no null, so writing drops null keys and rejects nulls inside arrays, and date-times are read as strings. See [TOML support](docs/src/concepts/toml.md).

CZML, the JSON scene format CesiumJS uses, is a schema-checkable standard. `acorn check` classifies any `.czml` file, and any `.json` array whose first packet has `"id": "document"`, as CZML; `--standard czml` skips detection. Only the schema category runs, so checking a scene never fetches its images, models, or tilesets. `acorn export --schema --standard czml` prints the JSON Schema (`--format yaml` for YAML), and `acorn diff` compares two CZML documents semantically. Crosswalks to or from CZML, formatting, and link, prose, quality, FAIR, and readability checks are unsupported. Field shapes follow [czml-writer's schema at `61cd1d5a`](https://github.com/AnalyticalGraphicsInc/czml-writer/tree/61cd1d5a890ad955da081250849b99c5fd238921/Schema); the six `agi_*` extension graphics are preserved unchanged rather than typed. Before CZML became a standard, these files were classified as RAD and failed RAD validation; they now get CZML schema checks instead.

Native `acorn download` can use HTTP Basic credentials from a selected netrc file for HTTPS BagIt archives: `acorn download https://data.example.org/bag.zip --netrc` discovers the home file, or `--netrc-file /private/path/credentials` selects one file. Both flags are opt-in and apply only to archive sources. See [netrc download configuration](docs/src/cli-reference/configuration.md#netrc-for-remote-bagit-archives) for the supported syntax and security boundaries.

Prose checks use Vale from `PATH` when available. Otherwise, ACORN downloads its pinned Vale 3.28.1 release into a versioned per-user cache, so an older cached binary does not override a pin update.

The source-built `acornd run [CONFIG]` serves authenticated requests and runs configured check/gather jobs in the foreground. Its authenticated `acorn.jobs.reload` JSON-RPC method applies a complete job configuration without restarting the process and returns the active generation. Listener and TLS changes require a restart. On Linux, place matching `acorn` and `acornd` binaries together, create a private token at the daemon data path, then run `acorn daemon install --config /path/to/.acorn.jsonc` to register and start a systemd user service. Add `--linger` only when this user should remain active after logout. `acorn daemon service-status`, `start`, `stop`, `restart`, and `uninstall` manage the user service; `list`, `status JOB_ID`, `history JOB_ID`, `run JOB_ID`, `pause JOB_ID`, `resume JOB_ID`, and `reload` use the protected token through an owner-only Unix socket. The daemon protects its data directory before opening that socket. TCP JSON-RPC remains bearer authenticated for other clients. Pass `--config PATH` to job commands when the service uses a non-default config path.

For a signed Linux release, keep `acornd-vVERSION-TARGET.tar.gz` and its `.minisig` file together. Run `acorn daemon verify-bundle /path/to/acornd-vVERSION-TARGET.tar.gz` to check the signature, target, manifest, and binary hashes. Run `acorn daemon install --config /path/to/.acorn.jsonc --bundle /path/to/acornd-vVERSION-TARGET.tar.gz` to stage the paired binaries, create an owner-only control token when needed, and activate the user service. Uninstall an existing source-built service before the first signed installation; later signed releases can upgrade in place. The installer retains earlier release directories for rollback and preserves daemon data on uninstall.

For an SSH-managed Linux host, put the daemon configuration on that host first, then run `acorn daemon --host ssh://user@host install --config /host/path/.acorn.jsonc --bundle /local/path/acornd-vVERSION-TARGET.tar.gz`. Keep the detached `.minisig` beside the local bundle. The CLI detects the host architecture, verifies the signed bundle locally, checks transferred bytes on the host, and uses the paired CLI to activate the service and check readiness. A release CLI can fetch its matching bundle from its embedded package registry; a source build needs `--release-url HTTPS_BASE_URL` when `--bundle` is omitted. Use `acorn daemon --host ssh://user@host list` and the other daemon subcommands for host-side control. The token stays on the host, and `--offline` requires a local `--bundle`.

For an access-controlled package registry, download the archive and its `.minisig` with your registry credentials, then pass the local archive with `--bundle`. Remote installation does not transmit registry credentials or the daemon token to the host.

On macOS, the same paired source-built binaries and private token can be registered with `acorn daemon install --config /absolute/path/to/.acorn.jsonc` from the selected user's account. The command requests administrator access only to install a root-owned system LaunchDaemon and manage launchd; `acornd` runs as that user with its home and an owner-only umask. The config and token must be private regular files owned by that user. `--linger` applies only to Linux. `stop` unloads the LaunchDaemon, `start` loads it, and `uninstall` removes its registration while preserving user data.

Logbooks accept both dated activity entries and project status updates. Status updates record the monthly change, its significance, project health, optional evidence and risk, and the reporting range used by reports. Existing activity entries retain their JSON format.
For existing local project indexes, `acorn intake stage --batch --source <URI-or-path>` groups JSONL into one reviewable multi-project batch. Sources can be local paths, `file:` URIs, or GitLab file URLs; remote sources are captured at an immutable commit for offline review. `intake inspect` previews routes and diffs before `intake apply --batch-id` writes them. After ingestion, `intake run --index` supports `--dry-run` previews, `--interactive` review, and `--force` to accept all eligible promotions. See [intake sources and review](docs/src/cli-reference/commands/intake.md).

The browser’s **Planning** page reads a loaded `.wiki` folder. On Home, **Open file or folder → Wiki** loads only the `.wiki` files from a chosen folder; a folder without one is loaded as a standalone wiki. Use **Overview** to inspect the queue, **Phase Tracker** to review work, **Graph** to explore links and **Search** to find text in plans and related documents. Search results link back to the plan or phase. Select a plan to open its details in the current tab: rendered Markdown with in-wiki links, each phase's parsed budget, write set and validation, adjacent documents and assets, parse warnings, related plans, and copyable agent commands for its next phase. Operating-system tags such as `os:linux` show the platform's logo and colour. You can try the bundled sample without editing project files. A Phase Tracker item's open button shows that phase in the plan details, and the Source tab then opens at the phase's line.

## Installation
See [the ACORN book](https://acorn.ornl.gov) for detailed installation instructions for the [CLI application](https://acorn.ornl.gov/getting-started.html#installation) and [🦀Rust packages](http://acorn.ornl.gov/packages/README.html). Portable integrations can use `acorn-schema`, `acorn-analysis`, and `acorn-service` directly; authenticated JSON-RPC and typed gRPC deployments use `acorn-server`. Python users can use the independently maintained [🐍`acorn-py` companion project](https://code.ornl.gov/research-enablement/acorn-py). Contributors can check the portable Rust surface using the [WebAssembly development guide](http://acorn.ornl.gov/packages/acorn-web.html).

Shell completion files are in [`completions/`](completions/). With the repository as the current directory, load the file for your shell:

| Shell | Load for the current session |
| --- | --- |
| Bash | `source completions/acorn.bash` |
| Zsh | `fpath=($PWD/completions $fpath); autoload -Uz compinit; compinit` |
| Fish | `source completions/acorn.fish` |
| PowerShell | `. ./completions/_acorn.ps1` |

For persistent completion, place the matching file in your shell's completion directory or add its load command to your shell profile. After changing CLI arguments, run `make completions` and `make check-completions`. The hidden `acorn --generate-completions <bash|fish|powershell|zsh>` option can also write a script to standard output.

The local [browser](crates/acorn-web/README.md) provides ten research tools without a backend. Its RADS template picker offers three validated starters in JSON or YAML with highlighted previews, and Review accepts bounded `code`, `template`, and HTTPS file `url` links. Run `make web-setup` once, then `make web-dev`; use `make web-check`, `make web-test`, `make web-build` and `make web-preview` for validation and release-preview review.

Private browser repository access stores session tokens separately by provider and HTTPS host. Authenticated transport failures distinguish a blocked authorization preflight from an unreachable host and offer retry, local-file fallback, and token-free diagnostics.

The [component Storybook](crates/acorn-web/design-system/storybook/README.md) includes the complete Oakley playground. Run `make storybook` locally; the GitHub mirror's Pages build publishes it only at `/acorn/design/`.

## Architecture

The browser's [3D model asset library](crates/acorn-web/assets/models/README.md) contains 51 validated GLBs: research objects, U.S. landmarks and 33 drone-related assets, with editable sources and ORNL colors. Run `npm --prefix crates/acorn-web run models` to browse them with orbit controls at [localhost:8085](http://127.0.0.1:8085/). Twelve Risk assets are delivered separately under `/Users/o9w/dev/risk`; the guide includes their viewer command. Models and tooling are excluded from crate releases; the ORNL oak-leaf pin is bundled as a globe landmark.

> See [ARCHITECTURE.md](./ARCHITECTURE.md)

## Desktop development

The development desktop application shares the browser workspace and provides an
Oakley chat panel backed by the existing `acorn ask` metadata prompt, plus offline one-shot Needle route preview with a native-selected existing model. See the
[desktop build and chat instructions](crates/acorn-desktop/README.md). Native manual
acceptance and signed distribution remain pending.

The desktop development app also prepares selected RAD snapshots as PDF, PowerPoint, DOCX logbook updates, CFF, JSON/JSONL, Markdown, YAML or ZON and saves them through native dialogs. PDF export fails before replacing output when authored images cannot load or decode. See [native export](crates/acorn-desktop/README.md#native-export) for renderer requirements and current limitations.

The desktop Host page manages scoped credentials in the operating system's protected store with explicit save/replace consent and delete controls. See [protected credentials](crates/acorn-desktop/README.md#protected-credentials) for platform prerequisites and the current agent integration boundary.

Native checks can include category execution metadata with `acorn check PATH --output json-report`. The versioned `execution` section distinguishes executed, skipped and unsupported checks and includes reasons. The existing `--output json` format is unchanged. The desktop local-check workflow uses the richer report.

`acorn check PATH --output sarif` writes one SARIF 2.1.0 log to stdout for code-scanning and CI consumers. Each validator or Vale finding becomes its own result with a stable rule ID and, when the source resolves uniquely, a one-based region. Exit status, `--all` and `--no-fail` behave as in the other output modes. SARIF output does not include fix suggestions. See [SARIF output](docs/src/cli-reference/commands/check.md#sarif-output).

Desktop local document intake can gather identifiers from a selected folder offline, review the captured-file/discovery report, and save it through the native dialog. It uses the CLI document readers without resolving identifiers, enriching metadata or persisting database candidates. A separate reviewed lookup can resolve DOI, arXiv, Handle, ISNI, ROR and SWHID values through their public providers, or ORCID and RAiD through exact-origin protected profiles, without database admission. Generic URNs, including ACORN graph URNs, are discovered and inspected locally with RFC 8141 syntax checks and are never sent for resolution. Desktop checks also accept loaded repository buckets as offline snapshots with source revision and sibling-file context. Gathering and resolution reports now offer partial project drafts with identity and provenance review, explicit Add/Save, and selected-editor synchronization. CLI users can request the same JSON preview with `acorn --no-local-database gather --drafts …`; ordinary reports are unchanged.

The desktop Host page also offers offline configuration previews for existing
GGUF models and complete MCP bundle export after manifest review. Install reads
a bundled release catalog; published desktop downloads remain pending. See the
[desktop publication contract](crates/acorn-desktop/release/contract.md) for the
confirmed origin and package identities.

## Contributing
> See [CONTRIBUTING.md](./CONTRIBUTING.md)

Desktop management now includes native-authorized macOS daemon lifecycle controls, a bundled version/hash-pinned daemon, protected service-secret creation, reviewed GitLab runner provisioning, trusted Rhai automation and pinned public model-metadata import. Local diagnostics offer reviewed prerequisite repairs with stale-plan refusal. These actions require explicit consent; native runtime acceptance and publication remain pending.

Desktop metadata-fix review supports non-Needle endpoint and named ACP suggestions, selectable check categories including consented Link checks and native-selected Vale Prose checks, source-bound diffs and explicitly accepted copies. Public CiteAs/OSTI/ROR enrichment has separate lookup consent and copy review. Offline ACRE configuration formatting previews JSON, JSONC, YAML and RON before Save. MCP tool schemas provide scalar argument fields alongside the JSON editor. Export can also generate JSON/YAML schemas for modeled standards without loading a document. Desktop Export queues reviewed PDFs and no-change manifests for multiple projects before separately confirmed GitLab package publication, retains per-project receipts across navigation, and stops the batch on failure or cancellation. Local document intake supports local or pinned GitLab JSONL batch staging, inspection, reviewed application, admitted remote review export and selected logbook promotion, refusing changed review/configuration digests. Bot container creation now preserves an explicitly selected host bind interface, including localhost. Runtime publication, native dialogs and batch mutation acceptance remain pending.

Desktop callback delivery previews existing SQLite queue records offline and sends only an explicitly selected, separately confirmed set. Protected Callback URL profiles remain scoped to an exact HTTPS origin; successful deliveries retain durable receipts. Remote polling and live callback acceptance remain pending.

Bot status is available under **Bot → Status** in the desktop app. The Bot page and its navigation entry require the native shell. Connect explicitly to an HTTPS origin (HTTP is allowed for loopback), then inspect readiness, polling counts and active workers. It uses an exact-origin Endpoint credential from protected storage; the form accepts a credential profile, not the token. Disconnect, leaving the page or closing the app stops observation. Interrupted/expired connections retain a visibly non-live snapshot and require manual reconnect.

Configure the bot with a dedicated `ACORN_BOT_OBSERVATION_TOKEN` (32–4096 non-whitespace ASCII characters). Set `ACORN_BOT_OBSERVATION_ORIGINS` to comma-separated exact browser origins when hosted web access is needed. `/state` and `/events` now require `Authorization: Bearer …`; existing unauthenticated state clients must update. Tokens in URLs are refused. `/health` and `/ready` retain their existing behavior. Bot container creation forwards these environment variable names without embedding their values in command arguments. The SSE feed has 16 connection slots, 16-KiB state events, 15-second heartbeats and 15-minute connection expiry. It is a current-state hint, not an operation history or management API.

Host → Downloads previews explicitly selected GitLab repository files or public, ungated, non-Needle Hugging Face GGUF files at a full commit SHA. Review every path, declared size/hash, model-license evidence and native-selected new destination before authorizing transfer. GitLab credentials come from the protected GitLab origin/profile; public models never use a credential. The downloader checks available space against payload size plus a 64 MiB reserve, streams and verifies exact bytes/SHA-256, and refuses replacement. Cancellation removes the attempt's new folder; cleanup failures identify the partial folder and reviewed files. The opt-in CLI `download reviewed plan` and `download reviewed apply` use the same engine; existing download defaults are unchanged.

For a CLI review, save source JSON containing `provider` (`gitlab` or `huggingface`), `origin`, `repository`, a lowercase 40-character `revision`, and the `files` array. Run `acorn download reviewed plan --source source.json > plan.json`, inspect the complete plan and its `sha256`, then use `acorn download reviewed apply --plan plan.json --review <sha256> --destination <new-folder> --consent`. The parent folder must exist. Private GitLab reads require both `ACORN_TRANSFER_TOKEN` and the matching exact `ACORN_TRANSFER_ORIGIN` in the environment; tokens are never command arguments or plan fields. Offline mode refuses metadata/acquisition, and Ctrl-C cancels an active CLI transfer with cleanup.

Host → Local document intake → Remote intake separates source inspection, read-only capture and selected queue admission. Choose the original ACRE configuration and existing operation database natively, inspect the configured GitLab project/inbox or note dates, then authorize capture with an exact-origin protected GitLab credential. Review up to 500 captured identities and content digests before separately consenting to local admission. Changed configuration/database identity, expired captures, unknown IDs and conflicting retained payloads are refused. Captures stay private and expire after 15 minutes. Admission never starts workers, updates poll cursors, cleans inboxes or sends callbacks; interrupted operations return per-item receipt checkpoints and mark uncertain items for queue inspection.

The opt-in CLI equivalents are `intake review sources`, `intake review capture` and `intake review admit`. Set `ACORN_DATABASE_PATH` to an existing operation database. Inspect `sources --config <acre> --origin <https-origin> --kind jsonl` (or `--kind notes --after YYYY-MM-DD --before YYYY-MM-DD`), then pass its binding to `capture` with the same source arguments, `--binding <binding> --output <new-private-capture.json> --yes`. GitLab credentials remain in the existing environment. Inspect the returned metadata and pass its digest plus exact selected IDs to `admit --config <acre> --review <capture.json> --sha256 <digest> --item-id <id> --receipts <new-receipts.json> --yes`. Capture requires online consent; inspection and admission work offline. Capture files contain original submissions and are created with private permissions. Existing `intake run` behavior is unchanged.

Metadata enrichment previews now include OpenAlex and ORCID using protected Endpoint profiles for `https://api.openalex.org` and `https://pub.orcid.org`. Select a provider/profile and authorize its lookups, then review the diff before accepting an enriched copy. Tokens stay native and use bearer headers; these provider requests reject redirects and bound response bodies. OpenAlex supports bearer-header API keys ([authentication documentation](https://help.openalex.org/api/authentication/)); ORCID search uses a read-public access token ([search documentation](https://info.orcid.org/ufaqs/how-do-i-use-the-orcid-search-api/)). No provider account registration or token acquisition is performed automatically.

Desktop Local model setup can preview and apply merges into existing Goose, llama-swap, OpenCode and VS Code settings. Review the diff and confirm the exact update; ACORN refuses changed source files and preserves a private original backup before atomic replacement. New configuration export remains available.

Desktop Integration setup also reviews persistent GitLab polling, webhook and hybrid bots: select a trusted pinned image and JSON configuration, review the target and persistent Docker resources, then authorize creation with scoped GitLab and separate observation credentials. The bot keeps running after the app closes; its receipt supplies the loopback Bot status origin. Webhook modes review the HTTPS receiver, separate protected token/signing profiles and optional project webhook registration. An external HTTPS proxy must route to the loopback listener.

Desktop Document intake can fetch a direct HTTPS document with explicit consent and an optional protected GitLab profile, then gather identifiers offline. The bounded report includes source provenance, SHA-256 and loading diagnostics, with an explicit Save action.

Desktop Document intake includes public DOE CODE searches for projects, people and organizations, with organization filtering, manually requested pages and report export. Search results are not automatically admitted to the workspace or database.


Desktop release binaries are hosted in the ACORN GitLab project's generic-package registry, with the website as the download landing page. Maintainers can review an accepted artifact catalog offline with `cargo xtask review-desktop CATALOG DIRECTORY`, then explicitly publish and verify public bytes with `cargo xtask publish-desktop CATALOG DIRECTORY`. See the [desktop publication contract](crates/acorn-desktop/release/contract.md); unverified channels stay pending.

Native release candidates can be built from a clean version-tagged checkout with `python3 crates/acorn-desktop/release/build.py`. Protected-tag manual CI jobs cover Linux ARM64/x86_64 and macOS ARM64, with component digests and separate build evidence. macOS requires an installed Developer ID identity and a notarization Keychain profile. Candidate builds do not publish or activate download channels.

Desktop Local checks now support native-selected repositories and pinned Git history without changing the checkout. Discovery drafts can be reviewed for transactional SQLite candidate admission. Rhai extensions separate manifest inspection, consented evaluation and reviewed writes; bot provisioning supports reviewed remote Docker contexts with verified configuration-volume staging. See the [desktop workflow guide](crates/acorn-desktop/README.md) and [printable acceptance source](crates/acorn-desktop/acceptance/abw-checklist.md) for limits and remaining owner checks.

The browser and desktop include **Retro (Field Terminal)**, a light monospace appearance with square controls and hard shadows. Select it in Settings → Appearance or open a browser route with `?theme=retro`.
Settings → Appearance also offers Dracula, Material Dark, and Night Owl for code syntax highlighting, independently of the workspace appearance.
