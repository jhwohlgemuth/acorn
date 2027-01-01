# Command-Line Help for `acorn-cli`

This document contains the help content for the `acorn-cli` command-line program.

**Command Overview:**

* [`acorn-cli`↴](#acorn-cli)
* [`acorn-cli check`↴](#acorn-cli-check)
* [`acorn-cli create`↴](#acorn-cli-create)
* [`acorn-cli create mcp`↴](#acorn-cli-create-mcp)
* [`acorn-cli create runner`↴](#acorn-cli-create-runner)
* [`acorn-cli create bot`↴](#acorn-cli-create-bot)
* [`acorn-cli create secret`↴](#acorn-cli-create-secret)
* [`acorn-cli daemon`↴](#acorn-cli-daemon)
* [`acorn-cli daemon verify-bundle`↴](#acorn-cli-daemon-verify-bundle)
* [`acorn-cli daemon install`↴](#acorn-cli-daemon-install)
* [`acorn-cli daemon uninstall`↴](#acorn-cli-daemon-uninstall)
* [`acorn-cli daemon start`↴](#acorn-cli-daemon-start)
* [`acorn-cli daemon stop`↴](#acorn-cli-daemon-stop)
* [`acorn-cli daemon restart`↴](#acorn-cli-daemon-restart)
* [`acorn-cli daemon service-status`↴](#acorn-cli-daemon-service-status)
* [`acorn-cli daemon list`↴](#acorn-cli-daemon-list)
* [`acorn-cli daemon status`↴](#acorn-cli-daemon-status)
* [`acorn-cli daemon history`↴](#acorn-cli-daemon-history)
* [`acorn-cli daemon run`↴](#acorn-cli-daemon-run)
* [`acorn-cli daemon pause`↴](#acorn-cli-daemon-pause)
* [`acorn-cli daemon resume`↴](#acorn-cli-daemon-resume)
* [`acorn-cli daemon reload`↴](#acorn-cli-daemon-reload)
* [`acorn-cli doctor`↴](#acorn-cli-doctor)
* [`acorn-cli diff`↴](#acorn-cli-diff)
* [`acorn-cli download`↴](#acorn-cli-download)
* [`acorn-cli download model`↴](#acorn-cli-download-model)
* [`acorn-cli download needle`↴](#acorn-cli-download-needle)
* [`acorn-cli download reviewed`↴](#acorn-cli-download-reviewed)
* [`acorn-cli download reviewed apply`↴](#acorn-cli-download-reviewed-apply)
* [`acorn-cli download reviewed plan`↴](#acorn-cli-download-reviewed-plan)
* [`acorn-cli export`↴](#acorn-cli-export)
* [`acorn-cli infer`↴](#acorn-cli-infer)
* [`acorn-cli infer run`↴](#acorn-cli-infer-run)
* [`acorn-cli format`↴](#acorn-cli-format)
* [`acorn-cli gather`↴](#acorn-cli-gather)
* [`acorn-cli import`↴](#acorn-cli-import)
* [`acorn-cli import model`↴](#acorn-cli-import-model)
* [`acorn-cli import spec`↴](#acorn-cli-import-spec)
* [`acorn-cli intake`↴](#acorn-cli-intake)
* [`acorn-cli intake review`↴](#acorn-cli-intake-review)
* [`acorn-cli intake review candidate`↴](#acorn-cli-intake-review-candidate)
* [`acorn-cli intake review admit`↴](#acorn-cli-intake-review-admit)
* [`acorn-cli intake review capture`↴](#acorn-cli-intake-review-capture)
* [`acorn-cli intake review sources`↴](#acorn-cli-intake-review-sources)
* [`acorn-cli intake run`↴](#acorn-cli-intake-run)
* [`acorn-cli intake export`↴](#acorn-cli-intake-export)
* [`acorn-cli intake deliver`↴](#acorn-cli-intake-deliver)
* [`acorn-cli intake stage`↴](#acorn-cli-intake-stage)
* [`acorn-cli intake inspect`↴](#acorn-cli-intake-inspect)
* [`acorn-cli intake apply`↴](#acorn-cli-intake-apply)
* [`acorn-cli link`↴](#acorn-cli-link)
* [`acorn-cli mcp`↴](#acorn-cli-mcp)
* [`acorn-cli mcp call`↴](#acorn-cli-mcp-call)
* [`acorn-cli mcp list`↴](#acorn-cli-mcp-list)
* [`acorn-cli report`↴](#acorn-cli-report)
* [`acorn-cli say`↴](#acorn-cli-say)
* [`acorn-cli swhid`↴](#acorn-cli-swhid)
* [`acorn-cli skill`↴](#acorn-cli-skill)
* [`acorn-cli serve`↴](#acorn-cli-serve)
* [`acorn-cli serve assistant`↴](#acorn-cli-serve-assistant)
* [`acorn-cli serve bot`↴](#acorn-cli-serve-bot)
* [`acorn-cli serve grpc`↴](#acorn-cli-serve-grpc)
* [`acorn-cli serve mcp`↴](#acorn-cli-serve-mcp)
* [`acorn-cli serve rpc`↴](#acorn-cli-serve-rpc)
* [`acorn-cli sync`↴](#acorn-cli-sync)
* [`acorn-cli tui`↴](#acorn-cli-tui)
* [`acorn-cli exec`↴](#acorn-cli-exec)
* [`acorn-cli exec automation`↴](#acorn-cli-exec-automation)
* [`acorn-cli exec check`↴](#acorn-cli-exec-check)
* [`acorn-cli exec check-safe`↴](#acorn-cli-exec-check-safe)
* [`acorn-cli exec hook`↴](#acorn-cli-exec-hook)
* [`acorn-cli exec hook apply`↴](#acorn-cli-exec-hook-apply)
* [`acorn-cli exec hook check`↴](#acorn-cli-exec-hook-check)
* [`acorn-cli exec hook review`↴](#acorn-cli-exec-hook-review)
* [`acorn-cli exec manifest`↴](#acorn-cli-exec-manifest)
* [`acorn-cli exec manifest check`↴](#acorn-cli-exec-manifest-check)

## `acorn-cli`

      ╭──────────────────────────────────────╮
      │ Plant an ACORN and grow your science │
      ╰────────────┬─────────────────────────╯
       ╭───────────╯
     ██▄
      ▄▄█▄▄▄            █████████     █████████     ███████    ███████████   ██████   █████
  ▄▄▄▀▀▄▄▄▄▀▀▄▄▄       ███▒▒▒▒▒███   ███▒▒▒▒▒███  ███▒▒▒▒▒███ ▒▒███▒▒▒▒▒███ ▒▒██████ ▒▒███
 ▀▀████▀▀▀▀████▀▀     ▒███    ▒███  ███     ▒▒▒  ███     ▒▒███ ▒███    ▒███  ▒███▒███ ▒███
███▄▄▄▄████▄▄▄▄███    ▒███████████ ▒███         ▒███      ▒███ ▒██████████   ▒███▒▒███▒███
 ▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄     ▒███▒▒▒▒▒███ ▒███         ▒███      ▒███ ▒███▒▒▒▒▒███  ▒███ ▒▒██████
 ████▀▀████▀▀████     ▒███    ▒███ ▒▒███     ███▒▒███     ███  ▒███    ▒███  ▒███  ▒▒█████
 ▀███  ████  ███▀     █████   █████ ▒▒█████████  ▒▒▒███████▒   █████   █████ █████  ▒▒█████
   ▀██████████▀      ▒▒▒▒▒   ▒▒▒▒▒   ▒▒▒▒▒▒▒▒▒     ▒▒▒▒▒▒▒    ▒▒▒▒▒   ▒▒▒▒▒ ▒▒▒▒▒    ▒▒▒▒▒
      ▀▀██▀▀

                              ~ Accessible Content Optimization for Research Needs ~

**Usage:** `acorn-cli [OPTIONS] [COMMAND]`

###### **Subcommands:**

* `check` — Perform static analysis on research activity data and apply standardized best practices
* `create` — Create research resources like GitLab runners, MCP servers, etc.
* `daemon` — Manage the ACORN daemon and its configured jobs locally or over SSH
* `doctor` — Diagnose and correct system requirements for using acorn
* `diff` — Compare files semantically or calculate pairwise similarity
* `download` — Download research activity data from buckets or model weights for local inference
* `export` — Export research activity data to a specific target
* `infer` — Run bounded inference through Needle or a configured prompt backend
* `format` — Formats supported metadata standards in place (inherently includes some elements of `acorn check`)
* `gather` — Gather persistent identifiers from documents, URLs, or text
* `import` — Import external metadata into ACORN
* `intake` — Process Power Automate JSONL intake and reviewed project changes
* `link` — Add linked data context to research activity data
* `mcp` — Discover and invoke allowlisted tools on configured MCP servers
* `report` — Generate bounded artifacts and publish immutable GitLab packages
* `say` — Show Oakley saying the supplied text.
* `swhid` — Calculate or verify a Software Hash Identifier (SWHID)
* `skill` — Print the embedded ACORN skill path and copy agent instructions to clipboard
* `serve` — Start a server (assistant, bot, MCP, etc.)
* `sync` — Synchronize local inference configuration from ACORN model entries
* `tui` — Launch the interactive terminal user interface (TUI)
* `exec` — Execute constrained Rhai extensions

###### **Options:**

* `--database-backend <BACKEND>` — Select database backend (`sqlite` or `duckdb`) for local cache/history storage

  Possible values:
  - `sqlite`:
    SQLite backend
  - `duckdb`:
    DuckDB backend

* `-P`, `--database-path <PATH>` — Override local database path (defaults to cache directory when omitted)
* `-N`, `--no-local-database` — Disable local database initialization at startup
* `-i`, `--interactive` — Launch interactive terminal user interface (TUI)
* `-X`, `--offline` — Prevent communication with the internet - intended for disconnected local environments

   Note: Use of --offline may require extra configuration options for certain commands
* `-w`, `--watch` — Re-run check or gather when input content changes
* `--watch-mode <MODE>` — Select automatic, native, or polling watch behavior

  Default value: `auto`

  Possible values:
  - `auto`:
    Prefer native notifications and use polling when required
  - `native`:
    Require native filesystem notifications
  - `poll`:
    Poll local and network sources

* `-p`, `--poll-interval <DURATION>` — Set the interval used by watch polling and Vale sync retries
* `-t`, `--threads <N>` — Limit concurrent work used for parallel processing

  Default value: `10`
* `--clear-cache` — Clear database cache data and downloaded Chromium artifacts
* `--clear-logs` — Clear ACORN-managed application audit logs
* `--reset-database` — Clear all data from database (all tables)
* `--no-clear-cache` — Disable automatic cache cleanup on startup (expires old cache entries)
* `--cache-ttl <SECONDS>` — Override default cache TTL (in seconds). Default is 2592000 (30 days)

   Set to 0 to disable caching
* `-v`, `--verbose` — Increase logging verbosity
* `-q`, `--quiet` — Decrease logging verbosity
* `--show-completions <SHELL>` — Write a shell completion script to standard output

  Possible values:
  - `bash`:
    Bash shell
  - `fish`:
    Fish shell
  - `powershell`:
    PowerShell
  - `zsh`:
    Zsh shell




## `acorn-cli check`

Perform static analysis on research activity data and apply standardized best practices

    Check a file
    $> acorn check /path/to/file.json

    Check all supported files in a folder
    $> acorn check /path/to/folder

    Skip static analysis
    $> acorn check /path/to/folder --skip schema

    Skip schema validation
    $> acorn check /path/to/folder --skip prose,schema

    Check file(s) that were changed in a given Git commit
    $> acorn check --commit <commit hash>

    Check file(s) that were changed in latest Git commit
    $> acorn check --commit HEAD

    Check text provided through standard input
    $> echo 'Text to check' | acorn check

    Check text copied to the clipboard
    $> acorn check --paste

    Check YAML copied to the clipboard as RAD
    $> acorn check --paste --format yaml --standard rads

**Usage:** `acorn-cli check [OPTIONS] [LOCATION]`

**Command Alias:** `lint`

###### **Arguments:**

* `<LOCATION>` — Local path, HTTP(S) URI, or explicit OCI artifact reference to check; piped standard input is used when omitted

###### **Options:**

* `--paste` — Check text copied to the system clipboard
* `-b`, `--branch <BRANCH>` — Check files that were changed in a given Git branch
* `-c`, `--commit <COMMIT>` — Check files that were changed in a given Git commit or commit range

   Check files that were changed in the last 10 commits &> acorn check --commit HEAD~10..HEAD

   See <https://git-scm.com/book/en/v2/Git-Tools-Revision-Selection> for more information of commit ranges
* `--config <PATH>` — Path to application configuration containing Rhai quality gates
* `-d`, `--disable-website-checks` — Disable website checks that require internet connection
* `--all` — Include all check results, including suggestions and info messages
* `-e`, `--exit-on-first-error` — Exit on first error
* `--ignore-sync-failure` — Continue watch mode when the prose analyzer cannot be synchronized

   Use `--skip prose` to skip prose analyzer synchronization and analysis entirely
* `-p`, `--poll-interval <DURATION>` — Set the interval used by watch polling and analyzer sync retries
* `--filter <LIST>` — Regular expression pattern(s) applied to absolute paths of files to include during checks

   Only files matching at least one pattern will be processed
* `--format <FORMAT>` — Force the file format used for standard input or clipboard text

   Supported formats: cff, json, jsonc, jsonld, markdown, rdfxml, ron, text, toml, turtle, yaml, zon
* `--fuzzy <MODE>` — Controlled-vocabulary fuzzy matching profile used by prose checks

  Default value: `relaxed`

  Possible values:
  - `strict`:
    Require high-confidence fuzzy matches
  - `off`:
    Disable fuzzy scoring; exact, alias, identifier, and normalized matches remain enabled
  - `relaxed`:
    Accept lower-confidence fuzzy matches while retaining ambiguity safeguards

* `-i`, `--ignore <LIST>` — Regular expression pattern(s) applied to absolute paths of files to exclude from checking

   Only applies to `--path` values that point to a directory

   Patterns that contain whitespace or special characters should be enclosed in quotes for most terminals

   Example: --ignore "[/]valid.json$,[/]draft.json$"
* `-m`, `--merge-request` — Format files that were changed in a given merge request (Gitlab) or pull request (GitHub)
* `--no-fail` — Prevent `acorn check` from exiting with a non-zero exit code when errors are found

   Useful for certain scenarios such as debugging

   > CAUTION: Use at your own risk
* `--raw` — Suppress output from external commands (e.g., Vale) while preserving ACORN output — useful for piping
* `-S`, `--skip <LIST>` — Skip one or more available check categories
* `--skip-verify-checksum` — Skip checksum verification when downloading files (e.g., downloading Vale to perform static analysis of prose) > CAUTION: Use at your own risk
* `-s`, `--standard <STANDARD>` — Metadata standard to validate against

   Supported standards: acre, rads, cff, czml, datacite, dcat, dcmi, document, invenio, huwise, kitfile, modelkit, oci, raid, text (`docx` and `pdf` alias `document`)
* `-r`, `--readability-test <METRIC>` — Readability test to use

  Default value: `fkgl`
* `-t`, `--terse` — Use compact output format instead of detailed output
* `--suggest-fixes` — Ask the configured inference backend for bounded, non-executable fix proposals
* `--output <FORMAT>` — Check and suggestion output format

  Default value: `human`

  Possible values:
  - `diff`:
    Unified diff previews for proposed document changes
  - `human`:
    Human-readable checks and fix summaries
  - `json`:
    Machine-readable checks and fix proposals
  - `json-patch`:
    RFC 6902 preview envelope for proposed document changes
  - `json-report`:
    Machine-readable checks, fix proposals and versioned category execution states
  - `sarif`:
    SARIF 2.1.0 diagnostic log for code-scanning and CI consumers

* `--backend <BACKEND>` — Inference backend; CLI overrides `ACORN_INFERENCE_BACKEND`, then defaults to `acp`

  Default value: `acp`

  Possible values:
  - `acp`:
    Run a local Agent Client Protocol process
  - `ollama`:
    Call an Ollama server through its OpenAI-compatible HTTP API
  - `openai`:
    Call an OpenAI-compatible HTTP endpoint

* `--agent <AGENT>` — ACP agent identifier; defaults to `opencode`

  Possible values:
  - `opencode`:
    Run OpenCode's native ACP server
  - `claude`:
    Run the Claude Agent ACP adapter with tools disabled
  - `codex`:
    Run the Codex ACP adapter
  - `copilot`:
    Run GitHub Copilot CLI's native ACP server

* `--agent-executable <PATH>` — Explicit ACP agent executable
* `--working-directory <PATH>` — ACP session working directory
* `--no-tools` — Run the ACP agent without its own tools, in an empty temporary folder
* `--model <MODEL>` — Model selector; required for OpenAI-compatible inference
* `--base-url <URL>` — OpenAI-compatible base URL; overrides `OPENAI_SERVER_HOST`
* `--endpoint-mode <MODE>` — OpenAI-compatible endpoint shape

  Possible values:
  - `chat-completions`:
    Use `POST /v1/chat/completions`
  - `responses`:
    Use `POST /v1/responses`

* `--timeout <DURATION>` — Maximum inference duration

  Default value: `30s`
* `--vale-directory <PATH>` — Existing Vale installation directory containing the executable and `.vale.ini`
* `-v`, `--verbose` — Increase logging verbosity
* `-q`, `--quiet` — Decrease logging verbosity



## `acorn-cli create`

Create research resources like GitLab runners, MCP servers, etc.

    $> acorn create runner --config ./acorn.json

    $> acorn create runner --group 12345

    Generate a secret and copy it to the system clipboard
    $> acorn create secret --paste

**Usage:** `acorn-cli create [COMMAND]`

###### **Subcommands:**

* `mcp` — Model context provider (MCP) server
* `runner` — GitLab runner
* `bot` — Bot server container
* `secret` — Cryptographically secure 256-bit secret



## `acorn-cli create mcp`

Model context provider (MCP) server

**Usage:** `acorn-cli create mcp [OPTIONS]`

###### **Options:**

* `--output <PATH>` — MCPB destination

  Default value: `acorn.mcpb`
* `--binary <PATH>` — Executable to package; defaults to the running ACORN executable
* `--platform <PLATFORM>` — Target platform; required when packaging another executable
* `--kitfile <PATH>` — Authoring Kitfile to update after creating the bundle
* `--clobber` — Replace an existing regular bundle
* `--dry-run` [alias: `what-if`] — Validate and print the plan without writing files



## `acorn-cli create runner`

GitLab runner

**Usage:** `acorn-cli create runner [OPTIONS]`

###### **Options:**

* `-c`, `--config <PATH>` — Path to configuration file for creating the resource

  Default value: `./`
* `--no-config` — Use only command-line arguments without discovering an application configuration
* `--description <DESCRIPTION>` — Runner description (alternative to providing a configuration file)
* `-g`, `--group <ID>` — GitLab group ID to create a runner for (alternative to providing a configuration file)
* `-r`, `--repo <REPO>` — GitLab repository domain override for runner creation (e.g., code.ornl.gov)
* `-p`, `--project <ID>` — GitLab project ID to create a runner for (alternative to providing a configuration file)
* `-n`, `--name <NAME>` — Runner container name for container executors; shell runners use --description
* `-s`, `--server <SERVER>` — Hosting server location (for use during registration)
* `-t`, `--tags <LIST>` — Tags to register the runner with (alternative to providing a configuration file)
* `-u`, `--untagged` — Whether this runner can pick up jobs without matching tags (alternative to providing a configuration file)
* `-R`, `--runtime <RUNTIME>` — Runner runtime override (docker, podman, apptainer, shell, and others). Defaults to the configured executor or Docker
* `--host <URI|ALIAS>` — SSH URI or alias of the remote host (e.g. ssh://user@host, my-alias).

   The local client and SSH configuration are used. Published ports and volumes belong to the remote host.
* `--context <NAME>` — Docker context / Podman connection name (from `docker context ls` / `podman system connection ls`)
* `-v`, `--verbose` — Increase logging verbosity
* `-q`, `--quiet` — Decrease logging verbosity



## `acorn-cli create bot`

Bot server container

**Usage:** `acorn-cli create bot [OPTIONS] <PROJECT_ID>`

###### **Arguments:**

* `<PROJECT_ID>` — GitLab project identifier to poll for note events

###### **Options:**

* `-b`, `--bind <ADDRESS>` — Address and port for the bot HTTP server to bind to
* `-p`, `--port <PORT>` — Port for the bot HTTP server to bind to
* `--after <TIMESTAMP>` — Initial ISO 8601 timestamp to start polling from
* `--poll-interval <SECONDS>` — Polling interval in seconds

  Default value: `10`
* `-R`, `--runtime <RUNTIME>` — Container runtime (docker, podman, apptainer)
* `--event-source <EVENT_SOURCE>` — Event delivery source

  Default value: `poll`

  Possible values:
  - `poll`:
    Poll GitLab's Events API
  - `webhook`:
    Receive authenticated GitLab webhooks
  - `hybrid`:
    Receive webhooks and retain polling as best-effort reconciliation

* `--public-url <URL>` — Externally reachable HTTPS base URL for webhook delivery
* `--register-webhook` — Register the project webhook before starting
* `--config <PATH>` — Application configuration containing deployment-owned workflow policy
* `-n`, `--name <NAME>` — Container name (defaults to `acorn-bot-{identifier}`)
* `-i`, `--image <IMAGE>` — Acorn Docker image to use for the bot container

  Default value: `acorn:latest`
* `-D`, `--domain <DOMAIN>` — GitLab domain override (e.g., code.ornl.gov)
* `--volume <VOLUME>` — Persistent named volume for bot state
* `--config-volume <VOLUME>` — Existing configuration volume containing .acorn, mounted read-only instead of the local config path
* `--host <URI|ALIAS>` — SSH URI or alias of the remote host (e.g. ssh://user@host, my-alias).

   The local client and SSH configuration are used. Published ports and volumes belong to the remote host.
* `--context <NAME>` — Docker context / Podman connection name (from `docker context ls` / `podman system connection ls`)
* `-d`, `--detach` — Run as detached container/service instead of foreground/in-process
* `-v`, `--verbose` — Increase logging verbosity
* `-q`, `--quiet` — Decrease logging verbosity



## `acorn-cli create secret`

Cryptographically secure 256-bit secret

**Usage:** `acorn-cli create secret [OPTIONS]`

###### **Options:**

* `--paste` [alias: `clipboard`] — Copy the generated value to the system clipboard



## `acorn-cli daemon`

Manage the ACORN daemon and its configured jobs locally or over SSH

**Usage:** `acorn-cli daemon [OPTIONS] <COMMAND>`

###### **Subcommands:**

* `verify-bundle` — Verify a signed paired release archive without installing it
* `install` — Install or update the daemon service with a configuration file
* `uninstall` — Remove the registered user service
* `start` — Start the registered user service
* `stop` — Stop the registered user service
* `restart` — Restart the registered user service
* `service-status` — Show the user service manager's status, and the assistant service's state when acornd runs one
* `list` — List configured daemon jobs
* `status` — Show a job and its latest run
* `history` — Show a job's recent runs
* `run` — Queue a job immediately
* `pause` — Pause a configured job
* `resume` — Resume a configured job
* `reload` — Reload configured jobs atomically

###### **Options:**

* `--host <HOST>` — SSH host or alias for remote daemon management



## `acorn-cli daemon verify-bundle`

Verify a signed paired release archive without installing it

**Usage:** `acorn-cli daemon verify-bundle <BUNDLE>`

###### **Arguments:**

* `<BUNDLE>` — Bundle archive; its detached signature must be beside it



## `acorn-cli daemon install`

Install or update the daemon service with a configuration file

**Usage:** `acorn-cli daemon install [OPTIONS] --config <CONFIG>`

###### **Options:**

* `--config <CONFIG>` — ACRE configuration path
* `--bundle <BUNDLE>` — Signed paired acorn/acornd release archive to stage and activate
* `--release-url <RELEASE_URL>` — Public package registry base URL for a remote signed bundle
* `--linger` — Ask logind to keep this user's service manager after logout



## `acorn-cli daemon uninstall`

Remove the registered user service

**Usage:** `acorn-cli daemon uninstall`



## `acorn-cli daemon start`

Start the registered user service

**Usage:** `acorn-cli daemon start`



## `acorn-cli daemon stop`

Stop the registered user service

**Usage:** `acorn-cli daemon stop`



## `acorn-cli daemon restart`

Restart the registered user service

**Usage:** `acorn-cli daemon restart`



## `acorn-cli daemon service-status`

Show the user service manager's status, and the assistant service's state when acornd runs one

**Usage:** `acorn-cli daemon service-status [OPTIONS]`

###### **Options:**

* `--config <CONFIG>` — ACRE configuration path used to locate the local listener



## `acorn-cli daemon list`

List configured daemon jobs

**Usage:** `acorn-cli daemon list [OPTIONS]`

###### **Options:**

* `--config <CONFIG>` — ACRE configuration path used to locate the local listener



## `acorn-cli daemon status`

Show a job and its latest run

**Usage:** `acorn-cli daemon status [OPTIONS] <JOB_ID>`

###### **Arguments:**

* `<JOB_ID>` — Configured job identifier

###### **Options:**

* `--config <CONFIG>` — ACRE configuration path used to locate the local listener



## `acorn-cli daemon history`

Show a job's recent runs

**Usage:** `acorn-cli daemon history [OPTIONS] <JOB_ID>`

###### **Arguments:**

* `<JOB_ID>` — Configured job identifier

###### **Options:**

* `--limit <LIMIT>` — Maximum number of runs, up to 100
* `--config <CONFIG>` — ACRE configuration path used to locate the local listener



## `acorn-cli daemon run`

Queue a job immediately

**Usage:** `acorn-cli daemon run [OPTIONS] <JOB_ID>`

###### **Arguments:**

* `<JOB_ID>` — Configured job identifier

###### **Options:**

* `--config <CONFIG>` — ACRE configuration path used to locate the local listener



## `acorn-cli daemon pause`

Pause a configured job

**Usage:** `acorn-cli daemon pause [OPTIONS] <JOB_ID>`

###### **Arguments:**

* `<JOB_ID>` — Configured job identifier

###### **Options:**

* `--config <CONFIG>` — ACRE configuration path used to locate the local listener



## `acorn-cli daemon resume`

Resume a configured job

**Usage:** `acorn-cli daemon resume [OPTIONS] <JOB_ID>`

###### **Arguments:**

* `<JOB_ID>` — Configured job identifier

###### **Options:**

* `--config <CONFIG>` — ACRE configuration path used to locate the local listener



## `acorn-cli daemon reload`

Reload configured jobs atomically

**Usage:** `acorn-cli daemon reload [OPTIONS]`

###### **Options:**

* `--config <CONFIG>` — ACRE configuration path used to locate the local listener



## `acorn-cli doctor`

Diagnose and correct system requirements for using acorn

    Print system diagnostics and identify issues
    $> acorn doctor

    Auto-correct systems issues
    $> acorn doctor --fix

    Start interactive TUI to selectively apply fixes
    $> acorn doctor --fix --interactive

    Generate JSON report for use when filing bug reports
    $> acorn doctor --report

**Usage:** `acorn-cli doctor [OPTIONS]`

###### **Options:**

* `--preview-fixes` — Preview registered host repair commands and their review digests without applying changes
* `--fix-id <ID>` — Apply one current registered host repair matching the separately reviewed digest
* `--reviewed-digest <SHA256>` — SHA-256 from the matching --preview-fixes result; changed host plans are refused
* `-f`, `--fix` — Auto-correct systems issues where possible
* `-i`, `--interactive` — Start interactive TUI to selectively apply fixes
* `-r`, `--report` — Choose to output a JSON issue report to stdout
* `-c`, `--check <LIST>` — Select one or more available diagnostic checks

  Default value: `all`

  Possible values: `all`, `system`, `memory`, `network`, `gpu`, `software`

* `-v`, `--verbose` — Increase logging verbosity
* `-q`, `--quiet` — Decrease logging verbosity



## `acorn-cli diff`

Compare files semantically or calculate pairwise similarity

    Print a unified semantic diff
    $> acorn diff before.json after.json

    Print an RFC 6902 JSON Patch
    $> acorn diff before.yaml after.yaml --format json-patch

    Compare literal text with optimal string alignment
    $> acorn diff Paul Pual --method optimal-string-alignment --values

    Compare file word sets and emit structured JSON
    $> acorn diff before.txt after.txt --method jaccard --format json

**Usage:** `acorn-cli diff [OPTIONS] <BEFORE> <AFTER>`

###### **Arguments:**

* `<BEFORE>` — Original file, or left literal with --values
* `<AFTER>` — Revised file, or right literal with --values

###### **Options:**

* `--cutoff <FLOAT>` — Positive numeric difference cutoff
* `--format <FORMAT>` — Comparison output format

  Possible values:
  - `diff`:
    Unified semantic diff
  - `json`:
    Structured similarity result
  - `json-patch`:
    RFC 6902 JSON Patch
  - `text`:
    Human-readable similarity result

* `--length <N>` — Positive prefix or suffix scalar count
* `--max-collection-items <N>` — Maximum generated or supplied collection items
* `--max-input-scalars <N>` — Maximum Unicode scalar values in either textual operand
* `--max-work-units <N>` — Maximum charged comparison work units
* `--method <METHOD>` — Pairwise similarity method; switches from semantic diff mode

  Possible values:
  - `absolute-difference`:
    Piecewise-linear similarity over absolute numeric difference
  - `cologne-phonetic`:
    German-language Cologne phonetic encoding equality
  - `cosine`:
    Cosine similarity over comma- or whitespace-delimited finite vectors
  - `damerau-levenshtein`:
    Unrestricted unit-cost Damerau-Levenshtein similarity
  - `exact`:
    Exact textual equality
  - `extended-jaccard`:
    Thresholded fuzzy Jaccard over unique token matches
  - `hamming`:
    Equal-length scalar Hamming similarity
  - `jaccard`:
    Deduplicated Jaccard set similarity
  - `jaro`:
    Conventional Jaro similarity
  - `jaro-winkler`:
    Conventional Jaro-Winkler similarity
  - `levenshtein`:
    Unit-cost Levenshtein similarity
  - `metaphone`:
    English-language original Metaphone encoding equality
  - `monge-elkan`:
    Directional Monge-Elkan token similarity
  - `optimal-string-alignment`:
    Restricted optimal string alignment similarity
  - `overlap`:
    Deduplicated overlap coefficient
  - `percentage-difference`:
    Piecewise-linear similarity over symmetric percentage difference
  - `prefix`:
    Exact equality over a leading scalar count
  - `soft-tfidf`:
    Soft TF-IDF over an explicit two-document corpus
  - `sorensen-dice`:
    Deduplicated Sorensen-Dice set similarity
  - `soundex`:
    English-language American Soundex encoding equality
  - `suffix`:
    Exact equality over a trailing scalar count
  - `tfidf-cosine`:
    TF-IDF cosine over an explicit two-document corpus
  - `weighted-levenshtein`:
    Weighted Levenshtein with the documented default edit costs

* `--ngram-width <N>` — Use unpadded character n-grams instead of words for set methods
* `--preprocess <MODE>` — Text preprocessing; defaults to raw

  Default value: `raw`

  Possible values:
  - `case-fold`:
    Apply full, locale-independent Unicode case folding
  - `lowercase`:
    Apply Rust Unicode lowercase mapping
  - `nfc`:
    Apply Unicode canonical normalization form C
  - `nfkc`:
    Apply Unicode compatibility normalization form KC
  - `raw`:
    Preserve the original scalar sequence

* `-s`, `--standard <STANDARD>` — Metadata standard override
* `--threshold <0..1>` — Token-match threshold from zero to one
* `--values` — Treat both operands as literal values instead of file paths



## `acorn-cli download`

Download research activity data from buckets or model weights for local inference

    Download research activity data from a bucket repository URL
    $> acorn download https://github.com/user/repo

    Download research activity data from a list of buckets
    $> acorn download --config /path/to/.acorn.json

    Download research activity data to a specific output directory
    $> acorn download --config /path/to/.acorn.yml --output /path/to/output

    Replace selected files that already exist in the output directory
    $> acorn download https://github.com/user/repo --output ./content --clobber

    Download using default configuration in current directory (first match):
    .acorn.json, .acorn.jsonc, .acorn.yaml, .acorn.yml, .acorn.ron
    $> acorn download

    Download default GGUF (Q4_K_M) model from a Hugging Face repository
    $> acorn download model meta-llama/Llama-3.1-8B

    Download a specific quantization
    $> acorn download model meta-llama/Llama-3.1-8B --filter "Q8_0.*\\.gguf$"

    Exclude low-quality quantizations
    $> acorn download model meta-llama/Llama-3.1-8B --ignore "Q2_|Q3_|imatrix"

    Download models from a config file
    $> acorn download model --config .acorn.json

**Usage:** `acorn-cli download [OPTIONS] [URL]... [COMMAND]`

**Command Aliases:** `fetch`, `pull`

###### **Subcommands:**

* `model` — Download model weights for use with ACORN research harnesses and local inference
* `needle` — Download and verify the pinned Needle 3 engine, model, and license for this platform
* `reviewed` — Preview immutable GitLab/public GGUF files and apply an exact reviewed transfer

###### **Arguments:**

* `<URL>` — Bucket repository URL(s)

###### **Options:**

* `-c`, `--config <PATH>` — Path to configuration file (JSON, JSONC, or YAML)
* `--filter <LIST>` — Regular expression pattern(s) used to include files while downloading

   Only files matching at least one pattern will be processed
* `-i`, `--ignore <LIST>` — Regular expression pattern(s) to ignore while downloading

   Values augment built-in ignores and can be provided as a comma-separated list
* `-o`, `--output <PATH>` — Path to output directory where the downloaded content should be saved

  Default value: `./content`
* `-f`, `--flatten` — Save downloaded files directly beneath the output directory
* `-C`, `--clobber` — Replace existing files or directories at selected output paths
* `--archive-format <FORMAT>` — Force archive handling and bypass content inference

  Possible values:
  - `7z`:
    7-Zip archive
  - `tar`:
    Uncompressed TAR archive
  - `tar.gz`:
    Gzip-compressed TAR archive
  - `zip`:
    ZIP archive

* `--netrc` — Use the netrc file in your home directory for HTTPS BagIt archive downloads
* `--netrc-file <PATH>` — Use exactly this netrc file for HTTPS BagIt archive downloads
* `--strict` — Reject deprecated research activity fields during database ingestion
* `--canonicalize` — Rewrite deprecated research activity fields before database ingestion
* `-v`, `--verbose` — Increase logging verbosity
* `-q`, `--quiet` — Decrease logging verbosity



## `acorn-cli download model`

Download model weights for use with ACORN research harnesses and local inference

**Usage:** `acorn-cli download model [OPTIONS] [MODEL]...`

###### **Arguments:**

* `<MODEL>` — Model ID/name(s), local path(s), direct URL(s), or explicit oci:// artifact reference(s)

###### **Options:**

* `--model-file <URI_OR_PATH>` — URI or local path to a model list file
* `-c`, `--config <PATH>` — Path to an application configuration file listing models
* `--no-fallback` — Disable automatic GGUF fallback repository discovery
* `--interactive` — Open an interactive picker when fallback finds multiple repositories
* `--search-limit <LIMIT>` — Maximum number of Hugging Face repositories to search

  Default value: `20`
* `--minimum-popularity <COUNT>` — Minimum downloads required for a GGUF fallback repository

  Default value: `100`
* `--sync <TARGET>` — Synchronize resolved models with configured inference applications

  Possible values:
  - `all`:
    Synchronize all eligible targets
  - `opencode`:
    Synchronize OpenCode only
  - `llama-swap`:
    Synchronize llama-swap only
  - `vscode`:
    Synchronize VS Code only
  - `goose`:
    Synchronize Goose CLI only

* `--force` — Assume synchronized models exist under the models directory
* `--dry-run` [alias: `what-if`] — Preview resolution and synchronization without writes
* `--filter <LIST>` — Regular expression pattern(s) used to include model weight sources while downloading

   Only sources matching at least one pattern will be downloaded
* `-i`, `--ignore <LIST>` — Regular expression pattern(s) to ignore model weight sources while downloading

   Sources matching any ignore pattern are excluded even if they match a filter pattern
* `--quantization <LIST>` — Ordered, exact GGUF quantizations to consider
* `--gpu-memory <MEMORY>` — Maximum GPU memory available for model weights
* `-o`, `--local-dir <PATH>` [alias: `output`] — Local directory where downloaded model weights should be saved

   Defaults to $HOME/.models when omitted
* `--copy` — Copy local model files into the model directory instead of referencing in place
* `--symlink` — Create symlinks to local model files in the model directory instead of referencing in place
* `--whitelist <NAME>` — Only download models with these user-facing names
* `--whitelist-file <URI_OR_PATH>` — URI or local path to a model whitelist file

   Accepts a plain-text list of names or a JSON/YAML list of names or model details
* `--skip-verify-checksum` — Skip SHA-256 checksum verification when checksum sidecar metadata is available
* `--raw` — Output structured JSON (or YAML with --format yaml) of resolved models
* `--format <FORMAT>` — Output format for --raw results

  Default value: `json`

  Possible values: `json`, `yaml`

* `-v`, `--verbose` — Increase logging verbosity
* `-q`, `--quiet` — Decrease logging verbosity



## `acorn-cli download needle`

Download and verify the pinned Needle 3 engine, model, and license for this platform

**Usage:** `acorn-cli download needle`



## `acorn-cli download reviewed`

Preview immutable GitLab/public GGUF files and apply an exact reviewed transfer

**Usage:** `acorn-cli download reviewed <COMMAND>`

###### **Subcommands:**

* `apply` — Download an exact review into a new directory; emit verified file receipts
* `plan` — Read immutable file metadata and emit a review; no payload files are downloaded



## `acorn-cli download reviewed apply`

Download an exact review into a new directory; emit verified file receipts

**Usage:** `acorn-cli download reviewed apply [OPTIONS] --plan <PLAN> --review <REVIEW> --destination <DESTINATION>`

###### **Options:**

* `--plan <PLAN>` — JSON plan returned by `download reviewed plan`
* `--review <REVIEW>` — Exact SHA-256 shown in the reviewed plan
* `--destination <DESTINATION>` — New destination directory; its parent must already exist
* `--consent` — Confirm the complete file list, destination and license evidence



## `acorn-cli download reviewed plan`

Read immutable file metadata and emit a review; no payload files are downloaded

**Usage:** `acorn-cli download reviewed plan --source <SOURCE>`

###### **Options:**

* `--source <SOURCE>` — Source JSON containing provider, origin, repository, revision and relative files



## `acorn-cli export`

Export research activity data to a specific target

    $> acorn export /path/to/data

    $> acorn export /path/to/data/data.json -vv

    $> acorn export /path/to/data --target highlight --format powerpoint

    $> acorn export /path/to/data -t poster -o /path/to/output

    Export folder as a BagIt archive to /path/to/bag.zip
    $> acorn export /path/to/data --format bag --output /path/to/bag

    Export an ordered JSON Lines metadata batch
    $> acorn export /path/to/data.ndjson --format jsonl --from datacite --to dcat

    Export file(s) that were changed in a given Git commit
    $> acorn export --commit <commit hash>

    Export file(s) that were changed in latest Git commit
    $> acorn export --commit HEAD

**Usage:** `acorn-cli export [OPTIONS] [PATH]`

###### **Arguments:**

* `<PATH>` — Path of input files to be exported

  Default value: `./`

###### **Options:**

* `-b`, `--branch <BRANCH>` — Export files that were changed in a given Git branch
* `--browser-storage` — With --schema, print the schema of what the browser workspace keeps in local storage instead of a metadata standard
* `--chrome-path <PATH>` — Chrome or Chromium executable to use for PDF export and for the diagrams in RevealJS presentations
* `--combine` — Combine all export artifacts into a single artifact
* `-c`, `--commit <COMMIT>` — Export files that were changed in a given Git commit
* `--config <PATH>` — Path to application configuration containing crosswalk import defaults
* `--dry-run` [alias: `what-if`] — Run export without making changes. Will print what would happen
* `-f`, `--format <FORMAT>` — Export target file format

   When used with --schema, specifies the output format (json or yaml)

  Default value: `pdf`

  Possible values: `pdf`, `bag`, `cff`, `docx`, `json`, `json-ld`, `jsonl`, `markdown`, `powerpoint`, `rdf-xml`, `revealjs`, `turtle`, `yaml`, `zon`

* `--archive-format <FORMAT>` — BagIt archive container format

  Possible values:
  - `7z`:
    7-Zip archive
  - `tar`:
    Uncompressed TAR archive
  - `tar.gz`:
    Gzip-compressed TAR archive
  - `zip`:
    ZIP archive

* `--filter <LIST>` — Regular expression pattern(s) applied to absolute paths of files to include during export

   Only files matching at least one pattern will be processed
* `--full-timestamp` — Show the full date and time in updates PDFs instead of month and day
* `-i`, `--ignore <LIST>` — Regular expression pattern(s) applied to absolute paths of files to exclude from export process

   Only applies to `--path` values that point to a directory

   Patterns that contain whitespace or special characters should be enclosed in quotes for most terminals

   Example: --ignore "[/]valid.json$,[/]draft.json$"
* `--show-aspect-labels` — Show ASPECT attribute labels in exported charts
* `--show-aspect-scores` — Show ASPECT numeric scores in exported charts
* `-m`, `--merge-request` — Export files that were changed in a given merge request (Gitlab) or pull request (GitHub)
* `-o`, `--output <DIRECTORY>` — Path to output directory where the export artifacts should be saved

  Default value: `./export`
* `--schema` — Print JSON or YAML schema for the selected standard to stdout

   Use --format to specify output format (default: json)
* `--tools` — Export the canonical Needle-compatible ACORN tool catalog as tools.json
* `--template <ID or PATH>` — Slide template for RevealJS presentations (default: chosen from the source)

   One project: project-brief. One or several projects: project-highlights, research-highlight. Several projects: portfolio-review. Plan: plan-review. Epic: epic-overview. A path ending in .json uses your own slide template.
* `--theme <ID>` — Theme for RevealJS presentations: acorn-dark, acorn-light, ornl or uswds (default: chosen by the template)
* `--no-notes` — Leave speaker notes and source paths out of RevealJS presentations; anyone with the file can read them otherwise
* `--plugins <IDS>` — Built-in plugins a RevealJS presentation may use, separated by commas: menu, simplemenu, verticator, search, pointer, zoom, copycode, glossary, references, sequence, tablechart, math, highlight, markdown (default: all but simplemenu, each only when the slides need it)
* `--plugin-file <PATH>` — Add a third-party plugin to RevealJS presentations; repeat for each .js, .css or .json settings file

   Scripts run in the given order, in the browser of everyone who opens the presentation, so use ones you trust. Their network requests are blocked. Use a plugin's browser build, not an ES module.
* `--no-plugins` — Leave every built-in plugin out of RevealJS presentations
* `--raw` — Suppress output from external commands while preserving ACORN output — useful for piping
* `-S`, `--skip <LIST>` — Skip one or more available export check categories
* `-r`, `--reference <PATH>` — Path to reference file to be used when exporting to PowerPoint

   Can be relative or absolute. Relative paths will be resolved against the directory of the target file.
* `-s`, `--standard <STANDARD>` — Metadata standard to validate against

   Supported standards: acre, rads, cff, czml, datacite, dcat, dcmi, document, invenio, huwise, kitfile, modelkit, raid, text (`docx` and `pdf` alias `document`)

  Default value: `rads`
* `--strict` — Fail if conversion loses data (only for crosswalk exports)
* `--target <TARGET>` — Artifact target to export

  Default value: `fact-sheet`

  Possible values:
  - `fact-sheet`:
    US letter sized single page PDF document presenting a certain research activity data
  - `highlight`:
    Single slide PowerPoint presentation for a certain research activity data
  - `poster`:
    Poster sized presentation format intended for large printing and presentation
  - `updates`:
    Standalone, since-filtered research activity logbook updates

* `--since <TIMESTAMP>` — Inclusive RFC 3339 timestamp for updates exports
* `--from <STANDARD>` — Metadata standard to use for source data inference (default: auto-detect)

   Supported standards: acre, rads, cff, czml, datacite, dcat, dcmi, document, invenio, huwise, kitfile, modelkit, raid, text (`docx` and `pdf` alias `document`)
* `--crosswalk-contact <PATH>` — JSON or YAML contact required for Dublin Core or RAiD import; overrides options.crosswalk.contact
* `--local-identifier <IDENTIFIER>` — Local RAD import identifier; overrides options.crosswalk.localIdentifier
* `--to <STANDARD>` — Target metadata standard for crosswalk conversion

   Supported standards: acre, rads, cff, czml, datacite, dcat, dcmi, document, invenio, huwise, kitfile, modelkit, raid, text (`docx` and `pdf` alias `document`)
* `-v`, `--verbose` — Increase logging verbosity
* `-q`, `--quiet` — Decrease logging verbosity



## `acorn-cli infer`

Run bounded inference through Needle or a configured prompt backend

    Use the pinned official runner
    $> acorn infer "Validate this research activity"

    Read the prompt from standard input
    $> echo "Validate this research activity" | acorn infer

    Use a local or private-registry ModelKit
    $> acorn infer "Validate this" --custom-location oci://harbor.example/acorn/needle@sha256:...

    Review metadata
    $> acorn ask -i "Check CITATION.cff for missing identifiers and inconsistent author details"

    Try chat
    $> cargo run --example metadata_chat

    Preview a hydrated prompt without starting a backend
    $> acorn infer run summarize activity.json --dry-run

    Run through OpenCode ACP (the default backend)
    $> acorn infer run summarize activity.json

    Run through an installed ACP adapter
    $> acorn infer run summarize activity.json --agent claude
    $> acorn infer run summarize activity.json --agent codex

    Run through an OpenAI-compatible endpoint
    $> acorn infer run summarize --backend openai --model qwen3 --base-url http://localhost:8080

**Usage:** `acorn-cli infer [OPTIONS] [PROMPT] [COMMAND]`

**Command Alias:** `ask`

###### **Subcommands:**

* `run` — Hydrate and run an embedded prompt or local Rhai script

###### **Arguments:**

* `<PROMPT>` — Prompt used to select and invoke ACORN tools

###### **Options:**

* `-i`, `--interactive` — Keep a grounded, persistent conversation in the current terminal
* `-b`, `--backend <BACKEND>` — Inference backend; CLI overrides `ACORN_INFERENCE_BACKEND`, then defaults to `acp`

  Default value: `acp`

  Possible values:
  - `acp`:
    Run a local Agent Client Protocol process
  - `ollama`:
    Call an Ollama server through its OpenAI-compatible HTTP API
  - `openai`:
    Call an OpenAI-compatible HTTP endpoint

* `-a`, `--agent <AGENT>` — ACP agent identifier; defaults to `opencode`

  Possible values:
  - `opencode`:
    Run OpenCode's native ACP server
  - `claude`:
    Run the Claude Agent ACP adapter with tools disabled
  - `codex`:
    Run the Codex ACP adapter
  - `copilot`:
    Run GitHub Copilot CLI's native ACP server

* `-E`, `--agent-executable <PATH>` — Explicit ACP agent executable
* `-W`, `--working-directory <PATH>` — ACP session working directory
* `-m`, `--model <MODEL>` — Model selector; required for OpenAI-compatible inference
* `-u`, `--base-url <URL>` — OpenAI-compatible base URL; overrides `OPENAI_SERVER_HOST`
* `-e`, `--endpoint-mode <MODE>` — OpenAI-compatible endpoint shape

  Possible values:
  - `chat-completions`:
    Use `POST /v1/chat/completions`
  - `responses`:
    Use `POST /v1/responses`

* `-T`, `--timeout <DURATION>` — Maximum inference duration

  Default value: `30s`
* `-r`, `--route` — Select one terminal native capability; unscoped requests preview only
* `-R`, `--route-preview` — Preview a route without invoking its handler (implied when unscoped)
* `-c`, `--capability <ID>` — Select one capability ID; required to run a routed handler
* `-j`, `--input-json <JSON>` — Exact caller-supplied JSON object; required to run a routed handler
* `-B`, `--binding <ID>` — Explicit configured executor binding ID
* `-A`, `--apply` — Grant one exact mutating operation using the supplied capability, binding, arguments, and destination
* `-d`, `--destination <PATH>` — Exact output destination for an authorized apply operation
* `-L`, `--custom-location <LOCATION>` — ModelKit directory, file:// URI, HTTP(S) manifest URI, or digest-pinned oci:// reference
* `-t`, `--threshold <0..1>` — Minimum calibrated confidence required before executing a tool (default: 0.8)
* `-n`, `--max-rounds <N>` — Maximum number of Needle tool-selection rounds (default: 8)
* `-v`, `--verbose` — Increase logging verbosity
* `-q`, `--quiet` — Decrease logging verbosity



## `acorn-cli infer run`

Hydrate and run an embedded prompt or local Rhai script

**Usage:** `acorn-cli infer run [OPTIONS] <ASSET|SCRIPT.rhai> [PATH]...`

###### **Arguments:**

* `<ASSET|SCRIPT.rhai>` — Embedded prompt name or local .rhai prompt script
* `<PATH>` — JSON, YAML, or ZON input files, directories, or glob patterns; use `-` for standard input

###### **Options:**

* `--data <JSON>` — JSON object; omit the value to read standard input or use `--paste`
* `--set <KEY=VALUE>` — Override one top-level scalar prompt-data value
* `--format <FORMAT>` — Serialization format for the prompt input-data block

  Default value: `zon`

  Possible values:
  - `json`:
    Pretty-printed JSON
  - `zon`:
    Canonical ZON

* `--dry-run` [alias: `what-if`] — Preview the fully hydrated prompt without starting an inference backend
* `--paste` — Read bare `--data` from the system clipboard
* `--output <FORMAT>` — Command output format

  Default value: `human`

  Possible values:
  - `human`:
    Human-readable text
  - `json`:
    Machine-readable JSON

* `--backend <BACKEND>` — Inference backend; CLI overrides `ACORN_INFERENCE_BACKEND`, then defaults to `acp`

  Default value: `acp`

  Possible values:
  - `acp`:
    Run a local Agent Client Protocol process
  - `ollama`:
    Call an Ollama server through its OpenAI-compatible HTTP API
  - `openai`:
    Call an OpenAI-compatible HTTP endpoint

* `--agent <AGENT>` — ACP agent identifier; defaults to `opencode`

  Possible values:
  - `opencode`:
    Run OpenCode's native ACP server
  - `claude`:
    Run the Claude Agent ACP adapter with tools disabled
  - `codex`:
    Run the Codex ACP adapter
  - `copilot`:
    Run GitHub Copilot CLI's native ACP server

* `--agent-executable <PATH>` — Explicit ACP agent executable
* `--working-directory <PATH>` — ACP session working directory
* `--no-tools` — Run the ACP agent without its own tools, in an empty temporary folder
* `--model <MODEL>` — Model selector; required for OpenAI-compatible inference
* `--base-url <URL>` — OpenAI-compatible base URL; overrides `OPENAI_SERVER_HOST`
* `--endpoint-mode <MODE>` — OpenAI-compatible endpoint shape

  Possible values:
  - `chat-completions`:
    Use `POST /v1/chat/completions`
  - `responses`:
    Use `POST /v1/responses`

* `--timeout <DURATION>` — Maximum inference duration

  Default value: `30s`
* `-v`, `--verbose` — Increase logging verbosity
* `-q`, `--quiet` — Decrease logging verbosity



## `acorn-cli format`

Formats supported metadata standards in place (inherently includes some elements of `acorn check`)

    $> acorn format /path/to/file.json

    $> acorn format /path/to/folder --dry-run

    Format file(s) that were changed in a given Git commit
    $> acorn format --commit <commit hash>

    Format file(s) that were changed in latest Git commit
    $> acorn format --commit HEAD

**Usage:** `acorn-cli format [OPTIONS] [PATH]`

**Command Alias:** `fmt`

###### **Arguments:**

* `<PATH>` — Path to look for files to format

  Default value: `./`

###### **Options:**

* `-b`, `--branch <BRANCH>` — Format files that were changed in a given Git branch
* `-c`, `--commit <COMMIT>` — Format files that were changed in a given Git commit
* `--config <PATH>` — Path to application configuration containing Rhai quality gates
* `-d`, `--dry-run` [alias: `what-if`] — Run format without making changes to target file(s). Will print a diff of changes
* `--enrich` — Fill missing metadata from public services after formatting, and show what was found.

   Your own values are never replaced. No model is used unless you add `--inference`.
* `--provider <PROVIDER>` — Enrichment provider(s); may be repeated or comma-delimited
* `--report <PATH>` — Write what enrichment found to a JSON file. An existing file is replaced
* `--evidence <PATH>` — Document that a model may use as its only source for empty fields: text, Markdown, HTML, PDF or an office file. HTML is sent with its tags
* `--inference <PROVIDER>` — Ask a model to propose text for fields that are still empty after enrichment. Works on one file at a time.

   Sends the text and file name of the `--evidence` document and the names of the empty fields to the provider, but not your file. Proposals are shown and never saved, unless you accept them with `--interactive`.

  Possible values:
  - `acp`:
    Run a coding agent that is installed on this computer, with its tools turned off
  - `ollama`:
    Call an Ollama server through its OpenAI-compatible HTTP API
  - `openai`:
    Call an OpenAI-compatible HTTP endpoint

* `--agent <AGENT>` — Coding agent used with `--inference acp` [default: opencode]

  Possible values:
  - `opencode`:
    Run OpenCode's native ACP server
  - `claude`:
    Run the Claude Agent ACP adapter with tools disabled
  - `codex`:
    Run the Codex ACP adapter
  - `copilot`:
    Run GitHub Copilot CLI's native ACP server

* `--agent-executable <PATH>` — Path or command name of the agent's ACP program
* `--model <MODEL>` — Model used with `--inference`. An agent uses its own default model unless you name one
* `--base-url <URL>` — OpenAI-compatible base URL; overrides `OPENAI_SERVER_HOST`
* `--endpoint-mode <MODE>` — OpenAI-compatible endpoint shape

  Possible values:
  - `chat-completions`:
    Use `POST /v1/chat/completions`
  - `responses`:
    Use `POST /v1/responses`

* `--timeout <DURATION>` — Maximum time for each model request, up to 10 minutes

  Default value: `30s`
* `--interactive` — Review uncertain formatting decisions in an inline terminal session
* `--fuzzy <MODE>` — Controlled-vocabulary fuzzy matching profile

  Default value: `strict`

  Possible values:
  - `strict`:
    Require high-confidence fuzzy matches
  - `off`:
    Disable fuzzy scoring; exact, alias, identifier, and normalized matches remain enabled
  - `relaxed`:
    Accept lower-confidence fuzzy matches while retaining ambiguity safeguards

* `--no-color` — Disable color in dry-run output
* `--filter <REGEX>` — Regex pattern applied to absolute paths of files to include in formatting process

   Only files matching the pattern will be processed
* `-i`, `--ignore <REGEX>` — Regex pattern applied to absolute paths of files that determines whether they should be included in formatting process

   Only applies to path values that point to a directory

   Patterns that contain whitespace or special characters should be enclosed in quotes for most terminals

   Example: --ignore "[/]valid.json$"
* `-m`, `--merge-request` — Format files that were changed in a given merge request (Gitlab) or pull request (GitHub)
* `-s`, `--standard <STANDARD>` — Metadata standard to validate against

   Supported standards: acre, rads, cff, czml, datacite, dcat, dcmi, document, invenio, huwise, kitfile, modelkit, raid, text (`docx` and `pdf` alias `document`)

  Default value: `rads`
* `-v`, `--verbose` — Increase logging verbosity
* `-q`, `--quiet` — Decrease logging verbosity



## `acorn-cli gather`

Gather persistent identifiers from documents, URLs, or text

    $> acorn gather report.docx --text "doi:10.1234/example"

Directory inputs are searched recursively. Use `--max-depth 1` to search only direct children.

**Usage:** `acorn-cli gather [OPTIONS] [INPUT]...`

**Command Alias:** `harvest`

###### **Arguments:**

* `<INPUT>` — Files, directories, URLs, or PID values; piped standard input is included automatically

###### **Options:**

* `--drafts` — Preview partial project drafts as JSON without database persistence
* `--fuzzy <MODE>` — Controlled-vocabulary fuzzy matching profile

  Default value: `strict`

  Possible values:
  - `strict`:
    Require high-confidence fuzzy matches
  - `off`:
    Disable fuzzy scoring; exact, alias, identifier, and normalized matches remain enabled
  - `relaxed`:
    Accept lower-confidence fuzzy matches while retaining ambiguity safeguards

* `-p`, `--poll-interval <DURATION>` — Set the interval used by watch polling
* `--filter <REGEX>` — Regex pattern applied to absolute paths of files to include in processing

   Only files matching the pattern will be processed
* `-i`, `--ignore <REGEX>` — Regex pattern applied to absolute paths of files that determines whether they should be included in processing

   Only applies to path values that point to a directory

   Patterns that contain whitespace or special characters should be enclosed in quotes for most terminals

   Example: --ignore "[/]valid.json$"
* `--max-depth <DEPTH>` — Maximum directory descendant depth to search; direct children have depth 1
* `-m`, `--merge-request` — Process files that were changed in a given merge request (GitLab) or pull request (GitHub)
* `-o`, `--output <PATH>` — Write the report to a file instead of stdout
* `--osti <OSTI>` — Search DOE CODE and return projects, people, or organizations

  Possible values:
  - `projects`:
    Software projects
  - `people`:
    Developers and contributors
  - `organizations`:
    Credited organizations

* `--organization <TERM>` — Restrict remote results to a credited organization
* `--organization-role <ORGANIZATION_ROLE>` — Organization relationship to match

  Possible values:
  - `any`:
    Any credited organization relationship
  - `site-owner`:
    Submitting site
  - `research`:
    Research organization
  - `sponsor`:
    Sponsoring organization
  - `contributor`:
    Contributing organization
  - `developer`:
    Developing organization

* `--lab <LAB>` — Restrict results to a DOE laboratory and add its known ROR to persisted project candidates

  Possible values:
  - `ames`:
    [Ames National Laboratory](https://www.ameslab.gov/)
  - `anl`:
    [Argonne National Laboratory](https://www.anl.gov/)
  - `bnl`:
    [Brookhaven National Laboratory](https://www.bnl.gov/)
  - `fnal`:
    [Fermi National Accelerator Laboratory](https://www.fnal.gov/)
  - `inl`:
    [Idaho National Laboratory](https://inl.gov/)
  - `lbnl`:
    [Lawrence Berkeley National Laboratory](https://www.lbl.gov/)
  - `llnl`:
    [Lawrence Livermore National Laboratory](https://www.llnl.gov/)
  - `lanl`:
    [Los Alamos National Laboratory](https://www.lanl.gov/)
  - `netl`:
    [National Energy Technology Laboratory](https://www.netl.doe.gov/)
  - `nrel`:
    [National Renewable Energy Laboratory](https://www.nrel.gov/)
  - `ornl`:
    [Oak Ridge National Laboratory](https://www.ornl.gov/)
  - `pnnl`:
    [Pacific Northwest National Laboratory](https://www.pnnl.gov/)
  - `pppl`:
    [Princeton Plasma Physics Laboratory](https://www.pppl.gov/)
  - `snl`:
    [Sandia National Laboratories](https://www.sandia.gov/)
  - `srnl`:
    [Savannah River National Laboratory](https://www.srnl.gov/)
  - `slac`:
    [SLAC National Accelerator Laboratory](https://www.slac.stanford.edu/)
  - `tjnaf`:
    [Thomas Jefferson National Accelerator Facility](https://www.jlab.org/)

* `--limit <COUNT>` — Number of upstream projects requested per page

  Default value: `20`
* `--offset <COUNT>` — Zero-based upstream project offset

  Default value: `0`
* `--all` — Retrieve every matching upstream project page
* `--format <FORMAT>` — Structured report format; defaults to console for terminals and JSON for pipes or files

  Possible values:
  - `console`:
    Human-readable console table
  - `json`:
    JavaScript Object Notation
  - `markdown`:
    GitHub-Flavored Markdown
  - `yaml`:
    YAML

* `--raw` — Print identifiers as plain text, or enriched RAD candidates as JSON lines with `--enrich`
* `--enrich` — Fill missing metadata of gathered research activities from public services, and show what was found.

   Your files are not changed. No model is used unless you add `--inference`.
* `--report <PATH>` — Write what enrichment found to a JSON file. An existing file is replaced
* `--evidence <PATH>` — Document that a model may use as its only source for empty fields: text, Markdown, HTML, PDF or an office file. HTML is sent with its tags
* `-t`, `--terse` — Use compact check output and suppress the discovery table
* `--resolve` — Resolve supported identifiers through their metadata providers
* `--citation-format <FORMAT>` — Citation format used for resolved DOI lines
* `-s`, `--standard <STANDARD>` — Metadata standard to validate against
* `--text <TEXT>` — Literal text to inspect; may be repeated
* `--scrape` — Extract research activity fields from HTML pages with explicit CSS selectors.

   Every INPUT must be an HTTP or HTTPS page URL. Private network addresses are refused and standard input is not read.
* `--selector <FIELD=CSS>` — Map one field to a CSS selector; may be repeated for different fields.

   Fields: title, subtitle, sections.achievement, sections.approach, sections.capabilities, sections.challenge, sections.impact, sections.mission

   Example: --selector "title=h1.project-title"
* `--attribute <FIELD=NAME>` — Read an HTML attribute instead of the text of a selected field.

   Example: --selector "title=meta[name='citation_title']" --attribute "title=content"
* `--require <FIELD>` — Fail when a selected field has no value; may be repeated
* `--inference <PROVIDER>` — Ask a model to propose values for fields that are still empty.

   With `--scrape`, sends the text of each page that lacks a required field. Needs `--require`.

   With `--enrich`, sends the text and file name of the `--evidence` document and the names of the empty fields, but not your file. Works on one research activity at a time.

   Proposals are reported but never saved.

  Possible values:
  - `acp`:
    Run a coding agent that is installed on this computer, with its tools turned off
  - `ollama`:
    Call an Ollama server through its OpenAI-compatible HTTP API
  - `openai`:
    Call an OpenAI-compatible HTTP endpoint

* `--agent <AGENT>` — Coding agent used with `--inference acp` [default: opencode]

  Possible values:
  - `opencode`:
    Run OpenCode's native ACP server
  - `claude`:
    Run the Claude Agent ACP adapter with tools disabled
  - `codex`:
    Run the Codex ACP adapter
  - `copilot`:
    Run GitHub Copilot CLI's native ACP server

* `--agent-executable <PATH>` — Path or command name of the agent's ACP program
* `--model <MODEL>` — Model used with `--inference`. An agent uses its own default model unless you name one
* `--base-url <URL>` — OpenAI-compatible base URL; overrides `OPENAI_SERVER_HOST`
* `--endpoint-mode <MODE>` — OpenAI-compatible endpoint shape

  Possible values:
  - `chat-completions`:
    Use `POST /v1/chat/completions`
  - `responses`:
    Use `POST /v1/responses`

* `--timeout <DURATION>` — Maximum time for each model request, up to 10 minutes

  Default value: `30s`
* `-v`, `--verbose` — Increase logging verbosity
* `-q`, `--quiet` — Decrease logging verbosity



## `acorn-cli import`

Import external metadata into ACORN

**Usage:** `acorn-cli import [OPTIONS] [URI]... [COMMAND]`

**Command Alias:** `load`

###### **Subcommands:**

* `model` — Import model metadata into the local database
* `spec` — Import endpoint resources from an API specification

###### **Arguments:**

* `<URI>` — Local directories, repository URIs, or BagIt archive URIs

###### **Options:**

* `-c`, `--config <PATH>` — Path to configuration file (JSON, JSONC, or YAML)
* `--filter <LIST>` — Regular expression patterns used to include files
* `-i`, `--ignore <LIST>` — Regular expression patterns used to exclude files
* `-o`, `--output <PATH>` — Directory where imported content is saved

  Default value: `./content`
* `-f`, `--flatten` — Save imported files directly beneath the output directory
* `-C`, `--clobber` — Replace existing files or directories at selected output paths
* `--archive-format <FORMAT>` — Force archive handling and bypass content inference

  Possible values:
  - `7z`:
    7-Zip archive
  - `tar`:
    Uncompressed TAR archive
  - `tar.gz`:
    Gzip-compressed TAR archive
  - `zip`:
    ZIP archive

* `-v`, `--verbose` — Increase logging verbosity
* `-q`, `--quiet` — Decrease logging verbosity



## `acorn-cli import model`

Import model metadata into the local database

**Usage:** `acorn-cli import model [OPTIONS] [MODEL]...`

###### **Arguments:**

* `<MODEL>` — Model ID/name(s), local path(s), direct URL(s), or explicit oci:// artifact reference(s)

###### **Options:**

* `--model-file <URI_OR_PATH>` — URI or local path to a model list file
* `-c`, `--config <PATH>` — Path to an application configuration file listing models
* `--no-fallback` — Disable automatic GGUF fallback repository discovery
* `--interactive` — Open an interactive picker when fallback finds multiple repositories
* `--search-limit <LIMIT>` — Maximum number of Hugging Face repositories to search

  Default value: `20`
* `--minimum-popularity <COUNT>` — Minimum downloads required for a GGUF fallback repository

  Default value: `100`
* `--sync <TARGET>` — Synchronize resolved models with configured inference applications

  Possible values:
  - `all`:
    Synchronize all eligible targets
  - `opencode`:
    Synchronize OpenCode only
  - `llama-swap`:
    Synchronize llama-swap only
  - `vscode`:
    Synchronize VS Code only
  - `goose`:
    Synchronize Goose CLI only

* `--force` — Assume synchronized models exist under the models directory
* `--dry-run` [alias: `what-if`] — Preview resolution and synchronization without writes
* `-v`, `--verbose` — Increase logging verbosity
* `-q`, `--quiet` — Decrease logging verbosity



## `acorn-cli import spec`

Import endpoint resources from an API specification

**Usage:** `acorn-cli import spec [OPTIONS] [SOURCE]`

**Command Alias:** `openapi`

###### **Arguments:**

* `<SOURCE>` — API specification source path or HTTP(S) URL

  Default value: `openapi.yaml`

###### **Options:**

* `--name <NAME>` — Endpoint template name to place on the generated object
* `--domain <DOMAIN>` — API domain for the generated endpoint object
* `--root <ROOT>` — Optional API root path for the generated endpoint object
* `--auth-token <TOKEN>` — Optional bearer token value for the generated endpoint object
* `-o`, `--output <PATH>` — Write generated endpoint JSON to this file
* `--dry-run` [alias: `what-if`] — Print generated endpoint JSON without writing a file
* `-v`, `--verbose` — Increase logging verbosity
* `-q`, `--quiet` — Decrease logging verbosity



## `acorn-cli intake`

Process Power Automate JSONL intake and reviewed project changes

    $> acorn intake stage --config .acorn.json --source logbook.jsonl
    $> acorn intake apply --config .acorn.json --submission-id UUID
    $> acorn intake run --index project/index.json --dry-run
    $> acorn intake run --index project/index.json --interactive
    $> acorn intake run --index project/index.json --force
    $> acorn intake run --config .acorn.json
    $> acorn intake export --config .acorn.json --submission-id UUID --output change.diff

**Usage:** `acorn-cli intake <COMMAND>`

###### **Subcommands:**

* `review` — Capture remote intake, review exact items, then admit only the selection
* `run` — Graduate a local index, or poll the configured GitLab intake worker
* `export` — Export a reviewed project change as a unified diff and JSON receipt
* `deliver` — Deliver ready durable callback intents once, without running a bot
* `stage` — Stage JSONL from a local path, file URI, or GitLab file URL for local review
* `inspect` — Inspect a staged batch, including project routes and proposed diffs
* `apply` — Apply one staged proposal or reviewed batch



## `acorn-cli intake review`

Capture remote intake, review exact items, then admit only the selection

**Usage:** `acorn-cli intake review <COMMAND>`

###### **Subcommands:**

* `candidate` — Review or admit one discovery draft to an explicitly selected local SQLite database
* `admit` — Admit retained selected items without running workers or callbacks
* `capture` — Fetch one bounded source without opening or modifying the operation queue
* `sources` — Inspect source and existing database identity offline before capture



## `acorn-cli intake review candidate`

Review or admit one discovery draft to an explicitly selected local SQLite database

**Usage:** `acorn-cli intake review candidate [OPTIONS] --database <DATABASE> --draft <DRAFT>`

###### **Options:**

* `--database <DATABASE>` — Existing local candidate database; preview does not migrate it
* `--draft <DRAFT>` — Discovery draft JSON containing data, identities and provenance
* `--expected <EXPECTED>` — Exact previously returned review JSON; required for admission
* `--yes` — Confirm this reviewed database write



## `acorn-cli intake review admit`

Admit retained selected items without running workers or callbacks

**Usage:** `acorn-cli intake review admit [OPTIONS] --config <CONFIG> --review <REVIEW> --sha256 <SHA256> --item-id <IDS> --receipts <RECEIPTS>`

###### **Options:**

* `--config <CONFIG>` — Original ACRE configuration
* `--review <REVIEW>` — Private capture file
* `--sha256 <SHA256>` — Exact captured SHA-256
* `--item-id <IDS>` — Exact captured item identity; repeat for each selected item
* `--receipts <RECEIPTS>` — New private file for durable per-item receipts
* `--yes` — Confirm this exact selection and local queue write



## `acorn-cli intake review capture`

Fetch one bounded source without opening or modifying the operation queue

**Usage:** `acorn-cli intake review capture [OPTIONS] --config <CONFIG> --origin <ORIGIN> --kind <KIND> --binding <BINDING> --output <OUTPUT>`

###### **Options:**

* `--config <CONFIG>` — ACRE configuration used to authorize the source
* `--origin <ORIGIN>` — Exact HTTPS GitLab origin bound to the credential
* `--kind <KIND>` — Capture the configured JSONL inbox or merge-request notes

  Possible values: `jsonl`, `notes`

* `--after <AFTER>` — GitLab after date for notes (YYYY-MM-DD)

  Default value: ``
* `--before <BEFORE>` — GitLab before date for notes, at most 31 days after start

  Default value: ``
* `--binding <BINDING>` — Source binding returned by sources
* `--output <OUTPUT>` — New private capture file (contains original submissions)
* `--yes` — Confirm read-only network access to the displayed source



## `acorn-cli intake review sources`

Inspect source and existing database identity offline before capture

**Usage:** `acorn-cli intake review sources [OPTIONS] --config <CONFIG> --origin <ORIGIN> --kind <KIND>`

###### **Options:**

* `--config <CONFIG>` — ACRE configuration used to authorize the source
* `--origin <ORIGIN>` — Exact HTTPS GitLab origin bound to the credential
* `--kind <KIND>` — Capture the configured JSONL inbox or merge-request notes

  Possible values: `jsonl`, `notes`

* `--after <AFTER>` — GitLab after date for notes (YYYY-MM-DD)

  Default value: ``
* `--before <BEFORE>` — GitLab before date for notes, at most 31 days after start

  Default value: ``



## `acorn-cli intake run`

Graduate a local index, or poll the configured GitLab intake worker

**Usage:** `acorn-cli intake run [OPTIONS]`

###### **Options:**

* `--accept <ACCEPT>` — Accept a reviewed entry; repeat for multiple entries. Requires the preview digest
* `--config <CONFIG>` — Explicit ACRE configuration for the GitLab worker; mutually exclusive with --index
* `--dry-run` — Preview local graduation without writing, even when combined with --force or --interactive
* `--expected-digest <EXPECTED_DIGEST>` — Require the exact SHA-256 digest from a previous preview, including when using --force
* `--force` — Accept every eligible local graduation without prompting; preserves validation and backups
* `--index <INDEX>` — Local JSON, JSONC, YAML, or ZONF index to graduate; mutually exclusive with --config
* `--interactive` — Select local promotions with Yes / No buttons and confirm the final write



## `acorn-cli intake export`

Export a reviewed project change as a unified diff and JSON receipt

**Usage:** `acorn-cli intake export --config <CONFIG> --submission-id <SUBMISSION_ID> --output <OUTPUT>`

###### **Options:**

* `--config <CONFIG>` — Explicit ACRE configuration used for admission
* `--submission-id <SUBMISSION_ID>` — Stable UUID from the submission envelope
* `--output <OUTPUT>` — Destination for the UTF-8 unified diff



## `acorn-cli intake deliver`

Deliver ready durable callback intents once, without running a bot

**Usage:** `acorn-cli intake deliver [OPTIONS] --config <CONFIG>`

###### **Options:**

* `--config <CONFIG>` — Explicit ACRE configuration used for intake and reporting
* `--preview` — Inspect eligible callbacks without changing the queue or contacting destinations
* `--receipts` — Read durable outcomes for a prior reviewed selection without sending
* `--review <REVIEW>` — Exact JSON review produced by --preview
* `--sha256 <SHA256>` — SHA-256 shown by the reviewed preview
* `--callback-id <CALLBACK_IDS>` — Exact reviewed callback identity; repeat to select multiple callbacks
* `--yes` — Confirm the exact selected callback POSTs



## `acorn-cli intake stage`

Stage JSONL from a local path, file URI, or GitLab file URL for local review

**Usage:** `acorn-cli intake stage [OPTIONS] --config <CONFIG> --source <URI_OR_PATH>`

###### **Options:**

* `--config <CONFIG>` — Explicit ACRE configuration with local folder destinations
* `--source <URI_OR_PATH>` — LF-terminated JSONL source: local path, file:///path, or https://host/project/-/raw/ref/path
* `--batch` — Stage all lines as one reviewable multi-project batch



## `acorn-cli intake inspect`

Inspect a staged batch, including project routes and proposed diffs

**Usage:** `acorn-cli intake inspect --config <CONFIG> --batch-id <BATCH_ID>`

###### **Options:**

* `--config <CONFIG>` — Explicit ACRE configuration used for staging
* `--batch-id <BATCH_ID>` — Stable ID returned by `intake stage --batch`



## `acorn-cli intake apply`

Apply one staged proposal or reviewed batch

**Usage:** `acorn-cli intake apply [OPTIONS] --config <CONFIG>`

###### **Options:**

* `--config <CONFIG>` — Explicit ACRE configuration used for staging
* `--submission-id <SUBMISSION_ID>` — Stable UUID from the submission envelope
* `--batch-id <BATCH_ID>` — Stable ID returned by `intake stage --batch`
* `--yes` — Confirm the reviewed proposal or batch without prompting (required when input or output is redirected)



## `acorn-cli link`

Add linked data context to research activity data

    $> acorn link /path/to/data/

**Usage:** `acorn-cli link [OPTIONS] [PATH]`

###### **Arguments:**

* `<PATH>` — Path to look for files to process

  Default value: `./`

###### **Options:**

* `-b`, `--branch <BRANCH>` — Process files that were changed in a given Git branch
* `-c`, `--commit <COMMIT>` — Process files that were changed in a given Git commit
* `--config <PATH>` — Path to application configuration containing Rhai quality gates
* `-d`, `--dry-run` [alias: `what-if`] — Run link without making changes to target file(s). Will print a diff of changes
* `-i`, `--ignore <REGEX>` — Regex pattern applied to absolute paths of files that determines whether they should be included in processing

   Only applies to path values that point to a directory

   Patterns that contain whitespace or special characters should be enclosed in quotes for most terminals

   Example: --ignore "[/]valid.json$"
* `-m`, `--merge-request` — Processes files that were changed in a given merge request (Gitlab) or pull request (GitHub)
* `-s`, `--standard <STANDARD>` — Metadata standard to validate against

  Default value: `rads`
* `-v`, `--verbose` — Increase logging verbosity
* `-q`, `--quiet` — Decrease logging verbosity



## `acorn-cli mcp`

Discover and invoke allowlisted tools on configured MCP servers

    List configured tools currently advertised by a server
    $> acorn mcp --config .acorn.yml list research-tools

    Call one configured tool with JSON-object arguments
    $> acorn mcp --config .acorn.yml call research-tools resolve_identifier --arguments '{"identifier":"https://doi.org/10.1000/example"}'

**Usage:** `acorn-cli mcp [OPTIONS] <COMMAND>`

###### **Subcommands:**

* `call` — Call one configured and currently advertised MCP tool
* `list` — List configured tools currently advertised by one MCP server

###### **Options:**

* `--config <PATH>` — Explicit application configuration; otherwise use project discovery



## `acorn-cli mcp call`

Call one configured and currently advertised MCP tool

**Usage:** `acorn-cli mcp call [OPTIONS] <SERVER> <TOOL>`

###### **Arguments:**

* `<SERVER>` — Configured MCP server alias
* `<TOOL>` — Allowlisted MCP tool name

###### **Options:**

* `--allow-mutation` — Permit tools configured with mutation, destructive, or filesystem-write effects
* `--arguments <JSON>` — JSON object supplied as MCP tool arguments

  Default value: `{}`



## `acorn-cli mcp list`

List configured tools currently advertised by one MCP server

**Usage:** `acorn-cli mcp list <SERVER>`

###### **Arguments:**

* `<SERVER>` — Configured MCP server alias



## `acorn-cli report`

Generate bounded artifacts and publish immutable GitLab packages

    $> acorn report --through 2026-10-01T00:00:00Z --commit "$CI_COMMIT_SHA"

**Usage:** `acorn-cli report [OPTIONS]`

###### **Options:**

* `--prepared <DIRECTORY>` — Review or publish retained request.json and report.pdf bytes without regenerating the PDF
* `--reviewed-digest <SHA256>` — Exact digest returned by the prepared report dry run; required before publication
* `-c`, `--config <PATH>` — Application configuration containing PowerAutomate project mappings
* `--commit <SHA>` — Exact merged default-branch commit used as report input
* `--combine` — Write one local PDF containing the title, selected projects, and final legend
* `--from <DATE|DDMMM|MMM|TIMESTAMP>` — Inclusive lower bound: YYYY-MM-DD, DDMMM, MMM, or RFC 3339 timestamp with an offset
* `--format <FORMATS>` — Generate PDF, PowerPoint, or both; repeat or separate values with commas

  Default value: `pdf`

  Possible values:
  - `pdf`:
    PDF report and its existing publication flow
  - `powerpoint`:
    Local PowerPoint presentation

* `--full-timestamp` — Show the full date and time in report PDFs instead of month and day
* `--through <DATE|DDMMM|MMM|TIMESTAMP>` — Exclusive upper bound; MMM includes its final day. Defaults to the end of --from MMM
* `--root <PATH>` — Repository checkout root containing configured project paths

  Default value: `.`
* `-o`, `--output <PATH>` — Directory for generated reports and failure diagnostics

  Default value: `.acorn/reports`
* `--project <ID>` — Restrict reporting to selected configured project identifiers
* `--reference <PATH>` — PowerPoint reference template, relative to each selected project index
* `--pipeline-id <ID>` — GitLab pipeline identifier recorded in the manifest
* `--job-id <ID>` — GitLab job identifier recorded in the manifest
* `--chrome-path <PATH>` — Path to Chromium executable used for PDF rendering
* `--dry-run` [alias: `what-if`] — Generate local artifacts and manifests without GitLab publication or callbacks
* `-v`, `--verbose` — Increase logging verbosity
* `-q`, `--quiet` — Decrease logging verbosity



## `acorn-cli say`

Show Oakley saying the supplied text.

    $> acorn say
    $> acorn say "Plant an ACORN and grow your science"
    $> acorn say "A longer message" --wrap 20

**Usage:** `acorn-cli say [OPTIONS] [TEXT]`

###### **Arguments:**

* `<TEXT>` — Text to display in Oakley's speech bubble

  Default value: `Hello there! I'm Oakley!`

###### **Options:**

* `--wrap <COLUMNS>` — Maximum text width before wrapping to a new line

  Default value: `40`



## `acorn-cli swhid`

Calculate or verify a Software Hash Identifier (SWHID)

    Hash a local file or directory
    $> acorn swhid ./src

    Calculate the current Git revision
    $> acorn swhid . --kind revision --reference HEAD

    Verify a local object
    $> acorn swhid ./src --verify swh:1:dir:0123456789abcdef0123456789abcdef01234567

**Usage:** `acorn-cli swhid [OPTIONS] [PATH]`

###### **Arguments:**

* `<PATH>` — Local file, directory, or Git repository

  Default value: `.`

###### **Options:**

* `--kind <KIND>` — Object source to calculate

  Default value: `auto`

  Possible values:
  - `auto`:
    Infer a local file or directory
  - `content`:
    Local file content
  - `directory`:
    Local directory traversal
  - `git-blob`:
    Git blob selected by REFERENCE
  - `git-tree`:
    Git tree selected by REFERENCE
  - `revision`:
    Git commit selected by REFERENCE
  - `release`:
    Annotated Git tag named by REFERENCE
  - `snapshot`:
    Local Git branches and tags

* `-r`, `--reference <REFERENCE>` — Git revision expression or annotated tag name
* `--verify <SWHID>` — Verify the calculated core object against this SWHID
* `--raw` — Print only the calculated identifier



## `acorn-cli skill`

Print the embedded ACORN skill path and copy agent instructions to clipboard

    $> acorn skill

**Usage:** `acorn-cli skill`



## `acorn-cli serve`

Start a server (assistant, bot, MCP, etc.)

    Start the assistant service for Oakley, with Ollama on this computer
    $> acorn serve assistant

    Start a GitLab bot server
    $> acorn serve bot <project-id>

    Start an MCP server
    $> acorn serve mcp

**Usage:** `acorn-cli serve [COMMAND]`

###### **Subcommands:**

* `assistant` — Assistant service for Oakley
* `bot` — Webhook/API bot server that polls GitLab for merge request note events
* `grpc` — Authenticated Protobuf/gRPC server
* `mcp` — Model context protocol (MCP) server
* `rpc` — Authenticated JSON-RPC HTTP server



## `acorn-cli serve assistant`

Assistant service for Oakley

Answers through any provider with an OpenAI-compatible Chat Completions API, or through Claude, Codex, GitHub Copilot or
OpenCode installed on this computer. By default, it uses the llama3.1:8b model in Ollama and serves the published ACORN web app and ACORN Desktop.

Settings come from the `assistant` section of the ACORN configuration, and each flag replaces the matching setting.
A configuration that is only found in the current folder must be named before it may choose a program, a secret or a remote provider.
Without `--access-file` or an `access` setting, the service creates a private access bearer and reuses it on later starts.
On a terminal, it shows what to enter in Oakley's settings. Otherwise it writes a JSON line that reports the bound address.

    Use the default model in Ollama
    $> acorn serve assistant

    Use the assistant section of a configuration file
    $> acorn serve assistant .acorn.jsonc

    Use Claude or Codex, which each need an extra npm package
    $> acorn serve assistant --agent claude
    $> acorn serve assistant --agent codex

    Use GitHub Copilot
    $> acorn serve assistant --agent copilot

    Use OpenCode with a chosen model
    $> acorn serve assistant --agent opencode --model anthropic/claude-sonnet-5-6

    Use LM Studio on this computer
    $> acorn serve assistant --base-url http://127.0.0.1:1234/v1 --model qwen3-8b

    Use a hosted provider, with its key in a private file
    $> acorn serve assistant --base-url https://models.example.org/v1 --model example-model --provider-key-file ~/.config/acorn/assistant-provider.key

    Serve a page from another address
    $> acorn serve assistant --origin http://localhost:8080

    Try Oakley without a model
    $> acorn serve assistant --provider fixture

**Usage:** `acorn-cli serve assistant [OPTIONS] [CONFIG]`

###### **Arguments:**

* `<CONFIG>` — Configuration file with an `assistant` section. Without it, ACORN looks in the current folder, then uses acornd's configuration

###### **Options:**

* `--access-file <PATH>` — File holding the access bearer that Oakley's settings ask for
* `--agent <AGENT>` — Answer through an agent installed on this computer, with its tools turned off: claude, codex, copilot or opencode
* `--base-url <URL>` — Base URL of an OpenAI-compatible provider: HTTPS, or HTTP on this computer [default: http://127.0.0.1:11434/v1, Ollama]
* `--bind <ADDRESS>` — Address to listen on [default: 127.0.0.1:8787]
* `--executable <PATH>` — Path or command name of the agent's ACP program [default: claude-agent-acp, codex-acp, copilot or opencode]
* `--model <MODEL>` — Model name sent to the provider or agent; required with --base-url [default: llama3.1:8b, or the agent's own choice]
* `--origin <ORIGIN>` — Exact browser origin allowed to call the service; repeat for more [default: https://acorn.ornl.gov, the published web app]
* `--print-access` — Print the access bearer first when standard output is not a terminal. A terminal always shows it
* `--privacy-notice <TEXT>` — Replace the notice that Oakley shows before asking for consent. The default says where messages go, which is usually enough
* `--profile <NAME>` — Assistant that apps other than Oakley can open: general, research or a configured one; repeat for more [default: the configured ones]
* `--provider <PROVIDER>` — Model provider: openai-compatible, acp for an installed agent, or fixture for fixed test replies [default: openai-compatible with --base-url, acp with --agent, or the configured one]
* `--provider-key-file <PATH>` — File holding the provider key



## `acorn-cli serve bot`

Webhook/API bot server that polls GitLab for merge request note events

**Usage:** `acorn-cli serve bot [OPTIONS] <PROJECT_ID>`

###### **Arguments:**

* `<PROJECT_ID>` — GitLab project identifier to poll for note events

###### **Options:**

* `-b`, `--bind <ADDRESS>` — Address and port for the bot HTTP server to bind to
* `-p`, `--port <PORT>` — Port for the bot HTTP server to bind to
* `--after <TIMESTAMP>` — Initial ISO 8601 timestamp to start polling from
* `--poll-interval <SECONDS>` — Polling interval in seconds

  Default value: `10`
* `-R`, `--runtime <RUNTIME>` — Container runtime (docker, podman, apptainer)
* `--event-source <EVENT_SOURCE>` — Event delivery source

  Default value: `poll`

  Possible values:
  - `poll`:
    Poll GitLab's Events API
  - `webhook`:
    Receive authenticated GitLab webhooks
  - `hybrid`:
    Receive webhooks and retain polling as best-effort reconciliation

* `--public-url <URL>` — Externally reachable HTTPS base URL for webhook delivery
* `--register-webhook` — Register the project webhook before starting
* `--config <PATH>` — Application configuration containing deployment-owned workflow policy
* `-d`, `--detach` — Run as detached container/service instead of foreground/in-process
* `--host <URI|ALIAS>` — SSH URI or alias of the remote host (e.g. ssh://user@host, my-alias).

   The local client and SSH configuration are used. Published ports and volumes belong to the remote host.
* `--context <NAME>` — Docker context / Podman connection name (from `docker context ls` / `podman system connection ls`)



## `acorn-cli serve grpc`

Authenticated Protobuf/gRPC server

**Usage:** `acorn-cli serve grpc [OPTIONS]`

###### **Options:**

* `--allow-mutation` — Enable registered mutating operations
* `--bind <ADDRESS>` — Address for the authenticated gRPC endpoint

  Default value: `127.0.0.1:50051`
* `--host <URI|ALIAS>` — SSH URI or alias of the remote host (e.g. ssh://user@host, my-alias).

   The local client and SSH configuration are used. Published ports and volumes belong to the remote host.
* `--context <NAME>` — Docker context / Podman connection name (from `docker context ls` / `podman system connection ls`)
* `-d`, `--detach` — Run as detached container/service instead of foreground/in-process
* `-R`, `--runtime <RUNTIME>` — Container runtime for detached execution
* `--tls-cert <PATH>` — PEM-encoded TLS certificate chain
* `--tls-key <PATH>` — PEM-encoded TLS private key



## `acorn-cli serve mcp`

Model context protocol (MCP) server

**Usage:** `acorn-cli serve mcp [OPTIONS]`

###### **Options:**

* `--allow-mutation` — Enable persistent mutating tools
* `--host <URI|ALIAS>` — SSH URI or alias of the remote host (e.g. ssh://user@host, my-alias).

   The local client and SSH configuration are used. Published ports and volumes belong to the remote host.
* `--context <NAME>` — Docker context / Podman connection name (from `docker context ls` / `podman system connection ls`)
* `-d`, `--detach` — Run as detached container/service instead of foreground/in-process
* `-R`, `--runtime <RUNTIME>` — Container runtime for detached execution



## `acorn-cli serve rpc`

Authenticated JSON-RPC HTTP server

**Usage:** `acorn-cli serve rpc [OPTIONS]`

###### **Options:**

* `--allow-mutation` — Enable registered mutating operations
* `--bind <ADDRESS>` — Address for the authenticated JSON-RPC HTTP endpoint

  Default value: `127.0.0.1:8001`
* `--host <URI|ALIAS>` — SSH URI or alias of the remote host (e.g. ssh://user@host, my-alias).

   The local client and SSH configuration are used. Published ports and volumes belong to the remote host.
* `--context <NAME>` — Docker context / Podman connection name (from `docker context ls` / `podman system connection ls`)
* `-d`, `--detach` — Run as detached container/service instead of foreground/in-process
* `-R`, `--runtime <RUNTIME>` — Container runtime for detached execution



## `acorn-cli sync`

Synchronize local inference configuration from ACORN model entries

    Synchronize configurations for installed applications
    $> acorn sync

    Include OpenCode configuration
    $> acorn sync --opencode

    Include llama-swap configuration
    $> acorn sync --llama-swap

    Include VS Code configuration
    $> acorn sync --vscode

    Include Goose CLI configuration
    $> acorn sync --goose

    Preview changes without writing files
    $> acorn sync --dry-run

**Usage:** `acorn-cli sync [OPTIONS]`

###### **Options:**

* `-c`, `--config <PATH>` — Path to ACORN configuration file (JSON, JSONC, or YAML)
* `--model-file <URI_OR_PATH>` — URI or local path to a model list file

   Accepts a plain-text list of repository IDs or a JSON/YAML list of IDs or model details
* `--force` — Bypass command detection for explicitly included targets
* `--assume-models` — Assume configured models exist without checking directories or GGUF files
* `--no-fallback` — Disable resolution through previously downloaded GGUF fallback repositories
* `--opencode` — Include OpenCode configuration synchronization
* `--llama-swap` — Include llama-swap configuration synchronization
* `--vscode` — Include VS Code custom endpoint configuration synchronization
* `--goose` — Include Goose CLI configuration synchronization
* `--mcp` — Configure the ACORN MCP server in selected compatible clients
* `--models-dir <PATH>` — Default directory where downloaded model weights live (overrides config)
* `--opencode-config <PATH>` — Path to OpenCode configuration file (overrides config)
* `--llama-swap-config <PATH>` — Path to llama-swap configuration file (overrides config)
* `--vscode-config <PATH>` — Path to VS Code `chatLanguageModels.json` (overrides config)
* `--vscode-mcp-config <PATH>` — Path to VS Code workspace `mcp.json` (overrides default)
* `--goose-config <PATH>` — Path to Goose CLI `config.yaml` (overrides config)
* `--dry-run` [alias: `what-if`] — Preview changes without writing any files
* `--no-color` — Disable color in dry-run output
* `--prune` — Remove stale managed models from target configurations
* `-v`, `--verbose` — Increase logging verbosity
* `-q`, `--quiet` — Decrease logging verbosity



## `acorn-cli tui`

Launch the interactive terminal user interface (TUI)

    $> acorn tui

**Usage:** `acorn-cli tui`



## `acorn-cli exec`

Execute constrained Rhai extensions

    Evaluate a script against an input file
    $> acorn exec check ./script.rhai ./input.json

    Perform an evaluation-free static check
    $> acorn exec check-safe ./script.rhai

ABI version: `// @acorn-exec-v0.2.0`

Hook evaluations contain `hook`, `path`, `index`, `input`, and `proposed`; scripts return a map containing a `findings` array.
Hook source is limited to 512 KiB; evaluation is bounded and does not permit dynamic evaluation or imports.

`automation` runs trusted local scripts with filesystem and process access. It is separate from manifest-authorized workflow hooks.

**Usage:** `acorn-cli exec [COMMAND]`

###### **Subcommands:**

* `automation` — Run a trusted local Rhai automation script
* `check` — Evaluate a script against supplied input and render findings
* `check-safe` — Check Rhai source without evaluating it
* `hook` — Validate or evaluate a manifest-authorized workflow hook
* `manifest` — Validate executable-hook deployment manifests



## `acorn-cli exec automation`

Run a trusted local Rhai automation script

**Usage:** `acorn-cli exec automation [OPTIONS] <SCRIPT> [ARGUMENT]...`

###### **Arguments:**

* `<SCRIPT>` — Trusted local Rhai automation script
* `<ARGUMENT>` — Arguments passed to the script

###### **Options:**

* `-v`, `--verbose` — Increase logging verbosity
* `-q`, `--quiet` — Decrease logging verbosity



## `acorn-cli exec check`

Evaluate a script against supplied input and render findings

**Usage:** `acorn-cli exec check [OPTIONS] <SCRIPT> <INPUT>`

###### **Arguments:**

* `<SCRIPT>` — Rhai script path
* `<INPUT>` — Input file to evaluate against

###### **Options:**

* `-v`, `--verbose` — Increase logging verbosity
* `-q`, `--quiet` — Decrease logging verbosity



## `acorn-cli exec check-safe`

Check Rhai source without evaluating it

**Usage:** `acorn-cli exec check-safe [OPTIONS] <SCRIPT>`

###### **Arguments:**

* `<SCRIPT>` — Rhai script path

###### **Options:**

* `--format <FORMAT>` — Output format (json or markdown)
* `-v`, `--verbose` — Increase logging verbosity
* `-q`, `--quiet` — Decrease logging verbosity



## `acorn-cli exec hook`

Validate or evaluate a manifest-authorized workflow hook

**Usage:** `acorn-cli exec hook [COMMAND]`

###### **Subcommands:**

* `apply` — Apply exact retained hook proposals after explicit review
* `check` — Evaluate one hook without applying its proposals
* `review` — Inspect capabilities, or evaluate against an exact prior inspection



## `acorn-cli exec hook apply`

Apply exact retained hook proposals after explicit review

**Usage:** `acorn-cli exec hook apply [OPTIONS] --review <REVIEW>`

###### **Options:**

* `--review <REVIEW>` — JSON returned by consented hook evaluation
* `--yes` — Authorize the exact reviewed writes



## `acorn-cli exec hook check`

Evaluate one hook without applying its proposals

**Usage:** `acorn-cli exec hook check [OPTIONS] --manifest <MANIFEST> --hook <HOOK> --input <FILE> <SCRIPT>`

###### **Arguments:**

* `<SCRIPT>` — Rhai script path

###### **Options:**

* `--manifest <MANIFEST>` — Deployment manifest name or explicit manifest path
* `--hook <HOOK>` — Workflow hook to evaluate
* `--input <FILE>` — Input file to evaluate against
* `-v`, `--verbose` — Increase logging verbosity
* `-q`, `--quiet` — Decrease logging verbosity



## `acorn-cli exec hook review`

Inspect capabilities, or evaluate against an exact prior inspection

**Usage:** `acorn-cli exec hook review [OPTIONS] --script <SCRIPT> --manifest <MANIFEST> --input <INPUT> --root <ROOT> --hook <HOOK>`

###### **Options:**

* `--script <SCRIPT>` — Selected source script
* `--manifest <MANIFEST>` — Selected manifest
* `--input <INPUT>` — Selected input beneath root
* `--root <ROOT>` — Allowed common filesystem root
* `--hook <HOOK>` — Authorized workflow hook
* `--expected <EXPECTED>` — Exact prior inspection; supplying it authorizes evaluation, never writes
* `--network` — Permit only the manifest's declared HTTPS reads during evaluation



## `acorn-cli exec manifest`

Validate executable-hook deployment manifests

**Usage:** `acorn-cli exec manifest [COMMAND]`

###### **Subcommands:**

* `check` — Parse and validate a script manifest



## `acorn-cli exec manifest check`

Parse and validate a script manifest

**Usage:** `acorn-cli exec manifest check [OPTIONS] <MANIFEST>`

###### **Arguments:**

* `<MANIFEST>` — Script manifest path

###### **Options:**

* `-v`, `--verbose` — Increase logging verbosity
* `-q`, `--quiet` — Decrease logging verbosity



<hr/>

<small><i>
    This document was generated automatically by
    <a href="https://crates.io/crates/clap-markdown"><code>clap-markdown</code></a>.
</i></small>
