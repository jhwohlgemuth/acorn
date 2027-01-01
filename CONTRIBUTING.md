[[_TOC_]]

# Getting Started
- Read this guide (including the [Code of Conduct](CODE_OF_CONDUCT.md))
- Fork this repository and clone your fork locally
- [Setup your environment](#project-setup) to use development tasks (test, lint, etc...)
- Adhere to the [project standards](#project-standards)
- Write some code and stuff...
- Push your changes and create a pull request

## Code of Conduct
> Please read and adhere to the [code of conduct](CODE_OF_CONDUCT.md)

## Introduction
> First off, thank you for considering contributing to `ACORN`!

If you would like to make a feature request or enhancement suggestion, please open an issue.

If you would like to generously provide a pull request to correct a verified issue, please adhere to this project's [standards](#project-standards). Before making a pull request for a desired feature, please socialize the concept by opening an issue first.

## Project Architecture
> See [ARCHITECTURE.md](./ARCHITECTURE.md)

## Project Setup
- When on Windows, execute `./setup.bat` to install and configure OpenSSL before trying to use any [development task](#development-tasks)
- Install task dependencies with
  ```shell
  cargo install cargo-nextest cargo-tarpaulin cargo-audit cargo-auditable sqruff
  ```
- Install the [Buf CLI](https://buf.build/docs/cli/installation/) before running `make lint` (`brew install bufbuild/buf/buf` on macOS or `scoop install buf` on Windows).
- Install [yamllint](https://yamllint.readthedocs.io/) (`pipx install yamllint`) so `make lint` checks YAML files against `.yamllint.yaml`; without it the check is skipped locally. CI installs it.
- Install [PowerShell 7](https://learn.microsoft.com/powershell/scripting/install/installing-powershell) and [PSScriptAnalyzer](https://learn.microsoft.com/powershell/utility-modules/psscriptanalyzer/overview) (`pwsh -Command "Install-Module PSScriptAnalyzer -Scope CurrentUser"`) so `make lint` checks PowerShell scripts and their formatting (`make pslint` alone; `pwsh -File scripts/lint-powershell.ps1 -Fix` formats them); without them the check is skipped locally. CI installs it.

### Development Tasks
| Purpose                                  | Command            |
| ---------------------------------------: | ------------------ |
| Clean code artifacts                     | `make clean`       |
| Build code artifacts                     | `make build`       |
| Lint **ALL** code                        | `make lint`        |
| Lint **ALL** code and run **ALL** tests  | `make lint test`   |
| Run **ALL** tests                        | `make test`        |
| Run tests except the slow gate (inner loop) | `make test-quick` |
| Run only the slow gate                   | `make test-slow`   |
| Check PDF rendering and image failures  | `make test-export-pdf` |
| Run product-crate tests with coverage    | `make cover`       |
| Coverage including `xtask` and fixtures  | `make cover-all`   |
| Coverage from a clean instrumented build | `make cover-clean` |
| Run benchmarks                           | `make bench`       |
| Save benchmark baseline                  | `make bench-baseline` |
| Compare to saved baseline                | `make bench-compare` |
| Generate a benchmark history report      | `make bench-report` |
| Run security audit on dependencies       | `make audit`       |
| Generate documentation                   | `make doc`         |
| Build the documentation book              | `make book`        |
| Build and check the acorn.ornl.gov site  | `make site site-test` |
| Open the browser design system preview     | `make design-preview` |
| Regenerate command-line help              | `make help`        |
| Generate CHANGELOG<sup>[[1]](#1)</sup>   | `make changelog`   |

`make test-export-pdf` requires installed Chromium (`CHROME_PATH` can select it) and Poppler's `pdfimages`. It checks direct, shared and native PDF rendering, including rejection of undecodable images before replacing an existing output. The rendering test stages the project JSON and a valid PNG in a temporary directory; the zero-byte images in `data/valid_project` remain discovery placeholders.

### Fast test and coverage loop

Run `make test-quick` after each change, then `make test` (or `make test-slow`) and `make cover` before pushing. Measured on a 4-vCPU, 15 GiB cloud container (December 2026, not a workstation, so expect different absolute times on your machine):

| Command | Time | Notes |
| --- | --- | --- |
| `make test-quick` | 26 s of tests (36 s wall clock) | 3962 tests; skips `SLOW_TESTS` |
| `make test-slow` | 16 s of tests | The 8 tests that took 3 s or more, listed in the Makefile's `SLOW_TESTS` |
| `make test` | 42 s of tests (52 s wall clock) | All 3970 default tests |
| `make cover`, cold | 19 min | 23 GB under `target/coverage` |
| `make cover`, warm | 4.5 min | Reuses instrumented artifacts; nearly all of it is test execution |

- **Timeouts:** nextest reports any test still running after 30 s and terminates it after 2 minutes (`.config/nextest.toml`). Tarpaulin keeps its own 300 s per-binary `--timeout`.
- **Coverage scope:** `make cover` measures product crates only. It leaves out `xtask` and `tests/downstream-host`, which together are 6 files and 958 lines. `make cover-all` includes them. CI's `coverage` job runs `make cover`.
- **Coverage build settings:** `make cover` no longer forces a clean build; `make cover-clean` does. The coverage profile skips DWARF and dependency optimization. tarpaulin would otherwise add `-Cdebuginfo=2` to every crate, and the build then grew past 55 GB without finishing. Line mapping comes from LLVM coverage maps, so covered lines are unchanged.

### Browser design system preview

From the repository root, run:

```shell
make design-preview
```

This serves the [component catalog](crates/acorn-web/design-system/README.md) at `http://127.0.0.1:8000/design-system/` and opens it in your default browser. To use another port, run `make design-preview DESIGN_SYSTEM_PORT=8001`.

Use the appearance selector to compare Light, Dark, and USWDS. Refer to examples by their visible IDs, such as `#buttons-primary`, and hover an ID for its full name. Press Ctrl+C in the terminal to stop the preview.

The catalog uses synthetic examples and production CSS. Use the browser smoke tests to check interactive behavior.

### Preparing and publishing a release

Releases use semantic versioning and are published by GitLab CI. A change to `Cargo.toml` on the default branch triggers the release pipeline, which creates the `vX.Y.Z` tag, publishes the crates and release assets, and updates the Homebrew formula.

1. Choose the next semantic version and update the workspace version and internal dependency pins:
   ```shell
   make release-version VERSION=x.y.z
   ```
2. Generate the release changelog entry and review it:
   ```shell
   make changelog-release
   ```
   This requires `GITLAB_TOKEN` in `.env` and `git-cliff` to be installed. Check `CHANGELOG.md` for accuracy and include it in the release commit.
3. Run the project checks (`make lint test`) and confirm the release metadata is consistent:
   ```shell
   make check-release-crates check-version
   ```
4. Commit the version and changelog updates, then merge or push them to the default branch. GitLab CI builds and validates the release, uploads the binary packages, then creates the version tag and publishes the crates. Monitor the pipeline and verify the GitLab release and Homebrew formula update when it completes.

Do not create the version tag manually; the default-branch release pipeline creates it from the workspace version.

Container image builds use `docker.io/library` for Docker Official Images by default. ORNL developers can avoid Docker Hub throttling by using the institutional proxy cache:

```shell
make acorn-image DOCKER_HUB_REGISTRY=regproxy.ornl.gov/hub_proxy
```

### Benchmarking

ACORN uses Criterion benchmarks for repeatable micro-performance measurements in `crates/acorn-lib/benches/`.

Run all library benchmarks:

```shell
make bench
```

Run only the research activity benchmark target:

```shell
cargo bench --package acorn-lib --bench research_activity
```

Run only the readability benchmark target:

```shell
cargo bench --package acorn-lib --bench readability
```

During local iteration, reduce runtime while preserving relative signal:

```shell
cargo bench --package acorn-lib --bench research_activity -- --sample-size 10
```

Analyze benchmark performance over time by saving and reusing Criterion baselines:

```shell
make bench-baseline
make bench-compare
```

Use a named baseline for branch or release tracking:

```shell
make bench-baseline BENCH_BASELINE=release-0.1.56
make bench-compare BENCH_BASELINE=release-0.1.56
```

Criterion stores benchmark history and comparisons under `target/criterion/`, including HTML reports and baseline deltas.

Generate normalized JSON, CSV, and a self-contained HTML report from the current Criterion results:

```shell
make bench-report
```

To append the current results to a previously downloaded history, provide its path explicitly:

```shell
make bench-report BENCH_HISTORY=previous-history.json
```

The report is written to `target/benchmark-results/`. GitLab CI runs `make bench-baseline` for every semantic version tag and after relevant default-branch library or benchmark changes, saving the raw Criterion baseline under the workspace version. It uploads an immutable `acorn-benchmarks` generic package containing `run.json`, cumulative `history.json`, `history.csv`, `report.html`, and the raw Criterion results. Release package versions are prefixed with the ACORN tag, and each normalized run records the project version. Pipeline artifacts expire after 30 days; the package registry is the persistent source of record and must be excluded from package cleanup policies.

Timing comparisons are grouped by runner ID, architecture, CPU model, and logical core count. Results from different environment fingerprints remain visible but are never used to calculate performance deltas. Toolchain versions are recorded with every run. The report is informational and does not fail CI for regressions.

### PDF Visual Regression Tests

PDF export has visual regression tests for output with and without ASPECT data. These tests are ignored by default because they require a Chromium-based browser and Poppler's `pdftoppm` executable.

Install Poppler for your platform:

- macOS: `brew install poppler`
- Ubuntu or Debian: `sudo apt install poppler-utils`
- Windows: install the [MSYS2 UCRT64 Poppler package](https://packages.msys2.org/packages/mingw-w64-ucrt-x86_64-poppler) with `pacman -S mingw-w64-ucrt-x86_64-poppler`, then add `C:\msys64\ucrt64\bin` to `PATH`

Ensure `pdftoppm -v` succeeds and Chrome or Chromium is available on `PATH`. If the browser is installed elsewhere, set `CHROME_PATH` to its executable. For example, in PowerShell:

```powershell
$env:CHROME_PATH = "C:\Program Files\Google\Chrome\Application\chrome.exe"
```

Run both PDF visual regression tests:

```shell
cargo test -p acorn-cli --all-features visual_snapshot -- --ignored --nocapture
```

The snapshots are stored in `crates/acorn-cli/src/commands/export/tests/snapshots/`. When an intentional PDF layout change produces new snapshots, install the review tool with `cargo install cargo-insta`, inspect the differences, and accept or reject them with:

```shell
cargo insta review
```

### Real adapter interoperability tests

The ACP and OpenAI-compatible interoperability tests use real configured services. They are ignored by default and never run as part of `make test`. Each test uses synthetic input, checks that it remains unchanged, and does not install software or apply a suggested fix.

Run the OpenCode ACP test only when `opencode` is on `PATH`, authenticated, and configured with an available model. OpenCode remains the default test agent:

```shell
make test-acp
```

Codex CLI installations do not include an ACP executable. Install the separate [`codex-acp` adapter](https://github.com/agentclientprotocol/codex-acp) globally with npm, or download a standalone Linux, macOS, or Windows binary from its releases:

```shell
npm install -g @agentclientprotocol/codex-acp
codex-acp --version
```

The global npm installation does not require `npx`. If npm and npx are unavailable, either install Node.js/npm first or download a standalone adapter binary from the [`codex-acp` releases](https://github.com/agentclientprotocol/codex-acp/releases) and place it on `PATH`.

Run the Codex ACP test when `codex-acp` is on `PATH` and Codex is authenticated:

```shell
make test-acp AGENT=codex
```

The Codex test checks for `codex-acp` before starting Cargo, then starts the installed adapter directly; it does not invoke `npx`, install packages, or perform authentication.

GitHub Copilot CLI needs no adapter. Run its test when `copilot` 1.0.120 or later is on `PATH` and signed in:

```shell
make test-acp AGENT=copilot
```

Configure the OpenAI-compatible test entirely through the repository `.env` file. The service must support both `/v1/responses` and `/v1/chat/completions` for the selected model. `TEST_OPENAI_API_KEY` is optional when the endpoint does not require bearer authentication.

```shell
TEST_OPENAI_BASE_URL=https://provider.example/v1
TEST_OPENAI_MODEL=example-model
TEST_OPENAI_API_KEY=token
```

Then run `make test-openai`. The target maps these test-only values to the runtime variables consumed by the interoperability test; it does not reuse general `OPENAI_*` configuration.

For a local OpenAI-compatible endpoint, [Indigo](https://github.com/jhwohlgemuth/indigo) can start its `llama-swap` service at `http://127.0.0.1:10732/v1`. After starting the Indigo stack and selecting an exposed model, run:

```shell
TEST_OPENAI_BASE_URL=http://127.0.0.1:10732/v1
TEST_OPENAI_MODEL=<model-id>
```

Without the corresponding `ACORN_TEST_*` gate, the ignored test exits before starting a process or making a network request. These tests complement the fake ACP and local HTTP coverage; use them to validate a configured provider before changing adapter behavior.

### RADS ontology tests

Run `make ontology` from the repository root to check the [RADS v1 ontology](./docs/src/_assets/ontology/rads.owl). Install [uv](https://docs.astral.sh/uv/) and put `java` on your PATH. The first run needs network access. uv provisions the locked Python dependencies in an isolated environment. The profile check downloads ROBOT 1.9.11 into `target/ontology/` and verifies its SHA-256 before each use.

| Target | What it checks |
| --- | --- |
| `make ontology-check` | The v1 identifiers, standalone vocabulary and OWL 2 RL profile. Only this check needs Java. |
| `make ontology-test` | The SPARQL query must fail before reasoning and pass after reasoning, including checks for unintended inferences. |
| `make ontology-validate` | SHACL, the inferred example, 20 invalid cases and two completeness warnings. |
| `make ontology-migrate` | All 66 vocabulary mappings, unknown values and repeat application. Runs in memory and leaves source files untouched. |
| `make ontology-view` | List domain classes, controlled values and the nine inference chains. Show each inverse pair once. |
| `make ontology-projection` | Build a Rust example and check its Turtle with the same reasoner and shapes. Requires Cargo. |
| `make ontology-evaluate` | Compare strict, hybrid and open extraction on seven synthetic inputs. Requires the optional engine below. |

The last three tasks run separately from `make ontology`. To see the asserted facts, run `cargo run --quiet -p acorn-schema --example rads_ontology`. The [example](./crates/acorn-schema/examples/rads_ontology.rs) connects an activity RAiD to an output DOI, creator ORCID and funder ROR. A shared DOI lets you find both records. It does not merge them or transfer credit.

The [Rust projection](./crates/acorn-schema/src/standard/rads/ontology/mod.rs) exports the provider, discovery time and an opaque lookup key for accepted logbook discoveries. Raw lookup fields and local paths stay in the record. Both RDF exports use opaque node IDs. Regenerate saved display-graph exports before comparing node IDs with a new export. Authored titles, identifiers and labels remain visible. See the [diagrams and worked questions](./.wiki/features/rads-ontology-reasoning.md#how-to-read-the-graph) for current coverage and the planned CLI and browser integration.

#### Ontology checks in CI

The `test-ontology` job in [`.gitlab-ci.yml`](./.gitlab-ci.yml) runs `make ontology` in the `extended-test` stage, for merge requests and default-branch pipelines that change ontology assets, `scripts/qa/`, the `Makefile`, `.gitlab-ci.yml`, the Rust projection under `crates/acorn-schema/src/standard/rads/ontology/` or `crates/acorn-schema/src/knowledge/`. The job pins its tools:

- Java: the Temurin 25.0.5 JRE image, by digest.
- uv: version 0.12.10, verified against the SHA-256 recorded in the job.
- Python: 3.12.8, managed by uv.

The job fails on any nonzero status and requires all four `PASS` lines. It keeps `target/ontology-report.log` as an artifact for 30 days. Java, ROBOT, uv and Python stay development and CI tools. None of them enters a shipped binary.

To reproduce the job from a clean state, point uv at empty directories, remove the cached jar and run the suite twice. The first run downloads Python, the locked packages and ROBOT. The second must finish without downloading anything.

```sh
rm -rf target/ontology target/ontology-ci
export UV_CACHE_DIR="$PWD/target/ontology-ci/uv" UV_PYTHON_INSTALL_DIR="$PWD/target/ontology-ci/python"
export UV_PYTHON=3.12.8 UV_PYTHON_PREFERENCE=only-managed
make ontology
make ontology
```

The job keeps two caches. The ROBOT cache holds `target/ontology/` and is keyed by `ROBOT_SHA256`. The uv cache holds the package and Python caches and is keyed by the uv version, the Python version and `scripts/qa/ontology.py.lock`. The runner checks the jar's SHA-256 before every use, so a corrupt or replaced cached jar fails the job instead of being trusted. To refresh a cache, change what its key is built from:

- **ROBOT upgrade:** update `ROBOT_VERSION` and `ROBOT_SHA256` in [`scripts/qa/ontology.py`](./scripts/qa/ontology.py), then set the same `ROBOT_SHA256` in the job. The job fails when the two digests differ.
- **Python dependencies:** edit the script header, then run `uv lock --script scripts/qa/ontology.py` to rewrite the lockfile.
- **uv or Python:** change `UV_VERSION` and both `UV_SHA256_*` values, or `UV_PYTHON`. Take the digests from the `.sha256` files on the uv release page.
- **Damaged cache:** use **Clear runner caches** on the project's **Build › Pipelines** page.

#### Evaluate extraction offline

Run `make ontology` once to populate the Python cache. To reproduce the [extraction experiment](./.wiki/features/rads-ontology-reasoning.md#offline-discovery-evaluation), install the pinned [Ontology Anything revision](https://github.com/gogoymh/ontology-anything/tree/7f6eedcb1da5a9fb4a8ee4c912292d7456b44f42) with default features. The v0.1.0 release binary lacks the required schema command.

```sh
cargo install --locked --git https://github.com/gogoymh/ontology-anything --rev 7f6eedcb1da5a9fb4a8ee4c912292d7456b44f42 --bin ontology-anything
make ontology-evaluate
```

Alternatively, set `ONTOLOGY_ANYTHING` to an existing executable path. Setup needs network access. Evaluation uses local fixtures and a temporary schema view. It checks that RADS terms and ordered property chains survive import and verifies three discoveries against source fields. The command prints counts and proposal names. It never promotes a candidate into a record or the ontology.

### SSL / TLS Support

ACORN uses `git2` (via `swhid`) for software heritage identifier computation, which requires OpenSSL for network operations.

- **Windows**: run `./scripts/setup.bat` before building to install and configure OpenSSL.
- **macOS / glibc Linux**: OpenSSL is resolved from the system at link time; no extra steps required.
- **musl Linux** (Alpine, static Docker images): OpenSSL is vendored and statically linked into the binary automatically when building for `target_env = "musl"`. This adds ~2–4 MB to the binary but removes all runtime shared-library dependencies, producing a fully portable static executable.

### Visual Studio Code Configuration
**General Development**
- Install [VSCode](https://code.visualstudio.com/)
- Install [rust-analyzer VSCode extension](https://marketplace.visualstudio.com/items?itemName=rust-lang.rust-analyzer)..they are all really handy and highly recommended 🤓

**Linux Development within Docker Container**
- [Follow the instructions of this article](https://code.visualstudio.com/docs/remote/containers)

## Fuzz Testing

ACORN includes a dedicated cargo-fuzz harness in [fuzz/Cargo.toml](fuzz/Cargo.toml) with an initial target focused on `ResearchActivity` parsing and validation across JSON and YAML inputs.

Available targets:
- `research_activity`
- `location_repository`

Seed corpora:
- `fuzz/corpus/research_activity`
- `fuzz/corpus/location_repository`

### Install tooling

```bash
make setup
```

### Run fuzzing

```bash
make fuzz
```

Optional runtime arguments can be passed through `FUZZ_ARGS`, for example:

```bash
make fuzz FUZZ_ARGS='-- -max_total_time=60'
```

Choose a non-default target when needed:

```bash
make fuzz FUZZ_TARGET=location_repository FUZZ_ARGS='-- -max_total_time=60'
```

### Reproduce a crash artifact

```bash
make fuzz-repro FUZZ_CRASH='fuzz/artifacts/research_activity/crash-...'
```

## Homebrew Tap Maintenance

- This repository includes a formula generator script:
  ```sh
  ./scripts/homebrew/generate-formula.sh 0.1.56 ./Formula/acorn-cli.rb
  ```
- The GitLab release pipeline can update your tap automatically when a version tag is created.
- On macOS, `./scripts/homebrew/smoke-test.sh [version]` generates, installs, and tests the formula against a version already published on crates.io.
- Required CI variables:
  - `HOMEBREW_TAP_REPO_URL` (authenticated clone URL for your tap repo)
  - `HOMEBREW_TAP_BRANCH` (optional, defaults to `main`)
  - `HOMEBREW_TAP_FORMULA_PATH` (formula file path in the tap repo)

> [!TIP]
> Run the installation smoke test in a disposable environment because it changes the active Homebrew installation.

## Project Standards
- Running `make lint` should not introduce any new lint and all format results should be included in proposed changes
- Running `make test` should not have any failures
- Running `make cover` should not decrease coverage
- Exceptions to any of these standards should be supported by strong reasoning and sufficient effort

### Keeping CLI documentation in sync

The CLI definitions and generated help are the option-level source of truth. Curated command pages explain intent, workflows, and troubleshooting without duplicating every flag.

When `Commands`, a subcommand enum, or an argument struct changes:

1. Run `make help` to regenerate `CommandLineHelp.md`.
2. Update the matching page under `docs/src/cli-reference/commands/`.
3. Add or remove its entry in `docs/src/SUMMARY.md` and the command index.
4. Run `make book`.
5. Include the generated-help and documentation diff in the same merge request as the CLI change.

Ownership follows the code that implements each workflow:

| Commands | Code owner | Documentation |
|---|---|---|
| `check`, `format`, `link`, `export` | RAD workflow module maintainers | Matching command page |
| `gather` | Identifier workflow module maintainers | Gather and persistent identifier lifecycle |
| `download`, `import`, `sync` | Model and I/O workflow module maintainers | Matching command page and model workflows |
| `create`, `serve` | Service and infrastructure module maintainers | Matching command page |
| `doctor`, `skill`, `tui` | CLI experience module maintainers | Matching command page |

The docs check builds the mdBook, verifies relative Markdown targets, requires one page and navigation entry per generated top-level command, and rejects WIP markers in command pages.

### Desktop command permissions

The desktop crate's [`build.rs`](crates/acorn-desktop/build.rs) passes its command list to Tauri during a build or check. Tauri writes one file per command under [`permissions/autogenerated/`](crates/acorn-desktop/permissions/autogenerated/), defining `allow-<command>` and `deny-<command>` IPC permissions. These files do not grant a window access on their own: [`permissions/chat.toml`](crates/acorn-desktop/permissions/chat.toml) groups allowed commands, and [`capabilities/main.json`](crates/acorn-desktop/capabilities/main.json) grants those groups to the main window. Command handlers still enforce their own consent and input rules.

When adding, renaming, or removing a desktop command, update the list in `build.rs` and the `tauri::generate_handler!` list in [`src/main.rs`](crates/acorn-desktop/src/main.rs). Review the permission groups and main capability, then build or check `acorn-desktop` to regenerate the TOML files. Review and include the generated file changes with the command change. Do not edit files marked `Automatically generated - DO NOT EDIT!` by hand.

## Running ACORN tasks from source
### Agent skill evaluations

The four declared skills are ACORN, Diagrams, Planning and Praxis (`scripts/package-skills.py`). A declared skill joins the Waza matrix once `tests/skills/<id>/eval.yaml` exists; until then `scripts/skills-eval.py` skips it with a notice. Install the checksum-verified Waza v0.42.5 binary used in CI, then run `make skills-check` for specs and packaging or `make skills-test` for grader unit tests, mock workspaces and Praxis rules. Use `make skill-test SKILL=praxis` for one skill and `make skills-dev SKILL=praxis` to inspect an interactive task. In GitLab CI, `test-skills` runs this offline suite and `test-rubric` runs `make rubric-test`, `make rubric-baseline` and, for merge requests, `make rubric-check` against the merge request's base. Merge requests test only the skills they change, and shared configuration (including `.gitlab-ci.yml`) selects every skill that has a suite. `main` and scheduled pipelines with `RUN_EXTENDED_TESTS=true` test every skill. `.github/workflows/skills.yml` runs the same checks on the GitHub mirror.

Only `make skill-test-real SKILL=praxis WAZA_MODEL=<model>` contacts a configured provider. It runs routing and the same evaluation tasks with and without the skill, using `--no-cache`; inspect `results/skills/<skill>/` for the model, task version, thresholds and grader outcomes. Results are ignored by Git. Share only sanitized summaries, never credentials, private prompts or raw workspace contents.

ACORN's full API is available without installation. Simply use `cargo run --bin acorn -- <commands, options, and flags>`
### Examples
| ACORN Command                                     | Equivalent Command                                      |
| ------------------------------------------------- | ------------------------------------------------------- |
| `acorn help`                                      | `cargo run --bin acorn -- help`                                     |
| `acorn check /path/to/folder -vvvv`               | `cargo run --bin acorn -- check /path/to/folder -vvvv`              |
| `acorn download --buckets /path/to/buckets.json`  | `cargo run --bin acorn -- download --buckets /path/to/buckets.json` |

-------------


**Footnotes**
-------------

[1]
---
> CHANGELOG generation requires settting `GITLAB_TOKEN` in an `.env` file and installing [typos](https://github.com/crate-ci/typos)
