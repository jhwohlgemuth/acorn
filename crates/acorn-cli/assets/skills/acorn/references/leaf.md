# LEAF design system

LEAF (Layouts and Elements for Accessible Frontends) is the design system of the ACORN browser workspace. Leaves are the part of an oak that people see first, and LEAF is that part of ACORN. Use it to give a web page or app the workspace's look and accessible behavior.

LEAF contains tokens, five themes, artwork, component recipes and page patterns. It is not a component library: it has no ACORN routing, storage, validation, desktop commands or agent chat. Its package ID is `acorn-workspace-design-system`.

## Get the files

Download version 0.1.0 from ACORN's GitLab package registry and check it. LEAF is not on npm, so do not invent an install command or a CDN link.

```shell
url=https://code.ornl.gov/api/v4/projects/16689/packages/generic/acorn-workspace-design-system/v0.1.0
curl --fail -LO "$url/acorn-workspace-design-system-0.1.0.tar.gz" -LO "$url/SHA256SUMS"
sha256sum --check --ignore-missing SHA256SUMS
```

If the download fails, build the archive from an ACORN checkout (<https://code.ornl.gov/research-enablement/acorn>) with Node.js 22 or later. `node crates/acorn-web/design-system/scripts/package.mjs` writes it to `target/design-system/`.

Unpack it into your project, such as `vendor/leaf/`, and keep `licenses/`. Record the version. Do not edit the unpacked files; put your own styles in your own stylesheet.

If you cannot get the files, stop and say so. Do not recreate token values from memory.

## Read before building

Read `AGENTS.md` in the unpacked `package/` folder first, then only what the page needs. When files disagree, `agent-manifest.json` wins.

| File | Use |
| --- | --- |
| `tokens/tokens.css` | Colors, fonts, sizes and timing as CSS custom properties, for each theme |
| `tokens/foundations.json` | What each token and asset is for |
| `themes/themes.json` | Theme IDs and what each theme changes |
| `components.json` | Recipes and patterns: elements, states, keyboard, responsive limits |
| `examples/html/`, `examples/dioxus/` | Working pages to start from |

## Build a page

1. Link `tokens/tokens.css`, then your stylesheet. Copy `examples/html/styles.css` as a starting point.
2. Put the page in one `.workspace` element. Omit `data-theme` for Dark, or set `light`, `retro`, `uswds` or `grid`. Grid also takes `data-grid-accent`: `clu`, `neon`, `quorra` or `rinzler`.
3. Pick the closest pattern: `workspace-navigator`, `portfolio-explorer`, `research-intake-form`, `validation-report` or `details-dialog`.
4. Build each component from its recipe's `semantics.elements`, `states` and `keyboard`.
5. Write the behavior listed under `behavior.consumer`. Leave out anything under `behavior.nonportable`.

```html
<link rel="stylesheet" href="vendor/leaf/package/tokens/tokens.css">
<link rel="stylesheet" href="styles.css">
<div class="workspace" data-theme="light">
  <a class="skip-link" href="#main">Skip to main content</a>
  <nav class="sidebar" aria-label="Primary"><a class="nav-item" href="#main" aria-current="page">Home</a></nav>
  <main id="main" tabindex="-1">
    <h1>Field notes</h1>
    <section class="card" aria-labelledby="recent"><h2 id="recent">Recent</h2><p class="muted">No notes yet.</p></section>
  </main>
</div>
```

`tokens.css` only defines values. Classes such as `card` and `sidebar` get their look from your stylesheet.

For Dioxus, use the same markup in `rsx!` and the same CSS, as `examples/dioxus/` does. Do not depend on `acorn-web`; its components need ACORN's private state.

## Build an app

Build the layout first and check it, then add one part at a time. Follow the framework, router and file layout the project already uses. If it has none, use plain HTML with one file per page.

| Part | Start from | Your app provides |
| --- | --- | --- |
| Layout | `workspace-navigator` pattern without its file tree, `navigation` recipe | One shared shell with a skip link, sidebar, header and `main`; a sidebar that still works at 390 pixels |
| Page | The closest pattern, or `cards` | An address, a document title, one `h1`, and a sidebar link with `aria-current="page"` |
| Tabs | `navigation` recipe | Arrow keys, Home, End and roving `tabindex`; one labeled `tabpanel` per tab |
| Table with details | `details-dialog` pattern | Sorting, the empty row, and moving focus into the drawer and back |
| Form | `research-intake-form` pattern | Validation, and what happens on submit |
| Geospatial | `map` recipe for layer controls and legend | The map itself, its data, visible attribution, fallback text, and a table of the same locations |
| Settings | `fields` and `toggle-groups` recipes in `cards` | Applying and saving each choice |

- Use tabs for views of one subject and pages for separate subjects. Do not put main navigation in tabs.
- LEAF has no map engine. Recommend a library, ask before adding it, and bundle it with its data instead of loading either from a CDN. Ask before using an online tile service.
- LEAF has no settings recipe. Offer the themes in `themes/themes.json`, save the choice in `localStorage`, and set `data-theme` before the page first paints. Keep working with the default if storage is blocked or holds an unknown value.
- After adding a part, check that existing pages, their links and every theme still work.

## Rules

- Style with `var(--token)`, never a copied color, so every theme works.
- Use native elements first. Keep a visible `:focus-visible` outline in `--focus`.
- Show selection with `aria-pressed`, invalid fields with `aria-invalid` and a linked message, and outcomes with `role="status"`. Never use color alone.
- Give each chart or map a text or table equivalent. Turn off animation under `prefers-reduced-motion`.
- Load nothing from the network, and use made-up data in examples.
- There is no Graph or Terminal recipe. If you design one, do not present it as part of LEAF.
- Do not present the USWDS theme or flag as an official government website.

## Check the page

Open it and check every theme it offers, keyboard use from start to end, 200% zoom, a 390-pixel width and reduced motion. Look for literal colors in your stylesheet and for network requests. Run an accessibility checker such as axe, and say that a clean result does not prove conformance.
