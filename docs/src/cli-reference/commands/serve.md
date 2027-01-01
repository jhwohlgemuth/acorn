# 📡 Serve

<blockquote class="blockquote-tag acorn-nutshell">
<p class="blockquote-tag-title acorn-nutshell-title">In a nutshell</p>
<p>Run an ACORN bot, Oakley's assistant service, local stdio MCP service, or authenticated JSON-RPC or gRPC endpoint with <code>acorn serve</code>.</p>
</blockquote>

For persistent API listeners and configured check/gather jobs, use [`acornd`](daemon.md).

Start a bot for a GitLab project:

```sh
acorn serve bot 12345
acorn serve bot 12345 --event-source webhook \
  --public-url https://bot.example.org --register-webhook
```

Bot event delivery can use polling, authenticated webhooks, or a hybrid of both. Use `acorn serve bot --help` to review bind, port, timestamp, polling, and webhook options before exposing the service.

Repository automation is constrained by the `workflow` section of application configuration passed with `--config`. The policy is validated before the bot starts; unknown workflow names, formats, actions, effects, and unsafe paths are rejected.

```yaml
workflow:
  allow-forks: false
  # destination: "12345" # Required, with allow-forks: true, for fork publication.
  workflows:
    repository-quality:
      paths:
        - "**/*.cff"
        - "**/*.{json,jsonc,yaml,yml,md,zonf}"
      formats: [cff, json, jsonc, markdown, yaml, zon]
      actions: [validate, format, link]
      outputs:
        mode: source-and-artifacts
      effects:
        - branch
        - commit
        - commit-status
        - completion-comment
        - draft-merge-request
        - label
        - note
```

```sh
acorn serve bot 12345 --event-source webhook \
  --config /etc/acorn/.acorn.json
```

Paths are repository-relative globs. Repository content cannot add workflows or widen this policy. Fork writes are denied by default and require both `allow-forks: true` and an explicit `destination`; publication then targets only that configured project. Detached bot containers mount this file read-only.

## Oakley's assistant service

`acorn serve assistant` lets Oakley, the chat assistant in ACORN's browser workspace and desktop app, answer through a model or an installed agent you choose. The model's key and the agent's sign-in stay with the service and never reach Oakley. The service cannot read files, run commands or change your research activity data. A reply can name actions, such as opening a page or editing a loaded file, that Oakley then runs in the workspace. [Oakley's reply format](../../browser/oakley-replies.md) describes the JSON that the model returns.

Without flags, it uses the `llama3.1:8b` model in [Ollama](https://ollama.com) on the same computer. [Chat with Oakley](../../browser/oakley.md) has the whole setup:

```sh
ollama pull llama3.1:8b
acorn serve assistant
```

On a terminal, the command shows the service origin and access bearer to enter under **Settings → Oakley assistant**. The service makes the bearer on its first start, keeps it in `assistant-access` in ACORN's data directory, and uses it again on later starts.

Any provider with an OpenAI-compatible Chat Completions API works. Each default can be replaced:

| Flag | Setting | Default |
| --- | --- | --- |
| `--base-url` | `provider.baseUrl` | `http://127.0.0.1:11434/v1`, Ollama on this computer |
| `--model` | `provider.model` | `llama3.1:8b`; required with another base URL; an agent's own choice with `--agent` |
| `--agent` | `provider.agent` | none; `claude`, `codex`, `copilot` or `opencode` |
| `--executable` | `provider.executable` | `claude-agent-acp`, `codex-acp`, `copilot` or `opencode` |
| `--provider-key-file` | `provider.key` | none |
| `--origin` | `origins` | `https://acorn.ornl.gov`, the published web app |
| `--profile` | `profiles` | none; `general`, `research` or [a configured name](#assistants-for-other-apps) |
| `--access-file` | `access` | a bearer that the service makes |
| `--bind` | `bind` | `127.0.0.1:8787` |

ACORN Desktop needs no `--origin`. For a hosted provider, use its HTTPS address as `--base-url` and put its key in a private file. `--provider fixture` gives fixed test replies and contacts nothing. Global `--offline` refuses a provider on another computer, and every agent.

Before a user allows messages, Oakley shows a notice that names the provider's host or the agent. That is usually enough. To replace it, for example to say how long a hosted provider keeps messages, use `--privacy-notice` or the `privacyNotice` setting.

### Installed agents

`--agent` answers through Claude Code, Codex, GitHub Copilot or OpenCode over the [Agent Client Protocol](https://agentclientprotocol.com). The service starts the agent for each request, in a private empty directory, and stops it when the answer arrives, the browser cancels or the deadline passes. At most four run at once for Oakley, and four more for other apps. The agent must be installed and signed in for the account that runs the service.

Claude and Codex also need an extra npm package, their ACP adapter: `@agentclientprotocol/claude-agent-acp` or `@agentclientprotocol/codex-acp`. The service does not start without it. GitHub Copilot and OpenCode need none. [Chat with Oakley](../../browser/oakley.md#use-claude-codex-github-copilot-or-opencode) has the commands.

An agent that answers for Oakley has its tools turned off, because a shared file could otherwise steer it into reading other files:

- **Claude** runs in plan mode without tools or your Claude settings.
- **Codex** (`codex-acp` 2.17 or later) runs read-only with its command, web, app and image tools off, and keeps the session out of its history. It still starts the MCP servers in your Codex configuration.
- **GitHub Copilot** (1.0.120 or later) runs with an empty list of tools, and without its built-in MCP servers, plugins and custom instructions. It still starts the MCP servers in your Copilot configuration, but the model is not offered their tools. It keeps the session in its history.
- **OpenCode** (2.2.6 or later) runs with a configuration that denies every tool, MCP server, plugin and skill. An organization's managed OpenCode policy ranks above it.

The agent does not receive the access bearer or variables from a `.env` file, except its own sign-in from the `.env` beside the configuration. GitHub Copilot uses `COPILOT_GITHUB_TOKEN`, `GH_TOKEN` or `GITHUB_TOKEN` instead of its saved sign-in when one of them is set.

If an agent completes a tool call anyway, the service discards the answer. In a configuration, an agent is:

```jsonc
{ "assistant": { "provider": { "type": "acp", "agent": "claude" } } }
```

When standard output is not a terminal, the command writes one line of JSON that reports the address. Add `--print-access` to print the bearer on a line before it.

The same settings can go in the `assistant` section of an [ACRE configuration](../configuration.md). Pass the file as the first argument. Without one, the command uses the first `.acorn.json`, `.acorn.jsonc`, `.acorn.yaml`, `.acorn.yml`, `.acorn.ron` or `.acorn.toml` that it finds in the current folder, then the configuration that [acornd](daemon.md) uses. It prints which file it used, and falls back to the defaults above when there is none.

A configuration in the current folder may have come with someone else's project. If it sets `provider.executable`, `provider.key`, `access`, the `instructions` or `lookups` of a profile or a `provider.baseUrl` on another computer, the command stops and asks you to name the file. A flag that replaces the setting also works.

Flags replace the matching settings:

```jsonc
{
  "assistant": {
    "provider": {
      "type": "openai-compatible",
      "baseUrl": "https://api.example.com/v1",
      "model": "example-model",
      "key": { "file": "~/.config/acorn/provider.key" }
    },
    "privacyNotice": "Messages go to Example, which keeps them for 30 days."
  }
}
```

```sh
acorn serve assistant ./.acorn.jsonc
```

`key` and `access` each take a `file` path or an `env` reference such as `"${PROVIDER_KEY}"`, never the secret itself. ACORN versions up to 0.9.0 reject a configuration that has an `assistant` section.

### Assistants for other apps

Web pages and programs other than Oakley can use the service through a **profile**. There are none until you name them:

```sh
acorn serve assistant --profile general --profile research --origin https://app.example.org
```

`general` is for chat and for data in the app's own form. `research` answers with quotes from the documents that the app sends, and can use ACORN's tools on them. Oakley works as before beside them.

The `profiles` setting defines profiles with their own instructions and limits. There, `"lookups": true` lets a `research` profile also ask OpenAlex, CiteAs, ORCID, ROR, OSTI, the Handle System and Software Heritage. It sends them short search words that can come from a document. Lookups are off by default and with `--offline`. Without `--profile`, the service offers all of them. With it, the service offers only those you name. Every allowed page with the access bearer can then spend your model quota.

[Use the assistant in your own app](../../packages/acorn-assistant.md) is the guide for developers.

### Run it in the background

To keep the service running in the background, [let acornd run it](daemon.md#run-oakleys-assistant-service).

## MCP, JSON-RPC and gRPC

Start the local MCP server with `acorn serve mcp`. Protocol frames use stdin/stdout and diagnostics use stderr. The default catalog is read-only; global `--offline` removes open-world tools. `--allow-mutation` enables persistent tools and requires a local database selected by the global database options:

```sh
acorn serve mcp
acorn --offline serve mcp
acorn --database-path ./acorn.db serve mcp --allow-mutation
```

Start the JSON-RPC 2.0 HTTP endpoint with a dedicated bearer token. The endpoint accepts `POST /rpc`, requires `application/json`, limits request bodies, and is read-only unless mutation is explicitly enabled:

```sh
export ACORN_SERVICE_TOKEN='replace-with-a-secret'
acorn serve rpc --bind 127.0.0.1:8001

curl --fail-with-body http://127.0.0.1:8001/rpc \
  --header 'Authorization: Bearer replace-with-a-secret' \
  --header 'Content-Type: application/json' \
  --data '{"jsonrpc":"2.0","id":1,"method":"acorn.version"}'
```

Use global `--offline` to deny open-world operations. Durable status and replay remain in the catalog; a composition without persistence returns a typed unavailable error.

The Protobuf/gRPC transport exposes the three canonical application operations through the typed, unversioned `acorn.service.AcornService`. Build the CLI normally and use the same dedicated service token:

```sh
cargo build --release --package acorn-cli
export ACORN_SERVICE_TOKEN='replace-with-a-secret'
./target/release/acorn serve grpc --bind 127.0.0.1:50051
```

Call the typed readability operation with `grpcurl` and the committed Protobuf contract:

```sh
grpcurl -plaintext \
  -H 'authorization: Bearer replace-with-a-secret' \
  -import-path crates/acorn-server/proto \
  -proto acorn/service/service.proto \
  -d '{"text":"A complete sentence for analysis.","metric":"READABILITY_METRIC_ARI"}' \
  127.0.0.1:50051 \
  acorn.service.AcornService/CheckReadability
```

Loopback development may use plaintext HTTP/2. A non-loopback bind requires a PEM certificate chain and private key:

```sh
export ACORN_SERVICE_TOKEN='replace-with-a-secret'
./target/release/acorn serve grpc \
  --bind 0.0.0.0:50051 \
  --tls-cert /etc/acorn/tls/server.pem \
  --tls-key /etc/acorn/tls/server.key
```

Clients send `authorization: Bearer …` metadata. Non-loopback clients require TLS; message limits and deadlines apply on both sides. Application errors map to gRPC status codes. The committed contract is at `crates/acorn-server/proto/acorn/service/service.proto`; generated Rust remains in Cargo's build output. `acorn.version` intentionally has no gRPC method. See [Protobuf and gRPC](../../packages/grpc.md).

<p class="acorn-next"><strong>Next stop:</strong>&nbsp;Diagnose the service host with <a href="doctor.md">Doctor</a>.</p>
