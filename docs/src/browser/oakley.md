# Chat with Oakley

Oakley is the assistant in the ACORN web app and ACORN Desktop. It knows what you have open and loaded, and it can work in the workspace for you: open pages, find connections, run tools, edit files, assess a project with ASPECT and draw diagrams. Its edits stay unsaved until they are saved, like your own. It answers through a model or an agent that you choose. By default, that is a model on your own computer.

![Oakley's chat open beside Portfolio, before it is connected, with four starter questions](../_assets/browser/oakley.webp)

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

3. Open the [ACORN web app](../../settings) in Chrome or Edge, or open ACORN Desktop. In **Settings → Oakley assistant**:

   1. Turn on **Show Oakley**.
   2. In Desktop only, select **Service** as the connection.
   3. Paste the access bearer, then select **Connect**. If the browser asks to reach your local network, allow it.
   4. Decide whether Oakley may see your data. **Share what is loaded in the workspace** starts on, and **Review content to share** shows what goes out.
   5. Turn on **Allow this agent to receive my messages and what I share**.

4. Select Oakley at the edge of the page, ask a question and press <kbd>Ctrl</kbd>+<kbd>Enter</kbd> (<kbd>⌘</kbd>+<kbd>Enter</kbd> on a Mac) to send it.

   Below the message box, the chat shows whether Oakley is ready, what answers and how much of your data it can get. **Connection settings** changes that.

The chat slides out from Oakley's dock and takes half of the window, or all of it on a phone. Both float over the page without moving anything in it. **Oakley's place** in the same settings moves the dock to the right, bottom or top edge. At the right edge, Oakley moves beside the details panel while that is open. **Open chat in new tab** at the top of the chat, or **Open chat in new window** in ACORN Desktop, gives the chat its own place, for example on a second screen. The conversation goes along, and what Oakley does still happens in the ACORN workspace, so keep that open. **Move chat back to ACORN** or closing the tab brings the chat back. Oakley's face shows what it is doing: thinking, working, asking you something or holding a new reply. When you leave it alone, it sometimes falls asleep and sometimes looks bored. It always sleeps when you switch to another browser tab, and it stretches awake when you point at it. While the chat is open, it looks at the message box while you write, at new replies and at what you point at, and now and then at something else. Point at a starter question, and it leans over with wide eyes. It also reacts to what happens: it nods when you send a message, blinks twice when it is done answering, and wiggles when everything you validate is valid. If your system is set to reduce motion, it looks straight ahead and keeps still. The chat stays open as you move between pages. **New conversation**, beside the chat's close button, starts over.

Turn on **System notifications** in the same settings to hear from Oakley while you do something else. When ACORN is in the background or Oakley is hidden, you get a notification with Oakley's picture when an answer is ready, when Oakley needs your OK or when it could not finish. Select it to come back to the chat. It never quotes your chat. ACORN Desktop has them on from the start; a browser asks you for permission first, and browsers on phones do not show them.

### What Oakley's face shows

<div role="img" aria-label="Oakley starts asleep. It is ready when you point at it, and asleep or bored when you leave it alone. When you send a message, Oakley answers: it thinks, starts an action, works in the workspace and thinks again when the action is done. If an action needs your OK, Oakley needs your answer. If you allow the action, Oakley works, and if you decline, it thinks again. You can cancel, and Oakley is ready at once. When the reply comes and the chat is open, it shows Answered, and is ready after 3 seconds. If the chat is closed, it shows New reply until you open the chat. If answering fails, it shows that something went wrong until you send another message.">

```pikchr
scale = 1
fontscale = 1.15
color = 0x183C43
$ink = 0x183C43
$userfill = 0xE8F1FB
$automatedfill = 0xE7F3E9
$forward = 0x00662C
box wid 8.2in ht 6.2in fill white color white thickness 0 at (3.2in,-2.0in)
Asleep: box "Asleep" bold "or bored" bold wid 1.1in ht 0.6in rad 0.08in fill $userfill thickness 0 at (0.7in,0)
Ready: box "Ready" bold wid 1.1in ht 0.5in rad 0.08in fill $userfill thickness 0 at (3.4in,0)
Answering: box wid 6.8in ht 2.35in rad 0.08in fill white color $forward thickness 0.012in at (3.3in,-2.0in)
text "Answering your message" bold ljust at Answering.nw+(0.15in,-0.2in)
Thinking: box "Thinking" bold wid 1.25in ht 0.5in rad 0.08in fill $automatedfill thickness 0 at (1.5in,-1.75in)
Working: box "Working in" bold "the workspace" bold wid 1.45in ht 0.6in rad 0.08in fill $automatedfill thickness 0 at (5.55in,-1.75in)
Asking: box "Needs your" bold "answer" bold wid 1.25in ht 0.6in rad 0.08in fill $automatedfill thickness 0 at (3.8in,-2.7in)
Answered: box "Answered" bold wid 1.25in ht 0.5in rad 0.08in fill $userfill thickness 0 at (0.8in,-4.15in)
News: box "New reply" bold wid 1.25in ht 0.5in rad 0.08in fill $userfill thickness 0 at (2.9in,-4.15in)
Stuck: box "Something" bold "went wrong" bold wid 1.25in ht 0.6in rad 0.08in fill $userfill thickness 0 at (5.25in,-4.15in)
Start: circle radius 0.07in fill $forward thickness 0 at (-0.3in,0)
arrow from Start.e to Asleep.w thick color $forward
arrow from Asleep.e+(0,0.12in) to Ready.w+(0,0.12in) thick color $forward
text "you point at it" at (2.05in,0.25in)
arrow from Ready.w+(0,-0.12in) to Asleep.e+(0,-0.12in) thick color $forward
text "you leave it alone" at (2.05in,-0.26in)
arrow from Ready.s+(0.2in,0) down until even with Answering.n thick color $forward
text "you send a message" ljust at (3.68in,-0.53in)
arrow from (3.2in,-0.825in) to Ready.s+(-0.2in,0) thick color $forward
text "you cancel" rjust at (3.12in,-0.53in)
Begin: circle radius 0.07in fill $forward thickness 0 at (0.25in,-1.75in)
arrow from Begin.e to Thinking.w thick color $forward
arrow from Thinking.e+(0,0.12in) to Working.w+(0,0.12in) thick color $forward
text "starts an action" at (3.5in,-1.5in)
arrow from Working.w+(0,-0.12in) to Thinking.e+(0,-0.12in) thick color $forward
text "action is done" at (3.5in,-2.01in)
arrow from Thinking.s+(0.15in,0) down until even with Asking.w+(0,0.12in) then to Asking.w+(0,0.12in) thick color $forward
text "needs your OK" at (2.42in,-2.44in)
arrow from Asking.w+(0,-0.12in) left until even with Thinking.s+(-0.15in,0) then to Thinking.s+(-0.15in,0) thick color $forward
text "you decline" at (2.42in,-2.97in)
arrow from Asking.e right until even with Working.s then to Working.s thick color $forward
text "you allow it" at (5.02in,-2.55in)
arrow from (0.8in,-3.175in) to Answered.n thick color $forward
text "reply comes," ljust "chat is open" ljust at (0.88in,-3.5in)
arrow from (2.9in,-3.175in) to News.n thick color $forward
text "reply comes," ljust "chat is closed" ljust at (2.98in,-3.5in)
arrow from (5.05in,-3.175in) to Stuck.n+(-0.2in,0) thick color $forward
text "it fails" rjust at (4.97in,-3.51in)
arrow from Stuck.n+(0.2in,0) to (5.45in,-3.175in) thick color $forward
text "you send" ljust "another message" ljust at (5.53in,-3.48in)
arrow from Answered.w left until even with (-0.55in,0) then up until even with (0,0.65in) then right until even with Ready.n then to Ready.n thick color $forward
text "after 3 seconds" at (1.4in,0.79in)
arrow from News.s down 0.3in then right until even with (6.95in,0) then up until even with Ready.e then to Ready.e thick color $forward
text "you open the chat" at (5.4in,0.14in)
```

</div>
<div data-pikchr-fit hidden></div>

*Each box is a state, with the words that Oakley shows when you point at it. Each arrow says what moves Oakley to the next state, and a dot shows where it starts. The frame holds the states that Oakley goes through to answer one message. About a minute after you last used it, Oakley falls asleep or gets bored, by chance. It also falls asleep when you switch to another browser tab, and using the chat wakes it too. Until it is connected, it says "Not connected" instead of "Asleep", "Bored" or "Ready".*

## What Oakley sees

With sharing on, every message carries:

- what you have open, such as a project, a plan or an entity in the graph, and your unsaved changes;
- the loaded projects and plans that are connected to it;
- all of the loaded data, on pages about the whole portfolio such as Portfolio, Planning and Graph;
- the notes that Oakley saved in earlier chats.

What does not fit in 256 KiB is listed by name, and Oakley reads it when it needs to. Images and PDFs are never sent. To send only your messages, turn sharing off. Oakley can then still move around the workspace, but cannot read your files. Nothing is sent before you allow messages.

> **Local models:** the loaded data can be longer than the context that a local model is started with, and the model then misses part of it. Raise the context length in Ollama's settings as far as your graphics card allows, or open one project before you ask.

## Have Oakley do something

Ask in your own words, such as "Fix the findings in this project", "Show me what is connected to this" or "Assess this project with ASPECT". The chat lists each step that Oakley takes. [Oakley's reply format](./oakley-replies.md) lists the actions and the JSON that a model answers with.

- **Edits** are unsaved changes in the Review editor. Select **Save** or **Discard** under the change in the chat, or do so in the editor. If you had unsaved changes of your own in that file, **Discard** in the chat drops only what Oakley changed. The editor shows the changes also when it is open in another window. Oakley saves a file itself only when you ask for that.
- **Deleting or renaming a file, discarding changes, or replacing a file that has your unsaved changes** waits for you to select **Allow** or **Decline**.
- **An ASPECT assessment** shows its chart in the chat. **Add to the project** puts it into the project's file as an unsaved change.
- **Cancel** stops Oakley at once. Steps that already ran stay done.
- **If Oakley stops before it finished**, ask it to go on. It knows which steps already ran.
- **A step marked as failed** says why when you open it, for example because a change was too large for one step. Oakley gets the same reason and can try another way.

Oakley also uses ACORN's [prompt templates](../cli-reference/commands/infer.md), the same ones as `acorn infer`. Ask it to explain something simply, extract claims, find gaps, suggest fixes, summarize, teach or translate, and it follows the matching template on what you have open.

Ask Oakley to remember something, and it saves a short note in this browser for later chats. To read or delete the notes, go to **Settings → Oakley assistant → Notes**.

After you reload the page, connect and allow messages again. The bearer stays the same.

## Check an answer

After an answer, select **Check this answer** below it. Oakley compares the answer with what it read for it and with what you have open. It quotes each statement that those contradict or do not support, along with the passage that shows it. If it finds none, it says "I found no mistakes."

- **The check is one more message** to the same model. It sends what Oakley read for the answer once more, and changes nothing in your workspace.
- **Only the last answer can be checked,** and only once. The button goes away when you ask something else, start a new conversation, change the connection, stop sharing or remove a loaded file. If the check fails, if Oakley did not check or if you cancel it, you can start it again.
- **A check can be wrong too.** It can miss a mistake or question something that is right. In our tests, Claude (`claude-opus-5-6`) found all 20 mistakes that we had put into answers and questioned none of 20 right ones.
- **Small local models may not check at all.** `llama3.1:8b` failed our test: it replied with a line such as "Checking my last answer..." and found nothing. When Oakley's reply neither repeats a part of the answer nor says "I found no mistakes.", the chat drops it and says that Oakley did not check its answer. Try again, or choose a larger model.

## Review a suggested change

For the selected file, Oakley can also propose a change without making it. You can decide in two places, and your file stays as it is until you save.

**In the Review editor,** suggested fixes are marked in blue. Step through them with **Prev** and **Next** in the **Fixes** row, as you do with issues, or point at a mark to see the text before and after. **Accept** applies the whole suggestion as an unsaved change, which is then marked in purple, as are edits that Oakley made itself. Undo takes it back and suggests it again. **Decline** removes the mark. This also works in full screen, and in an editor in another tab or window for as long as the workspace that opened it stays open.

**In the chat,** select **Accept** or **Decline** on each change. Accepting there edits a separate draft, which ACORN validates again:

- **In a browser,** select **Save to workspace** or **Download draft**.
- **In ACORN Desktop,** select **Save draft** and choose the file. An existing file is replaced only if it still holds the text that Oakley reviewed.

If the file already has unsaved changes in the Review editor, a change that you accept in the chat joins them. A draft that you started before waits until you save or discard those changes. After you save them, ACORN adds the changes of the draft to the saved text.

## Use another model

Oakley works with any provider that has an OpenAI-compatible Chat Completions API. Choose a model that is tuned to follow instructions.

| Model | Command |
| --- | --- |
| Another model in Ollama | `acorn serve assistant --model qwen3` |
| LM Studio | `acorn serve assistant --base-url http://127.0.0.1:1234/v1 --model MODEL` |
| A hosted provider | `acorn serve assistant --base-url https://api.example.com/v1 --model MODEL --provider-key-file KEY_FILE` |

Before you allow messages, Oakley shows where they go. This notice names the provider's host or the agent. To replace it, for example to say how long a hosted provider keeps messages, add `--privacy-notice "..."`.

**Settings → Oakley assistant → Set up an assistant service** writes these commands for you. Select the copy icon in the corner of a command to copy it.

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

The agent answers without its tools: ACORN turns off its file, command and web tools, and refuses a reply if the agent used one anyway. It sees only your messages and what you share, and it acts only through the workspace's own actions. The agent uses the model it is set to. To choose another, add `--model` with the name the agent lists.

Each request counts toward the allowance of your account with the agent. When Oakley works through several steps, one question takes several requests, at most nine.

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
