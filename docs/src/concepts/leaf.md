# LEAF Design System

**Layouts and Elements for Accessible Frontends** (LEAF) is the design system behind the ACORN browser workspace. Leaves are the part of an oak that people see first, and LEAF is that part of ACORN. Use it to give another website or app the same look and the same accessible behavior.

[Browse the components in Storybook](https://www.jasonwohlgemuth.com/acorn/design/) or [add LEAF to a project](../packages/leaf.md).

| Part | What it covers | Where to find it |
| --- | --- | --- |
| **Layouts** | Page patterns that combine elements into a working page | `components.json` |
| **Elements** | Component recipes, with keyboard, focus and state rules | `components.json` |
| **Tokens** | Color, type, size and timing values | `tokens/tokens.css`, `tokens/foundations.json` |
| **Themes** | Five color themes, with icons and artwork | `themes/themes.json`, `assets/` |

LEAF describes how an interface looks and behaves. It is not a component library, and it does not include ACORN's routing, storage, validation, desktop features or agent chat.

## Themes

<div class="leaf-themes">
<div class="leaf-theme" data-leaf-theme="dark" style="--canvas:#1f2229;--card:#252931;--border:#3c414e;--text:#abb2bf;--link:#61afef"><div><strong>Dark</strong><span>Body text</span><u>Link</u></div></div>
<div class="leaf-theme" data-leaf-theme="light" style="--canvas:#f7f8fa;--card:#fff;--border:#d6dae1;--text:#242931;--link:#00662c"><div><strong>Light</strong><span>Body text</span><u>Link</u></div></div>
<div class="leaf-theme" data-leaf-theme="retro" style="--canvas:#c7d1a4;--card:#d3dbb2;--border:#3d4a24;--text:#2c3618;--link:#2c3618"><div><strong>Retro</strong><span>Body text</span><u>Link</u></div></div>
<div class="leaf-theme" data-leaf-theme="uswds" style="--canvas:#fff;--card:#fff;--border:#adadad;--text:#1b1b1b;--link:#005ea2"><div><strong>USWDS</strong><span>Body text</span><u>Link</u></div></div>
<div class="leaf-theme" data-leaf-theme="grid" style="--canvas:color-mix(in srgb,var(--grid-accent) 3%,#080d16);--card:color-mix(in srgb,var(--grid-accent) 8%,#111d2b);--border:color-mix(in srgb,var(--grid-accent) 30%,#1a3244);--text:#d2e9ed;--link:var(--grid-accent);--grid-accent:#64dbea"><div><strong>Grid</strong><span>Body text</span><u>Link</u></div></div>
</div>

Dark is the default. Set `data-theme` on the `.workspace` element to choose another theme:

| Theme | `data-theme` | Character |
| --- | --- | --- |
| Dark | Leave it off | Quiet, low-glare surfaces and blue links |
| Light | `light` | White surfaces with ACORN green links and focus rings |
| Retro | `retro` | Monospaced type on handheld-console olive |
| USWDS | `uswds` | U.S. Web Design System 3.14.0 colors and icons |
| Grid | `grid` | Dark neon; `data-grid-accent` can also be `clu`, `neon`, `quorra` or `rinzler` |

> [!IMPORTANT]
> The USWDS theme does not make a site an official government website. Do not present it as one.

## Tokens

A token is a named value, such as `--canvas` for the page background. Use tokens instead of copying colors, and every theme works without extra styles.

| Tokens | Purpose |
| --- | --- |
| `--canvas`, `--side`, `--card`, `--code` | Backgrounds for pages, sidebars, cards and code |
| `--text`, `--muted`, `--heading`, `--border` | Text and dividers |
| `--link`, `--hover`, `--active`, `--focus` | Links, hovered and selected items, and focus rings |
| `--status-active`, `--status-paused`, `--status-completed`, `--status-canceled` | Activity status |
| `--font-family`, `--font-size-base`, `--radius-control`, `--control-min-height`, `--duration-hover` | Type, shape, control size and motion |

```css
.notice {
  background: var(--card);
  border: 1px solid var(--border);
  color: var(--text);
}
.notice a:focus-visible {
  outline: var(--focus-outline-width) solid var(--focus);
}
```

## Elements

A recipe lists the HTML elements, states, keyboard behavior, size limits and tokens a component needs. Build it with any framework, or none.

- **Actions and input:** buttons, links, fields, search fields and toggle groups
- **Navigation:** sidebar, tabs, disclosure and file tree
- **Content:** cards, tables, badges, status messages, details drawer and Portfolio
- **Specialized:** results and charts, editor diagnostics, map controls and the Oakley avatar

## Layouts

A layout, called a pattern in the package, combines elements into a larger part of a page:

- **Workspace navigator:** sidebar, file tree and content area
- **Portfolio explorer:** search, filter and browse research activities
- **Research intake form:** labeled fields with a validation summary
- **Validation report:** results with severity counts and filters
- **Details dialog:** one record opened from a table row

## Accessibility

Tokens alone do not make a page accessible. A page built with LEAF must also:

- Use native buttons, links, fields and tables before ARIA roles.
- Keep a visible focus ring on everything that can receive focus.
- Show state with text, shape or an attribute as well as color.
- Link each error message to its field.
- Move focus into a drawer when it opens, close it with <kbd>Escape</kbd>, and return focus to the control that opened it.
- Give every chart and map an equivalent in text or a table.
- Remove animation when the reader asks for reduced motion.

These rules do not replace testing. Check your finished page with a keyboard, a screen reader and an automated tool.

## Build with an agent

The [ACORN skill](../cli-reference/commands/skill.md) teaches a coding agent to build apps and pages with LEAF. After installing it, start with the layout:

```text
Use $acorn to scaffold a web app with the LEAF design system. Start with the layout only: a sidebar, a header, a content area and a Home page, working in every LEAF theme and on a phone. Ask me for the app's name and its main pages first.
```

Then add one part at a time, such as a page, tabs, a table with details, a form, a map or settings:

```text
Use $acorn to add a geospatial page to this LEAF app. Show my locations on a map with LEAF layer controls, and list the same locations in a table. Recommend a map library and ask before adding it.
```

The [Skills page](https://www.jasonwohlgemuth.com/acorn/skills) of the browser workspace has a prompt for each part.

## Next step

[Add LEAF to a project](../packages/leaf.md) covers downloading, checking, using and updating the package.
