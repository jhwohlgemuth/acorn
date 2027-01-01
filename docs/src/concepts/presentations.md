# 🎞️ Presentations
<blockquote class="blockquote-tag acorn-nutshell">
<p class="blockquote-tag-title acorn-nutshell-title">In a nutshell</p>
<p>Turn projects, a plan or an Epic into one HTML file that presents in any browser, without a network.</p>
</blockquote>

ACORN makes [RevealJS](https://revealjs.com) presentations from content you already maintain. The slides come from the source, so a presentation is refreshed by creating it again rather than by editing it.

## Create one

In the [browser workspace](../browser/portfolio.md#make-a-presentation), choose **Present** on Portfolio or in a details drawer:

| Place | Presentation |
| --- | --- |
| Portfolio, **Batch Actions** | The validated projects you select, in the order you set |
| A project's details | That project |
| A plan's or Epic's details | That plan, or the Epic with its child plans |

With several projects, drag a row by the handle on its left to change the slide order, or use its up and down buttons. With the handle focused, the up and down arrow keys do the same. **×** leaves a project out; **Left out** lists it so you can add it back in its old place.

Pick a slide template and a theme from thumbnails. Each one is the first slide of your own presentation, drawn with that choice; a diagram that is not saved yet appears as a plain stand-in. The dialog lists the slides, what a slide template leaves out and any diagram files it will add before you create anything. Only validated projects can be presented.

In a browser, **Open presentation** shows the slides in a new tab, and **Download HTML** saves them as one file. The browser keeps the last four presentations you opened, so reloading the tab shows the same slides. If the browser blocks the new tab, use the link in the dialog. The desktop app offers the download only.

From the command line:

```sh
acorn export /path/to/index.json --format revealjs
acorn export /path/to/project/ --format revealjs --combine
acorn export .wiki/features/my-plan.md --format revealjs --theme acorn-light
```

See [Export](../cli-reference/commands/export.md#revealjs-presentations) for every option.

## Slide templates

| Template | Source | Shows |
| --- | --- | --- |
| `project-brief` | One project | About four slides: mission beside the lead image, challenge and approach, impact and achievements, then people, contact and references |
| `research-highlight` | One or several projects | One dense slide for each project in the arrangement of the PowerPoint highlight template: achievement, impact and approach beside an image and credits |
| `project-highlights` | One or several projects | One summary slide for each project: mission and impact beside a large image |
| `portfolio-review` | Several projects | Contents and, for three projects or more, charts of their status, maturity, funders and keywords; where projects have ASPECT metadata, their levels beside a chart of the averages, then the chart and levels of every project one below another; then each project with its ASPECT levels beside its profile and its challenge, approach, achievements and research focus below it, and closing contacts and references |
| `plan-review` | Plan | Outcome with the diagrams below it, the phases in order one step at a time with a table of them below, then blockers, risks and acceptance criteria |
| `epic-overview` | Epic | Shared outcome with the diagrams below it, child plan status with a chart of remaining hours and each summarized child plan below, then blocked work and coordination |

Related content shares a slide when it fits. Text is larger on slides with little content and slightly smaller when that keeps a slide whole or saves a slide with only a few lines; anything longer continues on a slide below. A block of code stays on one slide unless it is taller than the slide. The themes are `acorn-dark`, `acorn-light`, `ornl` and `uswds`. The `ornl` theme uses the ORNL brand colors and puts the ORNL and U.S. Department of Energy logos in a green band at the foot of every slide.

Slides run in two directions. Right moves to the next topic and down opens the detail below the current one, so you can give a short talk along the top and go deeper where people ask. Content that continues is always below the slide it started on. For a flat deck with one slide for each project, use `project-highlights` or `research-highlight`.

You can also use your own slide template: choose **Use your own slide template** in the dialog, or pass a path ending in `.json` to `--template`. It is a JSON file of up to 64 KiB that names the layouts and content of each slide, and optionally a `heading` for a slide that combines several kinds of content or `"direction": "down"` to put a slide below the one before it. It cannot add styles, scripts or text. Start from a copy of a [built-in template](https://code.ornl.gov/research-enablement/acorn/-/tree/main/crates/acorn-export/assets/templates) and give it another `id`.

A slide can also hold Markdown you write yourself. Give it a `heading`, `"layout": "list"` and a `markdown` text, for example for an agenda:

```json
{ "layout": "list", "heading": "Agenda", "markdown": "- Goals\n- Results <!-- .element: class=\"fragment\" -->" }
```

It fills one slide and is not continued on another, so ACORN warns when the text may not fit.

A template can also explain terms of your own with a `glossary`, which comes before the meanings ACORN finds:

```json
"glossary": { "SNS": "Spallation Neutron Source, a user facility at ORNL" }
```

## Plugins

Presentations include the RevealJS plugins their slides need; only the topic bar is off until you turn it on, because it takes room from the slides. Under **Plugins**, the dialog shows what each one does, its key, and whether your slides need it. Plugins your slides have no use for are unselected; when you change the projects or the slide template and one becomes useful, it comes back as you had it. Turn one off there, or with `--plugins` or `--no-plugins` on the command line.

| Plugin | What it does |
| --- | --- |
| `menu` | <kbd>M</kbd>, or the button at the top left, lists the slides to jump to |
| `simplemenu` | A bar above the slides names 3 to 10 topics to jump to. Off by default |
| `verticator` | Dots at the right edge show how many slides are below a topic, and where you are |
| `search` | <kbd>Ctrl</kbd>+<kbd>Shift</kbd>+<kbd>F</kbd> finds text in the slides |
| `pointer` | <kbd>Q</kbd> turns the mouse pointer into a red dot, and back |
| `zoom` | <kbd>Alt</kbd>+click (<kbd>Ctrl</kbd>+click on Linux) magnifies part of a slide, and again to return |
| `copycode` | Copies source code from a button that shows when you point at it |
| `glossary` | Explains a dotted-underlined abbreviation when you point at it, tap it or reach it with <kbd>Tab</kbd> |
| `references` | Shows a publication when you point at its number, such as [2]; press the number to keep it open and go to the list |
| `sequence` | Walks through the phases of a plan on one slide, one at a time: the slide takes the name and status of each phase, above its place in the plan. Printed slides list every phase instead |
| `tablechart` | Draws the charts of a portfolio or an Epic from their tables |
| `math` | Typesets formulas: `$E = mc^2$` in a line, `$$…$$` on its own. Prices such as $5 stay text. |
| `highlight` | Colors source code in fences that name a language |
| `markdown` | Shows Markdown slides from your own slide template, with items that appear one by one |

**ASPECT profiles** draw portability, maturity, autonomy and motivity as quarter circles in the colors of the [ASPECT framework](./aspect/). A quarter grows evenly with its level, up to 5, and never reaches the edge of the gray disc, so every chart has the same margin. The names beside a chart are its color key. A quarter is empty at level 0 or when the project states no level; the text beside the chart tells which. Maturity groups technology readiness levels (TRLs) into five steps; the slide of a project also names its TRL and the data it uses. PDF and PowerPoint exports and a project's details in the browser workspace draw the same chart. The averages need two projects or more with levels.

Without `sequence` or `tablechart`, the same slides show a numbered list or a table with bars.

**References** are the works your projects name in `pid`, `related` and `outputs`, and the DOI, arXiv, ARK, Handle and SWHID identifiers in their text. ACORN recognizes each one however it is written and lists it once, with a link where the identifier has an address. In a portfolio, the number after a project's title stands for all of its works.

**Glossary** meanings come from your slide template, then from text that spells an abbreviation out, as in "discontinuous Galerkin (DG)", then from the sponsors ACORN knows, a [short list of explained terms](https://code.ornl.gov/research-enablement/acorn/-/blob/main/crates/acorn-export/assets/glossary.json) and ACORN's [list of acronyms](https://code.ornl.gov/research-enablement/acorn/-/blob/main/crates/acorn-schema/assets/constants/acronyms.csv).

To change how one works, add a `.json` file with its settings, such as `{ "menu": { "side": "right" } }` or `{ "pointer": { "color": "orange" } }`. Settings you leave out keep ACORN's values.

You can add [third-party plugins](https://github.com/hakimel/reveal.js/wiki/Plugins,-Tools-and-Hardware) from files you downloaded. Add all of a plugin's files under **Add plugin files**, or name each one:

```sh
acorn export .wiki/features/my-plan.md --format revealjs \
    --plugin-file clock.js --plugin-file clock.css --plugin-file clock.json
```

Use the plugin's browser build (often called UMD), not an ES module. ACORN finds the plugins in the scripts; if it misses one, list its global name in the `.json` file, as in `{ "plugins": ["RevealClock"] }`. All added files together can be up to 4 MiB. Files you add later in the dialog join the ones before them, and one with the same name takes its place. Your own copy of a plugin that ACORN includes, such as a newer `menu.js`, is used instead of ACORN's.

A plugin that loads more scripts, images or fonts from beside itself, such as Chalkboard with its pen pictures, does not find them.

> [!WARNING]
> An added plugin's code runs for everyone who opens the presentation, so use plugins you trust. Its network requests are blocked, but it could still open a web page with something from the slides in the address. In the browser workspace the new tab also keeps it away from your projects and settings; there, use **Download HTML** for the speaker view and PDF.

## Diagrams

`pikchr` and `mermaid` code fences in a project's text or in a plan become drawings on slides and in the browser workspace's details panel, as do `.pikchr` files a plan owns. ACORN saves each drawing with its source, and reuses it until the source changes:

| Source | Saved as |
| --- | --- |
| Project | `acorn-diagram-<name>.svg` beside the record, listed in the record's `media`. A record not named `index.json` adds its own name: `acorn-diagram-<record>--<name>.svg` |
| Plan in a folder | `_assets/diagrams/<name>.svg` in that folder |
| Plan in one file | `.wiki/_assets/diagrams/<plan path>/<name>.svg` |

HTML comments are left out of slides.

A diagram that cannot be drawn leaves a labeled placeholder, and the rest of the presentation is still created.

## Present and share

Open the file in a browser. Slides take the shape of the screen, from a tablet to a wide monitor, and their text grows to fill them. A list or table that continues on another slide moves items up when the screen has room for more, so a tall window can show on one slide what a wide one divides over two; printed slides keep the original division. <kbd>Space</kbd> steps through every slide in order. The left and right arrow keys move between topics, and up and down through the detail below one. <kbd>Esc</kbd> shows an overview, <kbd>F</kbd> fills the screen and <kbd>S</kbd> opens speaker notes. To make a PDF, add `?print-pdf` to the address and print.

> [!IMPORTANT]
> Speaker notes hold details that did not fit and the path of each source. Anyone with the file can read them. Turn off **Include speaker notes**, or use `--no-notes`, before sharing outside your team.

The file holds its images, RevealJS and its plugins, runs no other script and contacts no server. A project's lead image can be a PNG, JPEG, WebP or SVG file beside the record; an SVG that could run or load something is left out, and the report says why. It is limited to 16 MiB.
