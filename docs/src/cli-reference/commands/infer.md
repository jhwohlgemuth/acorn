# 🧠 Infer

`acorn infer` has three paths. A prompt argument or piped text uses the managed [Needle sidecar](../../inference/needle.md) and its legacy tool loop. `--route` opts into native capability routing. The `run` subcommand hydrates an embedded prompt asset or local Rhai script and optionally sends it to ACP or an OpenAI-compatible endpoint. `ask` is an alias for `infer`.

```sh
acorn infer "Validate this research activity"
echo "Validate this research activity" | acorn infer
acorn infer run summarize input.json --dry-run
acorn infer run summarize inputs/ --dry-run
acorn infer run summarize 'notes/*.json' --dry-run
acorn infer run summarize --data '{"text":"Inline JSON"}' --dry-run
acorn infer run summarize input.json --data '{"text":"Additional context"}' --dry-run
printf '%s' '{"text":"Additional context"}' | acorn infer run summarize input.json --data --dry-run
acorn infer run summarize --data --paste --dry-run
acorn infer run translate input.yaml --set language=French
cat input.zon | acorn infer run teach -
acorn infer run summarize input.json --agent codex
acorn infer run ./crates/acorn-cli/examples/prompts/summary.rhai --data '{"text":"Research notes"}' --dry-run
acorn infer run ./crates/acorn-cli/examples/prompts/title.rhai --data '{"description":"A study of local water quality"}' --agent codex
acorn infer run summarize --backend openai --model qwen3 --base-url http://localhost:8080
acorn infer run summarize --backend ollama --model gemma4
```

## Interactive metadata chat

`acorn ask --interactive [PROMPT]` keeps a conversation about local metadata in the current terminal. The optional prompt is the first message. Both standard input and standard output must be terminals. The chat draws in a bounded region starting at the current row and does not switch to a full-screen view. It uses ACP with OpenCode by default, or the `--agent`, `--backend`, `--model`, and `--base-url` selectors that `infer run` accepts. Needle-only flags are rejected.

```sh
acorn ask --interactive
acorn ask --interactive "Open activity.json and explain its findings" --agent claude
```

| Command or key | Effect |
| --- | --- |
| `/open PATH` | Attach a file or folder under the current directory after you confirm the path and its standard |
| `/check` | Recheck the attached target |
| `/fix` | Review each proposed fix as a diff; Enter defaults to **No** |
| `/history` | Print the current and saved transcript paths |
| `/clear` | Archive the transcript and start a fresh context |
| `/help` | List commands and keys |
| `/exit`, Escape | End the session |
| Enter | Send the message |
| Page Up, Page Down | Scroll the conversation |

Attachments use the local standards that [`acorn check`](check.md) detects. A folder that mixes standards needs an explicit choice. OCI artifacts use `acorn check` instead. Attaching a file gives the model context; it does not permit writes. The model only sees check results and the conversation, and cannot open paths or write files. A path the model mentions is never used until you confirm it. Each request carries at most the latest 16 turns and 32 KiB of text; the chat says when older turns were left out.

Each session writes a new JSONL transcript under `ask/sessions` in ACORN's platform data directory. Files are user-only where the platform supports it, and recognized credentials are redacted before writing. Complete records are flushed as they happen, so an interrupted session stays readable. A new command never resumes an old session. The saved path is shown on `/clear` and on exit; `/history` lists every saved transcript.

## Native capability routing

`--route` opts into the native capability registry. Without `--capability`, it only previews Needle's choice and never invokes a handler. When Needle returns a call, its name appears in `response.function_calls`; the outcome may be `needs-input` or `withheld`. The pinned runner selected 44 of 75 supported calibration capabilities correctly, below the required 95% gate. Use a direct ACORN command when you need a reliable operation choice. See the [routing evaluation](../../inference/routing-evaluation.md) for the measured limits.

```sh
acorn infer "Return the running ACORN version" --route
acorn infer "Return the running ACORN version" --route --capability acorn.version --input-json '{}'
acorn infer "Return the running ACORN version" --route --capability acorn.version --input-json '{}' --route-preview
```

An explicit `--capability` limits the catalog to that ID. A handler can run only when you also supply exact `--input-json` and the confidence, grounding, schema, binding, and policy checks pass. `--route-preview` keeps an explicit route in preview mode. Mutating operations additionally require `--apply`, `--binding`, and `--destination`; the destination must match the JSON arguments exactly. Keep the default confidence threshold while the selection gate is open.

After validating a complete research activity document, compare two of its Big-O expressions through the offline-safe native binding:

```sh
acorn --offline infer "Compare these validated Big-O bounds" --route \
  --capability acorn.diff::bigo --binding native:acorn.diff::bigo \
  --input-json '{"left":"O(n^2)","right":"O(n log n)"}'
```

The native route uses the same comparison input and result as `acorn.compare_big_o` in MCP. A `completed` result contains `content.dominance` and effective `content.assumptions`; `incomparable` and `undetermined` are successful results. Invalid notation or an unknown assumption yields `tool-failed` with a bounded `error` naming the side or symbol. The route requires a configured local Needle sidecar and may be withheld by its grounding or confidence gate; explicit capability and binding selection does not bypass those checks.

## Embedded prompts

Known assets are `eli5`, `extract-claim`, `find-gaps`, `suggest-fixes`, `summarize`, `teach`, and `translate`. Each resolved input file must contain a JSON, YAML, or ZON object. `infer run` merges those objects and supplies the result to the template as `data`.

### Prompt variables

The built-in templates read these data variables:

| Prompt | Variable | Type and default | Description |
| --- | --- | --- | --- |
| `eli5` | `text` | String, defaults to `""` | Material to explain in simple terms. |
| `extract-claim` | `text` | String, defaults to `""` | Material from which to extract explicit claims and supporting evidence. |
| `find-gaps` | `text` | String, defaults to `""` | Material to inspect for omissions and unanswered questions. |
| `suggest-fixes` | `version` | String, defaults to `"1"` | Version associated with the findings. |
| `suggest-fixes` | `findings` | Array, defaults to `[]` | Structured findings for which the prompt should suggest fixes. |
| `summarize` | `text` | String, defaults to `""` | Material to summarize. |
| `teach` | `text` | String, defaults to `""` | Material to turn into an instructional explanation. |
| `translate` | `language` | Required string | Target language. Supply it in an input object, `--data`, or `--set language=French`. |
| `translate` | `text` | String, defaults to `""` | Material to translate. |

Additional top-level fields are accepted and remain visible in the complete data block appended to every hydrated prompt, even when the template does not interpolate them directly. The names `config` and `data` are reserved and cannot be supplied as top-level data fields.

The templates also use internal configuration values. `infer run` currently uses their embedded defaults; `--data` and `--set` modify prompt data, not configuration. The prompt-specific settings are:

- `eli5`: `maxWords` is 150 and `includeAnalogy` is `true`.
- `extract-claim`: `maxItems` is 5 and `minConfidence` is 0.5.
- `find-gaps`: no prompt-specific settings.
- `suggest-fixes`: no prompt-specific settings.
- `summarize`: `maxItems` is 5 and `maxWords` is 160.
- `teach`: `includeExamples` and `includePractice` are both `true`.
- `translate`: no prompt-specific settings.

All templates also carry Dotprompt model configuration fields such as `temperature` and `maxOutputTokens`. Most carry `topK` and `stopSequences` as well. These are not accepted as `infer run` data variables. Prompt input and output names use camelCase; existing snake_case input names remain accepted when they correspond to a declared prompt setting.

Files, directories, and glob patterns may be combined for collective analysis. Directories recursively select JSON, YAML, YML, ZON, and ZONF files as if passed as `DIRECTORY/**/*`; matches are sorted, strings are joined with blank lines, arrays are concatenated, and conflicting scalar values are rejected.

Use `--data JSON` for an inline JSON object. Bare `--data` reads JSON from piped standard input; `--data --paste` reads it from the system clipboard instead. Piped standard input and `--paste` are mutually exclusive. Positional sources are loaded first, `--data` is merged after them, and repeated `--set KEY=VALUE` options are applied last. Bare piped standard input without `--data` retains automatic JSON, ZON, then YAML decoding. JSON booleans, numbers, and null supplied through `--set` retain their types, while other input becomes a string. Arrays, objects, reserved keys, invalid keys, and type changes are rejected.

The prompt data block defaults to canonical ZON; use `--format json` for troubleshooting. `--dry-run` prints the hydrated prompt without reading credentials, checking an executable, starting a process, or making a network request. `--output json` emits a tagged preview or result envelope.

### Backends

Backend precedence is an explicit `--backend`, then `ACORN_INFERENCE_BACKEND`, then `acp`. ACORN does not fall back if the selected backend fails.

- ACP uses `opencode acp` by default. Select `--agent codex` for `codex-acp`, `--agent claude` for `claude-agent-acp` or `--agent copilot` for `copilot --acp`. `--agent-executable`, `--working-directory`, and optional `--model` customize the selected agent session; ACORN does not install adapters or fall back between them.
- `--no-tools` runs the selected agent without its own tools, in an empty temporary folder, so it answers only from the prompt. An answer made with a tool is dropped. Use it when the prompt holds text you do not trust. It works with `infer run` and `check --suggest-fixes`, and not together with `--working-directory`. It needs version 2.17.0 of the Codex adapter, OpenCode 2.2.6 or GitHub Copilot 1.0.120, or later.
- Ollama uses its [OpenAI-compatible Chat Completions API](https://docs.ollama.com/api/openai-compatibility) at `http://localhost:11434/v1/chat/completions` by default. Select `--backend ollama --model MODEL` with a model already available to your Ollama server. `--base-url` selects another server and `--endpoint-mode responses` opts into its Responses API. The Ollama selector ignores `OPENAI_SERVER_HOST`; it does not start Ollama or download a model.
- OpenAI-compatible inference requires `--model`. `--base-url` overrides `OPENAI_SERVER_HOST`, `--endpoint-mode` selects `responses` or `chat-completions`, and `OPENAI_API_KEY` is the only credential source.

All backends use a 30-second default timeout. ACP tool mutation stays denied by policy. Local Ollama needs no credential; an explicit remote server uses the existing HTTPS and `OPENAI_API_KEY` rules.

#### Codex through ACP

ACORN starts `codex-acp`, requests a read-only Codex session, and rejects tool mutation requests. It does not invoke the `codex` executable directly. Use the software diagnostic to check the Codex CLI and adapter separately, then select Codex for a run:

```sh
acorn doctor --check software
acorn infer run summarize input.json --agent codex
acorn infer run summarize input.json --agent codex --model MODEL
acorn infer run summarize input.json --agent codex --agent-executable /path/to/codex-acp
```

If `codex-acp` is missing, install it with `npm install -g @agentclientprotocol/codex-acp`. That global installation does not require `npx`. If npm and npx are unavailable, install Node.js/npm or place a standalone binary from the [`codex-acp` releases](https://github.com/agentclientprotocol/codex-acp/releases) on `PATH`.

#### Claude through ACP

Install the adapter and authenticate through Claude Code, then pass the source content to ACORN:

```sh
npm install -g @agentclientprotocol/claude-agent-acp
claude auth login
acorn doctor --check software
acorn infer run summarize input.json --agent claude --timeout 120s
acorn infer run summarize input.json --agent claude --model haiku --timeout 120s
```

Install Claude Code separately if `claude` is missing. `--agent-executable /path/to/claude-agent-acp` selects a custom adapter location. Authentication stays with Claude Code and the adapter; ACORN does not read, store, or forward Anthropic credentials. Requests consume the selected Claude subscription allowance or API usage, according to the adapter's authentication configuration.

ACORN supplies the prompt content directly. The Claude profile disables agent tools and user/project/local settings sources, disallows permission bypass, and selects Plan mode before sending a prompt. If Plan mode is missing, rejected, or times out, inference fails without sending the prompt. Claude therefore cannot inspect neighboring files or apply suggested changes through this profile. ACORN validates structured proposals and leaves any later application to the existing explicit review workflow. This policy was exercised with adapter 0.113.0, including permissive fixture settings and a startup hook; it is not an operating-system sandbox for an arbitrary replacement executable.

#### GitHub Copilot through ACP

Install [GitHub Copilot CLI](https://docs.github.com/copilot/how-tos/copilot-cli) 1.0.120 or later and sign in, then select it for a run:

```sh
npm install -g @github/copilot
copilot login
acorn infer run summarize input.json --agent copilot --timeout 120s
```

ACORN starts `copilot --acp`, turns off its allow-all and update settings, and rejects requests to change anything. Copilot can still read files in the working directory, unless you add `--no-tools`. Requests count toward your Copilot allowance.

The opt-in live check exercises summaries, validated fixes, and mutation refusal on disposable inputs:

```sh
make test-acp AGENT=claude
```

The test is ignored by default. `AGENT=codex`, `AGENT=copilot` and `AGENT=opencode` select the other agents.

## Custom Rhai prompts

Pass a local `.rhai` path where `infer run` normally accepts an embedded prompt name. The standard ACORN binary enables the library's `exec` feature for this. The script uses the workflow Rhai header `// @acorn-exec-v0.2.0` and defines one `fn evaluate(context)` that returns nonempty text. That text is the complete prompt sent to the selected backend. ACORN does not append data after it.

For a prompt that includes every supplied input field, save this as `summary.rhai`. A copy is in `crates/acorn-cli/examples/prompts/summary.rhai`:

```rhai
// @acorn-exec-v0.2.0
fn evaluate(context) {
    "Summarize the following research material in three concise points. State uncertainty explicitly.\n\n" + context.data_block
}
```

Run it with the same file, directory, stdin, `--data`, and `--set` inputs used by embedded prompts:

```sh
acorn infer run ./summary.rhai --data '{"text":"Research notes"}' --dry-run
acorn infer run ./summary.rhai notes.json --agent codex
acorn infer run ./summary.rhai notes.json --format json --output json --dry-run
```

`context.data` is the merged input object, `context.config` contains the current prompt configuration defaults, and `context.data_block` is the complete fenced input block. `--format` selects ZON (the default) or JSON for that block. Scripts can use individual values instead; `crates/acorn-cli/examples/prompts/title.rhai` reads `context.data.description`. A script that needs no input receives an empty data object.

Prompt scripts have bounded size, runtime, and output. They receive no filesystem, network, process, environment, import, or dynamic evaluation functions. ACORN reads the script file, and `--dry-run` evaluates it and prints the result without starting an agent. Script errors stop the command before an inference request.

### Cargo examples

The Rust examples in `crates/acorn-cli/examples/` show the same library API used by `infer run`. Each has a built-in demonstration script and can also read a `.rhai` path. The preview runs without an agent; the ACP example starts the selected installed agent:

```sh
cargo run --example rhai_preview
cargo run --example rhai_preview -- ./crates/acorn-cli/examples/prompts/summary.rhai
cargo run --example rhai_preview -- ./crates/acorn-cli/examples/prompts/title.rhai
cargo run --example rhai_acp -- opencode
cargo run --example rhai_acp -- codex ./crates/acorn-cli/examples/prompts/title.rhai
```
