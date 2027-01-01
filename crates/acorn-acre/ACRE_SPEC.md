# Application Configuration for Research Enablement (ACRE)

ACRE is ACORN's versioned configuration format for research-enablement applications. It describes reusable application inputs such as research-activity buckets, model sources, synchronization targets, service endpoints, runners, deployment policy, and constrained script hooks. ACRE configures the application; it does not contain Research Activity Data (RAD).

This document describes ACRE schema version `2.0.0`. The generated JSON Schema is the machine-readable authority for accepted types, unions, enum values, and validation constraints:

```sh
acorn export --schema --standard acre
```

## Files and discovery

ACRE supports JSON, JSON with Comments (JSONC), YAML, and RON. ACORN discovers the first canonical file in the current directory in this order:

1. `.acorn.json`
2. `.acorn.jsonc`
3. `.acorn.yaml`
4. `.acorn.yml`
5. `.acorn.ron`

Use `--config <FILE>` with commands that consume a non-canonical filename. JSONC permits line comments, block comments, and trailing commas. RON uses string-keyed maps with the same field names and string enum values as JSON; it permits comments and trailing commas, and `()` represents an explicit null. Named Rust structs and enum constructors are outside this ACRE representation. Property names are case-sensitive.

An ACRE document is a single object. Every top-level attribute is optional, and omitted attributes have no effect. New files should set `schemaVersion` explicitly; an omitted version resolves to `2.0.0`. Unknown top-level attributes and unsupported explicit schema versions are rejected.

## Example

```json
{
  "schemaVersion": "2.0.0",
  "buckets": [
    {
      "name": "science",
      "description": "Reviewed research activities",
      "codeRepository": {
        "provider": "gitlab",
        "id": 42,
        "location": "https://gitlab.example/research/science"
      }
    }
  ],
  "models": [
    "Qwen/Qwen2.5-0.5B-Instruct-GGUF"
  ],
  "config": {
    "opencode": {
      "path": "./opencode.jsonc"
    }
  },
  "whitelist": {
    "buckets": ["science"],
    "models": ["Qwen/Qwen2.5-0.5B-Instruct-GGUF"]
  }
}
```

Validate, preview formatting, and export the exact schema with:

```sh
acorn check .acorn.json
acorn format .acorn.json --standard acre --dry-run
acorn export --schema --standard acre
```

Use `--standard acre` with `acorn check` when the input has a non-canonical filename or comes from standard input.

Equivalent RON can be authored as a map:

```ron
{
  "schemaVersion": "2.0.0",
  "models": ["acme/example"],
}
```

Save this as `.acorn.ron` or select a custom `.ron` file explicitly. For piped input, use `acorn check --format ron --standard acre`. RON syntax errors report a source position; typed ACRE errors report field paths. `acorn format .acorn.ron --standard acre --dry-run` previews canonical output. A write removes comments and source layout, sorts map keys except ordered `auth.profiles`, uses two-space indentation and LF, and ends with a newline. Omitted fields stay omitted. JSONC and YAML retain their existing comment-preserving formatting behavior. RON is ACRE-only: RAD, crosswalks, schema export, and check reports do not gain RON output.

## Folder-to-bucket association

These are ACRE 2.0.0 attributes accepted by the current validator.

This configuration demonstrates a folder belonging to a local bucket and a standalone folder. Neither declaration triggers copying.

```json
{
  "schemaVersion": "2.0.0",
  "members": ["administrator@example.org"],
  "buckets": [
    { "name": "research", "description": "Research activities", "source": "file:///C:/research/" }
  ],
  "folders": [
    { "id": "acorn", "bucket": "research", "path": "file:///C:/research/acorn/index.json" },
    { "id": "independent-study", "path": "file:///C:/independent-study/index.json" }
  ]
}
```

Folders that specify only an ID may use a string instead of `{ "id": "..." }`.
Their index path resolves beneath `options.folders.root` when set. For local folders, Acorn selects the first existing `index.json`, `index.jsonc`, `index.yaml`, `index.yml`, `index.md`, `index.markdown`, or `index.zonf`, in that order. If none exists, and for GitLab destinations, the default remains `<id>/index.json`.

This JSON is also valid JSONC. Equivalent YAML:

```yaml
schemaVersion: "2.0.0"
members: [administrator@example.org]
buckets:
  - name: research
    description: Research activities
    source: file:///C:/research/
folders:
  - id: acorn
    bucket: research
    path: file:///C:/research/acorn/index.json
  - id: independent-study
    path: file:///C:/independent-study/index.json
```

Both folders use absolute URIs because neither a folder root nor a GitLab fallback is configured; the bucket reference supplies no implicit root. The standalone activity is accessed in place, with its parent directory as the associated-file base. Importing the research bucket into a different destination is a separate explicit operation and does not redirect registered folders. Bucket membership and copying are separate concerns.

Discovery within a bucket grants no intake access. Global and folder members govern authorization. Standalone local JSONL intake stages a durable proposal and requires explicit human application before canonical writes; it does not infer GitLab review support from filesystem location.


### Index references for concise buckets

A folder may use a zero-based integer `bucket` reference instead of a string ID. This works for both concise and detailed bucket entries. String `"0"` is an ID, while integer `0` selects the first declared bucket. Resolve indexes before filtering or discovery. Reject negative, fractional, out-of-range, and boolean references. Index references and bucket array order must survive formatting and cross-format serialization unchanged; zero must not be omitted as empty.

JSON:

```json
{
  "schemaVersion": "2.0.0",
  "members": ["administrator@example.org"],
  "buckets": ["file:///C:/research/", "file:///C:/archive/"],
  "folders": [
    { "id": "acorn", "bucket": 0, "path": "file:///C:/research/acorn/index.json" },
    { "id": "history", "bucket": 1, "path": "file:///C:/archive/history/index.json" }
  ]
}
```

JSONC:

```jsonc
{
  "schemaVersion": "2.0.0",
  "members": ["administrator@example.org"],
  // Order matters for integer references.
  "buckets": ["file:///C:/research/", "file:///C:/archive/"],
  "folders": [
    { "id": "acorn", "bucket": 0, "path": "file:///C:/research/acorn/index.json" },
    { "id": "history", "bucket": 1, "path": "file:///C:/archive/history/index.json" }
  ]
}
```

YAML:

```yaml
schemaVersion: "2.0.0"
members: [administrator@example.org]
buckets:
  - file:///C:/research/
  - file:///C:/archive/
folders:
  - id: acorn
    bucket: 0
    path: file:///C:/research/acorn/index.json
  - id: history
    bucket: 1
    path: file:///C:/archive/history/index.json
```

Prefer names in long-lived configurations: reordering buckets changes index associations for new work. Persist the resolved bucket identity and destination at admission so retries retain their original routing. Index association does not supply a path root, trigger copying, or grant access.

## Attribute casing across ACRE formats

Attribute names are `snake_case` in every format: JSON, JSONC, and YAML serialize the same spelling. Rust fields are already snake_case, so no per-format adapter is needed to rename keys. Pre-existing camelCase attributes such as `schemaVersion`, `scriptManifest`, and the `options.powerAutomate` entry name are grandfathered and keep their current spelling; new attributes must not introduce camelCase. Values are never case-converted — environment-variable names, folder identifiers, aliases, paths, and user-defined keys inside `variables.custom` are preserved verbatim.

## Top-level attributes

| Attribute | Type | Description |
| --- | --- | --- |
| `schemaVersion` | string | ACRE schema version. The only supported explicit value is `2.0.0`; omission also resolves to `2.0.0`. |
| `assistant` | object | Settings of Oakley's assistant service, started by `acorn serve assistant` or acornd. |
| `buckets` | array | Research-activity collections that ACORN can import or download. Entries may be concise source strings or detailed bucket objects. |
| `config` | object | Output targets for synchronizing downloaded models into llama-swap, OpenCode, VS Code, and Goose. |
| `endpoints` | array | Named HTTP API endpoints and templated resources available to ACORN integrations. |
| `models` | array | Models to download or synchronize, expressed as selector strings or detailed model entries. |
| `folders` | array | Shared destination registry for intake and reporting routing. |
| `members` | array | Global submitter allowlist applying to every configured folder. |
| `variables` | object | Document-scoped environment-variable references. |
| `registries` | object | Map of profile names to credential-free OCI or Harbor registry settings referenced by model sources. |
| `runners` | array | CI/CD runners that ACORN can create and start locally or on a remote container host. |
| `whitelist` | object | Optional allowlists that restrict selectable bucket and model identifiers. An empty whitelist imposes no restriction. |
| `wikis` | array | Planning wikis designated by this document. Entries may be concise source strings or detailed wiki objects. |
| `workflow` | object | Deployment-owned allowlist of repository workflows, inputs, actions, outputs, and external effects. |
| `scriptManifest` | string or object | Safe deployment-manifest filename or inline authorization manifest for executable hooks. |
| `scripts` | array | Ordered Rhai script registrations and the workflow hooks to which they subscribe. |

## Attribute definitions

### `schemaVersion`

`schemaVersion` is a string containing `2.0.0`. Values such as `v1.0.0`, numeric versions, and unknown future versions are invalid. Producers should always emit the attribute even though consumers accept its omission.

### `buckets`

Each bucket identifies a source of research-activity files. A concise entry is a local path, `file:` URI, or credential-free HTTPS repository URL:

```yaml
buckets:
  - ./activities
  - https://github.com/example/research-activities
```

A detailed bucket has these attributes:

| Attribute | Required | Description |
| --- | --- | --- |
| `name` | No | Human-readable bucket name. |
| `description` | No | Human-readable explanation of the collection. |
| `codeRepository` | Yes | Source string or repository object used to enumerate and retrieve items. `repository` and `source` are accepted input aliases. |

A detailed bucket with any other attribute is rejected.

A repository object uses `provider` (`git`, `github`, `gitlab`, `huggingface`, or `oci`) and `location`. `location` may be a string or an object containing `scheme`, `uri`, and optional `revision`. GitLab sources may add numeric `id`; OCI sources may add a named `registry` profile.

### `assistant`

Settings of the service that lets Oakley answer in the browser workspace. `acorn serve assistant` and acornd read the same section. Versions up to 0.9.0 reject a document that has it.

| Field | Required | Description |
| --- | --- | --- |
| `origins` | No | Exact browser origins that may call the service: HTTPS, or HTTP on this computer. No path. The default is the published web app, `https://acorn.ornl.gov`. |
| `bind` | No | Address to listen on, with a literal IP address. The default is `127.0.0.1:8787`. |
| `provider` | No | `openai-compatible` accepts `baseUrl` (HTTPS, or HTTP on this computer), `model` and `key`. The default is `llama3.1:8b` in Ollama at `http://127.0.0.1:11434/v1`; another `baseUrl` requires `model`. `{ "type": "acp", "agent": "claude" }` answers through an agent installed beside the service: `claude`, `codex`, `copilot` or `opencode`, with an optional `executable` and `model`. `{ "type": "fixture" }` gives fixed test replies. |
| `privacyNotice` | No | Up to 512 characters that replace the notice users see before they allow messages. The default says where messages go, naming the provider's host or the agent. |
| `access` | No | Source of the access bearer that Oakley asks for. Without it, the service makes one on its first start and keeps it in ACORN's data directory. |
| `limits` | No | `sessionSeconds` (60–1800), `deadlineMs` (100–60000), `maxSessions` (1–10000), and `sessionRate` and `accessRate` (1–1000 a minute). |
| `profiles` | No | Up to 16 assistants that apps other than Oakley can open by name. There are none by default. |

Each key of `profiles` is a name of 1 to 64 lowercase letters, digits and hyphens that starts with a letter. Its value has these fields:

| Field | Required | Description |
| --- | --- | --- |
| `use` | Yes | `general` for chat and data in the app's own form, or `research` for tasks whose answers quote the documents sent. |
| `title` | No | Name for people, of 1 to 128 characters. The default is the profile's name. |
| `lookups` | No | `true` lets a `research` profile send short search words and identifiers, which can come from a document, to public research registries. The default is `false`, and a `general` profile cannot set it. |
| `deadlineMs` | No | Longest time for one request, from 100 to 1800000. The default is 120000. |
| `messageBytes` | No | Largest message in UTF-8 bytes, from 8192 to 2097152. The default is 8192. |
| `dataBytes` | No | Largest structured reply in bytes, from 65536 to 524288. The default is 65536. |
| `instructions` | No | `{ "file": "~/.config/acorn/papers.md" }`, UTF-8 text of at most 16 KiB that follows the built-in instructions. The service reads it once, when it starts. |

Any allowed page that has the access bearer can use every profile, and spend the provider's quota. `limits.deadlineMs` applies to Oakley only. `limits.maxSessions` and `limits.accessRate` apply twice: once to Oakley and once to all other apps together, so that neither can lock the other out.

`provider.key` and `access` each name exactly one source: `{ "file": "~/.config/acorn/provider.key" }` or `{ "env": "${PROVIDER_KEY}" }`. An inline secret is an error.

`daemon.assistant` tells acornd to run the service. `enabled` turns it on, with the defaults above when there is no `assistant` section; `restart` is `on-failure`, the default, or `never`.

### `config`

`config` selects application configuration files updated by `acorn sync`. It has four optional target attributes. Every target accepts an optional `path`; if omitted, ACORN uses that application's platform default.

| Attribute | Target-specific attributes |
| --- | --- |
| `goose` | `host` sets the OpenAI-compatible origin, `basePath` sets the chat-completions path, and `defaultModel` selects the active model. |
| `llamaSwap` | `modelsDirectory`, `executable`, `contextSize`, `ttl`, `extraArgs`, and `environment` set global defaults. `models` maps ACRE model names to overrides with `contextSize`, `ttl`, `aliases`, `extraArgs`, `environment`, and `executable`. |
| `opencode` | `baseUrl`, `providerId`, `providerName`, and `defaultModel` describe the managed OpenAI-compatible provider. |
| `vscode` | `mcpPath`, `url`, `providerName`, `apiKey`, `maxInputTokens`, and `maxOutputTokens` describe the custom chat-model endpoint and optional MCP output. |

`vscode.apiKey` names the environment variable that holds the key, written `${NAME}`, where `NAME` starts with an ASCII letter or `_` and continues with ASCII letters, digits, or `_`. A literal key, or any other form such as `${input:key}`, is rejected when the document is parsed. `acorn sync` reads the variable from the process environment, after loading a `.env` file if one is present, and fails if it is unset or empty.

`extraArgs` contains strings. `environment` contains `KEY=VALUE` strings. Token limits and context sizes must be positive; llama-swap `ttl` must be non-negative, where `0` means no expiry.

### `endpoints`

Each endpoint describes an API root and its callable resource templates.

| Attribute | Required | Description |
| --- | --- | --- |
| `domain` | Yes | API host or domain. |
| `name` | Yes | Stable name used for lookup and logging. |
| `scheme` | No | URI scheme override. |
| `port` | No | Network port. |
| `authentication` | No | Authentication object whose `scheme` selects the supported authentication mechanism. |
| `root` | No | Path prefix, such as `v3.0`. |
| `resources` | Yes | Resource definitions used to construct request paths. |

Each resource requires `name` and a Handlebars `template`; optional `method` defaults to `get`.

### `models`

Each model is either a selector string (model ID, local path, or URL) or a detailed object:

| Attribute | Required | Description |
| --- | --- | --- |
| `name` | Yes | User-facing model name used by download and synchronization commands. |
| `source` | Yes | Repository object containing a `provider` and `location`. |
| `revision` | No | Repository branch, tag, commit, or other revision. |
| `auth` | No | Authentication policy: `none`, `optional`, or `required`. |
| `filter` | No | Regular expressions that include matching files. |
| `ignore` | No | Regular expressions that exclude matching files. |
| `quantization` | No | One quantization or an ordered quantization allowlist for GGUF selection. |
| `gpuMemory` | No | Maximum memory available for model weights, such as `4GB`. |
| `copy` | No | Copy a local model into the model directory instead of referencing it in place. |
| `symlink` | No | Symlink a local model into the model directory instead of referencing it in place. |

`copy` and `symlink` are alternative local-materialization policies and must not both be enabled.

### `folders`

`folders` is the shared destination registry used by intake and reporting. Each item has a stable `id`, and accepts one item or an array of items.

| Attribute | Required | Description |
| --- | --- | --- |
| `id` | Yes | Stable identifier. Aliases and the default index folder derive from it. |
| `aliases` | No | One or more routing selectors, including folder names, that resolve to this folder. Selectors must be unique across the document. |
| `bucket` | No | Owning bucket, referenced by unique name or zero-based `buckets` index. Association never alters path precedence or grants access. |
| `members` | No | One or more submitter emails for intake authorization. |
| `path` | No | Destination index file or local folder. Relative unless it is an absolute URI. Omitted selects an existing local index in format order, or `<id>/index.json` for GitLab. |
| `variables` | No | Folder-scoped environment-variable references. |

A detailed folder with any other attribute is rejected.

Path resolution, in order: an explicit absolute URI identifies its own destination; otherwise a relative path resolves against `options.folders.root`; otherwise it resolves inside `options.powerAutomate.gitlab_project`. With neither configured, a relative or omitted path is rejected.

### `members`

Top-level `members` is the global submitter allowlist. A submitter is authorized when present in the effective global list **or** the effective list of the selected folder. Inline and `variables.members` values are unioned, trimmed, lowercased, and deduplicated.

### `variables`

Environment-variable references shared across the document. Names point at environment variables; values are never stored in the document.

| Attribute | Required | Description |
| --- | --- | --- |
| `members` | No | Name of one environment variable holding the member allowlist. |
| `custom` | No | Operator-defined references keyed by catalog name, valued by environment-variable name. |

The built-in Power Automate references are `power_automate.callback_url` and `power_automate.inbound_secret`.

### `options.powerAutomate`

Deployment-owned PowerAutomate settings. Routing lives in root `folders`, not here. The entry name is camelCase; its attributes stay snake_case.

| Attribute | Required | Description |
| --- | --- | --- |
| `callback_destination` | Yes | Stable name persisted with callback intents. |
| `package` | Yes | GitLab generic-package name for generated artifacts. |
| `gitlab_project` | Yes | GitLab project containing bucket files and packages. |
| `timezone` | No | Reporting timezone. Only `UTC` is supported. |
| `intake` | No | Enable GitLab JSONL inbox polling using the settings below. Omission disables inbox polling. |

`intake` accepts `branch` (default `main`), `path` (default `.acorn/intake/logbook.jsonl`), `poll_interval` (`Seconds`, default `30`), `max_file` (default `"10MB"`, 10 MiB), and `max_record` (default `"64KB"`, 64 KiB). Its source is the numeric `gitlab_project`. Inbox polling runs independently of the note-event source and interval selected for `acorn serve bot`.

Each nonempty UTF-8 line contains the existing strict `FormSubmission` envelope and ends in LF. `projectId` accepts one exact canonical folder ID or alias. Admission resolves the canonical ID, checks membership and the latest reporting cutoff, and atomically retains the original bytes, source evidence, normalized entry, destination service/project/path, review branch, and queue operation. Associated buckets must identify the same GitLab repository on the same service; unverifiable collection locations and local destinations are rejected. Standalone local proposal/apply is not supported by this adapter.

The canonical identity is `powerautomate:form:v1:{lowercase submission UUID}`. Retries must preserve the exact serialized line: changed bytes under an admitted UUID are a conflict, including formatting changes. Accepted entries and routes survive mapping changes and inbox removal. Legacy operations without verifiable JSONL byte evidence remain visible conflicts rather than being overwritten.

Cleanup removes only exact matches backed by durable admission, using the observed file's `last_commit_id`. Conflicts and uncertain responses trigger a fresh snapshot and recomputation, with at most three attempts per poll. Draining keeps an empty file. Rejections, malformed records, blank lines, and unadmitted records retain their bytes; network/storage failures remain retryable. Evidence and queued operations remain available through `OperationQueue::intake_records`, `intake_admission`, and existing operation status/replay APIs. Project updates continue through review branches and human merge.

### Standalone local JSONL review

Use `acorn intake stage --config .acorn.json --inbox logbook.jsonl` for a local regular-file inbox. The command accepts a bounded UTF-8, LF-terminated file (10 MiB total, 64 KiB per record), validates each nonempty line with the same strict form and member rules, and writes accepted proposals under `<config-directory>/.acorn/intake/proposals/<lowercase-UUID>.json`. Rejected lines are reported by physical line number; the command returns an error if any line is rejected. The source inbox and canonical indexes remain unchanged during staging. Review each proposal's exact `raw` submission, SHA-256 source digest, normalized `entry`, canonical destination, base index digest, and complete `proposed_content` before applying it.

Run `acorn intake apply --config .acorn.json --submission-id UUID` to replace the selected local index. Apply rechecks the current configuration route and authorization, then compares the index with the staged base digest and proposal content. If the index changed, stage again before applying; a repeated apply is idempotent. A crash after index replacement can be recovered by repeating apply. Staging the same UUID with changed serialized bytes is rejected. The local adapter supports standalone `file:` destinations only: bucket-associated folders and HTTP(S) or GitLab destinations require their own verified review workflows. It does not copy bucket data, open a merge request, drain the inbox, or run concurrently with another index writer.

For a multi-project snapshot, use `intake stage --batch --config .acorn.json --inbox logbook.jsonl`, then `intake inspect --config .acorn.json --batch-id ID`, `intake apply --config .acorn.json --batch-id ID`, and inspect again. The batch ID is derived from the exact source and configuration bytes. Its owner-readable manifest under `<config-directory>/.acorn/intake/batches/` records every line, canonical route, and per-project base and proposed content. Repeated project lines fold in source order. Identical UUID/raw-byte replays contribute no second entry; changed bytes under one UUID or any rejected line prevent applying the entire batch. The summary exposes this as `canApply`. Apply preflights all destinations before the first index write, then records each project separately. An interrupted apply may leave a partial batch; repeating the same command resumes indexes still at their staged base and recognizes indexes already at their staged final digest. An unrelated change fails closed. Stage and inspect never edit the source inbox or canonical indexes.


### `options.folders`

| Attribute | Required | Description |
| --- | --- | --- |
| `root` | No | Absolute local or remote URI used as the base for relative folder paths, for example `file:///C:/research/` or `https://data.example.org/research/`. |

### `registries`

`registries` maps an arbitrary profile name to a registry object. Model sources refer to the name through their repository `registry` attribute.

| Attribute | Required | Description |
| --- | --- | --- |
| `kind` | No | `oci` (default) or `harbor`. |
| `endpoint` | Yes | Registry or API endpoint; HTTPS is expected unless `plainHttp` is enabled for development. |
| `credentialEnv` | No | Name of an environment variable containing a token or password. |
| `username` | No | Username paired with `credentialEnv`. |
| `registryConfig` | No | Docker-compatible registry configuration path. |
| `caFile` | No | Custom certificate-authority file. |
| `clientCert` | No | Client certificate file. |
| `clientKey` | No | Client private-key file. |
| `plainHttp` | No | Permit development-only plain HTTP; defaults to `false`. |

Secrets are supplied at runtime and must not be embedded in ACRE.

### `runners`

Each entry describes a CI/CD runner and where its container should run.

| Attribute | Required | Description |
| --- | --- | --- |
| `codeRepository` | Yes | Git hosting repository, group, or project that owns the runner. `repository` is an accepted input alias. |
| `type` | Yes | Runner scope: group, instance, or project. |
| `name` | No | Runner name shown by the hosting service. |
| `description` | No | Human-readable runner description. |
| `executor` | No | Runner executor, defaulting to Docker. |
| `gpuEnabled` | No | Whether the runner requires GPU support; defaults to `false`. |
| `tags` | No | Job-selection tags assigned to the runner. |
| `runUntagged` | No | Whether the runner accepts untagged jobs; defaults to `false`. |
| `host` | No | GitLab domain override for self-managed instances. |
| `target` | No | SSH URI, SSH alias, or `{ "host": "..." }` object for the machine running the container. Omission runs it locally. |
| `dockerImage` | No | Runner container image; defaults to `gitlab/gitlab-runner:latest`. |
| `identifier` | No | Runner identifier assigned by GitLab. |

### `whitelist`

| Attribute | Required | Description |
| --- | --- | --- |
| `buckets` | No | Allowed bucket names or identifiers. |
| `models` | No | One model ID/URL, an array of model IDs/URLs, or one URL to a JSON whitelist document. |

An absent or empty whitelist allows all items.

### `wikis`

Each entry designates a planning wiki: a `.wiki` folder of Markdown plans. Its source is the `.wiki` folder, or a repository or folder that holds one. A concise entry is a local path, `file:` URI, or credential-free HTTPS repository URL, classified by the same rules as a [bucket](#buckets) source. One wiki may be written without an array.

```yaml
wikis:
  - ./.wiki
  - name: planning
    description: Reviewed plans
    source: https://gitlab.example/research/planning
```

A detailed wiki has these attributes:

| Attribute | Required | Description |
| --- | --- | --- |
| `name` | No | Human-readable wiki name. |
| `description` | No | Human-readable explanation of the wiki. |
| `source` | Yes | Source string or repository object that holds the wiki. |

A detailed wiki with any other attribute is rejected. The browser workspace loads GitHub and GitLab wikis with the configured buckets; see the [ACRE guide](https://acorn.ornl.gov/docs/concepts/acre.html#load-configured-buckets-and-wikis-in-the-workspace). CLI commands validate the list and otherwise ignore it. Designating a wiki does not register a bucket or folder, or grant access. Versions up to 0.9.0 reject a document that has it.

### `workflow`

`workflow` is deployment policy for repository automation. Its nested names use kebab case.

| Attribute | Required | Description |
| --- | --- | --- |
| `allow-forks` | No | Permit merge requests from forks to publish to the explicit destination; defaults to `false`. |
| `destination` | No | Explicit project receiving bot branches and merge requests. It is required when `allow-forks` is true. |
| `workflows` | Yes | Map of registered workflow names to policy objects. |

Each workflow policy requires:

| Attribute | Description |
| --- | --- |
| `actions` | Non-empty allowlist of `check`, `enrich`, `format`, `link`, and `validate` processing actions. |
| `effects` | Non-empty allowlist of external effects such as `branch`, `commit`, `commit-status`, `completion-comment`, `draft-merge-request`, `label`, and `note`. |
| `formats` | Non-empty allowlist of accepted input MIME types. |
| `outputs` | Object whose `mode` selects output behavior; version `2.0.0` supports `source-and-artifacts`. |
| `paths` | Non-empty list of safe repository-relative input glob patterns. |

### `scriptManifest`

`scriptManifest` is either a safe relative filename beneath ACORN's deployment manifest directory or an inline object with `version` and `scripts`. Each inline script authorization has:

| Attribute | Required | Description |
| --- | --- | --- |
| `version` | Yes | Rhai executable-extension ABI version. |
| `id` | Yes | Stable identifier matched by an entry in `scripts`. |
| `digest` | Yes | Expected SHA-256 identity of the script source. |
| `entry` | No | Required script function name; the host supplies its default when omitted. |
| `hooks` | Yes | Hooks the script is authorized to handle. |
| `capabilities` | No | Bounded `read`, `write`, `mutation`, and `network` permissions. |
| `limits` | No | `maxCalls`, `maxOperations`, and `maxRuntime` ceilings that may narrow host limits. |

Filesystem capabilities contain named absolute `roots` plus `maxBytes` and `maxFiles`. Network capability contains exact HTTPS `hosts` plus `maxRequests`, `maxResponseBytes`, and millisecond `timeout`. See [Rhai exec](docs/src/packages/exec.md) for trust and execution details.

### `scripts`

Each script registration has:

| Attribute | Required | Description |
| --- | --- | --- |
| `id` | No | Stable identifier used to match a manifest authorization. |
| `path` | Yes | Script path relative to `<project-root>/.acorn/`, unless `absolute` is true. |
| `hooks` | Yes | Non-empty, duplicate-free list containing `check`, `format`, `link`, `enrich`, or `validate`. |
| `absolute` | No | Interpret `path` as a platform-native absolute path; defaults to `false`. |

Script registrations select when code runs. `scriptManifest` independently defines what that code is authorized to do. The two keep distinct representations; `options.scripts` is the single owner of settings affecting both.

### `options.scripts`

| Attribute | Required | Description |
| --- | --- | --- |
| `enabled` | No | Whether script hooks may run. Both root `scripts` and root `scriptManifest` are ignored when `false`; defaults to `true`. |

`schemaVersion`, `config`, and `options` have no option counterpart and are excluded from this coverage. `options.crosswalk`, `options.folders`, and `options.powerAutomate` likewise own no root attribute of their own.

## Compatibility and conformance

ACRE `2.0.0` is a hard cutover. Version `1.0.0` documents are rejected rather than migrated; there is no compatibility adapter and no migration tool.

Consumers conform to ACRE `2.0.0` when they accept the documented root object, reject unsupported explicit versions, and interpret supported attributes according to the exported schema. Producers conform when they emit `schemaVersion: "2.0.0"`, use the canonical attribute names in this specification, and emit values accepted by that schema.

Before committing an ACRE file, run `acorn check` and use `acorn format --standard acre` to normalize supported JSON, JSONC, or YAML syntax. For operational examples, see the [ACORN configuration guide](docs/src/cli-reference/configuration.md).
