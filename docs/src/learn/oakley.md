# Chat with Oakley

Oakley is the assistant in the ACORN web app and ACORN Desktop. It explains validation findings and suggests changes that you review before anything is saved. It answers through a model or an agent that you choose. By default, that is a model on your own computer.

You need ACORN's command line, in a release later than 0.9.0, and [Ollama](https://ollama.com).

## Start

1. Download the default model. It is about 5 GB:

   ```sh
   ollama pull llama3.1:8b
   ```

2. Start the assistant service, and leave the terminal open:

   ```sh
   acorn serve assistant
   ```

   It shows a service origin and an access bearer.

3. Open the [ACORN web app](https://www.jasonwohlgemuth.com/acorn/settings) in Chrome or Edge, or open ACORN Desktop. In **Settings → Oakley assistant**:

   1. Turn on **Show Oakley**.
   2. In Desktop only, select **Service** as the connection.
   3. Paste the access bearer, then select **Connect**. If the browser asks to reach your local network, allow it.
   4. If a file is selected, decide whether to share it. **Share selected file and its validation findings** starts on.
   5. Turn on **Allow this agent to receive my messages and the displayed context**.

4. Select Oakley in the corner of the page and ask a question.

To discuss a file, load and select it. Sharing is on by default: once you allow messages, the selected file and its validation findings go with every question. To send only your messages, turn off **Share selected file and its validation findings** in the same settings. Nothing is sent before you allow messages, and Oakley asks again when you select another file.

After you reload the page, connect and allow messages again. The bearer stays the same.

## Review a suggested change

When you share a file, Oakley can suggest a change to it. Select **Accept** or **Decline** on each one. Accepting edits only a draft, which ACORN validates again. Your file stays as it is until you save:

- **In a browser,** select **Download draft**.
- **In ACORN Desktop,** select **Save draft** and choose the file. An existing file is replaced only if it still holds the text that Oakley reviewed.

## Use another model

Oakley works with any provider that has an OpenAI-compatible Chat Completions API. Choose a model that is tuned to follow instructions.

| Model | Command |
| --- | --- |
| Another model in Ollama | `acorn serve assistant --model qwen3` |
| LM Studio | `acorn serve assistant --base-url http://127.0.0.1:1234/v1 --model MODEL` |
| A hosted provider | `acorn serve assistant --base-url https://api.example.com/v1 --model MODEL --provider-key-file KEY_FILE` |

Before you allow messages, Oakley shows where they go. This notice names the provider's host or the agent. To replace it, for example to say how long a hosted provider keeps messages, add `--privacy-notice "..."`.

**Settings → Oakley assistant → Set up an assistant service** writes these commands for you.

## Use Claude, Codex, GitHub Copilot or OpenCode

Oakley can also answer through an agent that is installed on the same computer as the service, with the account the agent is signed in to.

Claude and Codex each need an extra npm package, called an adapter, to connect to ACORN. Without it, the service does not start. Installing Claude Code or Codex alone is not enough. The adapters come from the [Agent Client Protocol](https://agentclientprotocol.com) project, and npm needs [Node.js](https://nodejs.org) 22 or later. GitHub Copilot and OpenCode connect without one.

| Agent | Install first | Extra package | Sign in | Command |
| --- | --- | --- | --- | --- |
| Claude | [Claude Code](https://code.claude.com/docs) | `npm install -g @agentclientprotocol/claude-agent-acp` | `claude auth login` | `acorn serve assistant --agent claude` |
| Codex | [Codex CLI](https://github.com/openai/codex) | `npm install -g @agentclientprotocol/codex-acp` (2.17 or later) | `codex login` | `acorn serve assistant --agent codex` |
| GitHub Copilot | [GitHub Copilot CLI](https://docs.github.com/copilot/how-tos/copilot-cli) 1.0.120 or later | None | `copilot login` | `acorn serve assistant --agent copilot` |
| OpenCode | [OpenCode](https://opencode.ai) 2.2.6 or later | None | `opencode auth login` | `acorn serve assistant --agent opencode` |

In ACORN Desktop, the **Agent** connection needs the same agents and packages. To check what is installed, run `acorn doctor --check software`.

The agent answers without its tools: ACORN turns off its file, command and web tools, and refuses a reply if the agent used one anyway. It sees only your messages and the file you share. The agent uses the model it is set to. To choose another, add `--model` with the name the agent lists.

Messages go on to the agent's model provider, and the agent or its provider may keep a history of them.

## If something goes wrong

- **Oakley says that the service timed out:** the model may not fit on your graphics card. Run `ollama ps`. If it shows part of the model on the CPU, lower the context length in Ollama's settings, such as to 8,192 tokens, or choose a smaller model. A long file needs a longer context.
- **Oakley says that the model provider failed:** check that Ollama is running and that `ollama list` shows the model.
- **Oakley says that the model provider failed, and you use an agent:** the terminal that runs the service says why. Most often, the agent needs you to sign in again.
- **The service does not start, and says that an agent is missing:** install the package that the message names. If it is installed, open a new terminal so that the command is found.
- **The browser cannot connect:** use the `https` address of the web app. Safari cannot reach a service on your own computer, so use Chrome, Edge or ACORN Desktop.
- **You run the web app from another address:** add it, without a path, such as `acorn serve assistant --origin http://localhost:8080`.

Oakley stays optional. Every other page works without it, and offline.

Models make mistakes. Check an answer against the findings that it cites.

<p class="acorn-next"><strong>Next stop:</strong>&nbsp;See every <a href="../cli-reference/commands/serve.md#oakleys-assistant-service">service setting</a>, or <a href="../cli-reference/commands/daemon.md#run-oakleys-assistant-service">let acornd run it</a> in the background.</p>
