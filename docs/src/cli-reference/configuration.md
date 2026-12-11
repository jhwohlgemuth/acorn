# Configuration

## Flat file
Application Configuration for Research Enablement (ACRE) is the versioned configuration standard used by ACORN and reusable by other applications such as Xylem. ACRE files may use JSON, JSONC (JSON with Comments), YAML, RON, or [TOML](../concepts/toml.md).

The current schema version is `2.0.0`. New files should declare it with the `schemaVersion` property. Files that omit the property are interpreted as version `2.0.0`. Other explicit versions, including a `v` prefix, are rejected. There is no backwards compatibility: version `1.0.0` documents are rejected.

Attribute names are `snake_case` in every format — JSON, JSONC, YAML, RON, and TOML — so one document shape is valid everywhere. Pre-existing camelCase attributes such as `schemaVersion` keep their current spelling. RON uses string-keyed maps and string enum values; `()` represents an explicit null.

The optional `auth` attribute uses the frozen `tenantId`, `clientId`, `defaultResource`, `sitePath`, `libraryPath`, and `itemPath` field names in every format. Named profiles retain declaration order across JSON, JSONC, YAML, and RON, so the first profile is the default for future auth commands. Auth configuration is non-secret: place no password, client secret, access token, refresh token, or device code in ACRE. See the [synthetic SharePoint example](commands/sharepoint-intake.md#acre-configuration-contract) for profile and source fields. The schema and source matching are available now; CLI auth commands and profile resolution are implemented separately.

### Example
`.acorn.json` file
```json
{
    "schemaVersion": "2.0.0",
    "buckets": [
        {
            "name": "bessd",
            "source": {
                "provider": "gitlab",
                "id": 17603,
                "uri": "https://code.ornl.gov/research-enablement/buckets/bessd"
            }
        }
    ],
    "models": [
        {
            "name": "qwen-0.5b",
            "source": {
                "provider": "huggingface",
                "location": "https://huggingface.co/Qwen/Qwen2.5-0.5B-Instruct-GGUF"
            },
            "quantization": [
                "Q4_K_M"
            ],
            "gpuMemory": "4GB"
        }
    ],
    "runners": [
        {
            "name": "oklahoma-runner",
            "description": "Oklahoma Docker Runner",
            "repository": {
                "provider": "gitlab",
                "id": 24758,
                "uri": "https://code.ornl.gov/research-enablement"
            },
            "type": "group",
            "executor": "docker",
            "gpuEnabled": false,
            "tags": ["docker", "oklahoma"],
            "runUntagged": false,
            "host": "code.ornl.gov",
            "target": {
                "host": "oklahoma"
            },
            "dockerImage": "gitlab/gitlab-runner:latest"
        }
    ]
}
```

The runner example includes every user-configurable runner field. The top-level runner `host` is the GitLab domain override, while `target.host` is an SSH URI or alias for the machine running Docker. The shorter `"target": "oklahoma"` form is equivalent to `"target": {"host": "oklahoma"}`. Bare aliases use the local SSH client configuration and are normalized to `ssh://oklahoma`. Omit `target` to run the container locally.

Set `GITLAB_TOKEN`, `PRIVATE_TOKEN`, or `CI_JOB_TOKEN`, then create every configured runner with:

```sh
acorn create runner
```

Runner containers always start detached. Command-line `--host` or `--context` overrides `target.host` for every runner in that invocation.

For a shell runner, set `"executor": "shell"` and omit the container target:

```json
{
    "schemaVersion": "2.0.0",
    "runners": [
        {
            "description": "Windows shell runner",
            "repository": {
                "provider": "gitlab",
                "id": 12345,
                "uri": "https://code.ornl.gov/research-enablement"
            },
            "type": "group",
            "executor": "shell",
            "tags": ["windows-x86_64"],
            "host": "code.ornl.gov"
        }
    ]
}
```

Run `acorn create runner` on the intended shell host with GitLab Runner installed and a running service. The registration process must write the same `config.toml` that the service reads. GitLab Runner supports `CONFIG_FILE` to select that path; ACORN's `--config` selects the ACRE file instead. Shell jobs run locally on the host under the runner service account. See [GitLab Runner commands](https://docs.gitlab.com/runner/commands/) and the [shell executor](https://docs.gitlab.com/runner/executors/shell/).

`.acorn.jsonc` file
```jsonc
{
    // ACORN bucket configuration
    "buckets": [
        {
            "name": "bessd",
            "source": {
                "provider": "gitlab",
                "id": 17603,
                "uri": "https://code.ornl.gov/research-enablement/buckets/bessd"
            }
        },
    ]
}
```

> [!TIP]
> `.jsonc` files permit `//` line comments, `/* block */` comments, and trailing commas. All other syntax follows standard JSON rules. Rename a `.json` file to `.jsonc` if you need comments.
> [!TIP]
> ACORN looks for `.acorn.json`, `.acorn.jsonc`, `.acorn.yaml`, `.acorn.yml`, `.acorn.ron`, then `.acorn.toml` in the current working directory. You can also specify a different configuration file using the `--config <FILE>` flag when running ACORN commands.

Validate canonical filenames directly; ACORN detects ACRE from the exact filename:

```sh
acorn check .acorn.json
```

For custom filenames or standard input, select the standard explicitly:

```sh
acorn check settings.jsonc --standard acre
cat settings.yaml | acorn check --paste --format yaml --standard acre
```

Export the JSON Schema with `acorn export --schema --standard acre`.

### Netrc for remote BagIt archives

Native `acorn download` can read a netrc file for HTTPS BagIt archive URLs. This is an explicit operation choice; omit both flags to download anonymously. Use fake credentials when trying the syntax:

```text
machine data.example.org login example-user password example-password
```

Save that line as a protected file, then run either `acorn download https://data.example.org/bag.zip --netrc-file /private/path/credentials` or `acorn download https://data.example.org/bag.zip --netrc`. The flags conflict. `--netrc` selects `.netrc` in your home directory, with `_netrc` as a Windows fallback only when `.netrc` is absent. `--netrc-file` reads exactly the named path. On Unix, set permissions to owner-only (for example, `chmod 600 /private/path/credentials`); on Windows, restrict access with an appropriate file ACL. ACORN checks that the selected file is regular, bounded, readable, and syntactically valid before starting a transfer. Offline mode and unsupported sources fail before the credential file is opened.

Netrc applies to top-level HTTPS archive URLs, including `--archive-format` when a URL lacks a recognizable extension. Every selected source must be an eligible archive. Local paths, HTTP URLs, repository buckets, model downloads, and tool downloads reject these flags. Netrc uses HTTP Basic for the exact `machine` hostname; it does not use a `default` entry, hostname suffixes, or current-directory/environment file discovery. The parser accepts comments, quoted values, escapes, and `machine`/`login`/`password` records; it skips `macdef` bodies and rejects duplicate machines or incomplete records. Password text remains in the file and is neither written to ACRE nor printed in diagnostics.

Explicit request authentication and provider credentials take precedence. The CLI authorizes only each initial archive origin for netrc credentials. Redirects to other origins cannot carry those credentials, and HTTP downgrades never receive them. This release does not authenticate repository enumeration, Hugging Face or GitLab provider requests, link checking, OAuth, proxies, FTP, cookies, or browser/WASM downloads. Earthdata cookie and redirect workflows have not been validated; use of a netrc file alone does not establish Earthdata compatibility.

#### Supported platforms

| Platform | Architectures | `--netrc` home file | File protection check |
| --- | --- | --- | --- |
| Linux | x86_64, ARM64 | `$HOME/.netrc` | Requires owner-only permissions, such as `600` |
| macOS | ARM64 | `$HOME/.netrc` | Requires owner-only permissions, such as `600` |
| Windows | x86_64 | `%USERPROFILE%\.netrc`, then `%USERPROFILE%\_netrc` only when `.netrc` is absent | None; restrict access with a file ACL |

Each platform is validated with synthetic credential files and local HTTPS fixtures. No live authenticated service is part of this validation.

### Bucket sources

Repository-backed buckets accept a bare path or HTTPS URL when no label is needed:

```json
{
    "buckets": [
        "./science",
        "https://github.com/example/research-activities",
        "https://gitlab.example/research/science"
    ]
}
```

Use a `source` string to add a name or description:

```yaml
buckets:
  - name: science
    description: Reviewed science activities
    source: https://gitlab.example/research/science
```

Provider-specific fields use the detailed `source` form. The legacy `repository` and `codeRepository` keys remain accepted as input aliases:

```json
{
    "buckets": [{
        "name": "science",
        "source": {
            "provider": "gitlab",
            "id": 42,
            "location": "https://gitlab.example/research/science"
        }
    }]
}
```

Do not specify more than one of `source`, `repository`, and `codeRepository` on the same bucket. Concise remote sources must be credential-free HTTPS URLs; use local paths or `file:` URIs for local buckets.

### MCP clients

The optional `mcp` map configures outbound MCP servers by stable alias. Every server requires a tagged transport and a non-empty tool allowlist:

```yaml
mcp:
  research-tools:
    transport:
      type: child-process
      command: research-mcp
      args: [serve, --stdio]
      environment:
        RESEARCH_TOKEN: RESEARCH_MCP_TOKEN
    allowed:
      resolve_identifier:
        effects: [network-read]
        max_output: 256KB
        timeout: 20
```

Child-process `environment` values and Streamable HTTP `bearer_token_env` values are environment-variable names, not credentials. Streamable HTTP requires HTTPS except on `localhost` or a loopback IP address:

```yaml
mcp:
  institutional-tools:
    transport:
      type: streamable-http
      url: https://mcp.example.org/service
      bearer_token_env: INSTITUTIONAL_MCP_TOKEN
    allowed:
      lookup_record:
        effects: [network-read]
```

Supported effects are `credentials`, `destructive`, `filesystem-read`, `filesystem-write`, `inference`, `mutation`, `network-read`, and `process`. Duplicate effects and zero time or output limits are rejected. Omitted tool limits default to 30 seconds and 1 MiB. See [`acorn mcp`](commands/mcp.md) for runtime policy and examples.

## .env file and Environment Variables
The ACORN CLI tool can also be configured using `.env` files and/or environment variables.

Enrichment providers use optional API tokens and host overrides. See [Metadata enrichment](../concepts/enrichment.md#providers) for the complete provider-by-provider table and defaults.

### Example
`.env` file
```env
ACORN_LOG_LEVEL=info
READABILITY_METRIC=ari
MAX_ALLOWED_ARI=12
```

`ACORN_CITATION_FORMAT` selects the DOI citation family used by `acorn gather --raw --resolve` when `--citation-format` is not provided. Accepted case-insensitive values are `apa`, `chicago`, `harvard`, `ieee`, `mla`, and `vancouver`; IEEE is the default. The precedence is CLI option, environment variable, then IEEE. An unsupported environment value emits a warning and falls back to IEEE.

```powershell
$env:ACORN_CITATION_FORMAT = "apa"
acorn gather report.pdf --raw --resolve
```
