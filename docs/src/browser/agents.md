# Work with AI agents

AI is optional in the workspace, and every page works without it. There are three ways to use it:

| You want to | Use |
| --- | --- |
| Ask questions and have changes made in the workspace | [Oakley](./oakley.md), the built-in chat assistant |
| Let an agent in your browser run ACORN's checks | [WebMCP tools](#webmcp-tools) |
| Teach a coding agent to work with research metadata | [Agent skills](#agent-skills) |

## WebMCP tools

WebMCP is an experimental way for a web page to offer tools to an AI agent in the same browser. The **WebMCP** page says whether your browser supports it and lists ACORN's tools, such as validating a record, converting metadata or comparing two documents. Most tools link to the page where you can do the same yourself.

In Chrome, turn on `chrome://flags/#enable-webmcp-testing` and reload the workspace. In other browsers the badge at the foot of the sidebar says **unsupported**, which affects nothing else.

The tools run on your device, use only the text that the agent gives them, and change nothing in your workspace. The agent may send that text and the results to its own model.

Developers can find each tool's input and output in [WebAssembly development](../packages/acorn-web.md#webmcp-browser-tools).

## Agent skills

A skill is a set of instructions that a coding agent reads before it does a task. The **Skills** page offers four, with install steps and example prompts for Codex, Claude Code, GitHub Copilot and OpenCode.

![The Skills page, with tabs for four skills, a choice of agent, and prompts to copy](../_assets/browser/skills.webp)

| Skill | Helps an agent |
| --- | --- |
| ACORN | Write, check, link and convert research metadata |
| Planning | Write and maintain the plans that [Planning](./planning.md) shows |
| Praxis | Write and review Rust code |
| Diagrams | Draw process diagrams in Pikchr and Mermaid |

Choose your agent at the top of the page, copy a prompt and paste it into the agent. ACORN never changes your agent's folders, so update an installed skill yourself when you want a newer one. With the command line installed, [`acorn skill`](../cli-reference/commands/skill.md) saves the ACORN skill and prints where it is.

<p class="acorn-next"><strong>Next stop:</strong>&nbsp;Set up <a href="oakley.md">Oakley</a>.</p>
