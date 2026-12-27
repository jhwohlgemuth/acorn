# 🧩 Skill

<blockquote class="blockquote-tag acorn-nutshell">
<p class="blockquote-tag-title acorn-nutshell-title">In a nutshell</p>
<p>Extract ACORN's bundled agent instructions with <code>acorn skill</code>.</p>
</blockquote>

```sh
acorn skill
```

The command writes the bundled `SKILL.md` and the reference files that it links to into ACORN's platform cache directory, prints the path of `SKILL.md`, and attempts to copy agent instructions to the clipboard. A clipboard warning does not remove the extracted files; use the printed path when clipboard access is unavailable, such as in a headless session.

## What the skill enables

The extracted skill gives compatible AI agents a current, task-oriented guide to ACORN's schemas, commands, dry-run conventions, artifact checks, and offline behavior. It directs agents to verify syntax against the installed CLI or generated command help instead of inventing fields and flags.

The skill also helps an agent start a new Rust command-line app that follows ACORN's design decisions and quality checks. The app takes its help style, shared options, logging and exit codes from the `acorn-sdk` crate. The skill can also scaffold web apps and add pages to them with LEAF (Layouts and Elements for Accessible Frontends), the design system of the ACORN browser workspace. These guides are separate reference files, so keep them beside `SKILL.md` when you copy the skill somewhere else.

`acorn skill` does not launch an agent, invoke a model, or grant access to files and services. It produces instructions that a user can load into a compatible agent under that agent's existing permissions.

## Release-matched bundles

The canonical source is `crates/acorn-cli/assets/skills/acorn/`. From the checkout, `make web-skill` stages the complete tracked folder, raw `SKILL.md`, `acorn-skill.zip`, and `manifest.json` under `target/acorn-skill/`. The browser release build includes the same bundle under `acorn-skill/`; the Skill download interface and native desktop export remain planned.

The manifest records the workspace app version, Git source revision, source-dirty flag, content-derived skill revision, per-file SHA-256 hashes and archive/definition hashes. Compare those values with the selected release before replacing a user-managed agent copy. Retain an earlier matching bundle for rollback. App updates or removal do not replace or delete exported copies. The CLI continues to extract the same canonical definition through `acorn skill`.

<p class="acorn-next"><strong>Next stop:</strong>&nbsp;Explore library integration on the <a href="../../learn/developer.md">Developer trail</a>.</p>
