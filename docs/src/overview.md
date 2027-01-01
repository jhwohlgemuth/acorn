<style>
    img.banner {
        width: 240px;
        height: auto;
    }
    :is(.ayu, .coal, .navy) img.banner-light,
    :is(.light, .rust) img.banner-dark,
    html:not(.ayu, .coal, .navy, .light, .rust) img.banner-dark {
        display: none;
    }
</style>
<div align="center">
    <p>
        <img class="banner banner-light" src="_assets/banner-light.svg" alt="ACORN Banner" width="240" />
        <img class="banner banner-dark" src="_assets/banner-dark.svg" alt="ACORN Banner" width="240" />
    </p>
</div>

<div align="center">
  <div>
    <a href="https://code.ornl.gov/research-enablement/acorn">
        <img alt="gitlab" src="https://img.shields.io/badge/code.ornl.gov-read_the_code-00662C?style=for-the-badge&logo=gitlab&color=%2300662C
" height="20">
    </a>
    <a href="https://crates.io/crates/acorn-cli">
        <img alt="crates.io" src="https://img.shields.io/crates/v/acorn-cli.svg?style=for-the-badge&color=fc8d62&logo=rust" height="20">
    </a>
    <a href="https://code.ornl.gov/research-enablement/acorn/-/releases">
        <img alt="Releases" src="https://code.ornl.gov/research-enablement/acorn/-/badges/release.svg?style=flat-square" height="20">
    </a>
    <a href="https://www.aihonestybadge.com">
        <img alt="AI Assisted" src="https://www.aihonestybadge.com/badges/ai-assisted.svg" height="20">
    </a>
  </div>
</div>
<br/>

🌱 ACORN[^acronym] helps you describe research projects as data, check those records, and turn them into fact sheets, presentations and citations. The records are portable files called research activity data (RAD). You can keep them in version control and process them on your own computer.

The quickest way to start is the [browser workspace](browser/), which needs no installation. A command-line app and Rust libraries do the same work in scripts, CI and other software.

**[Open the workspace](../)** · [Try it with sample data](browser/#try-it-with-sample-data) · [Install the command line](getting-started.md#install-the-command-line)

![The browser workspace, showing a portfolio of sample research activities](_assets/browser/portfolio.webp)

ACORN keeps a project's description together with its identifiers, provenance and relationships, so people and software can read the record in context and see documented connections and gaps.

From one record, ACORN can write PDF, PowerPoint, HTML presentations, CFF, Markdown, JSON, YAML or ZON. The browser workspace makes presentations and converts metadata; PDF and PowerPoint export need the command line or the desktop app.

ACORN's validation, formatting, linking, and export workflows are deterministic. AI is optional. In the workspace, [Oakley](browser/oakley.md) answers questions and makes changes that you then save or discard. On the command line, ACORN can discover and download local GGUF models, configure them for OpenCode, VS Code, Goose, and llama-swap, and provide compatible agents with ACORN-specific operating instructions through [`acorn skill`](cli-reference/commands/skill.md).

> [!NOTE]
> **AI assistance disclosure, Level 4.** ACORN uses AI in accordance with [`VisidataMachineAssistanceLevel::Significant`](https://code.ornl.gov/research-enablement/acorn/-/blob/main/crates/acorn-schema/src/standard/rads/aspect/mod.rs#L154): humans author most project code, while AI tools may directly create or edit auxiliary files such as documentation and tests. Humans retain review and decision authority. AI-assisted contributions at this level must identify the model and version used and the responsible human operator in the contribution metadata.

[^acronym]: ACORN stands for "Accessible Content Optimization for Research Needs"

<br/>

![ACORN turns structured research data into reusable outputs](_assets/figures/acorn_io.png)

## Choose your trail

Start with the outcome closest to your work:

| I am a… | Start here | You will learn to… |
|---|---|---|
| New to ACORN | [Try the workspace with sample data](browser/#try-it-with-sample-data) | browse a portfolio, read a record, and check it |
| Researcher | [Follow the researcher trail](learn/researcher.md) | check, improve, link, and export a project record |
| Communicator | [Follow the communicator trail](learn/communicator.md) | turn a project record into a fact sheet or presentation |
| Project manager | [Follow the project manager trail](learn/project-manager.md) | review project updates, plans, and status reports |
| Developer | [Build with ACORN](learn/developer.md) | use schemas, prompt and model APIs, agent skills, external Python bindings, and WebAssembly |
| Platform engineer | [Operate ACORN](learn/platform-engineer.md) | operate local models, agent tools, runners, and automation services |

Not sure yet? The [role guide](learn/) shows every trail at a glance.

## Explore ACORN

Choose a route to explore its concepts and commands.

### Browser workspace

[Open your data](browser/open-data.md) · [portfolio](browser/portfolio.md) · [metadata tools](browser/metadata.md) · [graph and map](browser/analyze.md) · [plans](browser/planning.md) · [Oakley](browser/oakley.md)

### Research activity data

```pikchr
scale = 0.8
circle radius 0.07in fill 0x00662C thickness 0
arrow right 0.635in thick color 0x00662C
box "Research activity data" wid 1.35in ht 0.42in rad 0.08in fill white thickness 0
arrow right 0.635in thick color 0x00662C
Check: box "Check and format" wid 1.25in ht 0.42in rad 0.08in fill white thickness 0
arrow right 0.635in thick color 0x00662C
Linked: box "Linked data" wid 1.0in ht 0.42in rad 0.08in fill white thickness 0
arrow right 0.635in thick color 0x00662C
End: circle radius 0.1in fill white thickness 0
circle radius 0.05in fill 0x00662C thickness 0 at End
Artifacts: box "Shareable artifacts" wid 1.25in ht 0.42in rad 0.08in fill white thickness 0 at Linked+(0,-0.65in)
arrow from Check.e right 0.317in then down until even with Artifacts then to Artifacts.w thick color 0x00662C
arrow from Artifacts.e right 0.317in then up until even with End then to End.w thick color 0x00662C
```

[Explore: research activity data](concepts/acorn.md) · [check and format](cli-reference/commands/check.md) · [linked data](cli-reference/commands/link.md) · [shareable artifacts](cli-reference/commands/export.md)

### Persistent identifier lifecycle

```pikchr
scale = 0.8
circle radius 0.07in fill 0x00662C thickness 0
arrow right 1.129in thick color 0x00662C
box "Research activity data" wid 1.35in ht 0.42in rad 0.08in fill white thickness 0
arrow right 1.129in thick color 0x00662C
box "Persistent identifiers" wid 1.4in ht 0.42in rad 0.08in fill white thickness 0
arrow right 1.129in thick color 0x00662C
End: circle radius 0.1in fill white thickness 0
circle radius 0.05in fill 0x00662C thickness 0 at End
```

[Explore the persistent identifier lifecycle →](concepts/persistent-identifiers.md)

### Local AI and agent tooling

```pikchr
scale = 0.8
circle radius 0.07in fill 0x00662C thickness 0
arrow right 0.72in thick color 0x00662C
box "Model Catalog" wid 1.05in ht 0.42in rad 0.08in fill white thickness 0
arrow right 0.72in thick color 0x00662C
box "Local GGUF Models" wid 1.25in ht 0.42in rad 0.08in fill white thickness 0
arrow right 0.72in thick color 0x00662C
box "Agent And Inference Apps" wid 1.55in ht 0.42in rad 0.08in fill white thickness 0
arrow right 0.72in thick color 0x00662C
End: circle radius 0.1in fill white thickness 0
circle radius 0.05in fill 0x00662C thickness 0 at End
```

[Explore: local models](cli-reference/model-workflows.md) · [application sync](cli-reference/commands/sync.md) · [agent skill](cli-reference/commands/skill.md) · […but is it agentic?](concepts/agentic.md)
