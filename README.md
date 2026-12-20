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

:seedling: ACORN is a Rust CLI and library for validating research activity data (RAD), adding linked-data context, and exporting records as PDF, PowerPoint, CFF, Markdown, JSON, YAML, or ZON. Records are portable files you can keep in version control and process locally.

A browser workspace and a desktop app share the same tools, and they can also browse `.wiki` planning portfolios.

> [!NOTE]
> **AI assistance disclosure, Level 4.** ACORN uses AI in accordance with [`VisidataMachineAssistanceLevel::Significant`](./crates/acorn-schema/src/standard/rads/aspect/mod.rs): humans author most project code, while AI tools may directly create or edit auxiliary files such as documentation and tests. Humans retain review and decision authority. AI-assisted contributions at this level must identify the model and version used and the responsible human operator in the contribution metadata.

## Documentation

[The ACORN book](https://acorn.ornl.gov) is the main reference. Start with [Getting started](https://acorn.ornl.gov/getting-started.html), or [choose a path](https://acorn.ornl.gov/learn/) for your role. The book also covers concepts, every CLI command, configuration, local inference, and the Rust packages.

These guides live in the repository:

| Guide | Covers |
| --- | --- |
| [Browser workspace](crates/acorn-web/README.md) | Workspace tools, Planning, templates, themes, Storybook, and browser development |
| [Desktop app](crates/acorn-desktop/README.md) | Native export, credentials, intake, bot, daemon, and model setup |
| [ARCHITECTURE.md](ARCHITECTURE.md) | Crate boundaries and design |
| [CONTRIBUTING.md](CONTRIBUTING.md) | Setup, standards, tests, and agent skill evaluations |

The book does not yet cover CZML. `acorn check` treats a `.czml` file, or a JSON array whose first packet has `"id": "document"`, as a CesiumJS scene and runs schema checks only, so it never fetches the scene's images, models, or tilesets. Pass `--standard czml` to skip detection.

## Shell completions

The installed `acorn` writes its own completion script with `acorn --show-completions <SHELL>`, where `<SHELL>` is `bash`, `zsh`, `fish` or `powershell`. To load completions in the current session:

| Shell | Load for the current session |
| --- | --- |
| Bash | `source <(acorn --show-completions bash)` |
| Zsh | `source <(acorn --show-completions zsh)` (after `compinit`) |
| Fish | `acorn --show-completions fish \| source` |
| PowerShell | `acorn --show-completions powershell \| Out-String \| Invoke-Expression` |

To keep completions across sessions, write the script where your shell looks for completions, or add the load command to your profile:

| Shell | Install once |
| --- | --- |
| Bash | `mkdir -p ~/.local/share/bash-completion/completions && acorn --show-completions bash > ~/.local/share/bash-completion/completions/acorn` |
| Zsh | `mkdir -p ~/.zfunc && acorn --show-completions zsh > ~/.zfunc/_acorn`, then add `fpath=(~/.zfunc $fpath)` before `compinit` in `~/.zshrc` |
| Fish | `acorn --show-completions fish > ~/.config/fish/completions/acorn.fish` |
| PowerShell | Add `acorn --show-completions powershell \| Out-String \| Invoke-Expression` to `$PROFILE` |

Regenerate the script after upgrading `acorn` so it matches the new commands. Contributors: the checked-in copies in [`completions/`](completions/) come from the same flag; after changing CLI arguments, run `make completions` and `make check-completions`.

## Contributing

See [CONTRIBUTING.md](./CONTRIBUTING.md). Run `make help` to list the development tasks.

### RADS ontology tests

Run `make ontology` from the repository root to check the [RADS v1 ontology](./docs/src/_assets/rads.owl). Install [uv](https://docs.astral.sh/uv/) and put `java` on your PATH. The first run needs network access. uv provisions the locked Python dependencies in an isolated environment. The profile check downloads ROBOT 1.9.11 into `target/ontology/` and verifies its SHA-256 before each use.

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

#### Evaluate extraction offline

Run `make ontology` once to populate the Python cache. To reproduce the [extraction experiment](./.wiki/features/rads-ontology-reasoning.md#offline-discovery-evaluation), install the pinned [Ontology Anything revision](https://github.com/gogoymh/ontology-anything/tree/7f6eedcb1da5a9fb4a8ee4c912292d7456b44f42) with default features. The v0.1.0 release binary lacks the required schema command.

```sh
cargo install --locked --git https://github.com/gogoymh/ontology-anything --rev 7f6eedcb1da5a9fb4a8ee4c912292d7456b44f42 --bin ontology-anything
make ontology-evaluate
```

Alternatively, set `ONTOLOGY_ANYTHING` to an existing executable path. Setup needs network access. Evaluation uses local fixtures and a temporary schema view. It checks that RADS terms and ordered property chains survive import and verifies three discoveries against source fields. The command prints counts and proposal names. It never promotes a candidate into a record or the ontology.
