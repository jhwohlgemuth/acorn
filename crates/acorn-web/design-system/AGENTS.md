# Building pages with LEAF, the ACORN Workspace Design System

LEAF stands for Layouts and Elements for Accessible Frontends. This guide is for agents and people who build pages that look and behave like the ACORN workspace without using ACORN's application code. `agent-manifest.json` is the machine-readable version of these rules. If the two disagree, the manifest wins.

## Read these files

| File | What it gives you |
| --- | --- |
| `tokens/tokens.css` | Every color, font, radius, size and timing value as a CSS custom property, with one block per theme and per Grid accent. |
| `tokens/foundations.json` | What each token means, plus every asset and its license. |
| `themes/themes.json` | The five themes (Dark is the default, then Light, Retro, USWDS and Grid), what each one overrides, and the behavior that stays inside ACORN. |
| `components.json` | Component recipes and page patterns. Each one gives semantics, states, keyboard behavior, responsive limits, the tokens it needs and its portability limits. |
| `examples/html/` | A working static page built only from package files. |
| `examples/dioxus/` | The same layout as a standalone Dioxus crate that uses no ACORN crate. |

Use only package files: nothing from `crates/acorn-web/src`, `assets/app.css`, or the network.

## Steps

1. Link `tokens/tokens.css`, then your own stylesheet. Style everything through `var(--token)`. `examples/html/styles.css` is a starting point you can copy.
2. Put the page inside one `.workspace` element. Leave `data-theme` off for Dark, or set it to `light`, `retro`, `uswds` or `grid`. For Grid, `data-grid-accent` can also be `clu`, `neon`, `quorra` or `rinzler`.
3. Choose a pattern from `components.json`, then build each component in it from its recipe's `semantics.elements`, `states` and `keyboard`.
4. Your page has to provide the behavior a recipe lists under `behavior.consumer`. Behavior listed under `behavior.nonportable` stays inside ACORN, so don't imitate it or claim it.

## Required

- Use native elements first, and keep a visible `:focus-visible` outline in `--focus`.
- Show selection with `aria-pressed`, errors with `aria-invalid` plus a linked message, and outcomes with `role="status"`.
- Give every chart or map a text or table equivalent.
- Never show state by color alone. Under `prefers-reduced-motion`, remove animation.

## Prohibited

- Don't claim the page has ACORN routing, storage, validation, desktop commands, WebMCP tools or agent chat.
- Don't present the USWDS theme or flag as an official government website.
- Don't load assets from the network or include real research records, credentials or session data.

## Check your page

Run `node crates/acorn-web/design-system/build.mjs --check` after you change package files. `node --test crates/acorn-web/design-system/examples/html/consumer.test.mjs` shows how to check that a consumer uses only package inputs, has the right theme colors, works from the keyboard and has no serious axe findings.
