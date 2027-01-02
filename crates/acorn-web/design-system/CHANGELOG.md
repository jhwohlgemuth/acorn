# Changelog

Release notes for LEAF, the ACORN Workspace Design System. Versions follow the compatibility policy in [`contract.md`](contract.md) and are independent of ACORN's own version. Breaking changes are marked **Breaking**.

## 0.1.0

First release.

- 38 tokens and five themes (Dark, Light, Retro, USWDS and Grid with four accents) as CSS and JSON.
- 34 local SVG assets with license texts.
- 20 component recipes and seven page patterns with semantics, states, keyboard behavior and responsive limits.
- Dashboard tiles in the Portfolio recipe: one title and content frame on a 12, 6 or 2 column grid, with a labelled group of controls, a corner grip, a grid to choose a size from and a keyboard-operated handle while editing, popups that explain the part people point at, and content for one number, ranked bars, a donut with fixed category colors, a line over time, shares of a whole on tracks, a list of recent updates, or a table. A Settings section holds the dashboard choices, an icon bar above the tiles places tiles freely, adds them and opens the dashboard in a new tab, and a tile picker dialog lists every tile by purpose.
- A Settings section in the Disclosure recipe that ends with a Reset button, disabled while every choice is the default.
- Oakley's dock in the Oakley avatar recipe: a tab with the avatar, centered on the right, bottom or top edge, that moves with the chat sliding out from that edge and forms one shape with it. Both float over the page and change no layout; at the right edge they stand beside an open details drawer. The avatar and a hidden status say what Oakley is doing, and the tab is tinted when Oakley needs attention. When nobody uses Oakley for a while, it falls asleep or looks bored, by chance, and it wakes when someone points at or focuses the dock. While it sleeps, three Zs, smaller along a curve to the right and down, appear one at a time every 12 seconds. While the chat is open, it looks at the message box while that has focus, and otherwise around at the parts of the chat and at what people do there. `data-oakley-look` points its eyes in one of eight directions in both drawings, and `data-oakley-curious` widens them when someone points at a starter question. `data-oakley-reaction` names a short action that plays once over the state: a stretch when Oakley wakes, a hop when the chat opens, a nod when a message is sent, a double blink after an answer, a wiggle when everything checked is valid and a wink when the chat closes. Buttons in the chat line up on the right. The chat can also fill a tab or window of its own, where its text keeps a readable width; the dock then brings that window to the front.
- Oakley's system notification in the Oakley avatar recipe: its smooth or pixel picture, its name and one short sentence, for when nobody can see the dock.
- Oakley's connection overview in the Oakley avatar recipe: a line below the chat's message box with an icon and words for whether Oakley can answer, what answers and what it can get, and a link to its settings.
- Oakley's answer check in the Oakley avatar recipe: a button below the last answer that has Oakley compare the answer with what it read for it. It shows only while the answer can be checked, and pressing it moves focus to the conversation.
- Oakley's place and look: two choices of the same size in the Oakley avatar recipe, side by side while both fit, with each label above its control. Place docks Oakley at the right, bottom or top edge; look follows the theme or keeps the smooth or retro drawing in every theme.
- Identifiers in the Results recipe: rows grouped by file inside one bordered section, with Copy and Inspect buttons, and a lookup that shows where an identifier leads and how to cite it. An inspected identifier heads a bordered group with its status, type and links, and its citation is a plain-text code block with a copy button.
- The Details drawer recipe: the whole screen on phones held either way; elsewhere 45% of the window up to 760px until someone resizes it, and full-screen images that are each scaled up or down to the largest size that fits the window. An Assets list has a card for each file with Download and Full screen buttons in its corner, and shows text, code and diagram source as code blocks with a copy button.
- Rename and delete buttons for single files in the File tree and Details drawer recipes. They are always visible and sit close to the file name; on touch screens they are 44px and line up at the end of the row. The name and its buttons share one highlight.
- ACORN and ASPECT in interface text are `abbr` elements whose title is the full name, with a dotted underline in running text and none in controls, headings and the banner.
- Navigation through issues and fixes in the Editor diagnostics recipe: one bar for each, with the same look in the page, in full screen and in a tab of its own. Fixes that wait for a decision are marked in blue and have Accept and Decline buttons; fixes already in the unsaved text are marked in purple. Each bar keeps its own place. After a decision, the Fixes bar goes on to the next fix that waits for one, and the keyboard stays in it.
- The notice about unsaved edits appears at the bottom right, or in another corner when it would cover the open chat or the editor's controls there. Notifications make room for it.
- Guidance for coding agents in `AGENTS.md` and `agent-manifest.json`.
- HTML and Dioxus examples with navigation, a form, a table, a searchable Portfolio, and a details drawer with tabs.
- A static Storybook under `storybook/`.

Not included: Graph and Terminal recipes, interactive components, and any ACORN routing, session or host behavior.
