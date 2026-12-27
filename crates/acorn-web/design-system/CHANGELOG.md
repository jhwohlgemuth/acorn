# Changelog

Release notes for LEAF, the ACORN Workspace Design System. Versions follow the compatibility policy in [`contract.md`](contract.md) and are independent of ACORN's own version. Breaking changes are marked **Breaking**.

## 0.1.0

First release.

- 38 tokens and five themes (Dark, Light, Retro, USWDS and Grid with four accents) as CSS and JSON.
- 31 local SVG assets with license texts.
- 20 component recipes and seven page patterns with semantics, states, keyboard behavior and responsive limits.
- Dashboard tiles in the Portfolio recipe: one title and content frame on a 12, 6 or 2 column grid, with a labelled group of controls, a corner grip and a keyboard-operated handle while editing, and with content for one number, ranked bars, a donut with fixed category colors, a line over time, shares of a whole on tracks, a list of recent updates, or a table. A tile picker dialog lists every tile by purpose.
- Guidance for coding agents in `AGENTS.md` and `agent-manifest.json`.
- HTML and Dioxus examples with navigation, a form, a table, a searchable Portfolio, and a details drawer with tabs.
- A static Storybook under `storybook/`.

Not included: Graph and Terminal recipes, interactive components, and any ACORN routing, session or host behavior.
