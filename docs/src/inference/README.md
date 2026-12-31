# Local inference and tools

ACORN can publish a conservative tool catalog through two local interfaces:

- a managed [Needle sidecar](needle.md) for local inference and opt-in native route previews; and
- `acorn serve mcp`, a standard-input/standard-output Model Context Protocol server for external agents.

Both interfaces are projections of the same registry and invoke the same handlers. A tool being described to a model does not grant extra authority: ACORN still enforces its exposure and execution policy at dispatch time.

Native Needle routing is still experimental. Unscoped `--route` requests only preview a capability choice. Execution requires an explicit capability and caller-supplied JSON; the current [routing evaluation](routing-evaluation.md) remains below its 95% selection gate.

For direct inference APIs, embedded prompt instructions remain Markdown and the complete caller data object is appended once as canonical ZON. Local Rhai prompt scripts can build the complete prompt body from the merged data instead. Library callers can explicitly choose pretty JSON for troubleshooting. This is model-facing text only: ACP still uses JSON-RPC and OpenAI-compatible endpoints still use JSON request envelopes.

The CLI exposes that boundary through [`acorn infer run`](../cli-reference/commands/infer.md). ACP is the default backend and OpenCode is its default agent; `--agent codex` selects an installed `codex-acp` adapter, `--agent claude` selects `claude-agent-acp`, and `--agent copilot` runs GitHub Copilot CLI. Claude sessions disable tools and user/project settings sources, disallow permission bypass, and require Plan mode before inference. `--backend ollama --model MODEL` uses the local Ollama server through its OpenAI-compatible Chat Completions API. `ACORN_INFERENCE_BACKEND` supplies a default backend and an explicit `--backend` wins over it. ACORN never falls back between backends or agents. ACP permission requests remain governed by the fixed deny-mutation policy even when a session observer is attached.

## Chat controller contract

`acorn ask --interactive` keeps its conversation in `acorn::agent::ChatState`, which has no terminal dependency. A consumer turns user intent into a `ChatAction` (`Attach`, `UserText`, `AssistantText`, `ToolResult`, `Failure`, `Cancel`, or `Clear`), calls `ChatState::dispatch`, and renders the returned `ChatEvent`. Dispatch returns a new state and leaves the old one unchanged. Metadata check results and fix decisions are recorded as tool turns. `ChatState::context` selects the latest 16 turns within 32 KiB and reports whether older turns were omitted. Actions and events serialize as externally tagged JSON, for example `{"UserText":"question"}` and `"Cancelled"`, and the unit tests freeze that form.

The inline CLI chat is the first consumer. A future `acorn-tui` chat screen would be a second consumer of the same actions and events: it would draw them with its own widgets and share no terminal drawing code with the CLI. The unit tests include a headless consumer that drives attach, check, prompt, decision, cancel, and clear without a terminal. The screen itself is not implemented; it still needs its own input handling, path confirmation, transcript storage through `ChatSession`, and fix review.

Explicit executor bindings use the same trusted agent profiles:

```json
{
  "executors": [{
    "id": "acp:summary",
    "capabilityId": "acorn.summary",
    "executor": {"type": "acp", "profile": "claude"}
  }]
}
```

The accepted profiles are `claude`, `codex`, `copilot`, and `opencode`. Installing an agent does not enable a binding. See [Claude setup](../cli-reference/commands/infer.md#claude-through-acp) or [GitHub Copilot setup](../cli-reference/commands/infer.md#github-copilot-through-acp) for installation, authentication, and usage costs.
